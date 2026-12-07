//! Build effective snapshots from what real software already prints.
//!
//! Each importer reads a file the user produced (no subprocess, no network)
//! and decides, per setting, whether the value was inherited from the
//! product's defaults or chosen by the operator.
//!
//! | source | produce the input with | origin comes from |
//! |---|---|---|
//! | `postgresql` | `COPY (SELECT name, setting, unit, vartype, source FROM pg_settings) TO STDOUT WITH CSV HEADER` | `source`: `default`/`override` vs the rest |
//! | `mysql` | `mysql -B -e "SELECT v.VARIABLE_NAME, v.VARIABLE_VALUE, i.VARIABLE_SOURCE FROM performance_schema.global_variables v JOIN performance_schema.variables_info i USING (VARIABLE_NAME)"` | `VARIABLE_SOURCE`: `COMPILED` vs the rest |
//! | `mariadb` | `mariadb -B -e "SELECT VARIABLE_NAME, GLOBAL_VALUE, GLOBAL_VALUE_ORIGIN FROM information_schema.SYSTEM_VARIABLES WHERE VARIABLE_SCOPE <> 'SESSION ONLY'"` | `GLOBAL_VALUE_ORIGIN`: `COMPILE-TIME` and `AUTO` (sized by the server) vs the rest |
//! | `key-value` | `sshd -T`, `sysctl -a`, `git config -l`, … | equality with a second dump taken with an empty configuration (`--defaults`) |
//!
//! Values that differ on every host or build (versions, host names, UUIDs,
//! data paths) are dropped or rewritten to placeholders such as
//! `{hostname}` so that two installations compare on behavior only.

use crate::canonicalize::{Origin, Redaction, RuleOrder, Setting, Snapshot};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Postgresql,
    Mysql,
    Mariadb,
    KeyValue,
}

impl Source {
    pub fn adapter(self) -> &'static str {
        match self {
            Self::Postgresql => "postgresql",
            Self::Mysql => "mysql",
            Self::Mariadb => "mariadb",
            Self::KeyValue => "key-value",
        }
    }
}

pub struct Options<'a> {
    /// Setting names to leave out; a trailing `*` matches a prefix.
    pub ignore: &'a [String],
    /// For `key-value`: the same dump taken with an empty configuration.
    pub defaults: Option<&'a str>,
}

pub fn import(source: Source, text: &str, options: &Options<'_>) -> Result<Snapshot, String> {
    let settings = match source {
        Source::Postgresql => postgresql(text)?,
        Source::Mysql => mysql(text)?,
        Source::Mariadb => mariadb(text)?,
        Source::KeyValue => key_value(text, options.defaults)?,
    };
    let ignored = |name: &str| {
        options
            .ignore
            .iter()
            .any(|pattern| match pattern.strip_suffix('*') {
                Some(prefix) => name.starts_with(prefix),
                None => name == pattern,
            })
    };
    Ok(Snapshot {
        version: 1,
        adapter: source.adapter().into(),
        rule_order: RuleOrder::Ordered,
        redaction: match source {
            // Settings whose values can hold credentials; every other name,
            // including password_encryption, is policy and stays visible.
            Source::Postgresql => Redaction {
                name_heuristic: false,
                secret_settings: vec!["primary_conninfo".into(), "ssl_passphrase_command".into()],
            },
            // Neither system-variable view exposes credentials.
            Source::Mysql | Source::Mariadb => Redaction {
                name_heuristic: false,
                secret_settings: Vec::new(),
            },
            Source::KeyValue => Redaction::default(),
        },
        settings: settings
            .into_iter()
            .filter(|(name, _)| !ignored(name))
            .collect(),
        rules: Vec::new(),
    })
}

fn checked_name(name: &str) -> Result<(), String> {
    let ok = !name.is_empty()
        && name.len() <= 256
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'));
    if ok {
        Ok(())
    } else {
        Err(format!(
            "setting name {:?} is not an identifier (letters, digits, _ - .); leave it out with --ignore",
            truncate(name)
        ))
    }
}

