//! Pure regression math over `&[f64]` slices — the TI-84's STAT ▸ CALC
//! regression commands: `LinReg(ax+b)`, `QuadReg`, `ExpReg`, `LnReg` (the
//! DC-9 subset: "linear + a few regressions"). No UI, no store coupling:
//! the Stat-mode UI (task 6b) wires the fits on top.
//!
//! Outputs replicate TI-84 (research doc
//! `docs/superpowers/specs/2026-12-19-v0.3-ti84-research.md` §4):
//! least-squares closed forms (S5) with TI's transformation semantics
//! (S1 pp. 201–202).
//!
//! **Naming pin (research §4 ruling):** TI's own linear variants disagree —
//! `LinReg(ax+b)` gives a=slope, b=y-intercept (S1 p. 201) while
//! `LinReg(a+bx)` swaps them (S1 p. 202). OxiCalc pins **y = ax + b: [`LinReg::a`]
//! is the slope, [`LinReg::b`] the y-intercept**, matching TI's
//! `LinReg(ax+b)` (task-4 anchors `{(1,2),(2,4),(3,6)}` → a=2, b=0).
//! [`ExpReg`] and [`LnReg`] follow TI's pinned model forms (S1 p. 202):
//! ExpReg y = a·bˣ, LnReg y = a + b·ln(x) — note LnReg's `a` is the
//! intercept of the transformed fit, the reverse of LinReg's slope `a`.

// The math lands (task 4) before its consumers: the Stat-mode UI wires it
// in task 6b. `oxicalc-app` is a binary crate, so unused `pub` items trip
// `dead_code` under `-D warnings` until then. Remove this allowance in the
// task that wires the regressions into `main.rs` (reason recorded in
// D-028; D-015 precedent, same pattern as D-026/D-027 for `lists.rs`/`stats.rs`).
#![allow(dead_code)]

/// Linear least-squares fit `y = ax + b` — TI `LinReg(ax+b)` (S1 p. 201:
/// "fits the equation y=ax+b to the data using a least-squares fit. It
/// displays values for a (slope) and b (y-intercept); when DiagnosticOn is
/// set, it also displays values for r2 and r.").
///
/// Naming pin (research §4): `a` is the **slope**, `b` the **y-intercept**
/// (y = ax + b, TI's `ax+b` convention — OxiCalc resolves TI's own
/// ax+b/a+bx inconsistency in favor of the more common form).
#[derive(Debug, Clone, PartialEq)]
pub struct LinReg {
    /// Slope `a` of y = ax + b (TI: `a`, S1 p. 201).
    pub a: f64,
    /// y-intercept `b` of y = ax + b (TI: `b`, S1 p. 201).
    pub b: f64,
    /// Correlation coefficient `r` (DiagnosticOn; S1 p. 201). NaN when the
    /// y-variance is zero (undefined correlation, 0/0 — §3 R2 convention).
    pub r: f64,
    /// Coefficient of determination `r² = r·r` (S5; standard for the linear
    /// case, research §4). NaN exactly when `r` is NaN.
    pub r2: f64,
}

/// Quadratic least-squares fit `y = ax² + bx + c` — TI `QuadReg` (S1 p. 201:
/// "For three data points, the equation is a polynomial fit; for four or
/// more, it is a polynomial regression. At least three data points are
/// required."). Solved via the normal equations (research §4; S6 RE notes
/// show the ROM building the same system). TI reports `R²` only for
/// QuadReg (S1 p. 196) — hence no `r` field.
#[derive(Debug, Clone, PartialEq)]
pub struct QuadReg {
    /// x² coefficient (TI: `a`).
    pub a: f64,
    /// x coefficient (TI: `b`).
    pub b: f64,
    /// Constant term (TI: `c`).
    pub c: f64,
    /// Coefficient of determination R² = 1 − SSres/SStot (standard
    /// definition; TI displays `R²` for QuadReg, S1 p. 196). NaN when the
    /// y-variance is zero (0/0 — §3 R2 convention).
    pub r2: f64,
}

