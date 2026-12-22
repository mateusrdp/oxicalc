//! Config persistence: TOML file in the platform config directory.
//! v0.1 stores mode ("basic"), angle unit and the input/depth limits
//! (D-013). v0.2 adds `Mode::Scientific`, `notation` (NORMAL/SCI/ENG) and
//! `number_format` (float/fraction); v0.3 adds `Mode::Stat`/`Mode::Finance`;
//! v0.4 adds `keypad_layout` (D-036). Struct-level `#[serde(default)]`
//! keeps older config files loadable.

use std::path::{Path, PathBuf};

/// Calculator mode. v0.2 adds Scientific; v0.3 adds Stat and Finance; Basic
/// stays the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Basic,
    #[serde(rename = "scientific")]
    Scientific,
    /// Statistics mode (v0.3): list/statistics workflow (Task 6b UI).
    Stat,
    /// Finance mode (v0.3): TVM workflow (Task 8 UI).
    Finance,
}

/// Result notation (TI-84 MODE: NORMAL / SCI / ENG).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Notation {
    /// TI-84 FLOAT: fixed decimal within the display range, scientific
    /// outside it (research item 1).
    #[default]
    Normal,
    /// Scientific: `d.dddddddddE<exp>` (research item 1).
    Sci,
    /// Engineering: mantissa × 10^(3k) (research item 1).
    Eng,
}

/// Number display format. `Frac` shows a display-layer rational
/// approximation when one round-trips (design call: approximate at display);
/// v0.8 may replace this with exact arithmetic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NumberFormat {
    /// Decimal floating-point rendering.
    #[default]
    Float,
    /// Fraction rendering when the value round-trips, else float.
    Frac,
}

/// Angle unit for trigonometry. Persisted since v0.1; drives trig in v0.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AngleUnit {
    #[default]
    Deg,
    Rad,
}

/// Bridge to the core's angle unit, which drives trig evaluation (Task 9).
/// The core type has no serde derives (D-007), so the app keeps its own
/// persisted enum and converts at the boundary.
impl From<AngleUnit> for oxicalc_core::AngleUnit {
    fn from(unit: AngleUnit) -> Self {
        match unit {
            AngleUnit::Deg => oxicalc_core::AngleUnit::Deg,
            AngleUnit::Rad => oxicalc_core::AngleUnit::Rad,
        }
    }
}

/// On-screen keypad layout (v0.4, D-036). `Compact` (default) is the
/// mode-relevant 5×5 core grid; `Full` is the TI-84-style full grid.
/// Persisted as PascalCase ("Compact"/"Full"); the struct-level serde
/// default on [`Config`] keeps pre-v0.4 config files loadable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum KeypadLayout {
    #[default]
    Compact,
    Full,
}

/// Default cap on the input line length, in characters.
pub const DEFAULT_MAX_INPUT_LENGTH: usize = 256;

/// Persisted application configuration.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Config {
    pub mode: Mode,
    pub angle_unit: AngleUnit,
    /// Result notation (v0.2).
    pub notation: Notation,
    /// Number display format (v0.2).
    pub number_format: NumberFormat,
    /// Cap on the input line length, in characters (enforced while typing
    /// and re-checked at submit; D-013).
    pub max_input_length: usize,
    /// Cap on expression nesting depth, passed to the core parser (D-013).
    pub max_expression_depth: usize,
    /// On-screen keypad layout (v0.4, D-036).
    #[serde(default)]
    pub keypad_layout: KeypadLayout,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: Mode::Basic,
            angle_unit: AngleUnit::Deg,
            notation: Notation::Normal,
            number_format: NumberFormat::Float,
            max_input_length: DEFAULT_MAX_INPUT_LENGTH,
            max_expression_depth: oxicalc_core::DEFAULT_MAX_DEPTH,
            keypad_layout: KeypadLayout::Compact,
        }
    }
}

/// Why loading or saving the config failed.
#[derive(Debug)]
pub enum ConfigError {
    Io(std::io::Error),
    Parse(toml::de::Error),
    Ser(toml::ser::Error),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "config I/O error: {e}"),
            Self::Parse(e) => write!(f, "config parse error: {e}"),
            Self::Ser(e) => write!(f, "config serialization error: {e}"),
        }
    }
}

impl std::error::Error for ConfigError {}

/// Platform config directory for OxiCalc, or `None` when no home/env can be
/// resolved. Linux/BSD: `$XDG_CONFIG_HOME` (else `~/.config`) + `/oxicalc`;
/// macOS: `~/Library/Application Support/oxicalc`; Windows: `%APPDATA%\oxicalc`.
pub fn config_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("oxicalc"))
    } else if cfg!(target_os = "macos") {
        home_dir().map(|h| {
            h.join("Library")
                .join("Application Support")
                .join("oxicalc")
        })
    } else {
        // XDG spec says ignore a non-absolute $XDG_CONFIG_HOME; v0.1 keeps
        // this simple (set and non-empty wins).
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| home_dir().map(|h| h.join(".config")))?;
        Some(base.join("oxicalc"))
    }
}