fn truncate(text: &str) -> String {
    text.chars().take(60).collect()
}

fn insert(
    settings: &mut BTreeMap<String, Setting>,
    name: &str,
    value: Value,
    origin: Origin,
) -> Result<(), String> {
    checked_name(name)?;
    if settings
        .insert(name.into(), Setting { origin, value })
        .is_some()
    {
        return Err(format!("setting {:?} appears twice", truncate(name)));
    }
    Ok(())
}

/// Minimal RFC 4180 reader: quoted fields, doubled quotes, LF or CRLF.
fn csv_rows(text: &str) -> Result<Vec<Vec<String>>, String> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut chars = text.chars().peekable();
    let mut quoted = false;
    let mut started = false;
    while let Some(c) = chars.next() {
        if quoted {
            match c {
                '"' if chars.peek() == Some(&'"') => {
                    chars.next();
                    field.push('"');
                }
                '"' => quoted = false,
                _ => field.push(c),
            }
            continue;
        }
        match c {
            '"' if field.is_empty() => quoted = true,
            ',' => row.push(std::mem::take(&mut field)),
            '\r' if chars.peek() == Some(&'\n') => {}
            '\n' => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
                started = false;
                continue;
            }
            _ => field.push(c),
        }
        started = true;
    }
    if quoted {
        return Err("unterminated quoted CSV field".into());
    }
    if started || !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    Ok(rows)
}

fn columns(header: &[String], wanted: &[&str]) -> Result<Vec<usize>, String> {
    wanted
        .iter()
        .map(|name| {
            header
                .iter()
                .position(|h| h.eq_ignore_ascii_case(name))
                .ok_or_else(|| format!("input has no {name:?} column"))
        })
        .collect()
}

const MEMORY: [(&str, u64); 5] = [
    ("TB", 1 << 40),
    ("GB", 1 << 30),
    ("MB", 1 << 20),
    ("kB", 1 << 10),
    ("B", 1),
];
const TIME: [(&str, u64); 6] = [
    ("d", 86_400_000_000),
    ("h", 3_600_000_000),
    ("min", 60_000_000),
    ("s", 1_000_000),
    ("ms", 1_000),
    ("us", 1),
];

/// `16384` in units of `8kB` is `"128MB"`: the largest unit that divides the
/// value exactly, so the same quantity prints the same way in every version.
fn with_unit(setting: &str, unit: &str) -> Option<Value> {
    let number: i64 = setting.parse().ok()?;
    if number <= 0 {
        return Some(json!(number));
    }
    let digits = unit.trim_start_matches(|c: char| c.is_ascii_digit());
    let factor: u64 = match &unit[..unit.len() - digits.len()] {
        "" => 1,
        prefix => prefix.parse().ok()?,
    };
    let table: &[(&str, u64)] = if MEMORY.iter().any(|(u, _)| *u == digits) {
        &MEMORY
    } else if TIME.iter().any(|(u, _)| *u == digits) {
        &TIME
    } else {
        return None;
    };
    let base = table.iter().find(|(u, _)| *u == digits)?.1;
    let total = (number as u64).checked_mul(factor)?.checked_mul(base)?;
    let (name, size) = table.iter().find(|(_, size)| total % size == 0)?;
    Some(json!(format!("{}{name}", total / size)))
}

