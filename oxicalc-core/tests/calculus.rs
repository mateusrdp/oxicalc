//! Golden tests of derivatives and integrals: known values with their sources.
//!
//! - A&S: Abramowitz & Stegun, Handbook of Mathematical Functions, by table.
//! - DLMF: NIST Digital Library of Mathematical Functions, by equation.
//! - OEIS: On-Line Encyclopedia of Integer Sequences, decimal expansions.
//! - "rule" rows follow from the usual rules by hand.
//!
//! All decimals were also computed with mpmath 1.3 at 40 digits.

use std::f64::consts::PI;

use oxicalc_core::{
    AngleUnit, CalcError, ComplexDomain, DEFAULT_MAX_DEPTH, Domain, Effort, ExactDomain,
    FloatDomain, Number, Scope, Settings, evaluate, parse,
};

fn settings(angle: AngleUnit) -> Settings {
    Settings {
        angle,
        ..Settings::default()
    }
}

fn exact(input: &str, angle: AngleUnit) -> Result<Number, CalcError> {
    evaluate::<ExactDomain>(input, settings(angle), &|_| None)
}

fn float(input: &str) -> Result<f64, CalcError> {
    evaluate::<FloatDomain>(input, Settings::default(), &|_| None)
}

#[track_caller]
fn assert_close(input: &str, value: f64, expected: f64) {
    let error = (value - expected).abs();
    let allowed = 1e-11 * expected.abs().max(1e-3);
    assert!(error <= allowed, "{input}: {value}, expected {expected}");
}

#[test]
fn derivatives_are_exact_where_the_function_is() {
    let degrees = AngleUnit::Deg;
    let radians = AngleUnit::Rad;
    for (input, angle, expected) in [
        ("deriv(x^3/3,x,2/3)", radians, "4/9"),
        ("deriv(x^3/3,x,2/3,2)", radians, "4/3"),
        ("deriv(x^3/3,x,2/3,1)", radians, "4/9"),
        ("deriv((x^2+1)/(x-2),x,3)", radians, "-4"),
        ("deriv((x^2+1)/(x-2),x,3,2)", radians, "10"),
        ("deriv(1/x,x,1/3,2)", radians, "54"),
        ("deriv(sqrt(x),x,2)", radians, "√2/4"),
        ("deriv(sqrt(x),x,2,2)", radians, "-√2/16"),
        ("deriv(x^(3/2),x,0)", radians, "0"),
        ("deriv(nthroot(3,x),x,8)", radians, "1/12"),
        ("deriv(sin(x),x,pi/3)", radians, "1/2"),
        ("deriv(cos(x),x,pi/3,2)", radians, "-1/2"),
        ("deriv(tan(x),x,pi/4)", radians, "2"),
        ("deriv(atan(x),x,1)", radians, "1/2"),
        ("deriv(asin(x),x,1/2)", radians, "2√3/3"),
        ("deriv(acos(x),x,1/2)", radians, "-2√3/3"),
        ("deriv(ln(x),x,5)", radians, "1/5"),
        ("deriv(ln(x),x,5,2)", radians, "-1/25"),
        ("deriv(exp(x),x,0,2)", radians, "1"),
        // Per degree, the slope is π/180 of that per radian.
        ("deriv(sin(x),x,60)", degrees, "π/360"),
        ("deriv(cos(x),x,30)", degrees, "-π/360"),
        ("deriv(x%,x,7)", radians, "1/100"),
        ("deriv(-x^2,x,3)", radians, "-6"),
        ("deriv(5,x,1)", radians, "0"),
        ("deriv(x^0,x,0)", radians, "0"),
        ("deriv(0^x,x,2)", radians, "0"),
        ("deriv(x^2,x,0,2)", radians, "2"),
        ("2deriv(a^2,a,3)+1", radians, "13"),
        ("deriv(x^2,x,3", radians, "6"),
    ] {
        let value = exact(input, angle).unwrap_or_else(|error| panic!("{input}: {error}"));
        assert_eq!(value.to_string(), expected, "{input}");
    }
}

