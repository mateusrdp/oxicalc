//! Named variables a–z, stored in `variables.toml`.

use std::collections::BTreeMap;

use oxicalc_core::{ExactDomain, Number, Settings, evaluate};
use serde::{Deserialize, Serialize};

/// Values keyed by lowercase letter.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "BTreeMap<String, Entry>", into = "BTreeMap<String, Entry>")]
pub struct Variables(BTreeMap<char, Number>);

/// A value in the file. Up to v0.8 all of them were floats.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Entry {
    Whole(i64),
    Float(f64),
    /// Any other exact number, such as `"2/3"` or `"π/6"`.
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

impl Variables {
    /// The variable `name` refers to: a single letter in either case.
    pub fn key(name: &str) -> Option<char> {
        let mut chars = name.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) if c.is_ascii_alphabetic() => Some(c.to_ascii_lowercase()),
            _ => None,
        }
    }

    pub fn get(&self, name: &str) -> Option<&Number> {
        self.0.get(&Self::key(name)?)
    }

    pub fn remove(&mut self, name: char) {
        self.0.remove(&name);
    }

    /// Store `value` under `name`; false if the name is not a variable.
    pub fn set(&mut self, name: &str, value: Number) -> bool {
        Self::key(name)
            .map(|key| self.0.insert(key, value))
            .is_some()
    }
}

// TOML keys are strings. Unknown names are an error rather than dropped, so a
// hand-edited file does not lose data on the next save.
impl TryFrom<BTreeMap<String, Entry>> for Variables {
    type Error = String;

    fn try_from(map: BTreeMap<String, Entry>) -> Result<Self, String> {
        let mut variables = Self::default();
        for (name, value) in map {
            if !variables.set(&name, value.try_into()?) {
                return Err(format!("invalid variable name {name:?}"));
            }
        }
        Ok(variables)
    }
}

impl From<Variables> for BTreeMap<String, Entry> {
    fn from(variables: Variables) -> Self {
        variables
            .0
            .into_iter()
            .map(|(name, value)| (name.to_string(), value.into()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_single_letters_in_any_case() {
        let mut variables = Variables::default();
        assert!(variables.set("A", 1.5.into()));
        assert_eq!(variables.get("a"), Some(&1.5.into()));
        assert_eq!(variables.get("b"), None);
        for name in ["ans", "", "1", "é"] {
            assert!(!variables.set(name, 1.0.into()), "{name:?}");
        }
    }

    #[test]
    fn file_format() {
        let mut variables = Variables::default();
        let exact = |text| evaluate::<ExactDomain>(text, Settings::default(), &|_| None).unwrap();
        variables.set("b", 2.0.into());
        variables.set("a", 0.5.into());
        variables.set("c", exact("-42"));
        variables.set("d", exact("-2/3"));
        variables.set("e", exact("5π/6"));
        variables.set("f", exact("2^64"));
        variables.set("g", exact("(1+√5)/-2"));
        variables.set("h", exact("√8/3"));
        let text = toml::to_string(&variables).unwrap();
        assert_eq!(
            text,
            "a = 0.5\nb = 2.0\nc = -42\nd = \"-2/3\"\ne = \"5π/6\"\nf = \"18446744073709551616\"\ng = \"(-1-√5)/2\"\nh = \"2√2/3\"\n"
        );
        assert_eq!(toml::from_str::<Variables>(&text).unwrap(), variables);
        for damaged in ["ab = 1.0", "a = \"1/\"", "a = \"b\""] {
            assert!(toml::from_str::<Variables>(damaged).is_err(), "{damaged}");
        }
    }
}
