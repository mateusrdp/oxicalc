//! Statistics lists L1–L6, stored in `lists.toml`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The lists' names, in order.
pub const NAMES: [&str; 6] = ["L1", "L2", "L3", "L4", "L5", "L6"];

/// The six lists, addressed by index.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(
    try_from = "BTreeMap<String, Vec<f64>>",
    into = "BTreeMap<String, Vec<f64>>"
)]
pub struct Lists([Vec<f64>; NAMES.len()]);

impl Lists {
    pub fn get(&self, index: usize) -> &[f64] {
        &self.0[index]
    }

    pub fn set(&mut self, index: usize, values: Vec<f64>) {
        self.0[index] = values;
    }
}

// Names are stored in lowercase and read in any case. Unknown names are an
// error rather than dropped, so a hand-edited file does not lose data.
impl TryFrom<BTreeMap<String, Vec<f64>>> for Lists {
    type Error = String;

    fn try_from(map: BTreeMap<String, Vec<f64>>) -> Result<Self, String> {
        let mut lists = Self::default();
        for (name, values) in map {
            let index = NAMES
                .iter()
                .position(|n| n.eq_ignore_ascii_case(&name))
                .ok_or_else(|| format!("invalid list name {name:?}"))?;
            lists.0[index] = values;
        }
        Ok(lists)
    }
}

impl From<Lists> for BTreeMap<String, Vec<f64>> {
    fn from(lists: Lists) -> Self {
        NAMES
            .iter()
            .zip(lists.0)
            .filter(|(_, values)| !values.is_empty())
            .map(|(name, values)| (name.to_lowercase(), values))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_format() {
        let mut lists = Lists::default();
        lists.set(1, vec![1.0, 2.5]);
        let text = toml::to_string(&lists).unwrap();
        assert_eq!(text, "l2 = [1.0, 2.5]\n");
        assert_eq!(toml::from_str::<Lists>(&text).unwrap(), lists);
        assert_eq!(toml::from_str::<Lists>("L2 = [1.0, 2.5]").unwrap(), lists);
        assert!(toml::from_str::<Lists>("l7 = [1.0]").is_err());
    }
}
