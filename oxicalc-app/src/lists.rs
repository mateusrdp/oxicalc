//! Statistics list store (L1–L6), persisted to `lists.toml`.
//!
//! Design call DC-2 (D-026): lists get their own store next to
//! `variables.toml` instead of the a–Z scalar map — lists are vectors,
//! shape-incompatible with `BTreeMap<char, f64>`. Same load pattern as
//! config/variables (D-017): missing file → empty store; unreadable or
//! corrupt content is an error the caller degrades on, never fatal
//! (D-012 family). Lists are a Stat-mode concern only: they are **not**
//! expression variables, and the evaluator never resolves `L1`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::config;

/// The six list names (the TI-84's L1..L6), canonical lowercase.
const LIST_NAMES: [&str; 6] = ["l1", "l2", "l3", "l4", "l5", "l6"];

/// Remembered statistics lists keyed by canonical lowercase name
/// (`"l1"`..`"l6"`).
///
/// `BTreeMap` gives deterministic, sorted serialization. Lookups normalize
/// case (`L1` and `l1` hit the same list), mirroring `variables.rs`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Lists(#[serde(with = "serde_list_map")] BTreeMap<String, Vec<f64>>);

impl Lists {
    /// An empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Look up a list by name (`L1`..`L6`, case-insensitive). Invalid or
    /// never-stored names yield `None`.
    pub fn get(&self, name: &str) -> Option<&[f64]> {
        self.0.get(canonical_name(name)?).map(Vec::as_slice)
    }

    /// Store `values` under `name`. Only `L1`..`L6` (case-insensitive) are
    /// accepted; anything else is [`ListsError::InvalidName`]. The name is
    /// canonicalized to lowercase.
    pub fn set(&mut self, name: &str, values: Vec<f64>) -> Result<(), ListsError> {
        let key = canonical_name(name).ok_or_else(|| ListsError::InvalidName(name.to_string()))?;
        self.0.insert(key.to_string(), values);
        Ok(())
    }

    /// Drop the list stored under `name`, returning it to its never-stored
    /// state (`get` then yields `None`). Invalid names are ignored.
    // No wired consumer yet: the Task 6b editor clears a list by committing
    // an empty buffer; TI's STAT ▸ EDIT ▸ Clear Entry (distinct from empty,
    // it restores the never-stored state) is out of Task 6b's approved
    // callback set. Scoped allowance per the Task 6b ruling 1 (D-015
    // precedent; recorded in D-026's status note).
    #[allow(dead_code)]
    pub fn clear(&mut self, name: &str) {
        if let Some(key) = canonical_name(name) {
            self.0.remove(key);
        }
    }
}

/// Why loading, saving, or storing a list failed.
#[derive(Debug)]
pub enum ListsError {
    Io(std::io::Error),
    Parse(toml::de::Error),
    Ser(toml::ser::Error),
    /// A name that is not `L1`..`L6` (case-insensitive).
    InvalidName(String),
}

impl std::fmt::Display for ListsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "lists I/O error: {e}"),
            Self::Parse(e) => write!(f, "lists parse error: {e}"),
            Self::Ser(e) => write!(f, "lists serialization error: {e}"),
            Self::InvalidName(name) => write!(f, "invalid list name: {name:?}"),
        }
    }
}

impl std::error::Error for ListsError {}

/// Canonical lowercase list name for `name` (`L1`..`L6`, case-insensitive),
/// or `None` when `name` is not a list name.
fn canonical_name(name: &str) -> Option<&'static str> {
    LIST_NAMES
        .iter()
        .copied()
        .find(|candidate| candidate.eq_ignore_ascii_case(name))
}

/// Path of the lists file: `config_dir()/lists.toml` (sibling of
/// `variables.toml`, design call DC-2 / D-026).
pub fn lists_path() -> Option<PathBuf> {
    config::config_dir().map(|dir| dir.join("lists.toml"))
}

/// Load the lists at `path`. A missing file yields an empty store;
/// unreadable or corrupt content is an error.
pub fn load(path: &Path) -> Result<Lists, ListsError> {
    match std::fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).map_err(ListsError::Parse),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Lists::new()),
        Err(e) => Err(ListsError::Io(e)),
    }
}

/// Write `lists` to `path` as TOML, creating parent directories as needed.
pub fn save(lists: &Lists, path: &Path) -> Result<(), ListsError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(ListsError::Io)?;
    }
    let text = toml::to_string_pretty(lists).map_err(ListsError::Ser)?;
    std::fs::write(path, text).map_err(ListsError::Io)
}

/// serde bridge: keys are validated and case-normalized on load, so a
/// corrupt or hand-edited file errors instead of storing names the store
/// would never produce (mirrors `variables.rs`' key validation).
mod serde_list_map {
    use std::collections::BTreeMap;

    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use super::canonical_name;

