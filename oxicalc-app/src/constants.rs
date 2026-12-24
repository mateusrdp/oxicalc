//! The constants offered by the combo box, and their values.
//!
//! An expression refers to one as `{name}`. The braces keep names apart from the
//! single-letter variables and from whatever is typed next to them.
//!
//! Sources: CODATA 2022 for physics and chemistry; ISO 2533 (ISA), the 3rd CGPM
//! and the exact pound and inch for engineering; IAU 2012/2015 resolutions and
//! WGS 84 for astronomy. Market rates are left out, because they change.

use std::f64::consts::{E, LN_2, LN_10, PI, SQRT_2, TAU};

use crate::config::Mode;

pub struct Constant {
    pub name: &'static str,
    pub label: &'static str,
    pub value: f64,
    pub unit: &'static str,
}

pub struct Group {
    pub heading: &'static str,
    pub constants: &'static [Constant],
}

const fn constant(
    name: &'static str,
    label: &'static str,
    value: f64,
    unit: &'static str,
) -> Constant {
    Constant {
        name,
        label,
        value,
        unit,
    }
}

// Exact by definition, apart from GRAVITATION and PERMITTIVITY. Constants that
// follow from these are written as formulas, so they keep every digit.
const LIGHT: f64 = 299_792_458.0;
const PLANCK: f64 = 6.62607015e-34;
const CHARGE: f64 = 1.602176634e-19;
const BOLTZMANN: f64 = 1.380649e-23;
const AVOGADRO: f64 = 6.02214076e23;
const GAS: f64 = AVOGADRO * BOLTZMANN;
const GRAVITATION: f64 = 6.6743e-11;
const PERMITTIVITY: f64 = 8.8541878188e-12;
const GRAVITY: f64 = 9.80665;
const ATMOSPHERE: f64 = 101_325.0;
const ICE_POINT: f64 = 273.15;
const FOOT: f64 = 0.3048;
const POUND_FORCE: f64 = 0.45359237 * GRAVITY;
const JULIAN_YEAR: f64 = 365.25 * 86_400.0;
const ASTRONOMICAL_UNIT: f64 = 149_597_870_700.0;

const MATH: Group = Group {
    heading: "Mathematics",
    constants: &[
        constant("pi", "Pi, π", PI, ""),
        constant("e", "Euler’s number", E, ""),
        constant("tau", "Full turn, 2π", TAU, ""),
        constant("phi", "Golden ratio, φ", 1.618033988749895, ""),
        constant(
            "gamma",
            "Euler–Mascheroni constant, γ",
            0.5772156649015329,
            "",
        ),
        constant("sqrt2", "Square root of 2", SQRT_2, ""),
        constant("sqrt3", "Square root of 3", 1.7320508075688772, ""),
        constant("ln2", "Natural logarithm of 2", LN_2, ""),
        constant("ln10", "Natural logarithm of 10", LN_10, ""),
        constant("catalan", "Catalan’s constant", 0.915965594177219, ""),
        constant("zeta3", "Apéry’s constant, ζ(3)", 1.2020569031595942, ""),
        constant("rad", "Degrees in a radian", 180.0 / PI, "°"),
    ],
};

const UNIVERSAL: Group = Group {
    heading: "Universal",
    constants: &[
        constant("c", "Speed of light in vacuum", LIGHT, "m·s⁻¹"),
        constant("h", "Planck constant", PLANCK, "J·Hz⁻¹"),
        constant("hbar", "Reduced Planck constant, ħ", PLANCK / TAU, "J·s"),
        constant("G", "Gravitational constant", GRAVITATION, "m³·kg⁻¹·s⁻²"),
        constant("eps0", "Vacuum permittivity, ε₀", PERMITTIVITY, "F·m⁻¹"),
        constant("mu0", "Vacuum permeability, μ₀", 1.25663706127e-06, "N·A⁻²"),
        constant("Z0", "Impedance of vacuum", 376.730313412, "Ω"),
        constant(
            "ke",
            "Coulomb constant, 1/(4πε₀)",
            1.0 / (4.0 * PI * PERMITTIVITY),
            "N·m²·C⁻²",
        ),
        constant("mPl", "Planck mass", 2.176434e-08, "kg"),
        constant("lPl", "Planck length", 1.616255e-35, "m"),
        constant("tPl", "Planck time", 5.391247e-44, "s"),
        constant("TPl", "Planck temperature", 1.416784e+32, "K"),
    ],
};