fn postgresql(text: &str) -> Result<BTreeMap<String, Setting>, String> {
    let rows = csv_rows(text)?;
    let (header, rows) = rows.split_first().ok_or("empty input")?;
    let [name, setting, unit, vartype, source] =
        columns(header, &["name", "setting", "unit", "vartype", "source"])?[..]
    else {
        unreachable!()
    };
    let field = |row: &[String], index: usize| row.get(index).cloned().unwrap_or_default();
    let data_directory = rows
        .iter()
        .find(|row| field(row, name) == "data_directory")
        .map(|row| field(row, setting))
        .filter(|path| !path.is_empty());
    let mut settings = BTreeMap::new();
    for row in rows.iter().filter(|row| !row.iter().all(String::is_empty)) {
        let key = field(row, name);
        // Build and memory-sizing facts, not configuration.
        if matches!(
            key.as_str(),
            "server_version"
                | "server_version_num"
                | "shared_memory_size"
                | "shared_memory_size_in_huge_pages"
        ) {
            continue;
        }
        let raw = field(row, setting);
        let unit = field(row, unit);
        let value = match field(row, vartype).as_str() {
            "bool" => match raw.as_str() {
                "on" => json!(true),
                "off" => json!(false),
                _ => json!(raw),
            },
            "integer" if !unit.is_empty() => {
                with_unit(&raw, &unit).unwrap_or(json!(format!("{raw}{unit}")))
            }
            "integer" => raw.parse::<i64>().map(Value::from).unwrap_or(json!(raw)),
            "real" if !unit.is_empty() => json!(format!("{raw}{unit}")),
            "real" => raw
                .parse::<f64>()
                .ok()
                .and_then(|n| serde_json::Number::from_f64(n).map(Value::Number))
                .unwrap_or(json!(raw)),
            _ => match &data_directory {
                Some(dir) if raw.contains(dir.as_str()) => {
                    json!(raw.replace(dir.as_str(), "{data_directory}"))
                }
                _ => json!(raw),
            },
        };
        let origin = match field(row, source).as_str() {
            "default" | "override" => Origin::Default,
            _ => Origin::Explicit,
        };
        insert(&mut settings, &key, value, origin)?;
    }
    Ok(settings)
}

fn mysql_unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('0') => out.push('\0'),
            Some('\\') => out.push('\\'),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}

fn mysql(text: &str) -> Result<BTreeMap<String, Setting>, String> {
    system_variables(
        text,
        ["VARIABLE_NAME", "VARIABLE_VALUE", "VARIABLE_SOURCE"],
        &["COMPILED"],
        &[
            "version",
            "version_with_update",
            "innodb_version",
            "build_id",
            "server_uuid",
            "hostname",
            "version_comment",
            // Replication state of this server, not configuration.
            "gtid_executed",
            "gtid_purged",
        ],
    )
}

fn mariadb(text: &str) -> Result<BTreeMap<String, Setting>, String> {
    system_variables(
        text,
        ["VARIABLE_NAME", "GLOBAL_VALUE", "GLOBAL_VALUE_ORIGIN"],
        // AUTO: sized by the server from the host or other settings, not
        // chosen by the operator.
        &["COMPILE-TIME", "AUTO"],
        &[
            "version",
            "version_comment",
            "version_source_revision",
            "version_ssl_library",
            "innodb_version",
            "wsrep_patch_version",
            "server_uid",
            "hostname",
            // Replication state of this server, not configuration.
            "gtid_binlog_pos",
            "gtid_binlog_state",
            "gtid_current_pos",
            "gtid_slave_pos",
        ],
    )
}

/// MySQL and MariaDB print the same shape: name, value, origin, tab
/// separated with backslash escapes, names in either case.
fn system_variables(
    text: &str,
    wanted: [&str; 3],
    default_origins: &[&str],
    volatile: &[&str],
) -> Result<BTreeMap<String, Setting>, String> {
    let mut lines = text.lines().filter(|line| !line.is_empty());
    let header: Vec<String> = lines
        .next()
        .ok_or("empty input")?
        .split('\t')
        .map(str::to_owned)
        .collect();
    let [name, value, source] = columns(&header, &wanted)?[..] else {
        unreachable!()
    };
    let rows: Vec<Vec<String>> = lines
        .map(|line| line.split('\t').map(mysql_unescape).collect())
        .collect();
    let field = |row: &[String], index: usize| row.get(index).cloned().unwrap_or_default();
    let lookup = |key: &str| {
        rows.iter()
            .find(|row| field(row, name).eq_ignore_ascii_case(key))
            .map(|row| field(row, value))
            .filter(|v| !v.is_empty())
    };
    let hostname = lookup("hostname");
    // "8.4" in "/usr/share/mysql-8.4/".
    let release = lookup("version").and_then(|v| {
        let mut parts = v.split('.');
        Some(format!("{}.{}", parts.next()?, parts.next()?))
    });
    let mut settings = BTreeMap::new();
    for row in &rows {
        let key = field(row, name).to_ascii_lowercase();
        if volatile.contains(&key.as_str()) {
            continue;
        }
        let mut raw = field(row, value);
        if let Some(host) = &hostname {
            raw = raw.replace(host.as_str(), "{hostname}");
        }
        if let Some(release) = &release
            && raw.contains('/')
        {
            raw = raw.replace(release.as_str(), "{version}");
        }
        let origin = if default_origins.contains(&field(row, source).as_str()) {
            Origin::Default
        } else {
            Origin::Explicit
        };
        let value = if FLAG_LISTS.contains(&key.as_str()) && !raw.is_empty() {
            flag_map(&raw).map(Value::Object)
        } else {
            flags(&raw)
        };
        insert(&mut settings, &key, value.unwrap_or(json!(raw)), origin)?;
    }
    Ok(settings)
}

