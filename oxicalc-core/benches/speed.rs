//! Times of the domains: `cargo bench -p oxicalc-core`. The first group is what
//! drawing graphs and solving depend on, the second what Enter waits for, and the
//! third the slowest input lines found within the size and length limits. Complex numbers
//! have both kinds of line at the end.

use std::hint::black_box;
use std::time::{Duration, Instant};

use oxicalc_core::{
    AngleUnit, ComplexDomain, DEFAULT_MAX_DEPTH, Domain, ExactDomain, FloatDomain, MAX_ROOT_BITS,
    Number, Settings, evaluate, parse,
};

/// The best of several runs, which is the one least disturbed by the system.
fn time(name: &str, repeat: u32, mut run: impl FnMut()) {
    let best = (0..15)
        .map(|_| {
            let start = Instant::now();
            (0..repeat).for_each(|_| run());
            start.elapsed()
        })
        .min()
        .unwrap_or(Duration::ZERO);
    println!("{:>12.3?}  {name}", best / repeat);
}

fn main() {
    println!("One value of a parsed function, as for graphs");
    for function in ["x^2-3x+1", "sin(x)/x+cos(2x)", "x^3/7-abs(x)*exp(-x)"] {
        let tree = parse::<FloatDomain>(function, DEFAULT_MAX_DEPTH).unwrap();
        time(function, 100_000, || {
            let value = tree.eval::<FloatDomain>(AngleUnit::Rad, &|_| Some(black_box(1.37)));
            let _ = black_box(value);
        });
    }

    println!("One input line, as floats, exact, and with complex results on");
    for line in [
        "1/3+5/7",
        "2+3*4",
        "sin(30)*2.5",
        "sqrt(2)*ln(5)",
        "(1+sqrt(5))/2",
        "1/(sqrt(2)+sqrt(3))",
    ] {
        time_line::<FloatDomain>(line, "float");
        time_line::<ExactDomain>(line, "exact");
        time_line::<ComplexDomain>(line, "complex");
    }

    println!("The slowest lines of 1024 characters, exact");
    // Variables can hold numbers at the limits, which a line has no room for.
    let coefficient = |n: i64| format!("({n}^{})", MAX_ROOT_BITS as u32 / n.ilog2() / 2);
    let large = |roots: [i64; 3], n: i64| {
        let [p, q, r] = roots;
        let (a, b) = (coefficient(n), coefficient(n + 2));
        exact(&format!(
            "({a}+({a}+1)sqrt({p})-({a}+2)sqrt({q})+({a}+3)sqrt({r}))/{b}"
        ))
    };
    let (a, b) = (large([2, 3, 6], 3), large([2, 3, 6], 7));
    let complex = [
        ("a", Number::complex(a.clone(), b.clone())),
        ("b", Number::complex(b.clone(), a.clone())),
        ("p", exact("7^3500+5^4000*i")),
        ("q", exact("(3^6000+2i)/7^3400")),
    ];
    let variables = [
        ("a", a),
        ("b", b),
        ("c", large([5, 7, 11], 9)),
        ("p", exact("9^1000*π")),
    ];
    for part in [
        "9990nCr4990-",
        "999!+",
        "1/999!-1/998!+",
        "sqrt(999!+1)+",
        "a+b-",
        "a*b+",
        "a/b+",
        "b/c+",
        "a*c+",
        "max(a,b)+",
        "int(p)+",
        "1/(√2+√3+√5+√7)+",
        "√999999999989*√999999999961+",
    ] {
        time_long_line::<ExactDomain>(part, &variables);
    }

    println!("Complex input lines");
    for line in [
        "(1+i)^2",
        "(1/3+5i/7)*(2-i)",
        "sqrt(3+4i)",
        "e^(i*pi/3)",
        "ln(2+3i)",
        "asin(2+3i)",
        "(1+i)^(2-i)",
    ] {
        time_line::<ComplexDomain>(line, "complex");
    }

    println!("The slowest complex lines of 1024 characters");
    for part in [
        "a*b+",
        "a/b+",
        "a^9+",
        "√a+",
        "abs(a)+",
        "arg(a)+",
        "p*q+",
        "p/q+",
        "1/q+",
        "√q+",
        "abs(q)+",
        "q^.5+",
        "i^999999999+",
        "(3+4i)^9999+",
        "(√2+i√3)^999+",
    ] {
        time_long_line::<ComplexDomain>(part, &complex);
    }
}

fn time_line<D: Domain>(line: &str, domain: &str) {
    time(&format!("{line} ({domain})"), 20_000, || {
        let value = evaluate::<D>(black_box(line), Settings::default(), &|_| None);
        let _ = black_box(value);
    });
}

/// `part` as often as a line has room for.
fn time_long_line<D: Domain<Value = Number>>(part: &str, variables: &[(&str, Number)]) {
    let line = format!("{}1", part.repeat(1023 / part.chars().count()));
    time(part, 1, || {
        let value = evaluate::<D>(&line, Settings::default(), &|name| {
            let variable = variables.iter().find(|(known, _)| *known == name);
            variable.map(|(_, value)| value.clone())
        });
        let _ = black_box(value);
    });
}

fn exact(input: &str) -> Number {
    let value = evaluate::<ComplexDomain>(input, Settings::default(), &|_| None).unwrap();
    assert!(!matches!(value, Number::Float(_)), "{input}");
    value
}