const ELECTROMAGNETIC: Group = Group {
    heading: "Electromagnetism",
    constants: &[
        constant("qe", "Elementary charge", CHARGE, "C"),
        constant("eV", "Electronvolt", CHARGE, "J"),
        constant(
            "Phi0",
            "Magnetic flux quantum, Φ₀",
            PLANCK / (2.0 * CHARGE),
            "Wb",
        ),
        constant(
            "G0",
            "Conductance quantum",
            2.0 * CHARGE * CHARGE / PLANCK,
            "S",
        ),
        constant("KJ", "Josephson constant", 2.0 * CHARGE / PLANCK, "Hz·V⁻¹"),
        constant(
            "RK",
            "Von Klitzing constant",
            PLANCK / (CHARGE * CHARGE),
            "Ω",
        ),
        constant("muB", "Bohr magneton", 9.2740100657e-24, "J·T⁻¹"),
        constant("muN", "Nuclear magneton", 5.0507837393e-27, "J·T⁻¹"),
    ],
};

const ATOMIC: Group = Group {
    heading: "Atoms and particles",
    constants: &[
        constant("alpha", "Fine-structure constant, α", 0.0072973525643, ""),
        constant(
            "alphainv",
            "Inverse fine-structure constant",
            137.035999177,
            "",
        ),
        constant("Rinf", "Rydberg constant", 10973731.568157, "m⁻¹"),
        constant("Ry", "Rydberg energy", 2.179872361103e-18, "J"),
        constant("Eh", "Hartree energy", 4.359744722206e-18, "J"),
        constant("a0", "Bohr radius", 5.29177210544e-11, "m"),
        constant("re", "Classical electron radius", 2.8179403205e-15, "m"),
        constant("sigmaT", "Thomson cross section", 6.6524587051e-29, "m²"),
        constant("u", "Atomic mass constant", 1.66053906892e-27, "kg"),
        constant("me", "Electron mass", 9.1093837139e-31, "kg"),
        constant("mp", "Proton mass", 1.67262192595e-27, "kg"),
        constant("mn", "Neutron mass", 1.67492750056e-27, "kg"),
        constant("mmu", "Muon mass", 1.883531627e-28, "kg"),
        constant("mtau", "Tau mass", 3.16754e-27, "kg"),
        constant("md", "Deuteron mass", 3.3435837768e-27, "kg"),
        constant("mt", "Triton mass", 5.0073567512e-27, "kg"),
        constant("mhe3", "Helion mass", 5.0064127862e-27, "kg"),
        constant("malpha", "Alpha particle mass", 6.644657345e-27, "kg"),
        constant("mpme", "Proton–electron mass ratio", 1836.152673426, ""),
        constant(
            "qme",
            "Electron charge to mass quotient",
            -175882000838.0,
            "C·kg⁻¹",
        ),
        constant(
            "lambdaC",
            "Compton wavelength, electron",
            2.42631023538e-12,
            "m",
        ),
        constant(
            "lambdaCp",
            "Compton wavelength, proton",
            1.3214098536e-15,
            "m",
        ),
        constant(
            "lambdaCn",
            "Compton wavelength, neutron",
            1.31959090382e-15,
            "m",
        ),
        constant(
            "mue",
            "Electron magnetic moment",
            -9.2847646917e-24,
            "J·T⁻¹",
        ),
        constant("mup", "Proton magnetic moment", 1.41060679545e-26, "J·T⁻¹"),
        constant("mun", "Neutron magnetic moment", -9.6623653e-27, "J·T⁻¹"),
        constant("mumu", "Muon magnetic moment", -4.4904483e-26, "J·T⁻¹"),
        constant("ge", "Electron g factor", -2.00231930436092, ""),
        constant("gp", "Proton g factor", 5.5856946893, ""),
        constant("gn", "Neutron g factor", -3.82608552, ""),
        constant("gmu", "Muon g factor", -2.00233184123, ""),
        constant("ae", "Electron moment anomaly", 0.00115965218046, ""),
        constant(
            "gammae",
            "Electron gyromagnetic ratio",
            176085962784.0,
            "s⁻¹·T⁻¹",
        ),
        constant(
            "gammap",
            "Proton gyromagnetic ratio",
            267522187.08,
            "s⁻¹·T⁻¹",
        ),
        constant(
            "gamman",
            "Neutron gyromagnetic ratio",
            183247174.0,
            "s⁻¹·T⁻¹",
        ),
        constant("rp", "Proton charge radius", 8.4075e-16, "m"),
        constant(
            "kappa",
            "Quantum of circulation",
            0.00036369475467,
            "m²·s⁻¹",
        ),
        constant("GF", "Fermi coupling constant", 1.1663787e-05, "GeV⁻²"),
        constant("sin2W", "Weak mixing angle, sin²θ", 0.22305, ""),
        constant(
            "dnuCs",
            "Caesium-133 hyperfine frequency",
            9192631770.0,
            "Hz",
        ),
    ],
};

