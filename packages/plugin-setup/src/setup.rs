use std::fmt;
use std::fs;
use std::io;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};

use serde::de::{Deserializer, MapAccess, Visitor};
use serde_json::value::RawValue;

use crate::gojson;

const PLUGIN_DIRS_KEY: &str = "CLAUDE_CODE_PLUGIN_DIRS";

#[derive(Debug, thiserror::Error)]
pub enum SetupError {
    #[error("{path}: {message}")]
    Settings { path: String, message: String },
    #[error(transparent)]
    Io(#[from] io::Error),
}

pub fn write(files: &[(&str, &[u8])], dest: &Path) -> io::Result<()> {
    match fs::remove_dir_all(dest) {
        Err(err) if err.kind() != io::ErrorKind::NotFound => return Err(err),
        _ => {}
    }
    for (name, content) in files {
        let target = dest.join(name);
        if let Some(parent) = target.parent() {
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o755)
                .create(parent)?;
        }
        fs::write(&target, content)?;
        let mode = if name.ends_with(".sh") { 0o755 } else { 0o644 };
        fs::set_permissions(&target, fs::Permissions::from_mode(mode))?;
    }
    Ok(())
}

pub fn settings_path_from(claude_config_dir: Option<String>, home: &Path) -> PathBuf {
    match claude_config_dir.filter(|dir| !dir.is_empty()) {
        Some(dir) => PathBuf::from(dir).join("settings.json"),
        None => home.join(".claude").join("settings.json"),
    }
}

pub fn settings_path() -> io::Result<PathBuf> {
    let home =
        dirs::home_dir().ok_or_else(|| io::Error::other("cannot find the home directory"))?;
    Ok(settings_path_from(
        std::env::var("CLAUDE_CONFIG_DIR").ok(),
        &home,
    ))
}

struct Object(Vec<(String, Box<RawValue>)>);

impl<'de> serde::Deserialize<'de> for Object {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor;
        impl<'de> Visitor<'de> for ObjectVisitor {
            type Value = Object;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a JSON object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Object, A::Error> {
                let mut fields = Vec::new();
                while let Some(entry) = map.next_entry::<String, Box<RawValue>>()? {
                    fields.push(entry);
                }
                Ok(Object(fields))
            }
        }
        deserializer.deserialize_map(ObjectVisitor)
    }
}

impl Object {
    fn position(&self, key: &str) -> Option<usize> {
        self.0.iter().position(|(k, _)| k == key)
    }

    fn set(&mut self, key: &str, value: Box<RawValue>) {
        match self.position(key) {
            Some(at) => self.0[at].1 = value,
            None => self.0.push((key.to_string(), value)),
        }
    }

    fn encode(&self) -> String {
        let fields: Vec<String> = self
            .0
            .iter()
            .map(|(key, value)| {
                let key =
                    String::from_utf8(gojson::to_vec(key).unwrap_or_default()).unwrap_or_default();
                format!("{key}:{}", value.get())
            })
            .collect();
        format!("{{{}}}", fields.join(","))
    }
}

pub fn register(path: &Path, dir: &str) -> Result<bool, SetupError> {
    let fail = |message: String| SetupError::Settings {
        path: path.display().to_string(),
        message,
    };
    let raw = match fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(err) if err.kind() == io::ErrorKind::NotFound => String::new(),
        Err(err) => return Err(err.into()),
    };
    let raw = if raw.trim().is_empty() {
        "{}"
    } else {
        raw.as_str()
    };
    let mut root: Object = serde_json::from_str(raw).map_err(|err| fail(err.to_string()))?;
    let mut env = match root.position("env") {
        Some(at) => serde_json::from_str::<Object>(root.0[at].1.get())
            .map_err(|err| fail(format!("env: {err}")))?,
        None => Object(Vec::new()),
    };
    let mut dirs: Vec<String> = match env.position(PLUGIN_DIRS_KEY) {
        Some(at) => serde_json::from_str::<String>(env.0[at].1.get())
            .map_err(|_| fail(format!("env.{PLUGIN_DIRS_KEY} must be a string")))?
            .split(':')
            .filter(|part| !part.is_empty())
            .map(String::from)
            .collect(),
        None => Vec::new(),
    };
    if dirs.iter().any(|existing| existing == dir) {
        return Ok(false);
    }
    dirs.push(dir.to_string());
    let value =
        String::from_utf8(gojson::to_vec(&dirs.join(":")).unwrap_or_default()).unwrap_or_default();
    let to_raw = |text: String| RawValue::from_string(text).map_err(|err| fail(err.to_string()));
    env.set(PLUGIN_DIRS_KEY, to_raw(value)?);
    root.set("env", to_raw(env.encode())?);

    let mut out = gojson::indent(&root.encode(), "  ");
    out.push('\n');
    if let Some(parent) = path.parent() {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o755)
            .create(parent)?;
    }
    let tmp = PathBuf::from(format!("{}.{}.tmp", path.display(), std::process::id()));
    fs::write(&tmp, out)?;
    fs::rename(&tmp, path)?;
    Ok(true)
}