    pub fn serialize<S: Serializer>(
        map: &BTreeMap<String, Vec<f64>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        map.serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> Result<BTreeMap<String, Vec<f64>>, D::Error> {
        let stringy = BTreeMap::<String, Vec<f64>>::deserialize(d)?;
        let mut out = BTreeMap::new();
        for (key, value) in stringy {
            match canonical_name(&key) {
                Some(canonical) => {
                    if out.insert(canonical.to_string(), value).is_some() {
                        return Err(serde::de::Error::custom(format!(
                            "duplicate list name {key:?}"
                        )));
                    }
                }
                None => {
                    return Err(serde::de::Error::custom(format!(
                        "invalid list name {key:?}"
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
            "oxicalc-lists-test-{}-{name}-{n}.toml",
            std::process::id()
        ))
    }

    #[test]
    fn round_trip() {
        let path = temp_path("roundtrip");
        let _ = std::fs::remove_file(&path);
        let mut lists = Lists::new();
        lists.set("L1", vec![1.0, 2.0, 3.0]).unwrap();
        save(&lists, &path).unwrap();
        let mut loaded = load(&path).unwrap();
        assert_eq!(loaded, lists);
        assert_eq!(loaded.get("L1"), Some(&[1.0, 2.0, 3.0][..]));
        assert_eq!(loaded.get("L2"), None);
        // clear drops the list again; invalid names are no-ops.
        loaded.clear("L1");
        assert_eq!(loaded.get("L1"), None);
        loaded.clear("L7");
        assert_eq!(loaded.get("l1"), None);
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn missing_file_is_empty() {
        let path = temp_path("missing");
        let _ = std::fs::remove_file(&path);
        assert_eq!(load(&path).unwrap(), Lists::new());
    }

    #[test]
    fn corrupt_file_errors() {
        let path = temp_path("corrupt");
        std::fs::write(&path, "not toml {{{").unwrap();
        assert!(matches!(load(&path), Err(ListsError::Parse(_))));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn invalid_name_rejected() {
        let mut lists = Lists::new();
        for bad in ["L7", "A", ""] {
            assert!(matches!(
                lists.set(bad, vec![1.0]),
                Err(ListsError::InvalidName(name)) if name == bad
            ));
        }
        // Rejected sets leave the store untouched.
        assert_eq!(lists, Lists::new());
    }

    #[test]
    fn case_insensitive() {
        let mut lists = Lists::new();
        lists.set("L1", vec![1.0]).unwrap();
        assert_eq!(lists.get("l1"), Some(&[1.0][..]));
        assert_eq!(lists.get("L1"), Some(&[1.0][..]));
        lists.set("l2", vec![2.0]).unwrap();
        assert_eq!(lists.get("L2"), Some(&[2.0][..]));
        // Persistence normalizes case too.
        let path = temp_path("case");
        let _ = std::fs::remove_file(&path);
        save(&lists, &path).unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.get("L1"), Some(&[1.0][..]));
        assert_eq!(loaded.get("l2"), Some(&[2.0][..]));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn default_toml_shape() {
        // On-disk shape pinned (what `save` writes via `to_string_pretty`):
        // TOML table of list names -> arrays, keys sorted (BTreeMap),
        // stored lowercase; multi-element arrays expand over lines.
        let mut lists = Lists::new();
        lists.set("L3", vec![3.0]).unwrap();
        lists.set("L1", vec![1.0, 2.0]).unwrap();
        let text = toml::to_string_pretty(&lists).unwrap();
        assert_eq!(
            text, "l1 = [\n    1.0,\n    2.0,\n]\nl3 = [3.0]\n",
            "{text}"
        );
        let back: Lists = toml::from_str(&text).unwrap();
        assert_eq!(back, lists);
    }

    #[test]
    fn bridge_normalizes_uppercase_keys() {
        // Task 6b bridge test: a hand-edited file may use uppercase keys
        // (D-026 pins case-insensitivity, so TOML's distinct `l1`/`L1` both
        // reaching the bridge must normalize — not error).
        let path = temp_path("bridge-upper");
        std::fs::write(&path, "L1 = [2.0, 3.0]\n").unwrap();
        let loaded = load(&path).unwrap();
        assert_eq!(loaded.get("L1"), Some(&[2.0, 3.0][..]));
        assert_eq!(loaded.get("l1"), Some(&[2.0, 3.0][..]));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn bridge_rejects_invalid_and_duplicate_keys() {
        // Out-of-range names error instead of storing names the store would
        // never produce.
        let path = temp_path("bridge-invalid");
        std::fs::write(&path, "l7 = [1.0]\n").unwrap();
        assert!(matches!(load(&path), Err(ListsError::Parse(_))));
        // Keys that collide after normalization error via the bridge's dup
        // check (TOML itself accepts `L1` and `l1` as distinct keys).
        std::fs::write(&path, "L1 = [1.0]\nl1 = [2.0]\n").unwrap();
        assert!(matches!(load(&path), Err(ListsError::Parse(_))));
        std::fs::remove_file(&path).unwrap();
    }
}
