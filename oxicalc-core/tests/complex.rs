//! Golden tests of the complex domain: known values with their sources.
//!
//! - Wolfram: Wolfram Language results, whose conventions for principal values these are.
//! - DLMF: NIST Digital Library of Mathematical Functions, by equation.
//! - mpmath: version 1.3 at 300 bits, rounded to the nearest `f64`.
//! - "arithmetic" rows can be checked by hand.

use std::f64::consts::{FRAC_PI_2, LOG10_2, PI};

use oxicalc_core::{
    AngleUnit, CalcError, ComplexDomain, DEFAULT_MAX_DEPTH, Domain, ExactDomain, FloatDomain,
    Number, Settings, evaluate, parse,
};

fn compute<D: Domain<Value = Number>>(input: &str, angle: AngleUnit) -> Result<Number, CalcError> {
    let settings = Settings {
        angle,
        ..Settings::default()
    };
    evaluate::<D>(input, settings, &|_| None)
}

fn complex(input: &str) -> Result<Number, CalcError> {
    compute::<ComplexDomain>(input, AngleUnit::Rad)
}

#[track_caller]
fn check_exact(angle: AngleUnit, cases: &[(&str, &str, &str)]) {
    for (input, expected, source) in cases {
        let value = compute::<ComplexDomain>(input, angle)
            .unwrap_or_else(|error| panic!("{input}: {error}"));
        assert_eq!(value.to_string(), *expected, "{input} [{source}]");
    }
}

/// Compare with a tolerance relative to the size of the number.
#[track_caller]
fn check_floats(cases: &[(&str, f64, f64)]) {
    for &(input, real, imaginary) in cases {
        let value = complex(input).unwrap_or_else(|error| panic!("{input}: {error}"));
        let (x, y) = match &value {
            Number::Complex(z) => (z.real().to_f64(), z.imaginary().to_f64()),
            value => (value.to_f64(), 0.0),
        };
        let error = (x - real).hypot(y - imaginary);
        assert!(
            error <= 1e-14 * real.hypot(imaginary),
            "{input}: {value}, not {real} + {imaginary}i"
        );
    }
}

#[test]
fn arithmetic() {
    check_exact(
        AngleUnit::Rad,
        &[
            ("i*i", "-1", "definition"),
            ("3+4i", "3+4i", "definition"),
            ("(1+i)^2", "2i", "arithmetic"),
            ("1/i", "-i", "arithmetic"),
            ("(3+4i)/(1-2i)", "-1+2i", "arithmetic"),
            ("(1/3+i/2)+(1/6-i/2)", "1/2", "the imaginary part cancels"),
            ("(1/2+i/3)(1/2-i/3)", "13/36", "1/4 + 1/9"),
            ("(1+√2*i)(1-√2*i)", "3", "1 + 2"),
            ("(5+i)-(2+i)", "3", "arithmetic"),
            ("50%*i", "i/2", "arithmetic"),
            ("(20+10i)%", "1/5+i/10", "arithmetic"),
            ("-(1-i)", "-1+i", "arithmetic"),
            ("1/2i", "i/2", "implied multiplication is an ordinary one"),
            ("3i^2", "-3", "powers come first"),
            ("(1+i)^100", "-1125899906842624", "(2i)^50 = -2^50"),
            ("(1+i)^-3", "-1/4-i/4", "1/(-2+2i)"),
            ("i^1000000007", "-i", "1000000007 = 4·250000001 + 3"),
            ("i^(1E30)", "1", "4 divides 10^30"),
            ("(1E400+i)-(1E400-i)", "2i", "beyond the range of f64"),
            ("1/2+0*i", "1/2", "a real number again"),
        ],
    );
}