const PHYSICOCHEMICAL: Group = Group {
    heading: "Thermodynamics and chemistry",
    constants: &[
        constant("NA", "Avogadro constant", AVOGADRO, "mol⁻¹"),
        constant("kB", "Boltzmann constant", BOLTZMANN, "J·K⁻¹"),
        constant(
            "kBeV",
            "Boltzmann constant in eV/K",
            BOLTZMANN / CHARGE,
            "eV·K⁻¹",
        ),
        constant("R", "Molar gas constant", GAS, "J·mol⁻¹·K⁻¹"),
        constant("F", "Faraday constant", AVOGADRO * CHARGE, "C·mol⁻¹"),
        constant(
            "sigma",
            "Stefan–Boltzmann constant, σ",
            5.6703744191844314e-08,
            "W·m⁻²·K⁻⁴",
        ),
        constant(
            "b",
            "Wien wavelength displacement",
            0.0028977719551851727,
            "m·K",
        ),
        constant(
            "bf",
            "Wien frequency displacement",
            58789257576.468254,
            "Hz·K⁻¹",
        ),
        constant(
            "c1",
            "First radiation constant",
            TAU * PLANCK * LIGHT * LIGHT,
            "W·m²",
        ),
        constant(
            "c2",
            "Second radiation constant",
            PLANCK * LIGHT / BOLTZMANN,
            "m·K",
        ),
        constant(
            "Vm",
            "Molar volume, 0 °C and 1 atm",
            GAS * ICE_POINT / ATMOSPHERE,
            "m³·mol⁻¹",
        ),
        constant(
            "Vmbar",
            "Molar volume, 0 °C and 1 bar",
            GAS * ICE_POINT / 1e5,
            "m³·mol⁻¹",
        ),
        constant(
            "n0",
            "Loschmidt constant, 0 °C and 1 atm",
            ATMOSPHERE / (BOLTZMANN * ICE_POINT),
            "m⁻³",
        ),
        constant("Mu", "Molar mass constant", 0.00100000000105, "kg·mol⁻¹"),
        constant(
            "MC12",
            "Molar mass of carbon-12",
            0.0120000000126,
            "kg·mol⁻¹",
        ),
        constant(
            "S0R",
            "Sackur–Tetrode constant, 1 K and 1 bar",
            -1.15170753496,
            "",
        ),
        constant("Kcd", "Luminous efficacy, 540 THz", 683.0, "lm·W⁻¹"),
    ],
};

