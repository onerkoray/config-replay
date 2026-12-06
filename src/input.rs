use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

const LIMIT: usize = 4 * 1024 * 1024;

struct Unique(Value);

impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        struct JsonVisitor;
        impl<'de> Visitor<'de> for JsonVisitor {
            type Value = Unique;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("JSON with unique object keys")
            }
            fn visit_bool<E: de::Error>(self, v: bool) -> Result<Unique, E> {
                Ok(Unique(v.into()))
            }
            fn visit_i64<E: de::Error>(self, v: i64) -> Result<Unique, E> {
                Ok(Unique(v.into()))
            }
            fn visit_u64<E: de::Error>(self, v: u64) -> Result<Unique, E> {
                Ok(Unique(v.into()))
            }
            fn visit_f64<E: de::Error>(self, v: f64) -> Result<Unique, E> {
                Ok(Unique(v.into()))
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Unique, E> {
                Ok(Unique(v.into()))
            }
            fn visit_unit<E: de::Error>(self) -> Result<Unique, E> {
                Ok(Unique(Value::Null))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Unique, A::Error> {
                let mut values = Vec::new();
                while let Some(Unique(value)) = seq.next_element()? {
                    values.push(value);
                }
                Ok(Unique(Value::Array(values)))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Unique, A::Error> {
                let mut values = Map::new();
                while let Some((key, Unique(value))) = map.next_entry::<String, Unique>()? {
                    if values.insert(key, value).is_some() {
                        return Err(de::Error::custom("duplicate object key"));
                    }
                }
                Ok(Unique(Value::Object(values)))
            }
        }
        de.deserialize_any(JsonVisitor)
    }
}

fn read_bytes(path: &Path) -> Result<Vec<u8>, &'static str> {
    if !fs::metadata(path).is_ok_and(|metadata| metadata.is_file()) {
        return Err("input must be a regular file");
    }
    let file = File::open(path).map_err(|_| "cannot open input")?;
    if !file.metadata().is_ok_and(|metadata| metadata.is_file()) {
        return Err("input must be a regular file");
    }
    let mut bytes = Vec::new();
    file.take((LIMIT + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| "cannot read input")?;
    if bytes.len() > LIMIT {
        return Err("input exceeds 4 MiB");
    }
    Ok(bytes)
}

/// Read a bounded local UTF-8 text file.
pub fn read_text(path: &Path) -> Result<String, &'static str> {
    String::from_utf8(read_bytes(path)?).map_err(|_| "input is not UTF-8")
}

pub fn read(path: &Path) -> Result<Value, &'static str> {
    let bytes = read_bytes(path)?;
    serde_json::from_slice::<Unique>(&bytes)
        .map(|unique| unique.0)
        .map_err(|_| "invalid JSON or duplicate object keys")
}

pub fn output_path(path: &Path, inputs: &[&Path]) -> io::Result<std::path::PathBuf> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    let output = parent.canonicalize()?.join(name);
    match fs::symlink_metadata(&output) {
        Ok(metadata) if metadata.is_file() => {
            let existing = output.canonicalize()?;
            for input in inputs {
                if input.canonicalize()? == existing {
                    return Err(io::ErrorKind::InvalidInput.into());
                }
            }
            Ok(existing)
        }
        Ok(_) => Err(io::ErrorKind::InvalidInput.into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(output),
        Err(error) => Err(error),
    }
}