#[test]
fn powers_and_roots() {
    check_exact(
        AngleUnit::Rad,
        &[
            ("sqrt(-4)", "2i", "Wolfram: Sqrt[-4]"),
            ("sqrt(-8)", "2√2i", "Wolfram: Sqrt[-8]"),
            ("√-2", "√2i", "Wolfram: Sqrt[-2]"),
            ("sqrt(-1)*sqrt(-1)", "-1", "definition"),
            ("sqrt(3+4i)", "2+i", "(2+i)² = 3+4i"),
            ("sqrt(-3-4i)", "1-2i", "(1-2i)² = -3-4i"),
            ("sqrt(i)", "√2/2+√2i/2", "Wolfram: Sqrt[I] = E^(I Pi/4)"),
            (
                "sqrt(-1E-400)",
                &format!("i/1{}", "0".repeat(200)),
                "10^-200·i",
            ),
            ("(-8)^(1/3)", "1+√3i", "Wolfram: (-8)^(1/3)"),
            ("nthroot(3,-8)", "-2", "the real root"),
            ("nthroot(3,-8i)", "√3-i", "(√3-i)³ = -8i"),
            ("nthroot(4,-4)", "1+i", "(1+i)^4 = -4"),
            ("(-4)^0.5", "2i", "as sqrt"),
            ("(3+4i)^1.5", "2+11i", "(2+i)³"),
            ("(-1)^(-1/2)", "-i", "1/i"),
            ("0^(1+i)", "0", "Wolfram"),
        ],
    );
    check_floats(&[
        ("i^i", 0.20787957635076193, 0.0),
        ("(-2)^i", 0.03324182700885665, 0.02761202036833301),
        ("(1+i)^i", 0.4288290062943679, 0.15487175246424678),
    ]);
}

#[test]
fn exponentials_and_logarithms() {
    check_exact(
        AngleUnit::Rad,
        &[
            ("e^(i*pi)", "-1", "Euler's identity"),
            ("e^(i*pi)+1", "0", "Euler's identity"),
            ("exp(i*π/3)", "1/2+√3i/2", "DLMF table 4.17.1"),
            ("exp(-i*π/2)", "-i", "DLMF 4.2.23"),
            ("exp(i*π/12)", "(√2+√6)/4+(-√2+√6)i/4", "DLMF table 4.17.1"),
            ("ln(-1)", "πi", "Wolfram: Log[-1]"),
            ("ln(i)", "πi/2", "Wolfram: Log[I]"),
            ("ln(-i)", "-πi/2", "Wolfram: Log[-I]"),
        ],
    );
    // The angle unit is for angles that are given as such.
    check_exact(
        AngleUnit::Deg,
        &[
            ("e^(i*pi)", "-1", "Euler's identity"),
            ("ln(-1)", "πi", "Wolfram: Log[-1]"),
            ("sqrt(i)^4", "-1", "arithmetic"),
        ],
    );
}

#[test]
fn parts_modulus_and_argument() {
    check_exact(
        AngleUnit::Rad,
        &[
            ("abs(3+4i)", "5", "Pythagoras"),
            ("abs(1+i)", "√2", "Pythagoras"),
            ("abs(-π*i)", "π", "definition"),
            ("arg(-1-i)", "-3π/4", "Wolfram: Arg[-1-I]"),
            ("arg(1+√3*i)", "π/3", "DLMF table 4.17.1"),
            ("arg(-2)", "π", "Wolfram: Arg[-2]"),
            ("arg(5)+arg(0)", "0", "Wolfram: Arg[0] = 0"),
            ("arg(1E400+1E400i)", "π/4", "beyond the range of f64"),
            ("conj(1/2-√3*i)", "1/2+√3i", "definition"),
            ("real(1/2-√3*i)", "1/2", "definition"),
            ("imag(1/2-√3*i)", "-√3", "definition"),
            ("conj(7)+real(7)+imag(7)", "14", "definition"),
        ],
    );
    check_exact(
        AngleUnit::Deg,
        &[
            ("arg(i)", "90", "a quarter turn"),
            ("arg(-1-i)", "-135", "three eighths of a turn"),
            ("arg(-2)", "180", "half a turn"),
        ],
    );
}