/// `optimizer_switch`-style `name=value,name=value` lists become objects,
/// so a report names the one flag that changed.
fn flags(raw: &str) -> Option<Value> {
    flag_map(raw)
        .filter(|map| map.len() >= 2)
        .map(Value::Object)
}

/// Variables that are always `name=value` lists, even with one entry
/// (MariaDB's `character_set_collations` holds one pair by default in
/// 11.4 and five in 11.8).
const FLAG_LISTS: &[&str] = &[
    "optimizer_switch",
    "optimizer_trace",
    "character_set_collations",
];

fn flag_map(raw: &str) -> Option<serde_json::Map<String, Value>> {
    let mut map = serde_json::Map::new();
    for part in raw.split(',') {
        let (name, value) = part.split_once('=')?;
        let ident =
            !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
        if !ident || map.insert(name.to_owned(), json!(value)).is_some() {
            return None;
        }
    }
    Some(map)
}

/// `key value`, `key = value` or `key=value`, one per line; `#` comments.
/// Repeated keys (sshd's `hostkey`, `listenaddress`) become arrays.
fn key_value_pairs(text: &str) -> Result<BTreeMap<String, Value>, String> {
    let mut values: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = if let Some((k, v)) = line.split_once(" = ") {
            (k, v)
        } else {
            let space = line.find(char::is_whitespace);
            let equals = line.find('=');
            match (space, equals) {
                (Some(s), Some(e)) if e < s => (&line[..e], &line[e + 1..]),
                (Some(s), _) => (&line[..s], &line[s + 1..]),
                (None, Some(e)) => (&line[..e], &line[e + 1..]),
                (None, None) => (line, ""),
            }
        };
        values
            .entry(key.trim().into())
            .or_default()
            .push(value.trim().into());
    }
    Ok(values
        .into_iter()
        .map(|(key, mut list)| {
            let value = if list.len() == 1 {
                json!(list.remove(0))
            } else {
                json!(list)
            };
            (key, value)
        })
        .collect())
}

fn key_value(text: &str, defaults: Option<&str>) -> Result<BTreeMap<String, Setting>, String> {
    let values = key_value_pairs(text)?;
    let defaults = defaults.map(key_value_pairs).transpose()?;
    let mut settings = BTreeMap::new();
    for (key, value) in values {
        let origin = match &defaults {
            Some(defaults) if defaults.get(&key) == Some(&value) => Origin::Default,
            _ => Origin::Explicit,
        };
        insert(&mut settings, &key, value, origin)?;
    }
    Ok(settings)
}

