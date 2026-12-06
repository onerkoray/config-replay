use crate::diff::{Report, Status};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

pub fn json(report: &Report) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(report).map(|mut text| {
        text.push('\n');
        text
    })
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn html(report: &Report) -> Result<String, serde_json::Error> {
    let mut rows = String::new();
    for entry in &report.entries {
        let label = match entry.status {
            Status::Unchanged => "unchanged",
            Status::DefaultShifted => "default_shifted",
            Status::RuleDiverged => "rule_diverged",
            Status::RedactedChanged => "redacted_changed",
            Status::Introduced => "introduced",
            Status::Removed => "removed",
        };
        let before = escape(&serde_json::to_string(&entry.before)?);
        let after = escape(&serde_json::to_string(&entry.after)?);
        rows.push_str(&format!(
            "<tr><th scope=\"row\">{}</th><td>{label}</td><td><code>{before}</code></td><td><code>{after}</code></td></tr>\n",
            escape(&entry.path)
        ));
    }
    let summary = &report.summary;
    Ok(format!(
        r#"<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
<title>Config Replay report</title>
<style>
body {{font: 16px system-ui,sans-serif; color:#152033; background:#f3f6f9; margin:0}}
main {{max-width:70rem; margin:auto; padding:2rem 1rem}}
table {{width:100%; border-collapse:collapse; background:white}}
th,td {{text-align:left; padding:.6rem; border-bottom:1px solid #d7e0e8; overflow-wrap:anywhere}}
.table {{overflow:auto; border:1px solid #d7e0e8; border-radius:.5rem}}
</style>
<main>
<h1>Config Replay report</h1>
<p>{} · {} unchanged · {} default shifts · {} rule divergences · {} redacted changes · {} introduced · {} removed</p>
<div class="table"><table>
<thead><tr><th scope="col">Path</th><th scope="col">Result</th><th scope="col">Baseline</th><th scope="col">Target</th></tr></thead>
<tbody>{rows}</tbody>
</table></div>
</main></html>
"#,
        escape(&report.adapter),
        summary.unchanged,
        summary.default_shifted,
        summary.rule_diverged,
        summary.redacted_changed,
        summary.introduced,
        summary.removed
    ))
}

fn md_cell(value: &str) -> String {
    let text: String = value.chars().take(80).collect();
    let text = if value.chars().count() > 80 {
        format!("{text}…")
    } else {
        text
    };
    format!(
        "`{}`",
        text.replace('|', "\\|")
            .replace('`', "'")
            .replace(['\n', '\r'], " ")
    )
}

fn md_preview(preview: &crate::redact::Preview) -> String {
    use crate::redact::Preview;
    match preview {
        Preview::Missing => "—".into(),
        Preview::Redacted => "*redacted*".into(),
        Preview::Object => "*object*".into(),
        Preview::Array => "*array*".into(),
        Preview::Scalar(value) => md_cell(&match value {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        }),
    }
}

/// Changes only, grouped by result, for a pull-request comment or upgrade notes.
pub fn markdown(report: &Report) -> String {
    let s = &report.summary;
    let mut out = format!(
        "## Config Replay: {}\n\n{} default shifts · {} rule divergences · {} redacted changes · {} introduced · {} removed ({} set explicitly) · {} unchanged\n",
        report.adapter,
        s.default_shifted,
        s.rule_diverged,
        s.redacted_changed,
        s.introduced,
        s.removed,
        s.removed_explicit,
        s.unchanged
    );
    let groups = [
        (
            Status::DefaultShifted,
            "Default shifts",
            "Inherited values that changed: the configuration did not, the behavior did.",
        ),
        (Status::Removed, "Removed", "Present in the baseline only."),
        (
            Status::RuleDiverged,
            "Rule divergences",
            "Explicit values, rules, and shape changes.",
        ),
        (
            Status::RedactedChanged,
            "Redacted changes",
            "Secret values that changed; values are not shown.",
        ),
        (
            Status::Introduced,
            "Introduced",
            "Present in the target only.",
        ),
    ];
    for (status, title, note) in groups {
        let rows: Vec<_> = report
            .entries
            .iter()
            .filter(|e| e.status == status)
            .collect();
        if rows.is_empty() {
            continue;
        }
        out.push_str(&format!(
            "\n### {title} ({})\n\n{note}\n\n| path | baseline | target |\n|---|---|---|\n",
            rows.len()
        ));
        for entry in rows {
            let origin = match (status, entry.before_origin) {
                (Status::Removed, Some(crate::canonicalize::Origin::Explicit)) => " (explicit)",
                _ => "",
            };
            out.push_str(&format!(
                "| `{}`{origin} | {} | {} |\n",
                entry.path.replace('|', "\\|"),
                md_preview(&entry.before),
                md_preview(&entry.after)
            ));
        }
    }
    out
}

pub fn write(path: &Path, content: &str) -> io::Result<()> {
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let temporary = path.with_file_name(format!(
        ".config-replay-{}-{}.tmp",
        std::process::id(),
        SERIAL.fetch_add(1, Ordering::Relaxed)
    ));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&temporary)?;
    let written = file.write_all(content.as_bytes());
    drop(file);
    let result = written.and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}