/// A cut belongs to the side from which it is continuous counter-clockwise around its
/// end. The rows next to it show the value on both sides. Source: mpmath, which agrees
/// with Wolfram and with DLMF 4.2.2 and 4.23.
#[test]
fn branch_cuts() {
    check_floats(&[
        ("asin(2)", FRAC_PI_2, -1.3169578969248168),
        ("asin(-2)", -FRAC_PI_2, 1.3169578969248168),
        ("acos(2)", 0.0, 1.3169578969248168),
        ("acos(-2)", PI, -1.3169578969248168),
        ("atan(2i)", FRAC_PI_2, 0.5493061443340549),
        ("atan(-2i)", -FRAC_PI_2, -0.5493061443340549),
        ("asin(2+1E-20i)", FRAC_PI_2, 1.3169578969248168),
        ("asin(2-1E-20i)", FRAC_PI_2, -1.3169578969248168),
        ("asin(-2-1E-20i)", -FRAC_PI_2, -1.3169578969248168),
        (
            "acos(2+1E-20i)",
            5.7735026918962575e-21,
            -1.3169578969248168,
        ),
        ("acos(2-1E-20i)", 5.7735026918962575e-21, 1.3169578969248168),
        ("atan(1E-20+2i)", FRAC_PI_2, 0.5493061443340549),
        ("atan(-1E-20+2i)", -FRAC_PI_2, 0.5493061443340549),
        ("atan(1E-20-2i)", FRAC_PI_2, -0.5493061443340549),
        ("ln(-3)", 1.0986122886681098, PI),
        ("ln(-3-1E-20i)", 1.0986122886681098, -PI),
        ("log(-2)", LOG10_2, 1.3643763538418414),
        (
            "sqrt(-3-1E-20i)",
            2.8867513459481287e-21,
            -1.7320508075688772,
        ),
    ]);
}

/// Where simple formulas lose their digits or overflow. Source: mpmath.
#[test]
fn difficult_places() {
    check_floats(&[
        ("asin(1+1E-10i)", 1.5707863267948967, 1.0000000000083334e-05),
        (
            "acos(1+1E-10i)",
            9.999999999916666e-06,
            -1.0000000000083334e-05,
        ),
        ("ln(1+1E-9+1E-12i)", 9.999999995000004e-10, 9.99999999e-13),
        ("tan(1+400i)", 0.0, 1.0),
        ("atan(1E-9+i)", 0.7853981636474483, 10.708206508753179),
        ("sin(1E-9i+3)", 0.1411200080598672, -9.899924966004454e-10),
        (
            "sqrt(1E300*(3+4i)*e)",
            3.297442541400256e+150,
            1.648721270700128e+150,
        ),
    ]);
}

