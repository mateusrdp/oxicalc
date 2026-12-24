//! Golden tests of the exact domain: known values with their sources.
//!
//! - OEIS: the On-Line Encyclopedia of Integer Sequences, by sequence number.
//! - DLMF: NIST Digital Library of Mathematical Functions, table 4.17.1 (values of
//!   the trigonometric functions at multiples of π/12).
//! - "arithmetic" rows can be checked by hand.

use oxicalc_core::{
    AngleUnit, CalcError, ExactDomain, FloatDomain, MAX_BITS, Number, Settings, evaluate,
};

fn exact(input: &str, angle: AngleUnit) -> Result<Number, CalcError> {
    let settings = Settings {
        angle,
        ..Settings::default()
    };
    evaluate::<ExactDomain>(input, settings, &|_| None)
}

fn float(input: &str) -> Result<f64, CalcError> {
    evaluate::<FloatDomain>(input, Settings::default(), &|_| None)
}

#[track_caller]
fn check(angle: AngleUnit, cases: &[(&str, &str, &str)]) {
    for (input, expected, source) in cases {
        let value = exact(input, angle).unwrap_or_else(|error| panic!("{input}: {error}"));
        assert!(!matches!(value, Number::Float(_)), "{input} is not exact");
        assert_eq!(value.to_string(), *expected, "{input} [{source}]");
    }
}

#[test]
fn arithmetic() {
    check(
        AngleUnit::Rad,
        &[
            ("1/3+1/6", "1/2", "arithmetic"),
            ("0.1+0.2", "3/10", "arithmetic"),
            ("1/3*3", "1", "arithmetic"),
            ("-2^2/6", "-2/3", "arithmetic"),
            ("(2/3)^-3", "27/8", "arithmetic"),
            ("0^0", "1", "convention of IEEE 754 pow, as for floats"),
            (
                "200+10%",
                "2001/10",
                "TI-84 percent semantics, as for floats",
            ),
            ("1.5E-3", "3/2000", "arithmetic"),
            ("1E400/1E399", "10", "beyond the range of f64"),
            (
                "1/1+1/2+1/3+1/4+1/5+1/6+1/7+1/8+1/9+1/10",
                "7381/2520",
                "harmonic number H10: OEIS A001008 and A002805",
            ),
            (
                "1+1/(2+1/(2+1/(2+1/(2+1/2))))",
                "99/70",
                "convergent of √2: OEIS A001333 and A000129",
            ),
            (
                "2^127-1",
                "170141183460469231731687303715884105727",
                "Mersenne prime: OEIS A000668",
            ),
        ],
    );
}

#[test]
fn counting() {
    check(
        AngleUnit::Rad,
        &[
            ("0!", "1", "OEIS A000142"),
            ("30!", "265252859812191058636308480000000", "OEIS A000142"),
            (
                "100nCr50",
                "100891344545564193334812497256",
                "central binomial coefficient: OEIS A000984",
            ),
            ("52nCr5", "2598960", "number of poker hands"),
            ("10nPr4", "5040", "10·9·8·7"),
            ("3nPr4", "0", "more places than things"),
            ("1E300nCr1E300", "1", "C(n, n) = 1"),
            ("1000!/998!", "999000", "1000·999"),
        ],
    );
}

#[test]
fn roots_and_functions() {
    check(
        AngleUnit::Rad,
        &[
            ("sqrt(4/9)", "2/3", "arithmetic"),
            ("sqrt(2^200)", "1267650600228229401496703205376", "2^100"),
            ("(8/27)^(2/3)", "4/9", "arithmetic"),
            ("nthroot(3,-8/125)", "-2/5", "real odd root"),
            ("nthroot(-2,1/16)", "4", "arithmetic"),
            ("log(1000)", "3", "definition"),
            ("log(1E-25)", "-25", "definition"),
            ("ln(1)+exp(0)", "1", "definition"),
            ("abs(-7/3)", "7/3", "definition"),
            ("int(-7/3)", "-3", "greatest integer, as for floats"),
            ("round(-2.5)", "-3", "halves away from zero, as for floats"),
            ("round(2/3,4)", "6667/10000", "arithmetic"),
            ("round(1250,-2)", "1300", "arithmetic"),
            ("max(1/3,0.333)", "1/3", "arithmetic"),
            ("min(π,22/7)", "π", "22/7 exceeds π (Archimedes)"),
        ],
    );
}

