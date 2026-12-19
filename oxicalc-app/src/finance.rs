//! Pure finance math — the TVM solver and interest formulas behind the
//! TI-84's Finance solver (APPs ▸ Finance ▸ 1:Solver). No UI, no store
//! coupling: task 8 wires the Finance-mode UI on top of [`tvm_solve`] and
//! the interest functions.
//!
//! Model (research doc `docs/superpowers/specs/2026-12-19-v0.3-ti84-research.md`
//! §1, S1 pp. 387–388, 254): the equation of value
//! `0 = PV + PMT·a(i,N) + FV·(1+i)^(−N)` with the annuity factor
//! `a(i,N) = (1 − (1+i)^(−N))/i` (limit `N` as `i → 0`), END mode only
//! (`Gi = 1`; the struct carries no due/BEND flag, so research example
//! (k)'s BEGIN row is deliberately not covered). Sign convention (S1
//! p. 254): inflows positive, outflows negative.
//!
//! Units: [`Tvm::rate`] is the annual interest **percent** (TI's `I%`);
//! [`tvm_solve`] converts percent → decimal exactly once. The interest
//! functions take `r` as a **decimal** fraction.
//!
//! P/Y ↔ C/Y conversion (S1 p. 387): the periodic rate is
//! `i = (1 + (I%/100)/C/Y)^(C/Y/P/Y) − 1`; the I% solve inverts it with
//! `I% = 100·C/Y·((1+i)^(P/Y/C/Y) − 1)`.
//!
//! Return-value asymmetry (intentional, per the Task 7 brief and the
//! research §2 rulings): [`simple_interest`] returns the INTEREST
//! (`I = P·r·t`), while [`compound_interest`] and [`continuous_interest`]
//! return the ACCUMULATED amount (`A = P(1 + r/n)^(nt)`, `A = P·e^(rt)`).
//! The TVM path remains TI's compound-interest instrument (S1 p. 253).

// The math lands (task 7) before its consumers: the Finance-mode UI wires
// it in task 8. `oxicalc-app` is a binary crate, so unused `pub` items
// trip `dead_code` under `-D warnings` until then. Remove this allowance in
// the task that wires `finance` into `main.rs` (D-015 precedent; the
// reason — binary crate + module landing before its consumers — is
// recorded there and re-applied for lists/stats/regression/distributions
// in D-026..D-029; task 7's instance is D-030).
#![allow(dead_code)]

/// One TVM problem state: the five solver variables plus the payment and
/// compounding frequencies. Mirrors the TI-84 TVM Solver entry screen
/// (S1 pp. 253–254).
#[derive(Debug, Clone, PartialEq)]
pub struct Tvm {
    /// Number of payment periods (TI: `N`). Fractional values are
    /// accepted, as on the TI (research §1 example (e)).
    pub n: f64,
    /// Annual interest rate in **percent** (TI: `I%`; e.g. `7.0` for 7%).
    /// Must be ≥ 0.
    pub rate: f64,
    /// Present value (TI: `PV`) — inflow positive, outflow negative.
    pub pv: f64,
    /// Payment per period (TI: `PMT`) — inflow positive, outflow
    /// negative. END mode (payments at period end) throughout.
    pub pmt: f64,
    /// Future value (TI: `FV`) — inflow positive, outflow negative.
    pub fv: f64,
    /// Payments per year (TI: `P/Y`). Must be > 0.
    pub ppy: f64,
    /// Compounding periods per year (TI: `C/Y`). Must be > 0; may differ
    /// from `ppy` (research §1 examples (b), (h)).
    pub cpy: f64,
}

/// Which TVM variable [`tvm_solve`] solves for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SolveFor {
    /// Number of periods `N`.
    N,
    /// Annual interest rate `I%` (iterative: bisection on the equation
    /// of value; research §1 examples (b), (f)).
    Rate,
    /// Present value `PV`.
    Pv,
    /// Payment `PMT`.
    Pmt,
    /// Future value `FV`.
    Fv,
}