/// Random expressions. Source: mpmath.
#[test]
fn random_expressions() {
    check_floats(&[
        ("log((i-i*i))", 0.1505149978319906, 0.34109408846046035),
        (
            "(log((√4+(2.776)*i))/(((-2)-(-2.268)*i)^(e-i*i)))",
            -0.00019822720778539066,
            -0.011008965551588604,
        ),
        (
            "(((e+(-0.588)*i)-(-8))+((√10-i*i)^((6)-√9*i)))",
            -2176.764466768713,
            4716.698881766386,
        ),
        (
            "(ln(((-2.077)-√8*i))^asin(((3)+(-4)*i)))",
            -0.1506931957917707,
            -0.051266286573438076,
        ),
        ("(((i-(-4)*i)/√3)*atan(√8))", 0.0, 3.5534737548160056),
        (
            "log(cos((√6+(2.087)*i)))",
            0.6066301531714745,
            -1.0703487063213593,
        ),
        (
            "(((-2.421)+((-8)+(1.334)*i))/((-1.254)+(-7)))",
            1.2625393748485583,
            -0.16161860915919554,
        ),
        (
            "tan((√12-(4/3)*i))",
            0.0748727990710019,
            -0.8918312214485132,
        ),
        (
            "asin((((-1.899)-(8)*i)/((-1.63)-(8)*i)))",
            1.4090330953214578,
            -0.19913451612960675,
        ),
        (
            "(abs(((0.318)-π*i))/log(((-9/4)+√5*i)))",
            1.2166204697544,
            -2.4864460748479558,
        ),
        (
            "(acos((-5))*((-2.943)-(√8+(8/3)*i)))",
            -24.2446241746613,
            4.853021909759794,
        ),
        ("sin(((i+π*i)-((0)+(-5)*i)))", 0.0, 4667.810801155885),
        ("((i-e*i)/(-6/6))", 0.0, 1.7182818284590453),
        (
            "(((π-√5*i)+(3/3))/conj((4/8)))",
            8.283185307179586,
            -4.47213595499958,
        ),
        (
            "(conj((2.896))^asin(((-4)+e*i)))",
            -0.26675851346939117,
            0.24000023984036345,
        ),
        (
            "log(((√12+(-4/2)*i)+(i-i*i)))",
            0.6603659720128039,
            -0.09570600512563972,
        ),
        (
            "(asin(√10)/asin(((6)-(1)*i)))",
            0.8234696355530167,
            0.16657358847917234,
        ),
        (
            "sqrt((e+(-1.027)*i))",
            1.6769169638201178,
            -0.30621671262136685,
        ),
        (
            "(exp(((-3/5)-π*i))+((√5+e*i)/((-4/2)+(4)*i)))",
            -0.22876206815219635,
            -0.7190417783458625,
        ),
        (
            "(((e-i*i)-((6/4)-(5/4)*i))/(((6/4)+√9*i)-(√11-(7/1)*i)))",
            0.08199616589869793,
            -0.2367238096144714,
        ),
        (
            "((((2)+(0.519)*i)-((1.81)+(-0.505)*i))*acos(((-1)+i*i)))",
            1.9454674906330731,
            2.966768876860233,
        ),
        ("(e*(e+(5)*i))", 7.38905609893065, 13.591409142295227),
        (
            "log((i+((6)+(-7)*i)))",
            0.9286662482156343,
            -0.34109408846046035,
        ),
        ("acos((i^e))", 1.886371504848008, 0.8460206935180009),
        (
            "(tan((√7+(-4/8)*i))/cos(((9)+i*i)))",
            2.751780044484857,
            3.8639138091610765,
        ),
        (
            "tan(((π+(-5)*i)/((4/5)+(0)*i)))",
            7.453306344053831e-06,
            -0.9999999999722241,
        ),
        (
            "(cos((-0.337))*exp(((5/5)-(4)*i)))",
            -1.6768448444278985,
            1.9414866480767874,
        ),
        (
            "log(conj(((-4)+(1.021)*i)))",
            0.6157658995846591,
            -1.2558402115649505,
        ),
        ("(conj(((-2)-(6)*i))+imag(√7))", -2.0, 6.0),
        (
            "(sin(((-7/8)-√9*i))/cos(((4/2)+(8)*i)))",
            0.006075031927545933,
            -0.002921355913888802,
        ),
        (
            "(cos(((-7/7)+i*i))/(((9/5)+(7)*i)*((8)-π*i)))",
            -0.003924401373723822,
            0.005429191375338855,
        ),
        (
            "(conj((e-(2/9)*i))^(i^i))",
            1.2317404230438846,
            0.02088819644321621,
        ),
        (
            "(atan(((-1/1)+(-8)*i))+sin((i-i*i)))",
            -0.2567188286637852,
            0.5112898543257094,
        ),
        (
            "((((-6)+i*i)+i)/(√8*(8/1)))",
            -0.30935921676911454,
            0.04419417382415922,
        ),
        (
            "(tan(((5)+√4*i))*real(((-6)+(3)*i)))",
            0.12331809940953388,
            -6.1860480309149475,
        ),
        (
            "((√3*(1))-log(((-2.561)-(8)*i)))",
            0.8077754576441604,
            0.8167396991817238,
        ),
        ("log((-1))", 0.0, 1.3643763538418414),
        ("exp((i+e*i))", -0.8382724735577245, -0.5452515566923346),
        ("((i+(1)*i)/(-2.437))", 0.0, -0.8206811653672548),
        (
            "(imag(((-7/7)-(2/4)*i))-atan(((1)-√5*i)))",
            -1.880543138238714,
            0.37813660991117964,
        ),
        ("asin(((0)-π*i))", 0.0, -1.8622957433108482),
        (
            "acos((((1.164)-π*i)*((-0.983)-(1.565)*i)))",
            2.932928207298752,
            -2.5103416659601785,
        ),
        (
            "exp((((8/1)+e*i)+i))",
            -2498.8550253691246,
            -1625.3719828689505,
        ),
        ("tan(ln((-6)))", -0.001602746755507256, 1.0033804995059667),
        (
            "(real((√5+(5)*i))/acos((√9+e*i)))",
            0.3405374057717837,
            0.9473210582849333,
        ),
        ("sqrt(sin(i))", 0.7665511051599239, 0.7665511051599239),
        (
            "log((((2.174)-(-9/6)*i)-((-4)+(7)*i)))",
            0.9174273143530702,
            -0.3160478412292526,
        ),
    ]);
}

