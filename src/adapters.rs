use crate::canonicalize::{Origin, Rule, Setting, Snapshot};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub enum Adapter {
    CloakdbDemo,
    ExampleCli,
}

#[derive(Clone, Copy)]
pub enum Profile {
    Legacy,
    Current,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    Keep,
    Reject,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Policy {
    unmatched_column: Option<Action>,
    rules: Vec<Rule>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CliConfig {
    retries: Option<u32>,
    format: String,
}

fn setting<T>(explicit: Option<T>, default: T, encode: impl FnOnce(T) -> Value) -> Setting {
    let (value, origin) = match explicit {
        Some(value) => (value, Origin::Explicit),
        None => (default, Origin::Default),
    };
    Setting {
        value: encode(value),
        origin,
    }
}

pub fn export(adapter: Adapter, profile: Profile, input: Value) -> Result<Snapshot, &'static str> {
    let (name, settings, rules) = match adapter {
        Adapter::CloakdbDemo => {
            let policy: Policy =
                serde_json::from_value(input).map_err(|_| "invalid demo policy")?;
            let fallback = match profile {
                Profile::Legacy => Action::Keep,
                Profile::Current => Action::Reject,
            };
            let unmatched = setting(policy.unmatched_column, fallback, |action| match action {
                Action::Keep => json!("keep"),
                Action::Reject => json!("reject"),
            });
            (
                "cloakdb-demo",
                BTreeMap::from([("unmatched_column".into(), unmatched)]),
                policy.rules,
            )
        }
        Adapter::ExampleCli => {
            let config: CliConfig =
                serde_json::from_value(input).map_err(|_| "invalid example CLI config")?;
            if !matches!(config.format.as_str(), "json" | "text") {
                return Err("unsupported example CLI format");
            }
            let retries = setting(
                config.retries,
                match profile {
                    Profile::Legacy => 0,
                    Profile::Current => 2,
                },
                |value| json!(value),
            );
            let format = Setting {
                origin: Origin::Explicit,
                value: json!(config.format),
            };
            (
                "example-cli",
                BTreeMap::from([("retries".into(), retries), ("format".into(), format)]),
                vec![],
            )
        }
    };
    Ok(Snapshot {
        version: 1,
        adapter: name.to_owned(),
        rule_order: Default::default(),
        redaction: Default::default(),
        settings,
        rules,
    })
}
