//! User preferences, stored in `config.toml`.

use serde::{Deserialize, Serialize};

/// An option set the user cycles through.
pub trait Cycle: Copy + PartialEq + 'static {
    const ALL: &'static [Self];

    fn label(self) -> &'static str;

    fn index(self) -> usize {
        Self::ALL.iter().position(|&v| v == self).unwrap_or(0)
    }

    fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }
}

/// Define an option set stored under each variant's serde name.
macro_rules! options {
    ($(#[$doc:meta])* $name:ident { $($(#[$attr:meta])* $variant:ident = $label:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
        #[serde(rename_all = "lowercase")]
        pub enum $name { $($(#[$attr])* $variant),+ }

        impl Cycle for $name {
            const ALL: &'static [Self] = &[$(Self::$variant),+];

            fn label(self) -> &'static str {
                match self { $(Self::$variant => $label),+ }
            }
        }
    };
}

options! {
    Mode {
        #[default]
        Basic = "BASIC",
        /// Up to v0.7 its topics were modes of their own.
        #[serde(alias = "stat", alias = "matrix", alias = "graph")]
        Scientific = "SCIENTIFIC",
        Finance = "FINANCE",
    }
}

options! {
    /// What scientific mode is showing.
    Topic {
        #[default]
        Calculate = "CALC",
        Stat = "STAT",
        Matrix = "MATRIX",
        Graph = "GRAPH",
    }
}

options! {
    Notation {
        /// Ten significant digits, switching to scientific outside [0.001, 1E10).
        #[default]
        Normal = "NORMAL",
        Sci = "SCI",
        Eng = "ENG",
    }
}

options! {
    NumberFormat {
        #[default]
        Float = "DECIMAL",
        /// A fraction when one matches the value, else decimal.
        Frac = "FRACTION",
    }
}

options! {
    AngleUnit {
        #[default]
        Deg = "DEG",
        Rad = "RAD",
    }
}

options! {
    /// Whether results may be complex, and how they are written then.
    ComplexResults {
        #[default]
        Off = "OFF",
        Rectangular = "a+bi",
        Polar = "r∠θ",
    }
}

options! {
    KeypadLayout {
        #[default]
        #[serde(rename = "Compact")]
        Compact = "COMPACT",
        #[serde(rename = "Full")]
        Full = "FULL",
    }
}

options! {
    ColorTheme {
        /// Follow the desktop's light or dark setting.
        #[default]
        System = "SYSTEM",
        Dark = "DARK",
        Light = "LIGHT",
    }
}

impl From<AngleUnit> for oxicalc_core::AngleUnit {
    fn from(unit: AngleUnit) -> Self {
        match unit {
            AngleUnit::Deg => Self::Deg,
            AngleUnit::Rad => Self::Rad,
        }
    }
}

/// How the value of an expression is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Style {
    pub notation: Notation,
    pub number_format: NumberFormat,
    /// The unit of the angle if complex numbers are written as r∠θ, else as a+bi.
    pub polar: Option<AngleUnit>,
}

/// Largest accepted input length. A flat sum evaluates one stack frame per
/// term, so this also bounds the recursion.
pub const INPUT_LENGTH_LIMIT: usize = 1024;

/// Default height of a keypad row: larger for fingers than for a mouse.
const KEY_HEIGHT: f32 = if cfg!(any(target_os = "android", target_os = "ios")) {
    48.0
} else {
    36.0
};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub mode: Mode,
    pub topic: Topic,
    pub angle_unit: AngleUnit,
    pub notation: Notation,
    pub number_format: NumberFormat,
    pub complex_results: ComplexResults,
    pub keypad_layout: KeypadLayout,
    pub theme: ColorTheme,
    pub keypad_visible: bool,
    /// Height of one keypad row in logical pixels; the view limits its range.
    pub key_height: f32,
    max_input_length: usize,
    max_expression_depth: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: Mode::default(),
            topic: Topic::default(),
            angle_unit: AngleUnit::default(),
            notation: Notation::default(),
            number_format: NumberFormat::default(),
            complex_results: ComplexResults::default(),
            keypad_layout: KeypadLayout::default(),
            theme: ColorTheme::default(),
            keypad_visible: true,
            key_height: KEY_HEIGHT,
            max_input_length: 256,
            max_expression_depth: oxicalc_core::DEFAULT_MAX_DEPTH,
        }
    }
}