#[test]
fn angle_unit() {
    // In degrees both parts are degrees: sin(30° + i°) with mpmath.
    let value = compute::<ComplexDomain>("sin(30+i)", AngleUnit::Deg).unwrap();
    let Number::Complex(z) = value else {
        panic!("{value}")
    };
    assert!((z.real().to_f64() - 0.500_076_156_288_128_2).abs() < 1e-15);
    assert!((z.imaginary().to_f64() - 0.015_115_762_095_420_824).abs() < 1e-16);
    let back = compute::<ComplexDomain>("asin(sin(30+i))", AngleUnit::Deg).unwrap();
    let Number::Complex(z) = back else {
        panic!("{back}")
    };
    assert!((z.real().to_f64() - 30.0).abs() < 1e-13);
    assert!((z.imaginary().to_f64() - 1.0).abs() < 1e-13);
}

#[test]
fn errors() {
    for input in [
        "(1+i)!",
        "i nPr 2",
        "5 nCr i",
        "int(1+i)",
        "round(1+i)",
        "min(1,i)",
        "max(i,1)",
        // Singular, like the logarithm of 0.
        "atan(i)",
        "atan(-i)",
        "ln(0)",
        "nthroot(0,i)",
        "0^i",
    ] {
        assert_eq!(complex(input), Err(CalcError::DomainError), "{input}");
    }
    for input in ["i/0", "0^(i-1)", "1/(i-i)"] {
        assert_eq!(complex(input), Err(CalcError::DivideByZero), "{input}");
    }
    for input in ["exp(800+i)", "sin(800i)", "ln(-1E400)"] {
        let value = complex(input).unwrap();
        assert_eq!(value, Number::Float(f64::INFINITY), "{input}");
    }
}

/// Real results do not depend on the domain.
#[test]
fn real_calculations_are_those_of_the_exact_domain() {
    for input in [
        "1/3+1/6",
        "2^0.5",
        "2^π",
        "(-2)^3",
        "(-8)^2.0",
        "e^2",
        "e^-1.5",
        "0^0",
        "0^-1",
        "1/0",
        "sqrt(2)*ln(5)",
        "ln(0)",
        "log(1000)",
        "asin(1)+acos(-1)+atan(2)",
        "tan(π/2)",
        "sin(1E10)",
        "nthroot(3,-27)",
        "nthroot(5,-2)",
        "nthroot(0,2)",
        "nthroot(-2,0)",
        "(-3)!",
        "2.5!",
        "10nCr3",
        "min(π,22/7)+max(1,2)",
        "round(-2.5)+int(-0.5)",
        "abs(1-√2)",
        "1E308*10",
        "exp(1000)",
        "1000!",
    ] {
        for angle in [AngleUnit::Deg, AngleUnit::Rad] {
            let expected = compute::<ExactDomain>(input, angle);
            assert_eq!(compute::<ComplexDomain>(input, angle), expected, "{input}");
        }
    }
}