const ENGINEERING: Group = Group {
    heading: "Engineering standards",
    constants: &[
        constant("g", "Standard gravity", GRAVITY, "m·s⁻²"),
        constant("atm", "Standard atmosphere", ATMOSPHERE, "Pa"),
        constant("bar", "Bar, standard-state pressure", 1e5, "Pa"),
        constant("T0", "Ice point, 0 °C", ICE_POINT, "K"),
        constant("T25", "Standard ambient temperature, 25 °C", 298.15, "K"),
        constant("Tisa", "ISA sea-level temperature", 288.15, "K"),
        constant("rhoisa", "ISA sea-level air density", 1.225, "kg·m⁻³"),
        constant("aisa", "ISA sea-level speed of sound", 340.294, "m·s⁻¹"),
        constant("Lisa", "ISA temperature lapse rate", 0.0065, "K·m⁻¹"),
        constant("Rair", "Gas constant of dry air", 287.05287, "J·kg⁻¹·K⁻¹"),
        constant("kair", "Heat capacity ratio of air", 1.4, ""),
        constant("Mair", "Molar mass of dry air", 0.0289644, "kg·mol⁻¹"),
        constant("rhow", "Density of water, conventional", 1000.0, "kg·m⁻³"),
        constant(
            "rhoHg",
            "Density of mercury, conventional",
            13595.1,
            "kg·m⁻³",
        ),
        constant("cw", "Specific heat of water", 4186.8, "J·kg⁻¹·K⁻¹"),
        constant("Lf", "Heat of fusion of ice", 3.3355e5, "J·kg⁻¹"),
        constant(
            "Lv",
            "Heat of vaporization of water, 100 °C",
            2.2565e6,
            "J·kg⁻¹",
        ),
        constant("cal", "Calorie, thermochemical", 4.184, "J"),
        constant("BTU", "British thermal unit, IT", 1055.05585262, "J"),
        constant("kWh", "Kilowatt-hour", 3.6e6, "J"),
        constant(
            "hp",
            "Horsepower, mechanical",
            550.0 * FOOT * POUND_FORCE,
            "W",
        ),
        constant("hpM", "Horsepower, metric", 75.0 * GRAVITY, "W"),
        constant(
            "psi",
            "Pound per square inch",
            POUND_FORCE / (0.0254 * 0.0254),
            "Pa",
        ),
        constant("mmHg", "Millimetre of mercury", 13.5951 * GRAVITY, "Pa"),
        constant("lbf", "Pound-force", POUND_FORCE, "N"),
    ],
};

const ASTRONOMY: Group = Group {
    heading: "Earth and space",
    constants: &[
        constant("au", "Astronomical unit", ASTRONOMICAL_UNIT, "m"),
        constant("ly", "Light-year", LIGHT * JULIAN_YEAR, "m"),
        constant("pc", "Parsec", ASTRONOMICAL_UNIT * 648_000.0 / PI, "m"),
        constant("yr", "Julian year", JULIAN_YEAR, "s"),
        constant("dsid", "Sidereal day", 86164.0905, "s"),
        constant("omegaE", "Earth’s angular velocity", 7.292115e-5, "rad·s⁻¹"),
        constant("GME", "Earth, GM", 3.986004418e14, "m³·s⁻²"),
        constant("ME", "Earth mass", 5.9722e24, "kg"),
        constant("RE", "Earth radius, mean", 6.3710088e6, "m"),
        constant("REeq", "Earth radius, equatorial", 6.378137e6, "m"),
        constant("MM", "Moon mass", 7.346e22, "kg"),
        constant("RM", "Moon radius, mean", 1.7374e6, "m"),
        constant("dM", "Earth–Moon distance, mean", 3.844e8, "m"),
        constant("GMS", "Sun, GM", 1.3271244e20, "m³·s⁻²"),
        constant("MS", "Sun mass", 1.3271244e20 / GRAVITATION, "kg"),
        constant("RS", "Sun radius", 6.957e8, "m"),
        constant("LS", "Sun luminosity", 3.828e26, "W"),
        constant("TS", "Sun effective temperature", 5772.0, "K"),
        constant("S0", "Solar constant at 1 au", 1361.0, "W·m⁻²"),
    ],
};