#[test]
fn derivatives_of_transcendental_functions() {
    let ln2 = std::f64::consts::LN_2;
    for (input, expected) in [
        // rule: x^x·(ln x + 1), and x^x·((ln x + 1)² + 1/x)
        ("deriv(x^x,x,2)", 4.0 * (ln2 + 1.0)),
        ("deriv(x^x,x,1,2)", 2.0),
        // rule: 2^x·ln 2
        ("deriv(2^x,x,3)", 8.0 * ln2),
        ("deriv(2^x,x,3,2)", 8.0 * ln2 * ln2),
        // DLMF 4.7.4
        ("deriv(log(x),x,2)", 0.217_147_240_951_625_9),
        // rule: √[x]8 = 8^(1/x), whose slope is −8^(1/x)·ln 8/x²
        ("deriv(nthroot(x,8),x,3)", -2.0 * 3.0 * ln2 / 9.0),
        ("deriv(sin(x)^2,x,1,2)", 2.0 * 2.0_f64.cos()),
        // The standard normal density at 1 times −1. A&S table 26.1
        ("deriv(e^(-x^2/2)/sqrt(2pi),x,1)", -0.241_970_724_519_143_35),
    ] {
        assert_close(input, float(input).unwrap(), expected);
        let value = exact(input, AngleUnit::Rad).unwrap().to_f64();
        assert_close(input, value, expected);
    }
}

#[test]
fn there_is_no_slope_at_kinks_jumps_and_vertical_tangents() {
    for input in [
        "deriv(abs(x),x,0)",
        "deriv(abs(x^2-4),x,2)",
        "deriv(int(x),x,2)",
        "deriv(round(x),x,2.5)",
        "deriv(round(x),x,-0.5)",
        "deriv(round(x),x,2.5,2)",
        "deriv(round(x,2),x,2.675)",
        "deriv(round(x,-1),x,15)",
        "deriv(min(x,3),x,3)",
        "deriv(max(x^2,x),x,1)",
        "deriv(arg(x),x,0)",
        "deriv(sqrt(x),x,0)",
        "deriv(asin(x),x,1)",
        "deriv(nthroot(3,x),x,0)",
        "deriv(x^1.5,x,0,2)",
        "deriv(x!,x,3)",
        "deriv(5 nCr x,x,2)",
        "deriv(x nPr 2,x,5)",
        "deriv(round(2.5,x),x,1)",
    ] {
        let expected = Err(CalcError::NoDerivative);
        assert_eq!(exact(input, AngleUnit::Rad), expected, "{input}");
        assert_eq!(float(input), Err(CalcError::NoDerivative), "{input}");
    }
    // Elsewhere there is one, and a constant part never matters.
    for (input, expected) in [
        ("deriv(abs(x),x,-3)", -1.0),
        ("deriv(int(x),x,2.5)", 0.0),
        ("deriv(round(x),x,2)", 0.0),
        ("deriv(x+round(x),x,2,2)", 0.0),
        ("deriv(x^2+int(x),x,2.5,2)", 2.0),
        ("deriv(round(x,2),x,2.67)", 0.0),
        ("deriv(min(x,3),x,2)", 1.0),
        ("deriv(min(x,3),x,4)", 0.0),
        ("deriv(max(x^2,x),x,3,2)", 2.0),
        ("deriv(x*abs(0)+x*5!+x*int(2)+x*(5nCr2),x,1)", 132.0),
        ("deriv(conj(x)+real(x)+imag(x)+arg(x),x,1)", 2.0),
    ] {
        assert_eq!(float(input), Ok(expected), "{input}");
        let value = exact(input, AngleUnit::Rad).unwrap();
        assert_eq!(value.to_f64(), expected, "{input}");
    }
}

#[test]
fn a_function_without_a_value_says_so() {
    for (input, expected) in [
        ("deriv(1/x,x,0)", CalcError::DivideByZero),
        ("deriv(1-1/x,x,0)", CalcError::DivideByZero),
        ("deriv(ln(x),x,-1)", CalcError::DomainError),
        ("deriv(sqrt(x),x,-1)", CalcError::NonReal),
        ("deriv(x,x,sqrt(-1))", CalcError::NonReal),
        ("deriv(max(sqrt(x),1),x,-4)", CalcError::NonReal),
        ("deriv(sqrt(x)^0,x,-4)", CalcError::NonReal),
        ("integral(sqrt(x),x,0,sqrt(-1))", CalcError::NonReal),
        ("integral(ln(x),x,-1,2)", CalcError::DomainError),
        ("integral(x,x,0,1E300*1E300)", CalcError::DomainError),
    ] {
        assert_eq!(float(input), Err(expected), "{input}");
    }
    for input in [
        "integral(sqrt(x),x,-1,1)",
        "integral(max(sqrt(x),1),x,-2,-1)",
    ] {
        assert!(float(input).unwrap().is_nan(), "{input}");
    }
    assert_eq!(float("deriv(exp(x),x,1000)"), Ok(f64::INFINITY));
    assert_eq!(float("integral(exp(x),x,0,1000)"), Ok(f64::INFINITY));
}