/// Exponential least-squares fit `y = a·bˣ` — TI `ExpReg` (S1 p. 202:
/// "fits the model equation y=abˣ to the data using a least-squares fit
/// and transformed values x and ln(y)"). Linearized per research §4:
/// ln(y) = ln(a) + x·ln(b), least-squares on (x, ln y), then
/// a = e^intercept, b = e^slope. `r`/`r²` are the transformed fit's
/// correlation/determination (TI reports r and r² for ExpReg, S1 p. 196).
#[derive(Debug, Clone, PartialEq)]
pub struct ExpReg {
    /// Multiplicative constant `a` of y = a·bˣ (TI: `a`, S1 p. 202).
    pub a: f64,
    /// Base `b` of y = a·bˣ (TI: `b`, S1 p. 202).
    pub b: f64,
    /// Correlation `r` of the transformed (x, ln y) fit (S1 p. 196).
    pub r: f64,
    /// Determination `r² = r·r` of the transformed fit (S1 p. 196).
    pub r2: f64,
}

/// Natural-log least-squares fit `y = a + b·ln(x)` — TI `LnReg` (S1 p. 202:
/// "fits the model equation y=a+b ln(x) to the data using a least-squares
/// fit and transformed values ln(x) and y"). Least-squares on (ln x, y)
/// per research §4: `a` is the intercept and `b` the slope of the
/// transformed fit — the reverse of [`LinReg`]'s pinned a=slope, per TI's
/// own model form. `r`/`r²` are the transformed fit's correlation /
/// determination (TI reports r and r² for LnReg, S1 p. 196).
#[derive(Debug, Clone, PartialEq)]
pub struct LnReg {
    /// Intercept `a` of y = a + b·ln(x) (TI: `a`, S1 p. 202).
    pub a: f64,
    /// Slope `b` of y = a + b·ln(x) (TI: `b`, S1 p. 202).
    pub b: f64,
    /// Correlation `r` of the transformed (ln x, y) fit (S1 p. 196).
    pub r: f64,
    /// Determination `r² = r·r` of the transformed fit (S1 p. 196).
    pub r2: f64,
}

/// Why a regression fit failed.
#[derive(Debug)]
pub enum RegError {
    /// The x and y lists differ in length: they do not describe the same
    /// points.
    LengthMismatch,
    /// Fewer points than the fit requires: [`linreg`]/[`expreg`]/[`logreg`]
    /// need ≥ 2; [`quadreg`] needs ≥ 3 (S1 p. 201: "At least three data
    /// points are required").
    TooFewPoints,
    /// The fit is undefined on otherwise-valid input: every x identical
    /// (zero x-variance — the slope Sxy/Sxx and the normal equations
    /// divide by it, and the solution is not unique), or a log transform
    /// over a non-positive value (ln undefined for ≤ 0; research §4's
    /// transformed-value semantics).
    Degenerate,
}

impl std::fmt::Display for RegError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LengthMismatch => write!(f, "regression error: x and y lists differ in length"),
            Self::TooFewPoints => write!(f, "regression error: not enough points"),
            Self::Degenerate => write!(f, "regression error: degenerate data"),
        }
    }
}

impl std::error::Error for RegError {}

/// Shared input validation for every fit: matching lengths first, then
/// the per-fit minimum point count ([`linreg`]/[`expreg`]/[`logreg`]: 2;
/// [`quadreg`]: 3, S1 p. 201). Length wins when both are wrong, so the
/// error mapping is deterministic.
fn check_inputs(xs: &[f64], ys: &[f64], min_points: usize) -> Result<(), RegError> {
    if xs.len() != ys.len() {
        return Err(RegError::LengthMismatch);
    }
    if xs.len() < min_points {
        return Err(RegError::TooFewPoints);
    }
    Ok(())
}

