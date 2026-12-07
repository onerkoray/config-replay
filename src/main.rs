use clap::{Parser, Subcommand, ValueEnum, error::ErrorKind};
use config_replay::{
    adapters, canonicalize::Snapshot, diff, import, input, redact::Redactor, report,
};
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Clone, Copy, ValueEnum)]
enum Gate {
    DefaultShift,
    /// Default shifts, or settings the baseline set that the target lacks.
    Upgrade,
    Any,
    None,
}

#[derive(Clone, Copy, ValueEnum)]
enum Source {
    Postgresql,
    Mysql,
    Mariadb,
    KeyValue,
}

impl From<Source> for import::Source {
    fn from(source: Source) -> Self {
        match source {
            Source::Postgresql => Self::Postgresql,
            Source::Mysql => Self::Mysql,
            Source::Mariadb => Self::Mariadb,
            Source::KeyValue => Self::KeyValue,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum Adapter {
    CloakdbDemo,
    ExampleCli,
}

#[derive(Clone, Copy, ValueEnum)]
enum Profile {
    Legacy,
    Current,
}

#[derive(Subcommand)]
enum Command {
    /// Write a resolved snapshot for a demonstration adapter to stdout.
    Export {
        #[arg(long, value_enum)]
        adapter: Adapter,
        #[arg(long, value_enum)]
        profile: Profile,
        #[arg(long)]
        input: PathBuf,
    },
    /// Build a snapshot from a settings dump of real software, to stdout.
    Import {
        #[arg(long, value_enum)]
        from: Source,
        #[arg(long)]
        input: PathBuf,
        /// key-value only: the same dump taken with an empty configuration;
        /// values equal to it are classified as defaults.
        #[arg(long)]
        defaults: Option<PathBuf>,
        /// Leave a setting out (repeatable); a trailing `*` matches a prefix.
        #[arg(long)]
        ignore: Vec<String>,
    },
}

#[derive(Parser)]
#[command(
    version,
    about = "Compare effective configuration snapshots",
    args_conflicts_with_subcommands = true
)]
struct Args {
    #[arg(long)]
    baseline: Option<PathBuf>,
    #[arg(long)]
    target: Option<PathBuf>,
    #[arg(long, default_value = "report.json")]
    out_json: PathBuf,
    #[arg(long, default_value = "report.html")]
    out_html: PathBuf,
    /// Also write the changes as Markdown (for a PR comment or upgrade notes).
    #[arg(long)]
    out_md: Option<PathBuf>,
    #[arg(long)]
    redact_path: Vec<String>,
    #[arg(long, value_enum, default_value = "any")]
    fail_on: Gate,
    /// Write config lines that restore every shifted default's baseline value.
    #[arg(long, requires = "pin_format")]
    pin_out: Option<PathBuf>,
    #[arg(long, value_enum)]
    pin_format: Option<Source>,
    #[command(subcommand)]
    command: Option<Command>,
}

fn read_snapshot(path: &std::path::Path) -> Result<Snapshot, &'static str> {
    serde_json::from_value(input::read(path)?).map_err(|_| "invalid effective snapshot contract")
}

