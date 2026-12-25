//! Golden tests of the exact domain: known values with their sources.
//!
//! - OEIS: the On-Line Encyclopedia of Integer Sequences, by sequence number.
//! - DLMF: NIST Digital Library of Mathematical Functions, table 4.17.1 (values of
//!   the trigonometric functions at multiples of π/12).
//! - MathWorld: mathworld.wolfram.com, by article.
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
fn square_roots() {
    check(
        AngleUnit::Rad,
        &[
            ("sqrt(8)", "2√2", "8 = 2²·2"),
            ("1/sqrt(2)", "√2/2", "DLMF table 4.17.1, sin(π/4)"),
            ("(1+sqrt(5))/2", "(1+√5)/2", "MathWorld, Golden Ratio"),
            ("((1+√5)/2)^2-(1+√5)/2", "1", "golden ratio: φ² = φ + 1"),
            (
                "((1+√5)/2)^100+((1-√5)/2)^100",
                "792070839848372253127",
                "Lucas number L(100): OEIS A000032",
            ),
            (
                "(((1+√5)/2)^100-((1-√5)/2)^100)/√5",
                "354224848179261915075",
                "Fibonacci number F(100) by Binet's formula: OEIS A000045",
            ),
            ("sqrt(2)*sqrt(3)", "√6", "product of roots"),
            ("sqrt(2)^2", "2", "definition"),
            ("sqrt(2)^-3", "√2/4", "1/(2√2)"),
            ("2^0.5", "√2", "definition"),
            ("8^(-3/2)", "√2/32", "1/(16√2)"),
            ("nthroot(4,4/9)", "√6/3", "√(2/3)"),
            ("nthroot(-2,2)", "√2/2", "1/√2"),
            ("sqrt(3/8)", "√6/4", "arithmetic"),
            ("sqrt(12)-2√3", "0", "arithmetic"),
            ("sqrt(50)%", "√2/20", "5√2/100"),
            ("(√2+√3)(√3-√2)", "1", "difference of squares"),
            ("1/(√2+√3)", "-√2+√3", "difference of squares"),
            ("1/(√2+√3+√5)", "(3√2+2√3-√30)/12", "SymPy, radsimp"),
            ("(1+√2)(1+√3)", "1+√2+√3+√6", "arithmetic"),
            ("(√2+√3+√5)^2", "10+2√6+2√10+2√15", "arithmetic"),
            ("√1018081", "1009", "1009², a prime too large to be tried"),
        ],
    );
}

/// Each pair is so close that floats see no difference, or the wrong one.
#[test]
fn signs_and_order_are_exact() {
    check(
        AngleUnit::Rad,
        &[
            // The convergents of √2 (OEIS A001333, A000129) lie alternately below
            // and above it.
            (
                "min(√2,54608393/38613965)",
                "54608393/38613965",
                "convergent",
            ),
            ("max(√2,54608393/38613965)", "√2", "convergent"),
            (
                "abs(10^40√2-14142135623730950488016887242096980785696)",
                "-14142135623730950488016887242096980785696+10000000000000000000000000000000000000000√2",
                "√2 has the digits 1.4142135623730950488016887242096980785696|718 (OEIS A002193)",
            ),
            (
                "abs(14142135623730950488016887242096980785697-10^40√2)",
                "14142135623730950488016887242096980785697-10000000000000000000000000000000000000000√2",
                "OEIS A002193",
            ),
            (
                "int((√2+1)^50)",
                "13765255184676885125",
                "Pell–Lucas number Q(50) − 1: OEIS A002203",
            ),
            ("int(-(√2-1)^50)", "-1", "just below 0"),
            (
                "int(10^40√2)",
                "14142135623730950488016887242096980785696",
                "OEIS A002193",
            ),
            (
                "int(10^30π)",
                "3141592653589793238462643383279",
                "OEIS A000796",
            ),
            ("int(-π)", "-4", "greatest integer"),
            ("round(√2+√3,4)", "31463/10000", "3.14626… (OEIS A135611)"),
            ("round(-π,2)", "-157/50", "-3.14"),
            (
                "round(√2/2-0.2071067811865475244)",
                "1",
                "0.500…0008: OEIS A010503",
            ),
            (
                "round(√2/2-0.2071067811865475245)",
                "0",
                "0.499…9992: OEIS A010503",
            ),
            ("min(π,3.14159265358979323847)", "π", "OEIS A000796"),
            ("max(π,3.14159265358979323846)", "π", "OEIS A000796"),
            ("max(√2+√3,π)", "√2+√3", "3.1463 exceeds π"),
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
            ("asin(√3/2)", "π/3", "inverse of DLMF table 4.17.1"),
            ("acos(-√2/2)", "3π/4", "inverse of DLMF table 4.17.1"),
            ("atan(2-√3)", "π/12", "inverse of DLMF table 4.17.1"),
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
            (
                "asin(-(√5-1)/4)",
                "-18",
                "MathWorld, Trigonometry Angles--Pi/10",
            ),
            ("atan(√2-1)", "45/2", "MathWorld, Trigonometry Angles--Pi/8"),
        ],
    );
    assert_eq!(
        exact("tan(π/2)", AngleUnit::Rad),
        Err(CalcError::DomainError)
    );
}