#[test]
fn integrals_with_known_values() {
    for (input, expected) in [
        ("integral(x^2,x,0,1)", 1.0 / 3.0),
        ("integral(x^2,x,1,0)", -1.0 / 3.0),
        ("integral(sin(x),x,0,pi)", 2.0),
        // rule: ln x
        ("integral(1/x,x,1,2)", std::f64::consts::LN_2),
        // DLMF 7.2.1; erf(1) = 0.84270 07929 in A&S table 7.1
        (
            "2/sqrt(pi)*integral(e^(-t^2),t,0,1)",
            0.842_700_792_949_714_9,
        ),
        // A&S table 5.1: Si(1) = 0.94608 30704. The integrand has no value at 0.
        ("integral(sin(t)/t,t,0,1)", 0.946_083_070_367_183),
        ("integral(sin(t)/t,t,-1,1)", 2.0 * 0.946_083_070_367_183),
        // A&S table 17.1, m = 0.5: K = 1.85407 46773 and E = 1.35064 38810
        (
            "integral(1/sqrt(1-sin(t)^2/2),t,0,pi/2)",
            1.854_074_677_301_371_9,
        ),
        (
            "integral(sqrt(1-sin(t)^2/2),t,0,pi/2)",
            1.350_643_881_047_675_5,
        ),
        // DLMF 10.9.1; J0(1) = 0.76519 76866 in A&S table 9.1
        ("integral(cos(sin(t)),t,0,pi)/pi", 0.765_197_686_557_966_6),
        // A&S table 7.7: Fresnel's C(1) = 0.77989 34 and S(1) = 0.43825 91
        ("integral(cos(pi*t^2/2),t,0,1)", 0.779_893_400_376_822_8),
        ("integral(sin(pi*t^2/2),t,0,1)", 0.438_259_147_390_354_8),
        // OEIS A083648, "the sophomore's dream"
        ("integral(x^x,x,0,1)", 0.783_430_510_712_134_4),
        // DLMF 25.12.2: −π²/6
        ("integral(ln(1-x)/x,x,0,1)", -PI * PI / 6.0),
        // Kinks and jumps
        ("integral(abs(x-1/3),x,0,1)", 5.0 / 18.0),
        ("integral(int(x),x,0,10.3)", 48.0),
        // 12 periods and a bit: 1 − cos(1) of the last one is what is left
        ("integral(sin(100x),x,0,10)", (1.0 - 1000_f64.cos()) / 100.0),
        // A narrow peak: 2/ε·atan(1/ε)
        ("integral(1/(x^2+0.0001^2),x,-1,1)", 2e4 * 1e4_f64.atan()),
        // Of each other: a hemisphere, and the Gaussian integral
        (
            "integral(integral(sqrt(max(0,1-x^2-y^2)),x,-1,1),y,-1,1)",
            2.0 * PI / 3.0,
        ),
        ("integral(integral(e^(-x^2-y^2),x,-6,6),y,-6,6)", PI),
        // The inner limit is the outer variable, and x is hidden inside
        ("integral(integral(x,x,0,x),x,0,1)", 1.0 / 6.0),
        ("integral(deriv(t^3,t,x),x,0,2)", 8.0),
        ("integral(deriv(sin(t),t,x,2),x,0,pi)", -2.0),
    ] {
        let value = float(input).unwrap_or_else(|error| panic!("{input}: {error}"));
        assert_close(input, value, expected);
        let value = exact(input, AngleUnit::Rad).unwrap();
        assert_close(input, value.to_f64(), expected);
    }
}

#[test]
fn singular_ends_and_points_are_integrated() {
    for (input, expected) in [
        ("integral(1/sqrt(x),x,0,1)", 2.0),
        // DLMF 5.12.1: B(½, ½) = π
        ("integral(1/sqrt(x*(1-x)),x,0,1)", PI),
        ("integral(ln(x),x,0,1)", -1.0),
        ("integral(1/sqrt(abs(x)),x,-1,1)", 4.0),
        ("integral(ln(abs(x)),x,-1,1)", -2.0),
        ("integral(x^-0.9,x,0,1)", 10.0),
        ("integral(nthroot(3,x)^-2,x,-1,1)", 6.0),
    ] {
        let value = float(input).unwrap_or_else(|error| panic!("{input}: {error}"));
        assert_close(input, value, expected);
    }
}

#[test]
fn an_integral_of_zero_is_zero() {
    for input in [
        "integral(sin(x),x,0,2pi)",
        "integral(x^3,x,-2,2)",
        "integral(0,x,0,1)",
        "integral(1/x,x,3,3)",
    ] {
        assert_eq!(float(input), Ok(0.0), "{input}");
    }
}

