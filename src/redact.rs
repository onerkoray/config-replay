use crate::canonicalize::{Entries, Path};
use serde::Serialize;
use serde_json::Value;

#[derive(Default)]
pub struct Redactor {
    paths: Vec<Path>,
}

#[derive(Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub(crate) enum Preview {
    Missing,
    Redacted,
    Object,
    Array,
    Scalar(Value),
}

impl Preview {
    pub(crate) fn public(value: Option<&Value>) -> Self {
        match value {
            None => Self::Missing,
            Some(Value::Object(_)) => Self::Object,
            Some(Value::Array(_)) => Self::Array,
            Some(value) => Self::Scalar(value.clone()),
        }
    }
}

fn sensitive(name: &str) -> bool {
    let mut words = String::new();
    let mut previous_lower = false;
    for ch in name.chars() {
        if !ch.is_ascii_alphanumeric() || (previous_lower && ch.is_ascii_uppercase()) {
            words.push(' ');
        }
        if ch.is_ascii_alphanumeric() {
            words.push(ch.to_ascii_lowercase());
        }
        previous_lower = ch.is_ascii_lowercase() || ch.is_ascii_digit();
    }
    let compact = words.replace(' ', "");
    words.split_whitespace().any(|word| {
        matches!(
            word,
            "password"
                | "passwords"
                | "passwd"
                | "passphrase"
                | "token"
                | "tokens"
                | "key"
                | "secret"
                | "secrets"
                | "dsn"
                | "dsns"
                | "authorization"
                | "credential"
                | "credentials"
        )
    }) || matches!(
        compact.as_str(),
        "apikey"
            | "privatekey"
            | "clientsecret"
            | "accesstoken"
            | "refreshtoken"
            | "databaseurl"
            | "connectionstring"
    )
}

impl Redactor {
    pub fn new(pointers: &[String]) -> Result<Self, &'static str> {
        let mut paths = Vec::new();
        for pointer in pointers {
            let pointer = pointer
                .strip_prefix('/')
                .ok_or("redact paths must be JSON Pointers")?;
            let path = pointer
                .split('/')
                .map(|part| {
                    let mut chars = part.chars();
                    let mut decoded = String::new();
                    while let Some(ch) = chars.next() {
                        decoded.push(match ch {
                            '~' => match chars.next() {
                                Some('0') => '~',
                                Some('1') => '/',
                                _ => return Err("invalid JSON Pointer escape"),
                            },
                            _ => ch,
                        });
                    }
                    Ok(decoded)
                })
                .collect::<Result<Path, _>>()?;
            if path.len() < 2 || !matches!(path[0].as_str(), "settings" | "rules") {
                return Err("redact paths must name a setting or rule");
            }
            paths.push(path);
        }
        Ok(Self { paths })
    }

    pub(crate) fn masks(&self, path: &[String]) -> bool {
        path.iter().skip(1).any(|name| sensitive(name))
            || self.paths.iter().any(|private| path.starts_with(private))
    }

    pub(crate) fn has_descendant(&self, path: &[String]) -> bool {
        self.paths
            .iter()
            .any(|private| private.len() > path.len() && private.starts_with(path))
    }

    pub(crate) fn contains_secret_fields(value: &Value) -> bool {
        match value {
            Value::Object(fields) => fields
                .iter()
                .any(|(key, value)| sensitive(key) || Self::contains_secret_fields(value)),
            Value::Array(items) => items.iter().any(Self::contains_secret_fields),
            _ => false,
        }
    }

    pub(crate) fn validate(&self, before: &Entries, after: &Entries) -> Result<(), &'static str> {
        for path in &self.paths {
            let suffix = pointer(&path[2..]);
            let present = |entries: &Entries| {
                entries
                    .get(&path[..2])
                    .is_some_and(|(_, value)| value.pointer(&suffix).is_some())
            };
            if !present(before) && !present(after) {
                return Err("a redaction path did not match either snapshot");
            }
        }
        Ok(())
    }

    pub(crate) fn hidden_pair(
        before: Option<&Value>,
        after: Option<&Value>,
    ) -> (bool, Preview, Preview) {
        let preview = |value: Option<&Value>| {
            if value.is_some() {
                Preview::Redacted
            } else {
                Preview::Missing
            }
        };
        (before != after, preview(before), preview(after))
    }
}

pub(crate) fn pointer(path: &[String]) -> String {
    path.iter()
        .map(|part| format!("/{}", part.replace('~', "~0").replace('/', "~1")))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_common_key_spellings_and_pointer_escapes() {
        for name in [
            "db-password",
            "apiKey",
            "CLIENT_SECRET",
            "connectionString",
            "dsn",
            "serviceTokens",
            "authorization",
        ] {
            assert!(sensitive(name));
        }
        assert!(!sensitive("monkey"));
        let path = vec!["settings".into(), "auth".into(), "a/b~c".into()];
        let redactor = Redactor::new(&["/settings/auth/a~1b~0c".into()]).unwrap();
        assert!(redactor.masks(&path));
        assert_eq!(pointer(&path), "/settings/auth/a~1b~0c");
        assert!(Redactor::new(&["/settings/auth/a~2".into()]).is_err());
    }
}
