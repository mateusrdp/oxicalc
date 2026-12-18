//! Named-variable store for STO/RCL (a–Z), persisted to `variables.toml`.
//!
//! Design call 7: the store lives in its own file next to `config.toml`, so
//! a corrupt config file can't wipe remembered values. `ans` is deliberately
//! not storable: the API only accepts single letters, and `ans` is a word
//! (history owns it). Identifiers are lowercased at lex time, so keys are
//! stored lowercase and lookups normalize case.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::config;

/// Remembered values keyed by single letter a–z (stored lowercase).
///
/// `BTreeMap` gives deterministic, sorted serialization.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Variables(#[serde(with = "serde_char_map")] BTreeMap<char, f64>);

impl Variables {
    /// An empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Look up a variable by letter (case-insensitive).
    pub fn get(&self, key: char) -> Option<f64> {
        self.0.get(&key.to_ascii_lowercase()).copied()
    }

    /// Store `value` under `key`. Only single ASCII letters are accepted;
    /// anything else is [`VariablesError::InvalidKey`]. Case is normalized
    /// to lowercase (identifiers are lowercased at lex time).
    pub fn store(&mut self, key: char, value: f64) -> Result<(), VariablesError> {
        if !key.is_ascii_alphabetic() {
            return Err(VariablesError::InvalidKey(key));
        }
        self.0.insert(key.to_ascii_lowercase(), value);
        Ok(())
    }
}

/// Why loading, saving, or storing a variable failed.
#[derive(Debug)]
pub enum VariablesError {
    Io(std::io::Error),
    Parse(toml::de::Error),
    Ser(toml::ser::Error),
    /// A key that is not a single ASCII letter (e.g. a digit or symbol).
    InvalidKey(char),
}

impl std::fmt::Display for VariablesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "variables I/O error: {e}"),
            Self::Parse(e) => write!(f, "variables parse error: {e}"),
            Self::Ser(e) => write!(f, "variables serialization error: {e}"),
            Self::InvalidKey(c) => write!(f, "invalid variable key: {c:?}"),
        }
    }
}

impl std::error::Error for VariablesError {}

/// Path of the variables file: `config_dir()/variables.toml` (sibling of
/// `config.toml`, design call 7).
pub fn variables_path() -> Option<PathBuf> {
    config::config_dir().map(|dir| dir.join("variables.toml"))
}

/// Load the variables at `path`. A missing file yields an empty store;
/// unreadable or corrupt content is an error.
pub fn load(path: &Path) -> Result<Variables, VariablesError> {
    match std::fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).map_err(VariablesError::Parse),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Variables::new()),
        Err(e) => Err(VariablesError::Io(e)),
    }
}

/// Write `vars` to `path` as TOML, creating parent directories as needed.
pub fn save(vars: &Variables, path: &Path) -> Result<(), VariablesError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(VariablesError::Io)?;
    }
    let text = toml::to_string_pretty(vars).map_err(VariablesError::Ser)?;
    std::fs::write(path, text).map_err(VariablesError::Io)
}

/// Validate STO prompt text: a single ASCII letter, case-normalized to
/// lowercase. Anything else (including the word "ans", which is a word and
/// not a variable target — design call 7) yields `None`.
pub fn parse_store_key(text: &str) -> Option<char> {
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii_alphabetic() => Some(c.to_ascii_lowercase()),
        _ => None,
    }
}

/// serde bridge: TOML has no char keys, so the map travels as string keys.
/// Deserialization rejects keys that are not single ASCII letters (a corrupt
/// or hand-edited file should error, not silently drop entries).
mod serde_char_map {
    use std::collections::BTreeMap;

    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(map: &BTreeMap<char, f64>, s: S) -> Result<S::Ok, S::Error> {
        let stringy: BTreeMap<String, f64> = map.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        stringy.serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeMap<char, f64>, D::Error> {
        let stringy = BTreeMap::<String, f64>::deserialize(d)?;
        let mut out = BTreeMap::new();
        for (key, value) in stringy {
            let mut chars = key.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) if c.is_ascii_alphabetic() => {
                    out.insert(c.to_ascii_lowercase(), value);
                }
                _ => {
                    return Err(serde::de::Error::custom(format!(
                        "invalid variable key {key:?}"
                    )));
                }
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_path(name: &str) -> PathBuf {
        static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "oxicalc-vars-test-{}-{name}-{n}.toml",
            std::process::id()
        ))
    }

    #[test]
    fn round_trip() {
        let path = temp_path("roundtrip");
        let _ = std::fs::remove_file(&path);
        let mut vars = Variables::new();
        vars.store('a', 1.0).unwrap();
        vars.store('z', -2.5).unwrap();
        save(&vars, &path).unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded, vars);
        assert_eq!(loaded.get('a'), Some(1.0));
        assert_eq!(loaded.get('z'), Some(-2.5));
        assert_eq!(loaded.get('b'), None);
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn missing_file_is_empty() {
        let path = temp_path("missing");
        let _ = std::fs::remove_file(&path);
        assert_eq!(load(&path).unwrap(), Variables::new());
    }

    #[test]
    fn corrupt_file_errors() {
        let path = temp_path("corrupt");
        std::fs::write(&path, "not toml {{{").unwrap();
        assert!(matches!(load(&path), Err(VariablesError::Parse(_))));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn uppercase_normalized_to_lowercase() {
        let mut vars = Variables::new();
        vars.store('A', 3.0).unwrap();
        assert_eq!(vars.get('a'), Some(3.0));
        assert_eq!(vars.get('A'), Some(3.0));
        // Persistence normalizes case too.
        let path = temp_path("upper");
        let _ = std::fs::remove_file(&path);
        save(&vars, &path).unwrap();
        assert_eq!(load(&path).unwrap().get('a'), Some(3.0));
        std::fs::remove_file(&path).unwrap();
        // Only single letters are storable: "ans" is a word and cannot be
        // expressed as a char, so it is structurally un-storable.
        assert!(matches!(
            vars.store('1', 1.0),
            Err(VariablesError::InvalidKey('1'))
        ));
        assert!(matches!(
            vars.store('@', 1.0),
            Err(VariablesError::InvalidKey('@'))
        ));
    }

    #[test]
    fn storing_rejects_non_letters() {
        // The STO prompt passes user text; only a single ASCII letter is a
        // valid target (design call 7: "ans" is a word and un-storable).
        assert_eq!(parse_store_key("a"), Some('a'));
        assert_eq!(parse_store_key("Z"), Some('z'));
        assert_eq!(parse_store_key("ans"), None);
        assert_eq!(parse_store_key("ab"), None);
        assert_eq!(parse_store_key("1"), None);
        assert_eq!(parse_store_key(""), None);
        assert_eq!(parse_store_key("@"), None);
    }

    #[test]
    fn default_toml_shape() {
        // On-disk shape pinned: flat TOML table, keys sorted (BTreeMap).
        let mut vars = Variables::new();
        vars.store('b', 2.5).unwrap();
        vars.store('a', 1.0).unwrap();
        let text = toml::to_string_pretty(&vars).unwrap();
        assert_eq!(text, "a = 1.0\nb = 2.5\n", "{text}");
        let back: Variables = toml::from_str(&text).unwrap();
        assert_eq!(back, vars);
    }
}