/// Why a finance computation failed.
#[derive(Debug)]
pub enum FinanceError {
    /// An input is outside the solver's domain (non-finite TVM field,
    /// `P/Y ≤ 0`, `C/Y ≤ 0`, or `I% < 0`). The payload is a static
    /// message naming the offending constraint.
    InvalidInput(&'static str),
    /// The I% solve could not bracket or converge the root within the
    /// iteration cap — the equation of value has no sign change (or the
    /// bisection stalled) over the searched range.
    NoConvergence,
}

impl std::fmt::Display for FinanceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "finance error: {msg}"),
            Self::NoConvergence => write!(f, "finance error: no convergence"),
        }
    }
}

impl std::error::Error for FinanceError {}

/// Solver inputs must be finite, `P/Y > 0`, `C/Y > 0`, `I% ≥ 0`. The
/// message payload is `&'static str`, so a field name cannot be
/// formatted in; each check carries its own static message instead.
fn validate(tvm: &Tvm) -> Result<(), FinanceError> {
    let fields = [tvm.n, tvm.rate, tvm.pv, tvm.pmt, tvm.fv, tvm.ppy, tvm.cpy];
    if !fields.into_iter().all(f64::is_finite) {
        return Err(FinanceError::InvalidInput("TVM inputs must be finite"));
    }
    if tvm.ppy <= 0.0 {
        return Err(FinanceError::InvalidInput("P/Y must be positive"));
    }
    if tvm.cpy <= 0.0 {
        return Err(FinanceError::InvalidInput("C/Y must be positive"));
    }
    if tvm.rate < 0.0 {
        return Err(FinanceError::InvalidInput("I% cannot be negative"));
    }
    Ok(())
}

/// Annual percent → periodic decimal rate (S1 p. 387):
/// `i = (1 + (I%/100)/C/Y)^(C/Y/P/Y) − 1`. Applied exactly once per
/// solve, in [`tvm_solve`].
fn periodic_rate(rate_percent: f64, cpy: f64, ppy: f64) -> f64 {
    (1.0 + (rate_percent / 100.0) / cpy).powf(cpy / ppy) - 1.0
}

/// Invert a periodic rate back to annual percent:
/// `I% = 100·C/Y·((1+i)^(P/Y/C/Y) − 1)`.
fn invert_rate(i: f64, ppy: f64, cpy: f64) -> f64 {
    100.0 * cpy * ((1.0 + i).powf(ppy / cpy) - 1.0)
}

/// Annuity factor `a(i,N) = (1 − (1+i)^(−N))/i`, with the `i → 0`
/// limit `N` (so `i = 0` never divides by zero).
fn annuity(i: f64, n: f64) -> f64 {
    if i == 0.0 {
        n
    } else {
        (1.0 - (1.0 + i).powf(-n)) / i
    }
}

/// Discount factor `(1+i)^(−N)`.
fn discount(i: f64, n: f64) -> f64 {
    (1.0 + i).powf(-n)
}

// Bisection constants for the I% solve. `I_TOL` is the periodic-rate
// bracket width; the inverted annual-percent error it implies is
// ≈ 100·P/Y·I_TOL relative ≈ 3e-12 for the cited anchors — far inside
// the tests' 1e-9 relative tolerance.
const I_TOL: f64 = 1e-12;
const RATE_MAX_ITER: usize = 200;
const RATE_HI_CAP: f64 = 1e12;