/// Path of the config file: `config_dir()/config.toml`.
pub fn config_path() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join("config.toml"))
}

/// Load the config at `path`. A missing file yields [`Config::default`];
/// unreadable or corrupt content is an error.
pub fn load(path: &Path) -> Result<Config, ConfigError> {
    match std::fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).map_err(ConfigError::Parse),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
        Err(e) => Err(ConfigError::Io(e)),
    }
}

/// Write `config` to `path` as TOML, creating parent directories as needed.
pub fn save(config: &Config, path: &Path) -> Result<(), ConfigError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(ConfigError::Io)?;
    }
    let text = toml::to_string_pretty(config).map_err(ConfigError::Ser)?;
    std::fs::write(path, text).map_err(ConfigError::Io)
}

// `std::env::home_dir` is deprecated; resolve the home directory from env.
fn home_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    let var = "USERPROFILE";
    #[cfg(not(windows))]
    let var = "HOME";
    std::env::var_os(var).map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "oxicalc-config-test-{}-{name}-{n}.toml",
            std::process::id()
        ))
    }

    #[test]
    fn default_serializes_to_expected_toml() {
        let text = toml::to_string(&Config::default()).unwrap();
        assert!(text.contains("mode = \"basic\""), "{text}");
        assert!(text.contains("angle_unit = \"deg\""), "{text}");
        let back: Config = toml::from_str(&text).unwrap();
        assert_eq!(back, Config::default());
    }

    #[test]
    fn rad_angle_unit_round_trips() {
        let cfg = Config {
            mode: Mode::Basic,
            angle_unit: AngleUnit::Rad,
            ..Config::default()
        };
        let text = toml::to_string(&cfg).unwrap();
        let back: Config = toml::from_str(&text).unwrap();
        assert_eq!(back, cfg);
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let cfg: Config = toml::from_str("angle_unit = \"rad\"\n").unwrap();
        assert_eq!(
            cfg,
            Config {
                mode: Mode::Basic,
                angle_unit: AngleUnit::Rad,
                ..Config::default()
            }
        );
    }

    #[test]
    fn save_and_load_round_trip() {
        let path = temp_path("roundtrip");
        let _ = std::fs::remove_file(&path);
        let cfg = Config {
            mode: Mode::Basic,
            angle_unit: AngleUnit::Rad,
            ..Config::default()
        };
        save(&cfg, &path).unwrap();
        assert_eq!(load(&path).unwrap(), cfg);
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn limit_fields_serialize_with_defaults() {
        let text = toml::to_string(&Config::default()).unwrap();
        assert!(text.contains("max_input_length = 256"), "{text}");
        assert!(text.contains("max_expression_depth = 256"), "{text}");
        let back: Config = toml::from_str(&text).unwrap();
        assert_eq!(back, Config::default());
    }

    #[test]
    fn custom_limits_round_trip() {
        let cfg = Config {
            max_input_length: 64,
            max_expression_depth: 32,
            ..Config::default()
        };
        let text = toml::to_string(&cfg).unwrap();
        let back: Config = toml::from_str(&text).unwrap();
        assert_eq!(back, cfg);
    }

    #[test]
    fn config_without_limit_fields_uses_defaults() {
        // A config file predating the limit fields still loads.
        let cfg: Config = toml::from_str("mode = \"basic\"\nangle_unit = \"deg\"\n").unwrap();
        let defaults = Config::default();
        assert_eq!(cfg.max_input_length, defaults.max_input_length);
        assert_eq!(cfg.max_expression_depth, defaults.max_expression_depth);
    }

    #[test]
    fn save_creates_missing_parent_dirs() {
        let dir = std::env::temp_dir().join(format!(
            "oxicalc-config-test-{}-dirs-{}",
            std::process::id(),
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("nested").join("config.toml");
        save(&Config::default(), &path).unwrap();
        assert_eq!(load(&path).unwrap(), Config::default());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn load_missing_file_returns_default() {
        let path = temp_path("missing");
        let _ = std::fs::remove_file(&path);
        assert_eq!(load(&path).unwrap(), Config::default());
    }

    #[test]
    fn load_corrupt_file_errors() {
        let path = temp_path("corrupt");
        std::fs::write(&path, "not toml {{{").unwrap();
        assert!(matches!(load(&path), Err(ConfigError::Parse(_))));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    #[cfg(unix)]
    fn config_dir_resolves_on_unix() {
        assert!(config_dir().is_some());
        assert!(config_path().is_some());
    }

    // --- v0.2 Task 6: scientific mode, notation, number format ---

    #[test]
    fn scientific_mode_round_trip() {
        let cfg = Config {
            mode: Mode::Scientific,
            ..Config::default()
        };
        let text = toml::to_string(&cfg).unwrap();
        assert!(text.contains("mode = \"scientific\""), "{text}");
        let back: Config = toml::from_str(&text).unwrap();
        assert_eq!(back, cfg);
    }

    #[test]
    fn notation_and_format_defaults() {
        let defaults = Config::default();
        assert_eq!(defaults.notation, Notation::Normal);
        assert_eq!(defaults.number_format, NumberFormat::Float);
        // Non-default values round-trip through TOML.
        let cfg = Config {
            notation: Notation::Sci,
            number_format: NumberFormat::Frac,
            ..Config::default()
        };
        let text = toml::to_string(&cfg).unwrap();
        assert!(text.contains("notation = \"sci\""), "{text}");
        assert!(text.contains("number_format = \"frac\""), "{text}");
        let back: Config = toml::from_str(&text).unwrap();
        assert_eq!(back, cfg);
    }

    #[test]
    fn v0_1_config_file_still_loads() {
        // A config file predating the v0.2 fields still loads, with the new
        // fields falling back to their defaults (struct-level serde default).
        let text = "mode = \"basic\"\nangle_unit = \"deg\"\n\
                    max_input_length = 256\nmax_expression_depth = 256\n";
        let cfg: Config = toml::from_str(text).unwrap();
        assert_eq!(cfg.mode, Mode::Basic);
        assert_eq!(cfg.notation, Notation::Normal);
        assert_eq!(cfg.number_format, NumberFormat::Float);
    }

    // --- v0.3 Task 6a: Stat and Finance modes ---

    #[test]
    fn stat_finance_mode_round_trip() {
        for (mode, expected) in [
            (Mode::Stat, "mode = \"stat\""),
            (Mode::Finance, "mode = \"finance\""),
        ] {
            let cfg = Config {
                mode,
                ..Config::default()
            };
            let text = toml::to_string(&cfg).unwrap();
            assert!(text.contains(expected), "{text}");
            let back: Config = toml::from_str(&text).unwrap();
            assert_eq!(back, cfg);
            assert_eq!(back.mode, mode);
        }
    }

    #[test]
    fn v0_2_config_file_still_loads() {
        // A v0.2 config file (mode = "scientific" plus the v0.2 fields)
        // still loads after Mode grew Stat/Finance.
        let text = "mode = \"scientific\"\nangle_unit = \"rad\"\nnotation = \"sci\"\n\
                    number_format = \"frac\"\nmax_input_length = 256\n\
                    max_expression_depth = 256\n";
        let cfg: Config = toml::from_str(text).unwrap();
        assert_eq!(cfg.mode, Mode::Scientific);
        assert_eq!(cfg.angle_unit, AngleUnit::Rad);
        assert_eq!(cfg.notation, Notation::Sci);
        assert_eq!(cfg.number_format, NumberFormat::Frac);
    }

    #[test]
    fn angle_unit_mapping() {
        // config::AngleUnit → core::AngleUnit drives trig evaluation (task 9).
        use oxicalc_core::AngleUnit as CoreAngle;
        assert_eq!(CoreAngle::from(AngleUnit::Deg), CoreAngle::Deg);
        assert_eq!(CoreAngle::from(AngleUnit::Rad), CoreAngle::Rad);
    }

    // --- v0.4 Task 1: keypad layout (D-036) ---

    #[test]
    fn keypad_layout_defaults_to_compact() {
        assert_eq!(Config::default().keypad_layout, KeypadLayout::Compact);
        // A config file predating the keypad-layout field (v0.3 shape)
        // still loads, with the field falling back to its default.
        let text = "mode = \"basic\"\nangle_unit = \"deg\"\nnotation = \"normal\"\n\
                    number_format = \"float\"\nmax_input_length = 256\n\
                    max_expression_depth = 256\n";
        let cfg: Config = toml::from_str(text).unwrap();
        assert_eq!(cfg.keypad_layout, KeypadLayout::Compact);
    }

    #[test]
    fn keypad_layout_round_trip() {
        let cfg = Config {
            keypad_layout: KeypadLayout::Full,
            ..Config::default()
        };
        let text = toml::to_string(&cfg).unwrap();
        assert!(text.contains("keypad_layout = \"Full\""), "{text}");
        let back: Config = toml::from_str(&text).unwrap();
        assert_eq!(back, cfg);
        assert_eq!(back.keypad_layout, KeypadLayout::Full);
    }
}