#[test]
fn integrals_that_do_not_converge_are_refused() {
    for input in [
        "integral(1/x,x,0,1)",
        "integral(1/x,x,-1,1)",
        "integral(1/x,x,-1,2)",
        "integral(1/x^2,x,-1,1)",
        "integral(1/(x-1/3)^2,x,0,1)",
        "integral(tan(x),x,0,pi/2)",
        "integral(sin(1/x)/x,x,0,1)",
        "integral(integral(1/x,x,0,y),y,0,1)",
    ] {
        assert_eq!(float(input), Err(CalcError::NoConvergence), "{input}");
        assert_eq!(
            exact(input, AngleUnit::Rad),
            Err(CalcError::NoConvergence),
            "{input}"
        );
    }
}

#[test]
fn slopes_of_slopes_and_integrals_are_refused() {
    for input in [
        "deriv(deriv(t^3,t,x),x,1)",
        "deriv(integral(t,t,0,x),x,1)",
        "deriv(integral(t*x,t,0,1),x,1)",
        "deriv(deriv(t^3*x,t,2),x,1,2)",
    ] {
        let expected = Err(CalcError::NestedDerivative);
        assert_eq!(exact(input, AngleUnit::Rad), expected, "{input}");
    }
    // What does not depend on the variable is a number like any other.
    for (input, expected) in [
        ("deriv(x*deriv(t^3,t,2),x,1)", 12.0),
        ("deriv(x^2*deriv(x^3,x,2),x,1,2)", 24.0),
        ("deriv(x*integral(t^2,t,0,3),x,1)", 9.0),
    ] {
        let value = exact(input, AngleUnit::Rad).unwrap();
        assert_close(input, value.to_f64(), expected);
    }
}

#[test]
fn both_are_real_in_the_complex_domain() {
    let complex = |input| evaluate::<ComplexDomain>(input, Settings::default(), &|_| None);
    for input in [
        "deriv(sqrt(x),x,-1)",
        "deriv(i*x,x,1)",
        "deriv(i,x,1)",
        "deriv(x,x,i)",
        "integral(sqrt(x),x,0,i)",
        "integral(i*x,x,0,1)",
    ] {
        assert_eq!(complex(input), Err(CalcError::NonReal), "{input}");
    }
    // Only where they are taken may be calculated with complex numbers.
    assert_eq!(complex("deriv(x^2,x,abs(3+4i))").unwrap().to_string(), "10");
    let value = complex("i*integral(x,x,0,real(2+i))").unwrap();
    assert_eq!(value.to_string(), "2.0i");
    assert!(complex("deriv(i^2,i,1)").is_err(), "i is no variable there");
}

#[test]
fn variables_are_looked_up_from_the_inside_out() {
    let variables = |name: &str| match name {
        "x" => Some(Number::Exact(100.into())),
        "a" => Some(Number::Exact(3.into())),
        _ => None,
    };
    for (input, expected) in [
        ("deriv(a*x^2,x,x)", 600.0),
        ("deriv(x*t,t,1)", 100.0),
        ("integral(a,x,0,x)", 300.0),
        ("integral(x*t,t,0,2)", 200.0),
    ] {
        let value = evaluate::<ExactDomain>(input, Settings::default(), &variables);
        assert_close(input, value.unwrap().to_f64(), expected);
    }
    let value = evaluate::<ExactDomain>("integral(b*x,x,0,1)", Settings::default(), &variables);
    assert_eq!(value.unwrap_err().position(), Some(9));
}

fn time_limit_holds<D: Domain<Constant = C, Value = V>, C, V>(input: &str) {
    let effort = Effort::default();
    let scope = Scope {
        angle: AngleUnit::Rad,
        variables: &|_| None,
        effort: &effort,
    };
    let tree = parse::<D>(input, DEFAULT_MAX_DEPTH).unwrap();
    let result = tree.eval::<D>(&scope).err();
    assert_eq!(result, Some(CalcError::NoConvergence), "{input}");
    assert_eq!(effort.steps_left(), 0, "{input}");
}

/// Nested, they multiply the work: 21 values each at least.
#[test]
fn endless_work_is_cut_off() {
    let nested = format!("{}x{}", "integral(".repeat(50), ",x,0,1)".repeat(50));
    for input in [
        nested.as_str(),
        "integral(integral(integral(integral(sin(9x*y*z*t),x,0,9),y,0,9),z,0,9),t,0,9)",
    ] {
        time_limit_holds::<FloatDomain, _, _>(input);
        time_limit_holds::<ExactDomain, _, _>(input);
    }
}