/// Solve for the annual I% by bisecting the equation of value
/// `f(i) = PV + PMT·a(i,N) + FV·(1+i)^(−N)` over the periodic rate `i`
/// (research §1 examples (b), (f)), then inverting to annual percent.
/// `f(0) = 0` yields rate 0 directly; otherwise the bracket expands
/// from `[0, 1]` by ×4 while `f` keeps its sign at `i = 0` (capped at
/// [`RATE_HI_CAP`]), and bisection runs at most [`RATE_MAX_ITER`]
/// iterations. Termination is guaranteed: both loops are bounded, and
/// `f` cannot be NaN for validated finite inputs with `i ≥ 0`.
fn solve_rate(tvm: &Tvm) -> Result<f64, FinanceError> {
    let f = |i: f64| tvm.pv + tvm.pmt * annuity(i, tvm.n) + tvm.fv * discount(i, tvm.n);
    let flo = f(0.0);
    if flo == 0.0 {
        return Ok(0.0);
    }
    let mut lo = 0.0;
    let mut hi = 1.0;
    let mut fhi = f(hi);
    while flo.signum() == fhi.signum() {
        hi *= 4.0;
        if hi > RATE_HI_CAP {
            return Err(FinanceError::NoConvergence);
        }
        fhi = f(hi);
    }
    for _ in 0..RATE_MAX_ITER {
        let mid = (lo + hi) / 2.0;
        let fmid = f(mid);
        if fmid == 0.0 || (hi - lo) < I_TOL {
            return Ok(invert_rate(mid, tvm.ppy, tvm.cpy));
        }
        if flo.signum() == fmid.signum() {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Err(FinanceError::NoConvergence)
}

/// `N`: i=0 branch `N = −(PV+FV)/PMT` (S1 p. 388); otherwise the
/// equation-of-value closed form
/// `N = ln[(PMT − FV·i)/(PV·i + PMT)] / ln(1+i)`.
fn solve_n(tvm: &Tvm, i: f64) -> f64 {
    if i == 0.0 {
        -(tvm.pv + tvm.fv) / tvm.pmt
    } else {
        ((tvm.pmt - tvm.fv * i) / (tvm.pv * i + tvm.pmt)).ln() / (1.0 + i).ln()
    }
}

/// `PV`: i=0 branch `PV = −(FV + PMT·N)` (S1 p. 388); otherwise
/// `PV = −(PMT·a(i,N) + FV·(1+i)^(−N))`.
fn solve_pv(tvm: &Tvm, i: f64) -> f64 {
    if i == 0.0 {
        -(tvm.fv + tvm.pmt * tvm.n)
    } else {
        -(tvm.pmt * annuity(i, tvm.n) + tvm.fv * discount(i, tvm.n))
    }
}

/// `PMT`: i=0 branch `PMT = −(PV+FV)/N` (S1 p. 388); otherwise
/// `PMT = i·(−PV − FV·(1+i)^(−N))/(1 − (1+i)^(−N))` (derived from the
/// equation of value with `Gi = 1`, S1 p. 387 / S8-verified form).
fn solve_pmt(tvm: &Tvm, i: f64) -> f64 {
    if i == 0.0 {
        -(tvm.pv + tvm.fv) / tvm.n
    } else {
        let d = discount(i, tvm.n);
        i * (-tvm.pv - tvm.fv * d) / (1.0 - d)
    }
}

/// `FV`: i=0 branch `FV = −(PV + PMT·N)` (S1 p. 388); otherwise
/// `FV = (−PV − PMT·a(i,N))·(1+i)^N`.
fn solve_fv(tvm: &Tvm, i: f64) -> f64 {
    if i == 0.0 {
        -(tvm.pv + tvm.pmt * tvm.n)
    } else {
        (-tvm.pv - tvm.pmt * annuity(i, tvm.n)) * (1.0 + i).powf(tvm.n)
    }
}

/// Solve the TVM equation of value for one variable.
///
/// `tvm.rate` is the annual percent and is converted to the periodic
/// decimal rate exactly once, here. Solving [`SolveFor::Rate`] bisects
/// the equation of value over the periodic rate and inverts back to
/// annual percent; every other solve uses a closed form, with the
/// `rate == 0.0` branches of S1 p. 388 (`N = −(PV+FV)/PMT`, etc.)
/// selected to avoid division by zero.
///
/// Never panics: non-finite fields and `P/Y ≤ 0` / `C/Y ≤ 0` / `I% < 0`
/// yield [`FinanceError::InvalidInput`]; a failed I% bracket/convergence
/// yields [`FinanceError::NoConvergence`].
pub fn tvm_solve(tvm: &Tvm, solve: SolveFor) -> Result<f64, FinanceError> {
    validate(tvm)?;
    let i = periodic_rate(tvm.rate, tvm.cpy, tvm.ppy);
    match solve {
        SolveFor::Rate => solve_rate(tvm),
        SolveFor::N => Ok(solve_n(tvm, i)),
        SolveFor::Pv => Ok(solve_pv(tvm, i)),
        SolveFor::Pmt => Ok(solve_pmt(tvm, i)),
        SolveFor::Fv => Ok(solve_fv(tvm, i)),
    }
}

/// Simple interest earned: `I = P·r·t` (research §2, S5 SimpleInterest).
/// `r` is a decimal fraction (e.g. `0.05` for 5%), `t` in years.
///
/// Returns the interest only — the accumulated amount is `p + r·p·t`
/// (research example: P=1000, r=5%, t=3 → I = 150, A = 1150).
pub fn simple_interest(p: f64, r: f64, t: f64) -> f64 {
    p * r * t
}

/// Compound interest accumulated amount: `A = P·(1 + r/n)^(n·t)`
/// (research §2, S5 CompoundInterest). `r` is a decimal fraction, `n`
/// the number of compounding periods per year, `t` in years.
///
/// Returns the accumulated amount (principal + interest), not the
/// interest alone.
pub fn compound_interest(p: f64, r: f64, n: f64, t: f64) -> f64 {
    p * (1.0 + r / n).powf(n * t)
}

/// Continuously-compounded interest accumulated amount: `A = P·e^(r·t)`
/// (research §2, S5 CompoundInterest limit section). `r` is a decimal
/// fraction, `t` in years.
///
/// Returns the accumulated amount (principal + interest), not the
/// interest alone.
pub fn continuous_interest(p: f64, r: f64, t: f64) -> f64 {
    p * (r * t).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tolerance policy (research §1 ruling, DC-10): golden rows pin f64
    // values from the research doc's worked examples, but not by exact
    // equality. The anchors span 10 .. 250 000, and the f64 ULP at
    // 250 000 is ≈ 5.5e-11, so a single absolute tolerance is unusable;
    // comparisons are RELATIVE (1e-9) via [`rel_close`]. Rows that are
    // provably exact in IEEE arithmetic (integer-valued results such as
    // −200.0 and 10.0, and `simple_interest(1000, 0.05, 3) = 150.0` as
    // `(p·r)·t`) use `assert_eq!` instead.
    const TOL: f64 = 1e-9;

    fn rel_close(got: f64, expected: f64) -> bool {
        (got - expected).abs() <= TOL * expected.abs().max(1.0)
    }

    fn tvm(n: f64, rate: f64, pv: f64, pmt: f64, fv: f64, ppy: f64, cpy: f64) -> Tvm {
        Tvm {
            n,
            rate,
            pv,
            pmt,
            fv,
            ppy,
            cpy,
        }
    }

    // ------------------------------------------------------------------
    // §1 worked examples (research doc lines 80–92). All END mode;
    // example (k) (BEGIN) is out of scope — the struct has no due flag.
    // ------------------------------------------------------------------

    /// Anchor (a): car loan — N=48, I%=5, PV=9000, FV=0, P/Y=C/Y=12.
    /// Doc pins −207.26364213581928 (guidebook publishes no answer;
    /// equation-of-value residual 0). Independent re-derivation gives
    /// −207.26364213581854 (Δ 7.4e-13, last-ULP noise): the doc value
    /// is pinned, well inside the relative tolerance.
    #[test]
    fn anchor_a_car_loan_pmt() {
        let t = tvm(48.0, 5.0, 9000.0, 0.0, 0.0, 12.0, 12.0);
        let got = tvm_solve(&t, SolveFor::Pmt).unwrap();
        assert!(rel_close(got, -207.26364213581928), "got {got}");
    }

    /// Anchor (b): I% solve — S1 p. 253 "Computing Compound Interest":
    /// N=7, PV=−1250, PMT=0, FV=2000, P/Y=1, C/Y=12. Guidebook answer
    /// 6.73% (p. 253). P/Y ≠ C/Y example; bit-exact against the doc's
    /// f64 value.
    #[test]
    fn anchor_b_i_percent_py_neq_cy() {
        let t = tvm(7.0, 0.0, -1250.0, 0.0, 2000.0, 1.0, 12.0);
        let got = tvm_solve(&t, SolveFor::Rate).unwrap();
        assert!(rel_close(got, 6.733156947902419), "got {got}");
    }

    /// Anchor (c): mortgage PMT — PV=250000, I%=7, N=360, P/Y=C/Y=12.
    /// Doc pins −1663.256237947956 (residual −2.9e-11). Independent
    /// re-derivation gives −1663.2562379479625 (Δ −6.6e-12, last-ULP
    /// noise): the doc value is pinned, well inside the relative
    /// tolerance.
    #[test]
    fn anchor_c_mortgage_pmt() {
        let t = tvm(360.0, 7.0, 250000.0, 0.0, 0.0, 12.0, 12.0);
        let got = tvm_solve(&t, SolveFor::Pmt).unwrap();
        assert!(rel_close(got, -1663.256237947956), "got {got}");
    }

    /// Anchor (d): mortgage inverse — PMT=−1663.256237947956, I%=7,
    /// N=360, P/Y=C/Y=12, FV=0. DEVIATION from the research doc: row (d)
    /// prints −250000.00000000003, but that contradicts the doc's own
    /// equation of value (lines 63–68) and sign convention (lines 69–70,
    /// inflows positive): with an outflow PMT the present value is an
    /// INFLOW, PV = −(PMT·a + FV·d) = +249999.999999999 with the
    /// truncated PMT input (+250000.0 at full precision; residual 0.0).
    /// Real-world cross-check: a $250 000, 7%, 30-year mortgage pays
    /// −$1663.26/period. Pinned +250000.0 within relative tolerance.
    #[test]
    fn anchor_d_mortgage_pv_sign() {
        let t = tvm(360.0, 7.0, 0.0, -1663.256237947956, 0.0, 12.0, 12.0);
        let got = tvm_solve(&t, SolveFor::Pv).unwrap();
        assert!(rel_close(got, 250000.0), "got {got}");
    }

    /// Anchor (e): fractional N — PV=−1000, PMT=100, FV=0, I%=5,
    /// P/Y=C/Y=12. TI accepts non-integer N. Bit-exact.
    #[test]
    fn anchor_e_fractional_n() {
        let t = tvm(0.0, 5.0, -1000.0, 100.0, 0.0, 12.0, 12.0);
        let got = tvm_solve(&t, SolveFor::N).unwrap();
        assert!(rel_close(got, 10.235572520782311), "got {got}");
    }

    /// Anchor (f): I% solve — PV=−1000, PMT=100, N=12, FV=0,
    /// P/Y=C/Y=12. Bisection; f(i) decreasing in i; residual 0.
    /// Bit-exact.
    #[test]
    fn anchor_f_i_percent() {
        let t = tvm(12.0, 0.0, -1000.0, 100.0, 0.0, 12.0, 12.0);
        let got = tvm_solve(&t, SolveFor::Rate).unwrap();
        assert!(rel_close(got, 35.07424892296047), "got {got}");
    }

    /// Anchor (g): FV — PV=−100, PMT=0, I%=10, N=5, P/Y=C/Y=1. 1.1⁵ is
    /// exact in decimal. Bit-exact.
    #[test]
    fn anchor_g_fv() {
        let t = tvm(5.0, 10.0, -100.0, 0.0, 0.0, 1.0, 1.0);
        let got = tvm_solve(&t, SolveFor::Fv).unwrap();
        assert!(rel_close(got, 161.05100000000004), "got {got}");
    }

    /// Anchor (h): FV with P/Y ≠ C/Y — PV=−1000, PMT=0, N=5, I%=6,
    /// P/Y=1, C/Y=2. Periodic rate i = 1.03² − 1 = 0.060899999999999954;
    /// residual 0; cross-check 1000·1.03¹⁰ = 1343.9163793441223 agrees
    /// to 6e-13. Bit-exact.
    #[test]
    fn anchor_h_fv_py_neq_cy() {
        let t = tvm(5.0, 6.0, -1000.0, 0.0, 0.0, 1.0, 2.0);
        let got = tvm_solve(&t, SolveFor::Fv).unwrap();
        assert!(rel_close(got, 1343.9163793441217), "got {got}");
    }

    /// Anchor (i): FV at I%=0 — PV=−1000, PMT=100, N=12, P/Y=C/Y=1.
    /// i=0 branch (S1 p. 388): FV = −(PV + PMT·N) = −200, overdrawn-
    /// account framing. Exact integer arithmetic.
    #[test]
    fn anchor_i_fv_zero_rate() {
        let t = tvm(12.0, 0.0, -1000.0, 100.0, 0.0, 1.0, 1.0);
        let got = tvm_solve(&t, SolveFor::Fv).unwrap();
        assert_eq!(got, -200.0);
    }

    /// Anchor (j): N at I%=0 — PV=−1000, PMT=100, FV=0. i=0 branch:
    /// N = −(PV + FV)/PMT = 10. Exact integer arithmetic.
    #[test]
    fn anchor_j_n_zero_rate() {
        let t = tvm(0.0, 0.0, -1000.0, 100.0, 0.0, 1.0, 1.0);
        let got = tvm_solve(&t, SolveFor::N).unwrap();
        assert_eq!(got, 10.0);
    }

    // ------------------------------------------------------------------
    // §2 interest formulas (research doc lines 104–128).
    // ------------------------------------------------------------------

    /// Simple: P=1000, r=5%, t=3 y → I = 150 (exact as `(p·r)·t`),
    /// A = 1150.
    #[test]
    fn interest_simple() {
        assert_eq!(simple_interest(1000.0, 0.05, 3.0), 150.0);
    }

    /// Compound, quarterly: P=20000, r=2%, n=4, t=3 → A =
    /// 20000·(1.005)¹² = 21233.556237289966.
    #[test]
    fn interest_compound_quarterly() {
        let got = compound_interest(20000.0, 0.02, 4.0, 3.0);
        assert!(rel_close(got, 21233.556237289966), "got {got}");
    }

    /// Continuous: P=1000, r=5%, t=10 → A = 1000·e^0.5 =
    /// 1648.7212707001281.
    #[test]
    fn interest_continuous_10y() {
        let got = continuous_interest(1000.0, 0.05, 10.0);
        assert!(rel_close(got, 1648.7212707001281), "got {got}");
    }

    /// Brief extra: continuous P=1000, r=5%, t=3 → A = 1000·e^0.15 =
    /// 1161.834242728283. NOTE: the task brief prints "≈1161.8312" —
    /// a typo; 1000·e^0.15 is 1161.8342… (independently re-derived).
    #[test]
    fn interest_continuous_3y_brief_extra() {
        let got = continuous_interest(1000.0, 0.05, 3.0);
        assert!(rel_close(got, 1161.834242728283), "got {got}");
    }

    /// Brief extra: monthly compounding P=1000, r=5%, n=12, t=3 →
    /// A = 1000·(1 + 0.05/12)³⁶ = 1161.4722313334678.
    #[test]
    fn interest_compound_monthly_brief_extra() {
        let got = compound_interest(1000.0, 0.05, 12.0, 3.0);
        assert!(rel_close(got, 1161.4722313334678), "got {got}");
    }

    // ------------------------------------------------------------------
    // Degenerate cases (brief step 4, Review Focus #3).
    // ------------------------------------------------------------------

    /// `zero_rate`: the I%=0 closed forms (S1 p. 388) are used, with no
    /// division by zero. PMT = −(PV+FV)/N and PV = −(FV+PMT·N) on a
    /// 10-period, zero-rate loan; both exact.
    #[test]
    fn degenerate_zero_rate() {
        let t = tvm(10.0, 0.0, -1000.0, 0.0, 0.0, 1.0, 1.0);
        let pmt = tvm_solve(&t, SolveFor::Pmt).unwrap();
        assert_eq!(pmt, 100.0);
        let t2 = tvm(10.0, 0.0, 0.0, 100.0, 0.0, 1.0, 1.0);
        let pv = tvm_solve(&t2, SolveFor::Pv).unwrap();
        assert_eq!(pv, -1000.0);
    }

    /// `solve_rate`: the iterative I% solve converges to the cited
    /// rates — anchor (f)'s 35.07424892296047 (bisection on the
    /// annuity equation) — and the zero-equation edge (PV=−100, FV=100,
    /// PMT=0) returns exactly 0.0 via the f(0) branch.
    #[test]
    fn degenerate_solve_rate() {
        let t = tvm(12.0, 0.0, -1000.0, 100.0, 0.0, 12.0, 12.0);
        let got = tvm_solve(&t, SolveFor::Rate).unwrap();
        assert!(rel_close(got, 35.07424892296047), "got {got}");
        let t2 = tvm(5.0, 0.0, -100.0, 0.0, 100.0, 1.0, 1.0);
        let zero = tvm_solve(&t2, SolveFor::Rate).unwrap();
        assert_eq!(zero, 0.0);
    }

    /// `py_neq_cy`: P/Y ≠ C/Y matches the cited example — anchor (h):
    /// I%=6, P/Y=1, C/Y=2 gives periodic rate 1.03²−1 and
    /// FV = 1343.9163793441217, within 6e-13 of the semiannual
    /// cross-check 1000·1.03¹⁰.
    #[test]
    fn degenerate_py_neq_cy() {
        let t = tvm(5.0, 6.0, -1000.0, 0.0, 0.0, 1.0, 2.0);
        let got = tvm_solve(&t, SolveFor::Fv).unwrap();
        assert!(rel_close(got, 1343.9163793441217), "got {got}");
        let cross = 1000.0 * 1.03f64.powi(10);
        assert!(rel_close(got, cross), "got {got} vs cross {cross}");
    }

    // ------------------------------------------------------------------
    // Invalid inputs: tvm_solve must return Err, never panic.
    // ------------------------------------------------------------------

    /// Any non-finite TVM field is rejected (single static message;
    /// `&'static str` forbids naming the field dynamically).
    #[test]
    fn invalid_nonfinite_fields() {
        let bad = [
            tvm(f64::NAN, 5.0, -1000.0, 100.0, 0.0, 12.0, 12.0),
            tvm(12.0, f64::INFINITY, -1000.0, 100.0, 0.0, 12.0, 12.0),
            tvm(12.0, 5.0, f64::NAN, 100.0, 0.0, 12.0, 12.0),
            tvm(12.0, 5.0, -1000.0, f64::NEG_INFINITY, 0.0, 12.0, 12.0),
            tvm(12.0, 5.0, -1000.0, 100.0, f64::NAN, 12.0, 12.0),
            tvm(12.0, 5.0, -1000.0, 100.0, 0.0, f64::NAN, 12.0),
            tvm(12.0, 5.0, -1000.0, 100.0, 0.0, 12.0, f64::INFINITY),
        ];
        for t in bad {
            for solve in [
                SolveFor::N,
                SolveFor::Rate,
                SolveFor::Pv,
                SolveFor::Pmt,
                SolveFor::Fv,
            ] {
                assert!(
                    matches!(tvm_solve(&t, solve), Err(FinanceError::InvalidInput(_))),
                    "expected InvalidInput for {t:?} solving {solve:?}"
                );
            }
        }
    }

    /// P/Y ≤ 0 and C/Y ≤ 0 are rejected.
    #[test]
    fn invalid_nonpositive_frequencies() {
        for (ppy, cpy) in [(0.0, 12.0), (-1.0, 12.0), (12.0, 0.0), (12.0, -2.0)] {
            let t = tvm(12.0, 5.0, -1000.0, 100.0, 0.0, ppy, cpy);
            assert!(
                matches!(
                    tvm_solve(&t, SolveFor::Pmt),
                    Err(FinanceError::InvalidInput(_))
                ),
                "expected InvalidInput for P/Y={ppy}, C/Y={cpy}"
            );
        }
    }

    /// Negative I% is rejected.
    #[test]
    fn invalid_negative_rate() {
        let t = tvm(12.0, -0.5, -1000.0, 100.0, 0.0, 12.0, 12.0);
        assert!(matches!(
            tvm_solve(&t, SolveFor::Fv),
            Err(FinanceError::InvalidInput(_))
        ));
    }

    /// A rate solve whose equation of value never changes sign (PV=100,
    /// PMT=0, FV=0: f(i) = 100 for every i) exhausts the bracket
    /// expansion and yields NoConvergence — termination is guaranteed
    /// by the iteration cap.
    #[test]
    fn no_convergence_when_no_sign_change() {
        let t = tvm(5.0, 0.0, 100.0, 0.0, 0.0, 1.0, 1.0);
        assert!(matches!(
            tvm_solve(&t, SolveFor::Rate),
            Err(FinanceError::NoConvergence)
        ));
    }
}