/// Config lines that restore the baseline value of every shifted default.
pub fn pins(source: Source, shifted: &BTreeMap<String, Value>) -> String {
    let mut out = String::new();
    let mut names: BTreeSet<&String> = shifted.keys().collect();
    match source {
        Source::Postgresql => {
            out.push_str("# postgresql.conf: keep the previous defaults (review each line)\n");
            for name in std::mem::take(&mut names) {
                if name == "data_checksums" {
                    out.push_str("# data_checksums: chosen when the cluster is created (initdb --data-checksums / --no-data-checksums), not here\n");
                    continue;
                }
                let line = match &shifted[name] {
                    Value::Bool(b) => format!("{name} = {}", if *b { "on" } else { "off" }),
                    Value::Number(n) => format!("{name} = {n}"),
                    Value::String(s) => format!("{name} = '{}'", s.replace('\'', "''")),
                    other => format!("# {name}: cannot pin {other}"),
                };
                out.push_str(&line);
                out.push('\n');
            }
        }
        Source::Mysql | Source::Mariadb => {
            out.push_str(if source == Source::Mysql {
                "# my.cnf: keep the previous defaults (review each line)\n[mysqld]\n"
            } else {
                "# my.cnf: keep the previous defaults (review each line)\n[mariadb]\n"
            });
            for name in names {
                match &shifted[name] {
                    _ if name.starts_with("have_") => out.push_str(&format!(
                        "# {name}: read-only, reports what the build supports\n"
                    )),
                    Value::String(s) if s.contains('{') => out.push_str(&format!(
                        "# {name}: host- or version-specific, not pinned\n"
                    )),
                    Value::String(s) if s.starts_with('/') => out.push_str(&format!(
                        "# {name}: a path of this installation, not pinned\n"
                    )),
                    Value::String(s) if s.is_empty() => out.push_str(&format!("{name} = ''\n")),
                    Value::String(s) => out.push_str(&format!("{name} = {s}\n")),
                    Value::Object(map) => {
                        let list: Vec<String> = map
                            .iter()
                            .map(|(k, v)| format!("{k}={}", v.as_str().unwrap_or_default()))
                            .collect();
                        out.push_str(&format!("{name} = {}\n", list.join(",")));
                    }
                    other => out.push_str(&format!("{name} = {other}\n")),
                }
            }
        }
        Source::KeyValue => {
            out.push_str("# keep the previous defaults (review each line)\n");
            for name in names {
                match &shifted[name] {
                    Value::Array(items) => {
                        for item in items {
                            out.push_str(&format!(
                                "{name} {}\n",
                                item.as_str().unwrap_or_default()
                            ));
                        }
                    }
                    Value::String(s) => out.push_str(&format!("{name} {s}\n")),
                    other => out.push_str(&format!("{name} {other}\n")),
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> Options<'static> {
        Options {
            ignore: &[],
            defaults: None,
        }
    }

    #[test]
    fn postgresql_units_types_origins_and_volatile_values() {
        let csv = "name,setting,unit,vartype,source\n\
            DateStyle,\"ISO, MDY\",,string,configuration file\n\
            shared_buffers,16384,8kB,integer,command line\n\
            work_mem,4096,kB,integer,default\n\
            log_min_duration_statement,-1,ms,integer,default\n\
            checkpoint_timeout,300,s,integer,default\n\
            vacuum_cost_delay,2,ms,real,default\n\
            jit,on,,bool,default\n\
            data_directory,/var/lib/pg,,string,override\n\
            hba_file,/var/lib/pg/pg_hba.conf,,string,override\n\
            server_version,17.2,,string,default\n";
        let s = import(Source::Postgresql, csv, &opts()).unwrap();
        let v = |n: &str| s.settings[n].value.clone();
        assert_eq!(v("DateStyle"), json!("ISO, MDY"));
        assert_eq!(v("shared_buffers"), json!("128MB"));
        assert_eq!(v("work_mem"), json!("4MB"));
        assert_eq!(v("log_min_duration_statement"), json!(-1));
        assert_eq!(v("checkpoint_timeout"), json!("5min"));
        assert_eq!(v("vacuum_cost_delay"), json!("2ms"));
        assert_eq!(v("jit"), json!(true));
        assert_eq!(v("hba_file"), json!("{data_directory}/pg_hba.conf"));
        assert!(!s.settings.contains_key("server_version"));
        assert!(s.settings["shared_buffers"].origin == Origin::Explicit);
        assert!(s.settings["data_directory"].origin == Origin::Default);
    }

    #[test]
    fn mysql_unescapes_and_neutralises_host_and_release() {
        let tsv = "VARIABLE_NAME\tVARIABLE_VALUE\tVARIABLE_SOURCE\n\
            hostname\tdb1\tCOMPILED\n\
            version\t8.4.3\tCOMPILED\n\
            relay_log\tdb1-relay-bin\tCOMPILED\n\
            lc_messages_dir\t/usr/share/mysql-8.4/\tCOMPILED\n\
            init_connect\ta\\tb\tGLOBAL\n\
            optimizer_switch\tmrr=on,skip_scan=off\tCOMPILED\n\
            max_connections\t50\tCOMMAND_LINE\n";
        let s = import(Source::Mysql, tsv, &opts()).unwrap();
        assert_eq!(s.settings["relay_log"].value, json!("{hostname}-relay-bin"));
        assert_eq!(
            s.settings["lc_messages_dir"].value,
            json!("/usr/share/mysql-{version}/")
        );
        assert_eq!(s.settings["init_connect"].value, json!("a\tb"));
        assert_eq!(
            s.settings["optimizer_switch"].value,
            json!({"mrr": "on", "skip_scan": "off"})
        );
        let pinned = pins(
            Source::Mysql,
            &BTreeMap::from([(
                "optimizer_switch".to_owned(),
                s.settings["optimizer_switch"].value.clone(),
            )]),
        );
        assert!(pinned.contains("optimizer_switch = mrr=on,skip_scan=off\n"));
        assert!(s.settings["max_connections"].origin == Origin::Explicit);
        assert!(!s.settings.contains_key("hostname"));
    }

    #[test]
    fn key_value_formats_repeats_defaults_and_ignore() {
        let text =
            "port 2222\nhostkey /a\nhostkey /b\nnet.ipv4.ip_forward = 1\nuser.name=Ada\n# note\n";
        let defaults = "port 22\nhostkey /a\nhostkey /b\nnet.ipv4.ip_forward = 1\n";
        let ignore = vec!["user.*".to_owned()];
        let s = import(
            Source::KeyValue,
            text,
            &Options {
                ignore: &ignore,
                defaults: Some(defaults),
            },
        )
        .unwrap();
        assert_eq!(s.settings["hostkey"].value, json!(["/a", "/b"]));
        assert!(s.settings["hostkey"].origin == Origin::Default);
        assert!(s.settings["port"].origin == Origin::Explicit);
        assert!(s.settings["net.ipv4.ip_forward"].origin == Origin::Default);
        assert!(!s.settings.contains_key("user.name"));
        let bad = import(Source::KeyValue, "includeif.gitdir:~/x.path=y\n", &opts());
        assert!(bad.unwrap_err().contains("--ignore"));
    }

    #[test]
    fn pins_quote_per_format() {
        let mut shifted = BTreeMap::new();
        shifted.insert("jit".to_owned(), json!(false));
        shifted.insert("search_path".to_owned(), json!("'$user', public"));
        shifted.insert("work_mem".to_owned(), json!("4MB"));
        let pg = pins(Source::Postgresql, &shifted);
        assert!(pg.contains("jit = off\n"));
        assert!(pg.contains("search_path = '''$user'', public'\n"));
        assert!(pg.contains("work_mem = '4MB'\n"));
        let mut my = BTreeMap::new();
        my.insert("relay_log".to_owned(), json!("{hostname}-relay-bin"));
        my.insert("innodb_flush_method".to_owned(), json!("fsync"));
        let my = pins(Source::Mysql, &my);
        assert!(my.contains("[mysqld]\ninnodb_flush_method = fsync\n"));
        assert!(my.contains("# relay_log: host- or version-specific"));
    }

    #[test]
    fn csv_reader_handles_quotes_and_crlf() {
        let rows = csv_rows("a,b\r\n\"x, \"\"y\"\"\",\r\n").unwrap();
        assert_eq!(rows, vec![vec!["a", "b"], vec!["x, \"y\"", ""]]);
        assert!(csv_rows("\"open").is_err());
    }
}