#[test]
fn irrational_values_of_trigonometric_functions() {
    let pi_12 = "DLMF table 4.17.1";
    check(
        AngleUnit::Deg,
        &[
            ("sin(15)", "(-√2+√6)/4", pi_12),
            ("sin(45)", "√2/2", pi_12),
            ("sin(60)", "√3/2", pi_12),
            ("sin(75)", "(√2+√6)/4", pi_12),
            ("cos(15)", "(√2+√6)/4", pi_12),
            ("cos(30)", "√3/2", pi_12),
            ("cos(105)", "(√2-√6)/4", pi_12),
            ("cos(135)", "-√2/2", pi_12),
            ("tan(15)", "2-√3", pi_12),
            ("tan(30)", "√3/3", pi_12),
            ("tan(60)", "√3", pi_12),
            ("tan(75)", "2+√3", pi_12),
            ("tan(120)", "-√3", pi_12),
            (
                "sin(18)",
                "(-1+√5)/4",
                "MathWorld, Trigonometry Angles--Pi/10",
            ),
            (
                "sin(54)",
                "(1+√5)/4",
                "MathWorld, Trigonometry Angles--Pi/5",
            ),
            (
                "cos(36)",
                "(1+√5)/4",
                "MathWorld, Trigonometry Angles--Pi/5",
            ),
            (
                "cos(72)",
                "(-1+√5)/4",
                "MathWorld, Trigonometry Angles--Pi/5",
            ),
            ("tan(22.5)", "-1+√2", "MathWorld, Trigonometry Angles--Pi/8"),
            ("tan(67.5)", "1+√2", "MathWorld, Trigonometry Angles--Pi/8"),
            (
                "tan(7.5)",
                "-2+√2-√3+√6",
                "MathWorld, Trigonometry Angles--Pi/24",
            ),
            ("tan(82.5)", "2+√2+√3+√6", "1/tan(7.5°)"),
        ],
    );
    check(
        AngleUnit::Rad,
        &[
            ("sin(-π/4)", "-√2/2", pi_12),
            ("cos(1E20π+π/12)", "(√2+√6)/4", "period 2π"),
            ("tan(5π/12)", "2+√3", pi_12),
        ],
    );
}

/// Every multiple of half a degree over two turns against the floats, which checks
/// the tables, the signs and the inverses.
#[test]
fn exact_trigonometry_agrees_with_floats() {
    let mut found = [0; 3];
    for halves in -720..=720 {
        for (count, (name, inverse)) in
            found
                .iter_mut()
                .zip([("sin", "asin"), ("cos", "acos"), ("tan", "atan")])
        {
            let input = format!("{name}({halves}/2)");
            let Ok(value) = exact(&input, AngleUnit::Deg) else {
                assert!(name == "tan" && halves % 360 != 0 && halves % 180 == 0);
                continue;
            };
            let radians = (f64::from(halves) / 2.0).to_radians();
            let float = match name {
                "sin" => radians.sin(),
                "cos" => radians.cos(),
                _ => radians.tan(),
            };
            let error = (value.to_f64() - float).abs();
            assert!(error < 1e-11 * float.abs().max(1.0), "{input}");
            if matches!(value, Number::Float(_)) {
                continue;
            }
            *count += 1;
            let angle = exact(&format!("{inverse}({value})"), AngleUnit::Deg);
            let back = exact(&format!("{name}({})", angle.unwrap()), AngleUnit::Deg);
            assert_eq!(back, Ok(value), "{input}");
        }
    }
    // Per turn, a sine has 24 multiples of 15° and 8 of 18° that are not multiples
    // of 90°; a tangent has 48 multiples of 7.5° less the 2 poles. One end is double.
    assert_eq!(found, [2 * 32 + 1, 2 * 32 + 1, 2 * 46 + 1]);
}

#[test]
fn irrational_results_are_the_floats() {
    for input in [
        "e",
        "e^2",
        "sin(1)",
        "ln(2)",
        "π^2",
        "π+1",
        "1/π",
        "sqrt(1/3)*ln(5)",
        "sqrt(2)*π",
        "nthroot(3,2)",
        "2^0.2",
        "sqrt(sqrt(2))",
        "exp(sqrt(2))",
    ] {
        let expected = float(input).unwrap();
        assert_eq!(
            exact(input, AngleUnit::Rad),
            Ok(Number::Float(expected)),
            "{input}"
        );
    }
    // Near a listed angle is not at one, and the last two need nested roots
    // (MathWorld, Trigonometry Angles--Pi/10 and Pi/5).
    for input in [
        "sin(29.999999999999999999)",
        "sin(45.000000000000000001)",
        "cos(1E-30)",
        "cos(18)",
        "tan(36)",
    ] {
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

/// Beyond the limits, results are floats.
#[test]
fn roots_are_bounded() {
    for (input, expected) in [
        // One root too many: Python's mpmath.
        ("√2+√3+√5+√7+√11", 11.344_708_448_861_75),
        // A radicand above 64 bits.
        ("sqrt(2^89-1)/2^44", std::f64::consts::SQRT_2),
        // Coefficients above 1000 bits.
        ("(1+√2)^800/(1+√2)^799", 2.414_213_562_373_095),
    ] {
        let value = exact(input, AngleUnit::Rad).unwrap();
        assert!(matches!(value, Number::Float(_)), "{input}: {value}");
        assert!(
            (value.to_f64() - expected).abs() < 1e-12,
            "{input}: {value}"
        );
    }
}

/// Too long to stay exact, but rounded only once. Source: Python's mpmath.
#[test]
fn long_roots_give_the_nearest_float() {
    for (input, expected) in [
        ("√7*(7^400/3^690)", 1770513608.365043),
        ("(1+√2-√3)*(7^400/3^690)", 456497341.77573586),
    ] {
        assert_eq!(exact(input, AngleUnit::Rad), Ok(Number::Float(expected)));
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
