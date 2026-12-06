use crate::canonicalize::{Origin, Path, Snapshot};
use crate::redact::{Preview, Redactor, pointer};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Unchanged,
    DefaultShifted,
    RuleDiverged,
    RedactedChanged,
    /// A setting that exists only in the target (a new knob).
    Introduced,
    /// A setting that exists only in the baseline.
    Removed,
}

#[derive(Serialize)]
pub struct Entry {
    pub path: String,
    pub status: Status,
    pub(crate) before: Preview,
    pub(crate) after: Preview,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before_origin: Option<Origin>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after_origin: Option<Origin>,
}

#[derive(Default, Serialize)]
pub struct Summary {
    pub unchanged: usize,
    pub default_shifted: usize,
    pub rule_diverged: usize,
    pub redacted_changed: usize,
    pub introduced: usize,
    pub removed: usize,
    /// Removed settings that the baseline set explicitly: configuration
    /// the target no longer has.
    pub removed_explicit: usize,
}

#[derive(Serialize)]
pub struct Report {
    pub version: u32,
    pub adapter: String,
    pub summary: Summary,
    pub entries: Vec<Entry>,
}

pub fn compare(
    baseline: Snapshot,
    target: Snapshot,
    redactor: &Redactor,
) -> Result<Report, &'static str> {
    if baseline.adapter != target.adapter {
        return Err("snapshot adapter identifiers differ");
    }
    if baseline.rule_order != target.rule_order {
        return Err("snapshot rule order modes differ");
    }
    let adapter = baseline.adapter.clone();
    let before = baseline.canonicalize()?;
    let after = target.canonicalize()?;
    redactor.validate(&before, &after)?;
    let mut report = Report {
        version: 2,
        adapter,
        summary: Summary::default(),
        entries: Vec::new(),
    };
    for path in before.keys().chain(after.keys()).collect::<BTreeSet<_>>() {
        let old = before.get(path);
        let new = after.get(path);
        let before_origin = old.and_then(|item| item.0);
        let after_origin = new.and_then(|item| item.0);
        let defaults =
            before_origin == Some(Origin::Default) && after_origin == Some(Origin::Default);
        let presence = match (path.first().map(String::as_str), old, new) {
            (Some("settings"), None, Some(_)) => Some(Status::Introduced),
            (Some("settings"), Some(_), None) => Some(Status::Removed),
            _ => None,
        };
        if presence == Some(Status::Removed) && before_origin == Some(Origin::Explicit) {
            report.summary.removed_explicit += 1;
        }
        let first = report.entries.len();
        compare_node(
            &mut report,
            redactor,
            &mut path.clone(),
            old.map(|item| &item.1),
            new.map(|item| &item.1),
            defaults,
            presence,
        );
        if let Some(entry) = report.entries.get_mut(first) {
            entry.before_origin = before_origin;
            entry.after_origin = after_origin;
        }
    }
    Ok(report)
}

fn child_names(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::Object(map)) => map.keys().cloned().collect(),
        Some(Value::Array(items)) => (0..items.len()).map(|index| index.to_string()).collect(),
        _ => Vec::new(),
    }
}

fn child<'a>(value: Option<&'a Value>, name: &str) -> Option<&'a Value> {
    match value {
        Some(Value::Object(map)) => map.get(name),
        Some(Value::Array(items)) => items.get(name.parse::<usize>().ok()?),
        _ => None,
    }
}

fn compare_node(
    report: &mut Report,
    redactor: &Redactor,
    path: &mut Path,
    before: Option<&Value>,
    after: Option<&Value>,
    defaults: bool,
    presence: Option<Status>,
) {
    let scalar_present = [before, after]
        .into_iter()
        .flatten()
        .any(|value| !value.is_object() && !value.is_array());
    let hidden = redactor.masks(path)
        || (scalar_present
            && (redactor.has_descendant(path)
                || [before, after]
                    .into_iter()
                    .flatten()
                    .any(|value| redactor.contains_secret_fields(value))));
    let (status, old, new) = if hidden {
        let (changed, old, new) = Redactor::hidden_pair(before, after);
        (
            if changed {
                Status::RedactedChanged
            } else {
                Status::Unchanged
            },
            old,
            new,
        )
    } else {
        let equal = match (before, after) {
            (Some(Value::Object(_)), Some(Value::Object(_)))
            | (Some(Value::Array(_)), Some(Value::Array(_))) => true,
            _ => before == after,
        };
        let status = if equal {
            Status::Unchanged
        } else if let Some(presence) = presence {
            presence
        } else if defaults {
            Status::DefaultShifted
        } else {
            Status::RuleDiverged
        };
        (status, Preview::public(before), Preview::public(after))
    };
    match status {
        Status::Unchanged => report.summary.unchanged += 1,
        Status::DefaultShifted => report.summary.default_shifted += 1,
        Status::RuleDiverged => report.summary.rule_diverged += 1,
        Status::RedactedChanged => report.summary.redacted_changed += 1,
        Status::Introduced => report.summary.introduced += 1,
        Status::Removed => report.summary.removed += 1,
    }
    report.entries.push(Entry {
        path: pointer(path),
        status,
        before: old,
        after: new,
        before_origin: None,
        after_origin: None,
    });
    if !hidden {
        for name in child_names(before)
            .into_iter()
            .chain(child_names(after))
            .collect::<BTreeSet<_>>()
        {
            let old = child(before, &name);
            let new = child(after, &name);
            path.push(name);
            compare_node(report, redactor, path, old, new, defaults, presence);
            path.pop();
        }
    }
}