/// Count the bitwise-distinct values in `xs` (sort a copy with the total
/// order, then dedup; the caller's slice is never mutated). Used for the
/// exact degeneracy guards: `f64::total_cmp` is a total order, so the
/// sort cannot panic even on NaN input; `dedup` compares with `==`, so
/// NaN values never collapse and propagate through the fits as NaN
/// (§3 R2 convention).
fn count_distinct(xs: &[f64]) -> usize {
    let mut sorted = xs.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted.dedup();
    sorted.len()
}

/// Shared least-squares core behind every fit: slope, intercept and
/// correlation of (xs, ys) — callers apply any transformation (ln y, ln
/// x) first. Degeneracy is checked exactly, on the data: fewer than two
/// distinct x values (Sxx = 0 — the slope Sxy/Sxx is undefined and the
/// solution is not unique) → `Err(RegError::Degenerate)`; testing the
/// computed Sxx would miss identical x whose mean is not representable
/// (0.1 thrice: rounding leaves sxx tiny positive noise while the true
/// variance is zero). The computed `sxx == 0.0` check stays as a second
/// guard for distinct x whose variance underflows to zero. Identical y
/// leaves Sxy = Syy = 0, so r falls out as IEEE 0/0 = NaN — OxiCalc's
/// undefined convention (§3 R2 precedent), no panic.
fn linfit(xs: &[f64], ys: &[f64]) -> Result<(f64, f64, f64, f64), RegError> {
    if count_distinct(xs) < 2 {
        return Err(RegError::Degenerate);
    }
    let n = xs.len() as f64;
    let xbar: f64 = xs.iter().sum::<f64>() / n;
    let ybar: f64 = ys.iter().sum::<f64>() / n;
    // Research §4 closed form (S5): two-pass sums of deviations from the
    // means (the one-pass Σx² identity risks cancellation, §3/S8).
    let sxx: f64 = xs.iter().map(|x| (x - xbar) * (x - xbar)).sum();
    let syy: f64 = ys.iter().map(|y| (y - ybar) * (y - ybar)).sum();
    let sxy: f64 = xs
        .iter()
        .zip(ys)
        .map(|(x, y)| (x - xbar) * (y - ybar))
        .sum();
    if sxx == 0.0 {
        return Err(RegError::Degenerate);
    }
    // The doc writes TI's a+bx letters `b = Sxy/Sxx`, `a = ȳ − b·x̄`
    // (slope = b there); under the pinned y=ax+b naming the slope is our
    // `a` and the intercept our `b` (module doc).
    let a = sxy / sxx;
    let b = ybar - a * xbar;
    let r = sxy / (sxx * syy).sqrt();
    Ok((a, b, r, r * r))
}

/// Least-squares linear fit `y = ax + b` (TI `LinReg(ax+b)`, S1 p. 201).
///
/// Closed form (research §4, S5): with Sxx = Σ(xᵢ−x̄)², Syy = Σ(yᵢ−ȳ)²,
/// Sxy = Σ(xᵢ−x̄)(yᵢ−ȳ), the slope is Sxy/Sxx and the intercept ȳ −
/// slope·x̄ (the research doc writes TI's a+bx letters `b = Sxy/Sxx`,
/// `a = ȳ − b·x̄`; under OxiCalc's pinned y=ax+b naming the slope is our
/// `a` — see the module doc). `r = Sxy/√(Sxx·Syy)`, `R² = r²` (S5;
/// standard).
///
/// Requires `xs.len() == ys.len()` and ≥ 2 points. All-identical x →
/// [`RegError::Degenerate`] (zero x-variance). Identical y leaves the fit
/// exact (a = 0, b = ȳ) but `r` undefined: Sxy = Syy = 0, so 0/0 yields
/// NaN — OxiCalc's undefined convention (§3 R2 precedent). NaN inputs
/// propagate as NaN. Never panics.
pub fn linreg(xs: &[f64], ys: &[f64]) -> Result<LinReg, RegError> {
    check_inputs(xs, ys, 2)?;
    let (a, b, r, r2) = linfit(xs, ys)?;
    Ok(LinReg { a, b, r, r2 })
}