#[test]
fn the_other_domains_stay_real() {
    let exact = |input| compute::<ExactDomain>(input, AngleUnit::Rad);
    for input in ["sqrt(-4)", "(-8)^(1/3)", "nthroot(4,-4)"] {
        assert!(exact(input).unwrap().to_f64().is_nan(), "{input}");
    }
    for input in ["ln(-1)", "asin(2)"] {
        assert_eq!(exact(input), Err(CalcError::DomainError), "{input}");
    }
    // `i` is a variable there.
    let five = |name: &str| (name == "i").then(|| Number::Exact(5.into()));
    let value = evaluate::<ExactDomain>("2i+1", Settings::default(), &five);
    assert_eq!(value, Ok(Number::Exact(11.into())));
    let tree = parse::<FloatDomain>("2i+1", DEFAULT_MAX_DEPTH).unwrap();
    assert_eq!(
        tree.eval::<FloatDomain>(AngleUnit::Rad, &|_| Some(5.0)),
        Ok(11.0)
    );
    // A complex number from elsewhere is refused, even where floats ignore a NaN.
    let unit = |_: &str| ComplexDomain::imaginary_unit();
    for input in [
        "z+1", "-z", "z^0", "min(z,1)", "sin(z)", "abs(z)", "z%", "z!",
    ] {
        let value = evaluate::<ExactDomain>(input, Settings::default(), &unit);
        assert_eq!(value, Err(CalcError::NonReal), "{input}");
    }
    for (input, expected) in [("conj(-3)", -3.0), ("imag(-3)", 0.0), ("arg(-3)", 180.0)] {
        let tree = parse::<FloatDomain>(input, DEFAULT_MAX_DEPTH).unwrap();
        assert_eq!(
            tree.eval::<FloatDomain>(AngleUnit::Deg, &|_| None),
            Ok(expected)
        );
    }
}

#[test]
fn written_form_reads_back_as_the_same_value() {
    for (input, text) in [
        ("-i", "-i"),
        ("1-i", "1-i"),
        ("3i/4-1/2", "-1/2+3i/4"),
        ("π+πi/6", "π+πi/6"),
        ("(1+√5)/2*i", "(1+√5)i/2"),
        ("(1-√5)i-√2", "-√2+(1-√5)i"),
        ("0.5+e*i", "1/2+2.718281828459045i"),
        // A point or an exponent tells a float from an exact number.
        ("ln(e)+i", "1.0+i"),
        (
            "exp(1)*1E300*(1-i)",
            "2.718281828459045e300-2.718281828459045e300i",
        ),
        ("exp(-20)*i", "2.061153622438558e-9i"),
    ] {
        let value = complex(input).unwrap();
        assert_eq!(value.to_string(), text, "{input}");
        assert_eq!(text.parse(), Ok(value), "{input}");
    }
    assert_eq!("2/3".parse(), Ok(complex("2/3").unwrap()));
    assert!("3+4j".parse::<Number>().is_err());
}

/// The parts are bounded like real numbers, so no exponent takes long.
#[test]
fn size_is_bounded() {
    for input in [
        "(1/3+i/7)^999999999999",
        "(3/5+4i/5)^999999999999",
        "(√2+√3*i)^-99999999",
        "(9^3000+i)^3000",
    ] {
        assert!(complex(input).is_ok(), "{input}");
    }
}
