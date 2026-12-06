use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    Default,
    Explicit,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Setting {
    pub origin: Origin,
    pub value: Value,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub id: String,
    pub priority: i32,
    pub effect: Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleOrder {
    #[default]
    Ordered,
    Independent,
}

impl RuleOrder {
    fn is_ordered(&self) -> bool {
        *self == Self::Ordered
    }
}

/// How the producer wants its secrets found. Producers that know their
/// settings (the importers) declare secret settings and turn off the
/// field-name heuristic, which otherwise masks `password_encryption` or
/// MySQL's `key_buffer_size`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Redaction {
    #[serde(default = "yes")]
    pub name_heuristic: bool,
    #[serde(default)]
    pub secret_settings: Vec<String>,
}

fn yes() -> bool {
    true
}

impl Default for Redaction {
    fn default() -> Self {
        Self {
            name_heuristic: true,
            secret_settings: Vec::new(),
        }
    }
}

impl Redaction {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub version: u32,
    pub adapter: String,
    #[serde(default, skip_serializing_if = "RuleOrder::is_ordered")]
    pub rule_order: RuleOrder,
    #[serde(default, skip_serializing_if = "Redaction::is_default")]
    pub redaction: Redaction,
    pub settings: BTreeMap<String, Setting>,
    pub rules: Vec<Rule>,
}

pub type Path = Vec<String>;
pub type Entries = BTreeMap<Path, (Option<Origin>, Value)>;

fn public_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 256
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
}

impl Snapshot {
    pub fn canonicalize(self) -> Result<Entries, &'static str> {
        if self.version != 1
            || !public_id(&self.adapter)
            || self.settings.keys().any(|name| !public_id(name))
        {
            return Err("unsupported snapshot version or identifier");
        }
        let mut entries = Entries::new();
        for (name, setting) in self.settings {
            entries.insert(
                vec!["settings".into(), name],
                (Some(setting.origin), setting.value),
            );
        }
        let mut ids = BTreeSet::new();
        let mut rules = self.rules;
        // Stable sort keeps input precedence when rules share a priority.
        if self.rule_order.is_ordered() {
            rules.sort_by_key(|rule| std::cmp::Reverse(rule.priority));
        }
        for (order, rule) in rules.into_iter().enumerate() {
            if !public_id(&rule.id) || !ids.insert(rule.id.clone()) {
                return Err("invalid or duplicate rule identifier");
            }
            let mut snapshot = json!({"priority": rule.priority, "effect": rule.effect});
            if self.rule_order.is_ordered() {
                snapshot["order"] = json!(order);
            }
            entries.insert(vec!["rules".into(), rule.id], (None, snapshot));
        }
        Ok(entries)
    }
}
