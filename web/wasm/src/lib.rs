//! The Config Replay engine for the browser page: import two settings
//! exports, compare them, and return the report, Markdown notes and the pin
//! file, exactly as `config-replay import` and `config-replay --baseline
//! --target --pin-out` produce them.

use config_replay::{diff, import, redact::Redactor, report};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

fn source(name: &str) -> Result<import::Source, String> {
    match name {
        "postgresql" => Ok(import::Source::Postgresql),
        "mysql" => Ok(import::Source::Mysql),
        "mariadb" => Ok(import::Source::Mariadb),
        other => Err(format!("unknown source {other:?}")),
    }
}

/// Compares two exports of one database engine. `ignore` lists setting
/// names to leave out, comma-separated, `prefix*` allowed (`--ignore`).
/// Returns JSON:
/// `{ report, markdown, pins, baseline: {name: {value, origin}}, target: {…} }`.
#[wasm_bindgen]
pub fn replay(engine: &str, baseline: &str, target: &str, ignore: &str) -> Result<String, String> {
    let src = source(engine)?;
    let ignore: Vec<String> = ignore
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect();
    let options = import::Options {
        ignore: &ignore,
        defaults: None,
    };
    let a = import::import(src, baseline, &options).map_err(|e| format!("Baseline: {e}"))?;
    let b = import::import(src, target, &options).map_err(|e| format!("Target: {e}"))?;
    let settings = |s: &config_replay::canonicalize::Snapshot| -> Value {
        s.settings
            .iter()
            .map(|(k, v)| (k.clone(), json!({ "value": v.value, "origin": v.origin })))
            .collect()
    };
    let (sa, sb) = (settings(&a), settings(&b));
    let baseline_values: BTreeMap<String, Value> = a
        .settings
        .iter()
        .map(|(k, v)| (k.clone(), v.value.clone()))
        .collect();
    let redactor = Redactor::new(&[])?.with_hints(&[&a.redaction, &b.redaction]);
    let result = diff::compare(a, b, &redactor)?;
    let shifted: BTreeMap<String, Value> = result
        .entries
        .iter()
        .filter(|e| e.status == diff::Status::DefaultShifted)
        .filter_map(|e| {
            let rest = e.path.strip_prefix("/settings/")?;
            Some(rest.split('/').next().unwrap_or(rest))
        })
        .filter_map(|name| Some((name.to_owned(), baseline_values.get(name)?.clone())))
        .collect();
    let out = json!({
        "report": serde_json::from_str::<Value>(&report::json(&result).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?,
        "markdown": report::markdown(&result),
        "pins": import::pins(src, &shifted),
        "baseline": sa,
        "target": sb,
    });
    Ok(out.to_string())
}

#[wasm_bindgen]
pub fn version() -> String {
    config_replay::VERSION.to_owned()
}