const PERIODS: Group = Group {
    heading: "Day counts and periods",
    constants: &[
        constant(
            "d360",
            "Days in a year, 30/360 and Actual/360",
            360.0,
            "days",
        ),
        constant("d365", "Days in a year, Actual/365", 365.0, "days"),
        constant("d366", "Days in a leap year", 366.0, "days"),
        constant("davg", "Days in a year, average", 365.25, "days"),
        constant("d30", "Days in a month, 30/360", 30.0, "days"),
        constant("dm", "Days in a month, average", 365.25 / 12.0, "days"),
        constant("td", "Trading days in a year", 252.0, "days"),
        constant("tm", "Trading days in a month", 21.0, "days"),
        constant("daily", "Payments a year, daily", 365.0, ""),
        constant("weekly", "Payments a year, weekly", 52.0, ""),
        constant("biweekly", "Payments a year, every two weeks", 26.0, ""),
        constant("semimonthly", "Payments a year, twice a month", 24.0, ""),
        constant("monthly", "Payments a year, monthly", 12.0, ""),
        constant("quarterly", "Payments a year, quarterly", 4.0, ""),
        constant("semiannual", "Payments a year, twice a year", 2.0, ""),
    ],
};

const RATES: Group = Group {
    heading: "Rates and bonds",
    constants: &[
        constant("bp", "Basis point", 1e-4, ""),
        constant("tick", "Bond price tick, 1/32", 1.0 / 32.0, ""),
        constant("par", "Bond par value, per 100", 100.0, ""),
        constant("r72", "Rule of 72, doubling time × rate %", 72.0, ""),
        constant(
            "r69",
            "Doubling, continuous compounding, 100·ln 2",
            100.0 * LN_2,
            "",
        ),
        constant("r114", "Rule of 114, tripling", 114.0, ""),
        constant("r144", "Rule of 144, quadrupling", 144.0, ""),
    ],
};

const RISK: Group = Group {
    heading: "Risk",
    constants: &[
        constant(
            "volday",
            "Annual volatility from daily, √252",
            15.874507866387544,
            "",
        ),
        constant(
            "volweek",
            "Annual volatility from weekly, √52",
            7.211102550927978,
            "",
        ),
        constant(
            "volmonth",
            "Annual volatility from monthly, √12",
            3.4641016151377544,
            "",
        ),
        constant(
            "z90",
            "Normal quantile, 90 % one-sided",
            1.2815515655446004,
            "",
        ),
        constant(
            "z95",
            "Normal quantile, 95 % one-sided",
            1.6448536269514722,
            "",
        ),
        constant(
            "z975",
            "Normal quantile, 97.5 % one-sided",
            1.959963984540054,
            "",
        ),
        constant(
            "z99",
            "Normal quantile, 99 % one-sided",
            2.3263478740408408,
            "",
        ),
        constant(
            "z995",
            "Normal quantile, 99.5 % one-sided",
            2.5758293035489004,
            "",
        ),
        constant(
            "z999",
            "Normal quantile, 99.9 % one-sided",
            3.090232306167846,
            "",
        ),
    ],
};

const SCIENCE: &[&Group] = &[
    &MATH,
    &UNIVERSAL,
    &ELECTROMAGNETIC,
    &ATOMIC,
    &PHYSICOCHEMICAL,
    &ENGINEERING,
    &ASTRONOMY,
];
const FINANCE: &[&Group] = &[&PERIODS, &RATES, &RISK, &MATH];

/// The groups offered in `mode`.
pub fn groups(mode: Mode) -> &'static [&'static Group] {
    match mode {
        Mode::Finance => FINANCE,
        _ => SCIENCE,
    }
}

/// The value `{name}` stands for. Every constant is known in every mode, so an
/// expression from the history keeps working after a mode change.
pub fn value(name: &str) -> Option<f64> {
    SCIENCE
        .iter()
        .chain(FINANCE)
        .flat_map(|group| group.constants)
        .find(|constant| constant.name == name)
        .map(|constant| constant.value)
}

