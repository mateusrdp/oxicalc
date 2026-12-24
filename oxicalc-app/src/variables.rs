//! Named variables a–z, stored in `variables.toml`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Values keyed by lowercase letter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "BTreeMap<String, f64>", into = "BTreeMap<String, f64>")]
pub struct Variables(BTreeMap<char, f64>);

impl Variables {
    /// The variable `name` refers to: a single letter in either case.
    pub fn key(name: &str) -> Option<char> {
        let mut chars = name.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) if c.is_ascii_alphabetic() => Some(c.to_ascii_lowercase()),
            _ => None,
        }
    }

    pub fn get(&self, name: &str) -> Option<f64> {
        self.0.get(&Self::key(name)?).copied()
    }

    pub fn remove(&mut self, name: char) {
        self.0.remove(&name);
    }

    /// Store `value` under `name`; false if the name is not a variable.
    pub fn set(&mut self, name: &str, value: f64) -> bool {
        Self::key(name)
            .map(|key| self.0.insert(key, value))
            .is_some()
    }
}

// TOML keys are strings. Unknown names are an error rather than dropped, so a
// hand-edited file does not lose data on the next save.
impl TryFrom<BTreeMap<String, f64>> for Variables {
    type Error = String;

    fn try_from(map: BTreeMap<String, f64>) -> Result<Self, String> {
        let mut variables = Self::default();
        for (name, value) in map {
            if !variables.set(&name, value) {
                return Err(format!("invalid variable name {name:?}"));
            }
        }
        Ok(variables)
    }
}

impl From<Variables> for BTreeMap<String, f64> {
    fn from(variables: Variables) -> Self {
        variables
            .0
            .into_iter()
            .map(|(name, value)| (name.to_string(), value))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_single_letters_in_any_case() {
        let mut variables = Variables::default();
        assert!(variables.set("A", 1.5));
        assert_eq!(variables.get("a"), Some(1.5));
        assert_eq!(variables.get("b"), None);
        for name in ["ans", "", "1", "é"] {
            assert!(!variables.set(name, 1.0), "{name:?}");
        }
    }

    #[test]
    fn file_format() {
        let mut variables = Variables::default();
        variables.set("b", 2.0);
        variables.set("a", 0.5);
        let text = toml::to_string(&variables).unwrap();
        assert_eq!(text, "a = 0.5\nb = 2.0\n");
        assert_eq!(toml::from_str::<Variables>(&text).unwrap(), variables);
        assert!(toml::from_str::<Variables>("ab = 1.0").is_err());
    }
}