fn run(args: Args) -> Result<u8, &'static str> {
    if let Some(Command::Export {
        adapter,
        profile,
        input,
    }) = args.command
    {
        let adapter = match adapter {
            Adapter::CloakdbDemo => adapters::Adapter::CloakdbDemo,
            Adapter::ExampleCli => adapters::Adapter::ExampleCli,
        };
        let profile = match profile {
            Profile::Legacy => adapters::Profile::Legacy,
            Profile::Current => adapters::Profile::Current,
        };
        let snapshot = adapters::export(adapter, profile, input::read(&input)?)?;
        let mut output = io::stdout().lock();
        serde_json::to_writer_pretty(&mut output, &snapshot)
            .map_err(|_| "cannot write snapshot")?;
        writeln!(output).map_err(|_| "cannot write snapshot")?;
        return Ok(0);
    }

    if let Some(Command::Import {
        from,
        input,
        defaults,
        ignore,
    }) = args.command
    {
        let text = input::read_text(&input)?;
        let defaults = defaults.as_deref().map(input::read_text).transpose()?;
        let options = import::Options {
            ignore: &ignore,
            defaults: defaults.as_deref(),
        };
        if defaults.is_some() && !matches!(from, Source::KeyValue) {
            return Err("--defaults applies to --from key-value only");
        }
        let snapshot = import::import(from.into(), &text, &options).map_err(|reason| {
            eprintln!("config-replay: {reason}");
            "cannot import settings"
        })?;
        let mut output = io::stdout().lock();
        serde_json::to_writer_pretty(&mut output, &snapshot)
            .map_err(|_| "cannot write snapshot")?;
        writeln!(output).map_err(|_| "cannot write snapshot")?;
        return Ok(0);
    }

    let baseline = args
        .baseline
        .ok_or("--baseline and --target are required")?;
    let target = args.target.ok_or("--baseline and --target are required")?;
    let paths = [&*baseline, &*target];
    let json_path = input::output_path(&args.out_json, &paths)
        .map_err(|_| "unsafe or unavailable JSON output path")?;
    let html_path = input::output_path(&args.out_html, &paths)
        .map_err(|_| "unsafe or unavailable HTML output path")?;
    let pin_path = args
        .pin_out
        .as_deref()
        .map(|path| input::output_path(path, &paths))
        .transpose()
        .map_err(|_| "unsafe or unavailable pin output path")?;
    let md_path = args
        .out_md
        .as_deref()
        .map(|path| input::output_path(path, &paths))
        .transpose()
        .map_err(|_| "unsafe or unavailable Markdown output path")?;
    let mut outputs = vec![&json_path, &html_path];
    outputs.extend(pin_path.as_ref());
    outputs.extend(md_path.as_ref());
    if outputs
        .iter()
        .collect::<std::collections::BTreeSet<_>>()
        .len()
        != outputs.len()
    {
        return Err("output paths must differ");
    }
    if json_path == html_path
        || (cfg!(windows)
            && json_path
                .to_string_lossy()
                .eq_ignore_ascii_case(&html_path.to_string_lossy()))
    {
        return Err("JSON and HTML output paths must differ");
    }
    let baseline_snapshot = read_snapshot(&baseline)?;
    let target_snapshot = read_snapshot(&target)?;
    let redactor = Redactor::new(&args.redact_path)?
        .with_hints(&[&baseline_snapshot.redaction, &target_snapshot.redaction]);
    let baseline_values: BTreeMap<String, serde_json::Value> = baseline_snapshot
        .settings
        .iter()
        .map(|(name, setting)| (name.clone(), setting.value.clone()))
        .collect();
    let result = diff::compare(baseline_snapshot, target_snapshot, &redactor)?;
    if let (Some(path), Some(format)) = (&pin_path, args.pin_format) {
        let shifted: BTreeMap<String, serde_json::Value> = result
            .entries
            .iter()
            .filter(|entry| entry.status == diff::Status::DefaultShifted)
            .filter_map(|entry| {
                // A shifted member of an object pins the whole setting.
                let rest = entry.path.strip_prefix("/settings/")?;
                Some(rest.split('/').next().unwrap_or(rest))
            })
            .filter_map(|name| Some((name.to_owned(), baseline_values.get(name)?.clone())))
            .collect();
        report::write(path, &import::pins(format.into(), &shifted))
            .map_err(|_| "cannot write pin file")?;
    }
    let json = report::json(&result).map_err(|_| "cannot encode JSON report")?;
    let html = report::html(&result).map_err(|_| "cannot encode HTML report")?;
    report::write(&json_path, &json).map_err(|_| "cannot write JSON report")?;
    report::write(&html_path, &html).map_err(|_| "cannot write HTML report")?;
    if let Some(path) = &md_path {
        report::write(path, &report::markdown(&result))
            .map_err(|_| "cannot write Markdown report")?;
    }
    let summary = result.summary;
    let changed = summary.default_shifted
        + summary.rule_diverged
        + summary.redacted_changed
        + summary.introduced
        + summary.removed;
    eprintln!(
        "Config Replay: {changed} changed, {} unchanged",
        summary.unchanged
    );
    Ok(u8::from(match args.fail_on {
        Gate::DefaultShift => summary.default_shifted > 0,
        Gate::Upgrade => summary.default_shifted + summary.removed_explicit > 0,
        Gate::Any => changed > 0,
        Gate::None => false,
    }))
}

fn main() -> ExitCode {
    let args = match Args::try_parse() {
        Ok(args) => args,
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ) =>
        {
            let _ = error.print();
            return ExitCode::SUCCESS;
        }
        Err(_) => {
            eprintln!("config-replay: invalid arguments; see --help");
            return ExitCode::from(2);
        }
    };
    match run(args) {
        Ok(code) => ExitCode::from(code),
        Err(reason) => {
            eprintln!("config-replay: {reason}");
            ExitCode::from(2)
        }
    }
}