/// Quadratic least-squares fit `y = ax² + bx + c` (TI `QuadReg`, S1 p. 201:
/// polynomial *fit* for three points, polynomial *regression* for four or
/// more; "At least three data points are required").
///
/// Solved via the normal equations (research §4; S6 RE notes): the 3×3
/// system in the power sums Σxᵏ, Σxᵏy. Fewer than three *distinct* x
/// values make the system singular → [`RegError::Degenerate`] (no unique
/// least-squares solution). `R² = 1 − SSres/SStot` (standard definition;
/// TI displays R² for QuadReg, S1 p. 196); zero y-variance yields a
/// non-finite R² via IEEE division (display gate D-017/I1 handles it
/// downstream). NaN inputs propagate as NaN. Never panics.
pub fn quadreg(xs: &[f64], ys: &[f64]) -> Result<QuadReg, RegError> {
    check_inputs(xs, ys, 3)?;
    // Singularity guard (exact, data-level): the normal equations are
    // singular exactly when fewer than three distinct x values exist —
    // the design matrix [x² x 1] then has rank < 3, while a quadratic is
    // determined by three distinct nodes (Vandermonde). A pivot test on
    // the computed system would miss mathematically singular data: the
    // elimination divides by inexact factors, so an exact zero pivot
    // survives as ~1e-16 rounding noise (e.g. {1,1,2,2}).
    if count_distinct(xs) < 3 {
        return Err(RegError::Degenerate);
    }
    // Normal equations (research §4; S6 RE notes show the ROM building the
    // same system): the 3×3 system in the power sums
    //     [Σx⁴ Σx³ Σx²] [a]   [Σx²y]
    //     [Σx³ Σx² Σx ] [b] = [Σxy ]
    //     [Σx² Σx  n  ] [c]   [Σy  ]
    // for y = ax² + bx + c.
    let n = xs.len() as f64;
    let s1: f64 = xs.iter().sum();
    let s2: f64 = xs.iter().map(|x| x * x).sum();
    let s3: f64 = xs.iter().map(|x| x * x * x).sum();
    let s4: f64 = xs.iter().map(|x| x * x * x * x).sum();
    let t0: f64 = ys.iter().sum();
    let t1: f64 = xs.iter().zip(ys).map(|(x, y)| x * y).sum();
    let t2: f64 = xs.iter().zip(ys).map(|(x, y)| x * x * y).sum();
    let [a, b, c] = solve3([[s4, s3, s2], [s3, s2, s1], [s2, s1, n]], [t2, t1, t0])
        .ok_or(RegError::Degenerate)?;
    // R² = 1 − SSres/SStot (standard definition; TI displays R² for
    // QuadReg, S1 p. 196). Zero y-variance divides by zero → non-finite
    // R² (the display gate D-017/I1 handles non-finite results
    // downstream).
    let ybar = t0 / n;
    let ss_tot: f64 = ys.iter().map(|y| (y - ybar) * (y - ybar)).sum();
    let ss_res: f64 = xs
        .iter()
        .zip(ys)
        .map(|(x, y)| {
            let d = y - (a * x * x + b * x + c);
            d * d
        })
        .sum();
    Ok(QuadReg {
        a,
        b,
        c,
        r2: 1.0 - ss_res / ss_tot,
    })
}

