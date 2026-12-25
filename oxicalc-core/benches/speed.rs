//! Times of the two domains: `cargo bench -p oxicalc-core`. The first group is what
//! drawing graphs and solving depend on, the second what Enter waits for, and the
//! third the slowest input lines found within the size and length limits.

use std::hint::black_box;
use std::time::{Duration, Instant};

use oxicalc_core::{
    AngleUnit, DEFAULT_MAX_DEPTH, ExactDomain, FloatDomain, Settings, evaluate, parse,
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

    println!("One input line, as floats and exact");
    for line in ["1/3+5/7", "2+3*4", "sin(30)*2.5", "sqrt(2)*ln(5)"] {
        time(&format!("{line} (float)"), 20_000, || {
            let value = evaluate::<FloatDomain>(black_box(line), Settings::default(), &|_| None);
            let _ = black_box(value);
        });
        time(&format!("{line} (exact)"), 20_000, || {
            let value = evaluate::<ExactDomain>(black_box(line), Settings::default(), &|_| None);
            let _ = black_box(value);
        });
    }

    println!("The slowest lines of 1024 characters, exact");
    for (part, repeat) in [("9990nCr4990-", 85), ("999!+", 204), ("1/999!-1/998!+", 73)] {
        let line = format!("{}1", part.repeat(repeat));
        time(part, 1, || {
            let value = evaluate::<ExactDomain>(&line, Settings::default(), &|_| None);
            let _ = black_box(value);
        });
    }
}