impl Config {
    // The limits are clamped on use because the file can hold any number.

    /// Longest accepted input line, in characters.
    pub fn max_input_length(&self) -> usize {
        self.max_input_length.clamp(1, INPUT_LENGTH_LIMIT)
    }

    /// Deepest accepted expression nesting.
    pub fn max_expression_depth(&self) -> usize {
        self.max_expression_depth
            .clamp(1, oxicalc_core::MAX_DEPTH_LIMIT)
    }

    pub fn set_limits(&mut self, input_length: usize, expression_depth: usize) {
        self.max_input_length = input_length;
        self.max_expression_depth = expression_depth;
    }

    /// How results are written. Fractions and exponents belong to scientific
    /// mode; the others always show plain decimals.
    pub fn display(&self) -> Style {
        let polar = self.complex_results == ComplexResults::Polar;
        let polar = polar.then_some(self.angle_unit);
        match self.mode {
            Mode::Scientific => Style {
                notation: self.notation,
                number_format: self.number_format,
                polar,
            },
            Mode::Basic | Mode::Finance => Style {
                polar,
                ..Style::default()
            },
        }
    }

    /// Whether expressions can have complex values, and `i` is the imaginary unit.
    pub fn is_complex(&self) -> bool {
        self.complex_results != ComplexResults::Off
    }

    pub fn evaluation(&self) -> oxicalc_core::Settings {
        oxicalc_core::Settings {
            angle: self.angle_unit.into(),
            max_depth: self.max_expression_depth(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_through_toml() {
        let config = Config {
            mode: Mode::Finance,
            topic: Topic::Matrix,
            angle_unit: AngleUnit::Rad,
            notation: Notation::Eng,
            number_format: NumberFormat::Frac,
            complex_results: ComplexResults::Polar,
            keypad_layout: KeypadLayout::Full,
            theme: ColorTheme::Light,
            keypad_visible: false,
            key_height: 40.5,
            max_input_length: 512,
            max_expression_depth: 64,
        };
        let text = toml::to_string_pretty(&config).unwrap();
        assert_eq!(toml::from_str::<Config>(&text).unwrap(), config);
    }

    #[test]
    fn files_from_earlier_versions_load() {
        let v0_1 = "mode = \"basic\"\nangle_unit = \"rad\"\n";
        assert_eq!(
            toml::from_str::<Config>(v0_1).unwrap(),
            Config {
                angle_unit: AngleUnit::Rad,
                ..Config::default()
            }
        );
        let v0_4 = "mode = \"scientific\"\nmax_input_length = 100\nkeypad_layout = \"Full\"\n";
        let config = toml::from_str::<Config>(v0_4).unwrap();
        assert_eq!(config.keypad_layout, KeypadLayout::Full);
        assert_eq!(config.mode, Mode::Scientific);
        assert!(!config.is_complex());
        assert_eq!(config.max_input_length(), 100);
        for mode in ["stat", "matrix", "graph"] {
            let config = toml::from_str::<Config>(&format!("mode = \"{mode}\"")).unwrap();
            assert_eq!(config.mode, Mode::Scientific);
        }
    }

    #[test]
    fn limits_are_clamped_on_use() {
        let mut config = Config::default();
        config.set_limits(0, 0);
        assert_eq!(
            (config.max_input_length(), config.max_expression_depth()),
            (1, 1)
        );
        config.set_limits(usize::MAX, usize::MAX);
        assert_eq!(config.max_input_length(), INPUT_LENGTH_LIMIT);
        assert_eq!(config.max_expression_depth(), oxicalc_core::MAX_DEPTH_LIMIT);
    }

    #[test]
    fn cycling_wraps() {
        assert_eq!(Mode::Finance.next(), Mode::Basic);
        assert_eq!(Notation::Normal.next(), Notation::Sci);
        assert_eq!(Topic::Matrix.index(), 2);
    }
}
