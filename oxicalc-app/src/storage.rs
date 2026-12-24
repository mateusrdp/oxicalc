//! Values persisted as TOML files in one directory.

use std::fmt;
use std::ops::Deref;
use std::path::{Path, PathBuf};

use oxicalc_core::{ExactDomain, Number, Settings, evaluate};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// A value mirrored to a file. Reading goes through `Deref`; the only way to
/// change it is [`Stored::update`], so memory and disk cannot drift apart.
pub struct Stored<T> {
    value: T,
    path: Option<PathBuf>,
}

impl<T: Default + Serialize + DeserializeOwned> Stored<T> {
    /// Load `file_name` from `dir`. A missing file gives the default; an unreadable one
    /// also does, with a warning, because a damaged file must not stop the
    /// calculator from starting.
    pub fn load(dir: Option<&Path>, file_name: &str) -> Self {
        let path = dir.map(|dir| dir.join(file_name));
        let value = match path.as_deref().map(read) {
            Some(Ok(value)) => value,
            Some(Err(error)) => {
                eprintln!("oxicalc: {file_name}: {error}; using defaults");
                T::default()
            }
            None => T::default(),
        };
        Self { value, path }
    }
}

impl<T: Serialize> Stored<T> {
    /// A value that is never written to disk.
    #[cfg(test)]
    pub fn in_memory(value: T) -> Self {
        Self { value, path: None }
    }

    /// Change the value and save it. A failed save only warns: the new value
    /// stays in effect for the session.
    pub fn update(&mut self, change: impl FnOnce(&mut T)) {
        change(&mut self.value);
        if let Some(path) = &self.path
            && let Err(error) = write(&self.value, path)
        {
            eprintln!("oxicalc: could not save {}: {error}", path.display());
        }
    }
}

impl<T> Deref for Stored<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

#[derive(Debug)]
enum StorageError {
    Io(std::io::Error),
    Parse(toml::de::Error),
    Serialize(toml::ser::Error),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
            Self::Parse(error) => error.fmt(f),
            Self::Serialize(error) => error.fmt(f),
        }
    }
}

fn read<T: Default + DeserializeOwned>(path: &Path) -> Result<T, StorageError> {
    match std::fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).map_err(StorageError::Parse),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(error) => Err(StorageError::Io(error)),
    }
}

/// Write through a sibling file and rename it into place, so a crash midway
/// leaves the previous contents intact.
fn write<T: Serialize>(value: &T, path: &Path) -> Result<(), StorageError> {
    let text = toml::to_string_pretty(value).map_err(StorageError::Serialize)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(StorageError::Io)?;
    }
    let partial = path.with_extension("toml.partial");
    std::fs::write(&partial, text)
        .and_then(|()| std::fs::rename(&partial, path))
        .map_err(StorageError::Io)
}

/// Where the state files belong: `oxicalc` in `$XDG_CONFIG_HOME` or `~/.config` on
/// Linux and the BSDs, in `~/Library/Application Support` on macOS and iOS, in
/// `%APPDATA%` on Windows. Android tells its apps the directory instead.
pub fn config_dir() -> Option<PathBuf> {
    // The XDG specification says to ignore relative paths.
    let absolute = |name| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    let base = if cfg!(windows) {
        absolute("APPDATA")
    } else if cfg!(target_vendor = "apple") {
        absolute("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        absolute("XDG_CONFIG_HOME").or_else(|| absolute("HOME").map(|home| home.join(".config")))
    };
    base.map(|base| base.join("oxicalc"))
}

/// A number in a file. Up to v0.8 all of them were floats, and in matrices up to v0.9.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum Entry {
    Whole(i64),
    Float(f64),
    /// Any other exact number, such as `"2/3"`, `"√2/2"` or `"π/6"`.
    Exact(String),
}

impl From<Number> for Entry {
    fn from(value: Number) -> Self {
        let whole = match &value {
            Number::Float(value) => return Self::Float(*value),
            Number::Exact(value) => value.to_integer().and_then(|n| n.to_i64()),
            Number::Root(_) | Number::Pi(_) => None,
        };
        whole.map_or_else(|| Self::Exact(value.to_string()), Self::Whole)
    }
}

impl TryFrom<Entry> for Number {
    type Error = String;

    fn try_from(entry: Entry) -> Result<Self, String> {
        Ok(match entry {
            Entry::Whole(value) => Self::Exact(value.into()),
            Entry::Float(value) => Self::Float(value),
            Entry::Exact(text) => evaluate::<ExactDomain>(&text, Settings::default(), &|_| None)
                .map_err(|error| format!("{text:?}: {error}"))?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    type Map = BTreeMap<String, f64>;

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oxicalc-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("nested").join("file.toml")
    }

    #[test]
    fn updates_reach_the_file() {
        let path = temp_file("round-trip");
        let mut stored = Stored {
            value: Map::new(),
            path: Some(path.clone()),
        };
        stored.update(|map| {
            map.insert("a".into(), 0.1);
        });
        assert_eq!(read::<Map>(&path).unwrap(), *stored);
        assert!(!path.with_extension("toml.partial").exists());
    }

    #[test]
    fn missing_files_are_empty_and_corrupt_ones_are_errors() {
        let path = temp_file("corrupt");
        assert_eq!(read::<Map>(&path).unwrap(), Map::new());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "not toml [").unwrap();
        assert!(matches!(read::<Map>(&path), Err(StorageError::Parse(_))));
    }
}