/// Solve a 3×3 linear system by Gaussian elimination with partial
/// pivoting. `None` when singular — a zero pivot column means the normal
/// equations have no unique solution (e.g. fewer than three distinct x
/// values, research §4 QuadReg semantics).
fn solve3(m: [[f64; 3]; 3], rhs: [f64; 3]) -> Option<[f64; 3]> {
    // Augmented matrix.
    let mut a = [
        [m[0][0], m[0][1], m[0][2], rhs[0]],
        [m[1][0], m[1][1], m[1][2], rhs[1]],
        [m[2][0], m[2][1], m[2][2], rhs[2]],
    ];
    for col in 0..3 {
        // Partial pivot: the row with the largest |entry| in this column.
        let mut piv = col;
        for row in (col + 1)..3 {
            if a[row][col].abs() > a[piv][col].abs() {
                piv = row;
            }
        }
        if a[piv][col] == 0.0 {
            return None; // Singular: no unique solution.
        }
        a.swap(col, piv);
        for row in (col + 1)..3 {
            let f = a[row][col] / a[col][col];
            for j in col..4 {
                a[row][j] -= f * a[col][j];
            }
        }
    }
    // Back substitution.
    let mut x = [0.0; 3];
    for i in (0..3).rev() {
        let mut s = a[i][3];
        for j in (i + 1)..3 {
            s -= a[i][j] * x[j];
        }
        x[i] = s / a[i][i];
    }
    Some(x)
}

/// Exponential least-squares fit `y = a·bˣ` (TI `ExpReg`, S1 p. 202).
///
/// Linearized per research §4: ln(y) = ln(a) + x·ln(b), least-squares on
/// (x, ln y) — reusing [`linreg`]'s closed form — then a = e^intercept,
/// b = e^slope. `r`/`r²` are the transformed fit's (S1 p. 196).
///
/// Requires matching lengths and ≥ 2 points. Any y ≤ 0 →
/// [`RegError::Degenerate`] (ln undefined; guarded before the transform,
/// research §4). All-identical x → Degenerate (via the shared fit). NaN
/// inputs propagate as NaN. Never panics.
pub fn expreg(xs: &[f64], ys: &[f64]) -> Result<ExpReg, RegError> {
    check_inputs(xs, ys, 2)?;
    // Domain guard before the transform: the fit takes ln(y), undefined
    // for y ≤ 0 (research §4; S1 p. 202 transformed values). NaN inputs
    // pass the guard and propagate as NaN.
    if ys.iter().any(|y| *y <= 0.0) {
        return Err(RegError::Degenerate);
    }
    // Linearize (research §4): ln(y) = ln(a) + x·ln(b) — least-squares on
    // (x, ln y) via the shared core, then undo the transform:
    // a = e^intercept, b = e^slope. `r`/`r²` are the transformed fit's
    // (TI reports them for ExpReg, S1 p. 196).
    let log_ys: Vec<f64> = ys.iter().map(|y| y.ln()).collect();
    let (slope, intercept, r, r2) = linfit(xs, &log_ys)?;
    Ok(ExpReg {
        a: intercept.exp(),
        b: slope.exp(),
        r,
        r2,
    })
}