#[test]
fn multiples_of_pi() {
    check(
        AngleUnit::Rad,
        &[
            ("2π/3", "2π/3", "definition"),
            ("π/2+π/3", "5π/6", "arithmetic"),
            ("-π", "-π", "definition"),
            ("π-π", "0", "arithmetic"),
            ("π/4/π", "1/4", "arithmetic"),
            ("50%*π", "π/2", "arithmetic"),
            ("asin(1/2)", "π/6", "inverse of DLMF table 4.17.1"),
            ("acos(-1/2)", "2π/3", "inverse of DLMF table 4.17.1"),
            ("4atan(1)", "π", "Leibniz: atan(1) = π/4"),
        ],
    );
}

#[test]
fn rational_values_of_trigonometric_functions() {
    check(
        AngleUnit::Rad,
        &[
            ("sin(π)", "0", "DLMF table 4.17.1"),
            ("sin(π/6)", "1/2", "DLMF table 4.17.1"),
            ("cos(2π/3)", "-1/2", "DLMF table 4.17.1"),
            ("tan(3π/4)", "-1", "DLMF table 4.17.1"),
            ("cos(0)", "1", "DLMF table 4.17.1"),
            ("sin(1E30π+π/6)", "1/2", "period 2π"),
        ],
    );
    check(
        AngleUnit::Deg,
        &[
            ("sin(-30)", "-1/2", "DLMF table 4.17.1"),
            ("cos(60)", "1/2", "DLMF table 4.17.1"),
            ("tan(225)", "1", "DLMF table 4.17.1"),
            ("acos(1/2)", "60", "inverse of DLMF table 4.17.1"),
            ("atan(-1)", "-45", "inverse of DLMF table 4.17.1"),
        ],
    );
    assert_eq!(
        exact("tan(π/2)", AngleUnit::Rad),
        Err(CalcError::DomainError)
    );
}

#[test]
fn irrational_results_are_the_floats() {
    for input in [
        "sqrt(2)",
        "2^0.5",
        "e",
        "e^2",
        "sin(1)",
        "ln(2)",
        "π^2",
        "π+1",
        "1/π",
        "sqrt(1/3)*ln(5)",
    ] {
        let expected = float(input).unwrap();
        assert_eq!(
            exact(input, AngleUnit::Rad),
            Ok(Number::Float(expected)),
            "{input}"
        );
    }
    // √2/2 (DLMF table 4.17.1): near a rational value is not at one.
    for input in ["sin(45)", "sin(29.999999999999999999)", "cos(1E-30)"] {
        let value = exact(input, AngleUnit::Deg).unwrap();
        assert!(matches!(value, Number::Float(_)), "{input}");
    }
}

#[test]
fn errors_are_those_of_the_floats() {
    for input in [
        "1/0",
        "π/0",
        "0^-1",
        "nthroot(0,8)",
        "nthroot(-3,0)",
        "ln(0)",
        "log(-10)",
        "asin(2)",
        "2.5!",
        "(-3)!",
        "round(1,16)",
        "3nCr0.5",
    ] {
        let expected = float(input).unwrap_err();
        assert_eq!(exact(input, AngleUnit::Rad), Err(expected), "{input}");
    }
    for input in ["sqrt(-4)", "(-8)^(1/3)", "nthroot(2,-4)"] {
        let value = exact(input, AngleUnit::Rad).unwrap();
        assert!(value.to_f64().is_nan(), "{input} is not real");
    }
}

/// Whatever is typed, numbers stay within the limit, and what would exceed it ends
/// as a float at once instead of being computed first.
#[test]
fn size_is_bounded() {
    let bits = |input: &str| match exact(input, AngleUnit::Rad) {
        Ok(Number::Exact(value)) => value.bits(),
        other => panic!("{input}: {other:?}"),
    };
    assert!(bits("1000!") <= MAX_BITS);
    assert_eq!(bits("2^9999"), MAX_BITS);
    for input in [
        "2^10000",
        "9^9^9",
        "9^-(9^9)",
        "1.000001^99999",
        "2000!",
        "1E300!",
        "1E300nPr1E300",
        "20000nCr10000",
        "1E300nCr5E299",
        "1E99999",
        "1E3000*1E3000",
    ] {
        let value = exact(input, AngleUnit::Rad).unwrap();
        assert!(matches!(value, Number::Float(_)), "{input}: {value:?}");
    }
}