/// What entering the constant adds to an expression. π has a sign of its own.
pub fn text(name: &str) -> String {
    match name {
        "pi" => "π".into(),
        name => format!("{{{name}}}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn names_are_unique() {
        let mut labels = HashMap::new();
        for constant in SCIENCE
            .iter()
            .chain(FINANCE)
            .flat_map(|group| group.constants)
        {
            let label = labels.insert(constant.name, constant.label);
            assert!(label.is_none_or(|label| label == constant.label));
            assert!(constant.value.is_finite(), "{}", constant.name);
        }
    }

    /// Published values of the constants that are computed here: CODATA 2022,
    /// and NIST SP 811 for the units.
    #[test]
    fn formulas_match_the_published_values() {
        for (name, published) in [
            ("hbar", 1.054571817e-34),
            ("ke", 8.9875517862e9),
            ("Phi0", 2.067833848e-15),
            ("G0", 7.748091729e-5),
            ("KJ", 483597.8484e9),
            ("RK", 25812.80745),
            ("kBeV", 8.617333262e-5),
            ("R", 8.314462618),
            ("F", 96485.33212),
            ("c1", 3.741771852e-16),
            ("c2", 1.438776877e-2),
            ("Vm", 22.41396954e-3),
            ("Vmbar", 22.71095464e-3),
            ("n0", 2.686780111e25),
            ("hp", 745.6998716),
            ("hpM", 735.49875),
            ("psi", 6894.757293),
            ("mmHg", 133.3223874),
            ("ly", 9.4607304725808e15),
            ("pc", 3.0856775815e16),
        ] {
            let value = value(name).unwrap();
            assert!((value / published - 1.0).abs() < 1e-9, "{name} = {value}");
        }
    }

    /// Relations between measured constants, which a mistyped digit would break.
    #[test]
    fn measured_values_are_consistent() {
        let of = |name| value(name).unwrap();
        let (c, h, me, qe) = (of("c"), of("h"), of("me"), of("qe"));
        for (name, expected) in [
            ("mu0", 1.0 / (of("eps0") * c * c)),
            ("Z0", 1.0 / (of("eps0") * c)),
            ("alpha", qe * qe / (2.0 * of("eps0") * h * c)),
            ("alphainv", 1.0 / of("alpha")),
            ("Rinf", of("alpha").powi(2) * me * c / (2.0 * h)),
            ("Ry", of("Rinf") * h * c),
            ("Eh", 2.0 * of("Ry")),
            ("a0", of("hbar") / (me * c * of("alpha"))),
            ("re", of("alpha").powi(2) * of("a0")),
            ("sigmaT", 8.0 * PI / 3.0 * of("re").powi(2)),
            ("muB", qe * of("hbar") / (2.0 * me)),
            ("muN", qe * of("hbar") / (2.0 * of("mp"))),
            ("mpme", of("mp") / me),
            ("qme", -qe / me),
            ("lambdaC", h / (me * c)),
            ("lambdaCp", h / (of("mp") * c)),
            ("lambdaCn", h / (of("mn") * c)),
            ("mue", of("ge") / 2.0 * of("muB")),
            ("mup", of("gp") / 2.0 * of("muN")),
            ("mun", of("gn") / 2.0 * of("muN")),
            ("mumu", of("gmu") / 2.0 * of("muB") * me / of("mmu")),
            ("gammae", -of("ge") * of("muB") / of("hbar")),
            ("gammap", of("gp") * of("muN") / of("hbar")),
            ("gamman", -of("gn") * of("muN") / of("hbar")),
            ("ae", -of("ge") / 2.0 - 1.0),
            ("kappa", h / (2.0 * me)),
            ("Mu", of("NA") * of("u")),
            ("MC12", 12.0 * of("Mu")),
            (
                "sigma",
                2.0 * PI.powi(5) * of("kB").powi(4) / (15.0 * h.powi(3) * c * c),
            ),
        ] {
            let ratio = of(name) / expected;
            assert!((ratio - 1.0).abs() < 1e-7, "{name}: {ratio}");
        }
        // These have only a few digits.
        for (name, expected) in [
            ("mPl", (of("hbar") * c / of("G")).sqrt()),
            ("lPl", (of("hbar") * of("G") / c.powi(3)).sqrt()),
            ("tPl", of("lPl") / c),
            ("TPl", of("mPl") * c * c / of("kB")),
            ("ME", of("GME") / of("G")),
            ("aisa", (of("kair") * of("Rair") * of("Tisa")).sqrt()),
            ("rhoisa", of("atm") / (of("Rair") * of("Tisa"))),
            ("Rair", of("R") / of("Mair")),
        ] {
            let ratio = of(name) / expected;
            assert!((ratio - 1.0).abs() < 1e-4, "{name}: {ratio}");
        }
    }
}