/// Natural-log least-squares fit `y = a + b·ln(x)` (TI `LnReg`, S1 p. 202).
///
/// Least-squares on (ln x, y) per research §4 — reusing [`linreg`]'s
/// closed form — with `a` the intercept and `b` the slope of the
/// transformed fit (TI's own model form; the reverse of [`LinReg`]'s
/// pinned a=slope). `r`/`r²` are the transformed fit's (S1 p. 196).
///
/// Requires matching lengths and ≥ 2 points. Any x ≤ 0 →
/// [`RegError::Degenerate`] (ln undefined; guarded before the transform,
/// research §4). All-identical x → Degenerate (via the shared fit). NaN
/// inputs propagate as NaN. Never panics.
pub fn logreg(xs: &[f64], ys: &[f64]) -> Result<LnReg, RegError> {
    check_inputs(xs, ys, 2)?;
    // Domain guard before the transform: the fit takes ln(x), undefined
    // for x ≤ 0 (research §4; S1 p. 202 transformed values). NaN inputs
    // pass the guard and propagate as NaN.
    if xs.iter().any(|x| *x <= 0.0) {
        return Err(RegError::Degenerate);
    }
    // Least-squares on (ln x, y) (research §4) via the shared core; TI's
    // model form y = a + b·ln(x) makes `a` the intercept and `b` the
    // slope — the reverse of LinReg's pinned letters (module doc).
    // `r`/`r²` are the transformed fit's (S1 p. 196).
    let log_xs: Vec<f64> = xs.iter().map(|x| x.ln()).collect();
    let (slope, intercept, r, r2) = linfit(&log_xs, ys)?;
    Ok(LnReg {
        a: intercept,
        b: slope,
        r,
        r2,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Absolute tolerance for regression values (task-4 constraint and
    /// research §4 precision note: exact-fit ExpReg/LnReg rows are only
    /// ~1e-15 exact in f64 — ln values are not bit-exact — and the
    /// normal-equation solve carries ~1e-14 coefficient wobble, so those
    /// rows use 1e-9). Integer LinReg anchors are provably exact (small
    /// IEEE integers, exact divisions, perfect-square roots: √16 = 4) and
    /// are compared exactly — the golden convention of
    /// `oxicalc-core/tests/golden.rs` (comparison policy per row, DC-10).
    const TOL: f64 = 1e-9;

    #[test]
    fn golden_linreg_through_origin() {
        // Anchor + citation: research §4 task-4 anchors `{(1,2),(2,4),(3,6)}`
        // → a=2, b=0, r=1, r²=1 (y=2x; task-4-brief). Provably exact in
        // f64: x̄=2, ȳ=4, Sxx=2, Sxy=4, Syy=8 → slope 4/2=2, intercept
        // 4−2·2=0, r=4/√16=4/4=1 (perfect square). Exact equality.
        let fit = linreg(&[1.0, 2.0, 3.0], &[2.0, 4.0, 6.0]).expect("valid input");
        assert_eq!(fit.a, 2.0);
        assert_eq!(fit.b, 0.0);
        assert_eq!(fit.r, 1.0);
        assert_eq!(fit.r2, 1.0);
    }

    #[test]
    fn golden_linreg_intercept() {
        // Anchor + citation: research §4 task-4 anchors `{(1,3),(2,5),(3,7)}`
        // → a=2, b=1, r=1 (y=2x+1; task-4-brief). Provably exact: x̄=2,
        // ȳ=5, Sxx=2, Sxy=4, Syy=8 → slope 2, intercept 5−4=1, r=4/√16=1.
        let fit = linreg(&[1.0, 2.0, 3.0], &[3.0, 5.0, 7.0]).expect("valid input");
        assert_eq!(fit.a, 2.0);
        assert_eq!(fit.b, 1.0);
        assert_eq!(fit.r, 1.0);
        assert_eq!(fit.r2, 1.0);
    }

    #[test]
    fn golden_linreg_worked_example() {
        // Dataset + citation: research §4 worked example (S6 ROM
        // cross-check — the division at 6804 is 80/10 and the stores at
        // 6978 are 8, −4; values reproduced in S8): L1={1,2,3,4,5},
        // L2={6,11,18,27,38} → LinReg(ax+b): a=8.0 (slope), b=−4.0
        // (intercept), r=0.9892387336589958, r²=0.9785932721712537. The
        // data lie on y=x²+2x+3, so the linear fit is approximate — r<1
        // by construction. a/b provably exact (x̄=3, ȳ=20, Sxx=10, Sxy=80
        // → 80/10=8; 20−8·3=−4); r/r² derive from √6540, whose last bit
        // is libm-defined, so they use TOL (the cited f64 bits match in
        // verification, but the policy is per-row evidence-based).
        let xs = [1.0, 2.0, 3.0, 4.0, 5.0];
        let ys = [6.0, 11.0, 18.0, 27.0, 38.0];
        let fit = linreg(&xs, &ys).expect("valid input");
        assert_eq!(fit.a, 8.0);
        assert_eq!(fit.b, -4.0);
        assert!((fit.r - 0.9892387336589958).abs() < TOL);
        assert!((fit.r2 - 0.9785932721712537).abs() < TOL);
    }

    #[test]
    fn golden_quadreg_exact_fit() {
        // Dataset + citation: research §4 exact-fit goldens (S8): QuadReg
        // on the §4 worked-example data → (a,b,c)=(1,2,3), R²=1 (exact
        // fit — the data lie on y=x²+2x+3). TOL, not exact equality: the
        // real-arithmetic fit is exact but the f64 normal-equation solve
        // carries ~1e-14 coefficient wobble (verified in the reference
        // reproduction), and R² rounds to 1 — 1e-9 covers both (§4
        // precision-note policy).
        let xs = [1.0, 2.0, 3.0, 4.0, 5.0];
        let ys = [6.0, 11.0, 18.0, 27.0, 38.0];
        let fit = quadreg(&xs, &ys).expect("valid input");
        assert!((fit.a - 1.0).abs() < TOL);
        assert!((fit.b - 2.0).abs() < TOL);
        assert!((fit.c - 3.0).abs() < TOL);
        assert!((fit.r2 - 1.0).abs() < TOL);
    }

    #[test]
    fn golden_expreg_exact_fit() {
        // Dataset + citation: research §4 exact-fit goldens (S8): ExpReg
        // with x={1,2,3,4}, y={6,18,54,162}=2·3ˣ → a≈2, b≈3 via the
        // ln-transform ("exact only to ~1e-15 in f64 — ln values are not
        // bit-exact"). The data fit y=2·3ˣ exactly in real arithmetic, so
        // the transformed correlation is r=r²=1 (derived row: exact fit ⇒
        // r=1; same 1e-9 policy, §4 precision note).
        let xs = [1.0, 2.0, 3.0, 4.0];
        let ys = [6.0, 18.0, 54.0, 162.0];
        let fit = expreg(&xs, &ys).expect("valid input");
        assert!((fit.a - 2.0).abs() < TOL);
        assert!((fit.b - 3.0).abs() < TOL);
        assert!((fit.r - 1.0).abs() < TOL);
        assert!((fit.r2 - 1.0).abs() < TOL);
    }

    #[test]
    fn golden_logreg_exact_fit() {
        // Dataset + citation: research §4 exact-fit goldens (S8): LnReg
        // with x={1,e,e²}, y={1,3,5} → y=1+2·ln(x), i.e. a≈1 (intercept),
        // b≈2 (slope of the (ln x, y) fit). f64 note: with E =
        // std::f64::consts::E, ln(E) and ln(E²) round to exactly 1.0 and
        // 2.0 in the reference reproduction (so that fit is exact there);
        // the §4 precision note still pins 1e-9 for exact-fit LnReg rows
        // because ln is libm-defined at the last bit.
        let e = std::f64::consts::E;
        let fit = logreg(&[1.0, e, e * e], &[1.0, 3.0, 5.0]).expect("valid input");
        assert!((fit.a - 1.0).abs() < TOL);
        assert!((fit.b - 2.0).abs() < TOL);
        assert!((fit.r - 1.0).abs() < TOL);
        assert!((fit.r2 - 1.0).abs() < TOL);
    }

    #[test]
    fn length_mismatch_and_too_few() {
        // Review focus #2 (plan): mismatched list lengths and short data
        // must error, never index-out-of-bounds panic. Minimums:
        // linreg/expreg/logreg ≥ 2 (brief); quadreg ≥ 3 (S1 p. 201:
        // "At least three data points are required"). Length is checked
        // before count: equal-length empties are TooFewPoints.
        assert!(matches!(
            linreg(&[1.0], &[1.0, 2.0]),
            Err(RegError::LengthMismatch)
        ));
        assert!(matches!(
            linreg(&[1.0, 2.0], &[1.0]),
            Err(RegError::LengthMismatch)
        ));
        assert!(matches!(
            linreg(&[], &[1.0, 2.0]),
            Err(RegError::LengthMismatch)
        ));
        assert!(matches!(linreg(&[], &[]), Err(RegError::TooFewPoints)));
        assert!(matches!(
            linreg(&[1.0], &[2.0]),
            Err(RegError::TooFewPoints)
        ));

        assert!(matches!(
            quadreg(&[1.0, 2.0], &[1.0, 2.0]),
            Err(RegError::TooFewPoints)
        ));
        assert!(matches!(quadreg(&[], &[]), Err(RegError::TooFewPoints)));
        assert!(matches!(
            quadreg(&[1.0], &[1.0, 2.0, 3.0]),
            Err(RegError::LengthMismatch)
        ));

        assert!(matches!(
            expreg(&[1.0], &[2.0]),
            Err(RegError::TooFewPoints)
        ));
        assert!(matches!(
            expreg(&[1.0, 2.0], &[1.0]),
            Err(RegError::LengthMismatch)
        ));
        assert!(matches!(
            logreg(&[1.0], &[2.0]),
            Err(RegError::TooFewPoints)
        ));
        assert!(matches!(
            logreg(&[1.0], &[2.0, 3.0]),
            Err(RegError::LengthMismatch)
        ));
    }

    #[test]
    fn degenerate_and_domain_guards() {
        // RegError::Degenerate covers the undefined-fit cases (documented
        // on the enum): (a) every x identical — zero x-variance, the slope
        // Sxy/Sxx and the normal equations divide by it, and the solution
        // is not unique; (b) log transform over non-positive values — ln
        // undefined there (research §4 transformed-value semantics), so
        // the guards fire before the transform. No panics anywhere.
        assert!(matches!(
            linreg(&[2.0, 2.0, 2.0], &[1.0, 2.0, 3.0]),
            Err(RegError::Degenerate)
        ));
        // quadreg with only two distinct x values: singular normal equations.
        assert!(matches!(
            quadreg(&[1.0, 1.0, 2.0, 2.0], &[1.0, 2.0, 3.0, 4.0]),
            Err(RegError::Degenerate)
        ));
        assert!(matches!(
            expreg(&[1.0, 1.0], &[2.0, 3.0]),
            Err(RegError::Degenerate)
        ));
        assert!(matches!(
            logreg(&[1.0, 1.0], &[2.0, 3.0]),
            Err(RegError::Degenerate)
        ));
        // Domain guards: ln(y) for y ≤ 0 in expreg, ln(x) for x ≤ 0 in
        // logreg (zero and negative both rejected).
        assert!(matches!(
            expreg(&[1.0, 2.0], &[1.0, 0.0]),
            Err(RegError::Degenerate)
        ));
        assert!(matches!(
            expreg(&[1.0, 2.0], &[1.0, -2.0]),
            Err(RegError::Degenerate)
        ));
        assert!(matches!(
            logreg(&[0.0, 1.0], &[1.0, 2.0]),
            Err(RegError::Degenerate)
        ));
        assert!(matches!(
            logreg(&[-1.0, 1.0], &[1.0, 2.0]),
            Err(RegError::Degenerate)
        ));
    }

    #[test]
    fn constant_y_leaves_fit_exact_and_r_nan() {
        // Identical y: the fit is the exact horizontal line (a=0, b=ȳ —
        // provably exact for representable ȳ), but r = Sxy/√(Sxx·Syy) =
        // 0/0 is undefined — IEEE NaN, OxiCalc's undefined convention
        // (§3 R2 precedent: NaN for the undefined singleton Sx; TI
        // guidebook p. 200 freqlist "values are not displayed"). No panic
        // and no error: the coefficients themselves are defined.
        let fit = linreg(&[1.0, 2.0, 3.0], &[4.0, 4.0, 4.0]).expect("valid input");
        assert_eq!(fit.a, 0.0);
        assert_eq!(fit.b, 4.0);
        assert!(fit.r.is_nan(), "r is undefined (0/0) for identical y");
        assert!(fit.r2.is_nan(), "r2 = r·r is NaN with r");
    }
}
