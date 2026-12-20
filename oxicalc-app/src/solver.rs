//! Pure numeric root-finding — the hybrid solver behind the TI-84's
//! equation solver (MATH ▸ B:Solver). No UI, no store coupling: task 10
//! wires the Solver-mode UI on top of [`solve_equation`].
//!
//! Algorithm (research doc `docs/superpowers/specs/2026-12-19-v0.3-ti84-research.md`
//! §6, DC-4): Newton with a numerical (central-difference) derivative,
//! secant as the alternative when the derivative is unusable, and
//! bisection fallback whenever the derivative ≈ 0 or a proposed step
//! leaves the user's bracket. Convergence requires `|f(x)| ≤ FUN_TOL`
//! AND a small step; the iteration cap is [`MAX_ITER`].
//!
//! DEVIATION from TI internals (research §6 ruling, DC-4): the TI-84
//! ROM uses a safeguarded secant method (SLATEC DFZERO) with an
//! iteration cap of 499 (S6); DC-4 rules the hybrid above with a cap
//! of ~100. The user-visible contract is replicated (real-only, S1
//! p. 42; the equation=0 assumption, p. 42; guess + bounds semantics,
//! p. 44); TOL NOT MET is unreachable in OxiCalc (no user-visible
//! tolerance, §6 ruling), and the iteration count is an OxiCalc
//! addition (DC-5: TI displays `leftNrt=diff`, not iterations).
//!
//! Input semantics (DC-5, research §6): the solver takes `f(x)`; an
//! `=` means `f − g = 0`, a bare expression means `f = 0` (S1 p. 42:
//! "The equation is assumed to be equal to zero"). The equation is
//! parsed exactly once ([`parse_with_limits`]) and evaluated per
//! iteration ([`eval_with_angle`] with a closure binding `x`) — the
//! parse-once/eval-many contract from the design Risks; nothing
//! re-parses inside the loop. "Solver is valid only for real numbers"
//! (S1 p. 42): non-finite evaluations and failed steps surface as
//! [`SolveError::NoConvergence`], never NaN/inf (S1 p. 43:
//! "Expressions must resolve to real numbers at each step during the
//! iteration").
//!
//! Purity: [`solve`] and [`solve_equation`] are pure functions — ANS
//! and history live in app state and are untouched on success AND on
//! error (research §6 DC-5: "a non-converged solve leaves ANS/history/
//! input untouched").

// The math lands (task 9) before its consumers: the Solver-mode UI wires
// it in task 10. `oxicalc-app` is a binary crate, so unused `pub` items
// trip `dead_code` under `-D warnings` until then. Remove this allowance
// when task 10 wires the Solver-mode UI onto it (D-015 precedent; the
// reason — binary crate + module landing before its consumers — is
// recorded there and re-applied for lists/stats/regression/distributions
// in D-026..D-029, for finance in D-030; task 9's instance is D-031).
#![allow(dead_code)]

use oxicalc_core::{
    AngleUnit, BinOp, CalcError, Expr, FloatDomain, Limits, eval_with_angle, parse_with_limits,
};

/// The equation under the solver: a pure `x → f(x)` map. An `Err` or a
/// non-finite value aborts the iteration (S1 p. 43). Private alias for
/// the helper signatures; [`solve`]'s public signature stays literal.
type Eq<'a> = &'a dyn Fn(f64) -> Result<f64, CalcError>;

/// Iteration cap before the solve gives up (DC-4). DEVIATION from the
/// TI-84 ROM, which caps at 499 (S6); DC-4 rules ~100 for the hybrid.
const MAX_ITER: usize = 100;

/// Convergence tolerance on `|f(x)|` (absolute). Tolerance policy
/// (research §6): TI documents no user-visible tolerance — TOL NOT MET
/// is unreachable in OxiCalc — so the solver's internal constants are
/// an OxiCalc choice, not a replication of the ROM's (the S6
/// 1e-13/1e-99 pair belongs to a different scheme).
const FUN_TOL: f64 = 1e-12;

/// A step counts as small when `|step| ≤ STEP_TOL · max(1, |x|)`;
/// convergence requires it AND `|f(x)| ≤ FUN_TOL` (DC-4).
const STEP_TOL: f64 = 1e-12;

/// Bounds-constraint slack (controller ruling, fix round 1): a
/// converged root counts as within `[left, right]` when each bound is
/// within `BOUNDS_TOL · max(1, |root|)` — a small scale-aware slack
/// for boundary floating point, wider than [`STEP_TOL`] so a root
/// converging onto a bound is never falsely rejected.
const BOUNDS_TOL: f64 = 1e-9;

/// Central-difference step scale: `h = 1e-6 · max(1, |x|)`.
const DERIV_H: f64 = 1e-6;

/// A numerical derivative with `|d| ≤ DERIV_MIN` — or one that is
/// non-finite or failed to evaluate — counts as ≈ 0 and routes the
/// iteration to the bisection/secant fallback (DC-4).
const DERIV_MIN: f64 = 1e-14;

/// The result of a converged solve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolveOutcome {
    /// The approximate root: `f(root)` is 0 or within `FUN_TOL`.
    pub root: f64,
    /// Iteration steps taken; `0` when the guess was already a root
    /// (or a bound was exactly a root). An OxiCalc addition to the
    /// TI's output (DC-5).
    pub iterations: usize,
}

/// Why a solve failed.
#[derive(Debug)]
pub enum SolveError {
    /// The iteration could not converge: the cap ([`MAX_ITER`]) was
    /// reached, a step failed to evaluate to a finite real (S1
    /// p. 43), or no method could produce a first step (a flat point
    /// with no bracket and no secant history). The variant never
    /// carries a value, so no NaN/inf escapes as a "result".
    NoConvergence,
    /// The input equation failed to parse, or named an identifier
    /// other than `x` (plus the constants `pi`/`e`): the solver is a
    /// single-variable instrument ("Solver is valid only for real
    /// numbers", S1 p. 42; DC-5 binds `x` as the only variable).
    Parse(CalcError),
}

impl std::fmt::Display for SolveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoConvergence => write!(f, "solver error: no convergence"),
            Self::Parse(err) => write!(f, "solver error: {err}"),
        }
    }
}

impl std::error::Error for SolveError {}

/// Iterate to a root of `f`, starting at `guess` and optionally
/// bracketed by `[left, right]` (the TI's `bound={lower,upper}`, S1
/// p. 44). See the module docs for the algorithm (DC-4).
///
/// Bounds semantics — HARD CONSTRAINT (controller ruling, fix round
/// 1): when both bounds are given, a returned root always lies within
/// `[left − tol, right + tol]` ([`root_within_bounds`]; tol is
/// [`BOUNDS_TOL`]·max(1,|root|), a small scale-aware slack for
/// boundary floating point). Converging outside the bounds, or no
/// in-bounds root within [`MAX_ITER`], surfaces as
/// [`SolveError::NoConvergence`]. The bracket safeguard is armed only
/// when both bounds are finite, ordered, evaluate to finite values,
/// and the guess lies inside them; otherwise the solve proceeds
/// Newton-only — but any root it converges to is still constrained,
/// so an out-of-bounds guess that converges outside the bounds is
/// rejected too. TI correspondence (research §6): BAD GUESS for an
/// out-of-range guess (S1 p. 394) and NO SIGN CHNG when no sign
/// change is detected within the bounds (S1 p. 396); the brief's
/// [`SolveError`] has no BadGuess/NoSignChng variants, so both
/// surface as `NoConvergence` — task 10's UI pre-validates the guess
/// to render the TI-faithful BAD GUESS message. Bounds that fail to
/// evaluate disable the bracket (a broken safeguard must not
/// invalidate the Newton path); the constraint still applies.
///
/// Never panics and never returns NaN/inf: every evaluation is checked
/// for finiteness, and the iteration is bounded by [`MAX_ITER`].
pub fn solve(
    f: &dyn Fn(f64) -> Result<f64, CalcError>,
    guess: f64,
    left: Option<f64>,
    right: Option<f64>,
) -> Result<SolveOutcome, SolveError> {
    if !guess.is_finite() {
        return Err(SolveError::NoConvergence);
    }
    let fx = match f(guess) {
        Ok(v) if v.is_finite() => v,
        _ => return Err(SolveError::NoConvergence),
    };
    if fx == 0.0 {
        // The hard constraint covers every Ok return: a guess that is
        // itself a root outside the bounds is rejected too (TI's BAD
        // GUESS fires before any iteration; task 10 pre-validates the
        // guess for that message).
        if !root_within_bounds(guess, left, right) {
            return Err(SolveError::NoConvergence);
        }
        return Ok(SolveOutcome {
            root: guess,
            iterations: 0,
        });
    }

    // Bracket setup (S1 p. 44): the safeguard is used only when both
    // bounds are finite, ordered, evaluate to finite values, and the
    // guess lies inside them. Bounds that fail to evaluate disable it
    // rather than poison the Newton path; a guess outside the bounds
    // disables it too — but the hard-constraint contract still applies
    // to any root the Newton-only path converges to (see
    // `root_within_bounds`).
    let mut bracket: Option<(f64, f64)> = None;
    if let (Some(lo), Some(hi)) = (left, right)
        && lo.is_finite()
        && hi.is_finite()
        && lo < hi
        && lo <= guess
        && guess <= hi
    {
        let flo = f(lo).ok().filter(|v| v.is_finite());
        let fhi = f(hi).ok().filter(|v| v.is_finite());
        if let (Some(flo), Some(fhi)) = (flo, fhi) {
            if flo == 0.0 {
                return Ok(SolveOutcome {
                    root: lo,
                    iterations: 0,
                });
            }
            if fhi == 0.0 {
                return Ok(SolveOutcome {
                    root: hi,
                    iterations: 0,
                });
            }
            if flo * fhi < 0.0 {
                bracket = Some((lo, hi));
            }
        }
    }

    let mut x = guess;
    let mut fx = fx;
    // Secant history: the previous point, for the derivative-less
    // fallback (DC-4's secant alternative).
    let mut prev: Option<(f64, f64)> = None;

    for iteration in 1..=MAX_ITER {
        let next = match propose_step(f, x, fx, bracket, prev) {
            Some(v) => v,
            None => return Err(SolveError::NoConvergence),
        };
        // S1 p. 43: "Expressions must resolve to real numbers at each
        // step during the iteration" — a failed or non-finite
        // evaluation aborts the solve, never yields NaN/inf.
        let f_next = match f(next) {
            Ok(v) if v.is_finite() => v,
            _ => return Err(SolveError::NoConvergence),
        };

        if f_next == 0.0
            || (f_next.abs() <= FUN_TOL && (next - x).abs() <= STEP_TOL * next.abs().max(1.0))
        {
            // Hard-constraint contract: with both bounds given, never
            // return a root outside them — a Newton-only convergence
            // to an out-of-bounds root (no sign change to arm the
            // bracket) is rejected. TI surfaces BAD GUESS / NO SIGN
            // CHNG here; NoConvergence is the in-interface error.
            if !root_within_bounds(next, left, right) {
                return Err(SolveError::NoConvergence);
            }
            return Ok(SolveOutcome {
                root: next,
                iterations: iteration,
            });
        }

        // Tighten the bracket on a sign change: the root lies between
        // x and next (both inside the bracket by construction), so the
        // interval between them intersects the old bracket.
        if let Some((lo, hi)) = bracket
            && fx * f_next < 0.0
        {
            bracket = Some((x.min(next).max(lo), x.max(next).min(hi)));
        }

        prev = Some((x, fx));
        x = next;
        fx = f_next;
    }
    Err(SolveError::NoConvergence)
}

/// The bounds hard-constraint check (controller ruling, fix round 1):
/// when BOTH bounds are `Some`, a returned root must lie within
/// `[lo − tol, hi + tol]` with `tol = BOUNDS_TOL · max(1, |root|)` —
/// scale-aware slack so a root converging onto a bound is not falsely
/// rejected. One bound `None` ⇒ unconstrained. NaN bounds make
/// containment unverifiable ⇒ `false` (the solve then surfaces
/// [`SolveError::NoConvergence`]); infinite bounds constrain only the
/// other side, by natural comparison semantics.
fn root_within_bounds(root: f64, left: Option<f64>, right: Option<f64>) -> bool {
    match (left, right) {
        (Some(lo), Some(hi)) => {
            let tol = BOUNDS_TOL * root.abs().max(1.0);
            root >= lo - tol && root <= hi + tol
        }
        _ => true,
    }
}

/// Central-difference derivative at `x`, or `None` when unusable: an
/// evaluation failed or went non-finite, the slope is within
/// [`DERIV_MIN`] of zero, or the quotient is non-finite. `None` routes
/// the iteration to the fallback in [`propose_step`] (DC-4).
fn numerical_derivative(f: Eq, x: f64) -> Option<f64> {
    let h = DERIV_H * x.abs().max(1.0);
    let left = f(x - h).ok()?;
    let right = f(x + h).ok()?;
    if !left.is_finite() || !right.is_finite() {
        return None;
    }
    let d = (right - left) / (2.0 * h);
    if !d.is_finite() || d.abs() <= DERIV_MIN {
        return None;
    }
    Some(d)
}

/// Propose the next iterate (DC-4): a Newton step from the numerical
/// derivative when it is usable — replaced by the bisection midpoint
/// when the step leaves the bracket — else the bisection midpoint when
/// bracketed, else a secant step from the previous point, else `None`:
/// no local method can move (a flat point with no bracket and no
/// history), which the caller surfaces as [`SolveError::NoConvergence`].
fn propose_step(
    f: Eq,
    x: f64,
    fx: f64,
    bracket: Option<(f64, f64)>,
    prev: Option<(f64, f64)>,
) -> Option<f64> {
    if let Some(d) = numerical_derivative(f, x) {
        let candidate = x - fx / d;
        if candidate.is_finite() {
            let safeguarded = match bracket {
                Some((lo, hi)) if candidate < lo || candidate > hi => 0.5 * (lo + hi),
                _ => candidate,
            };
            return Some(safeguarded);
        }
    }
    if let Some((lo, hi)) = bracket {
        return Some(0.5 * (lo + hi));
    }
    let (px, pfx) = prev?;
    let denom = fx - pfx;
    if denom == 0.0 {
        return None;
    }
    let candidate = x - fx * (x - px) / denom;
    if candidate.is_finite() {
        Some(candidate)
    } else {
        None
    }
}

/// Solve the equation `input` for `x` (DC-5): an `=` means `f − g = 0`,
/// a bare expression means `f = 0` (S1 p. 42). The input is parsed
/// exactly once via [`parse_with_limits`] (each side of an `=`
/// separately — the core tokenizer has no `=` — and combined into one
/// subtraction tree), then evaluated per iteration via
/// [`eval_with_angle`] with a closure binding `x`. `limits` and
/// `angle` are the app's configured parser limits and angle unit.
///
/// Pure: no ANS/history/input mutation on success or error (ruling f;
/// research §6 DC-5).
pub fn solve_equation(
    input: &str,
    limits: Limits,
    angle: AngleUnit,
    guess: f64,
    left: Option<f64>,
    right: Option<f64>,
) -> Result<SolveOutcome, SolveError> {
    let expr = parse_equation(input, limits)?;
    check_single_variable(&expr)?;
    let f = |x: f64| -> Result<f64, CalcError> {
        eval_with_angle::<FloatDomain, _>(
            &expr,
            |name: &str| if name == "x" { Some(x) } else { None },
            angle,
        )
    };
    solve(&f, guess, left, right)
}

/// Build the equation tree (DC-5): split on the first `=` — the core
/// tokenizer has no `=` token and would reject it — parse each side
/// with [`parse_with_limits`], and combine into the single subtraction
/// tree `lhs − rhs` that stands for `lhs − rhs = 0`. A bare expression
/// means `f = 0` (S1 p. 42: "The equation is assumed to be equal to
/// zero"). Parsing happens exactly once per solve; the iterations only
/// evaluate the resulting tree.
fn parse_equation(input: &str, limits: Limits) -> Result<Expr, SolveError> {
    if let Some((lhs, rhs)) = input.split_once('=') {
        let lhs = parse_with_limits(lhs, limits).map_err(SolveError::Parse)?;
        let rhs = parse_with_limits(rhs, limits).map_err(SolveError::Parse)?;
        Ok(Expr::Bin {
            op: BinOp::Sub,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        })
    } else {
        parse_with_limits(input, limits).map_err(SolveError::Parse)
    }
}

/// Reject anything the single-variable solver cannot bind (DC-5): only
/// `x` plus the domain constants `pi`/`e` — resolved by
/// [`eval_with_angle`] through the domain before `vars` — may appear.
/// The up-front check keeps the error classes distinct: a bad
/// identifier is a [`SolveError::Parse`], never a NoConvergence
/// ("iteration failed" vs "bad input"). The error shape mirrors
/// eval's own `UnknownIdentifier` (position 0). Recursion is bounded
/// by the parser's depth limit.
fn check_single_variable(expr: &Expr) -> Result<(), SolveError> {
    match expr {
        Expr::Ident(name) if name == "x" || name == "pi" || name == "e" => Ok(()),
        Expr::Ident(name) => Err(SolveError::Parse(CalcError::UnknownIdentifier {
            name: name.clone(),
            position: 0,
        })),
        Expr::Number(_) => Ok(()),
        Expr::Bin { lhs, rhs, .. } => {
            check_single_variable(lhs)?;
            check_single_variable(rhs)
        }
        Expr::Neg(inner) | Expr::Percent(inner) | Expr::Fact(inner) => check_single_variable(inner),
        Expr::Call { args, .. } => args.iter().try_for_each(check_single_variable),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tolerance policy (research §6 Value-tolerance discussion; house
    // precedent `finance.rs`): TI documents no user-visible tolerance
    // (§6 ruling: TOL NOT MET is unreachable in OxiCalc), so the
    // goldens pin the values instead. The golden roots are exact
    // factorizations or high-precision constants and the solver
    // converges to ~machine precision, so comparisons are RELATIVE
    // (1e-9), matching the house tolerance.
    const TOL: f64 = 1e-9;

    fn rel_close(got: f64, expected: f64) -> bool {
        (got - expected).abs() <= TOL * expected.abs().max(1.0)
    }

    fn solve_str(input: &str, guess: f64) -> Result<SolveOutcome, SolveError> {
        solve_equation(input, Limits::default(), AngleUnit::Rad, guess, None, None)
    }

    // ------------------------------------------------------------------
    // Golden anchors (brief Step 1; research §6–§7). Every value
    // re-derived independently before pinning (anchor-fidelity rule):
    // exact factorizations for the polynomials, an independent f64
    // Newton run for the transcendental.
    // ------------------------------------------------------------------

    /// Anchors: x²−4 = (x−2)(x+2), roots ±2 exactly (research §7,
    /// S8-verified factorization; independently re-derived). Guess 1
    /// → 2, guess −3 → −2 (the solver returns the root its iteration
    /// reaches — for multiple roots the TI picks "closest to your
    /// guess", S1 p. 44; the hybrid's path decides here). The third
    /// solve exercises the bare-expression form: `x^2-4` means
    /// `x^2-4 = 0` (DC-5, S1 p. 42).
    #[test]
    fn anchor_quadratic_roots() {
        let pos = solve_str("x^2-4=0", 1.0).unwrap();
        assert!(rel_close(pos.root, 2.0), "got {}", pos.root);
        let neg = solve_str("x^2-4=0", -3.0).unwrap();
        assert!(rel_close(neg.root, -2.0), "got {}", neg.root);
        let bare = solve_str("x^2-4", 1.0).unwrap();
        assert!(rel_close(bare.root, 2.0), "got {}", bare.root);
    }

    /// Anchor: x³−x = x(x−1)(x+1), roots {−1, 0, 1} exactly (research
    /// §7, lines 394–395; independently re-derived by factorization).
    /// One solve per root, from a guess whose iteration reaches it
    /// (Newton traces verified: 1.5 → 1, −1.5 → −1, 0.25 → 0).
    #[test]
    fn anchor_cubic_roots() {
        let pos = solve_str("x^3-x=0", 1.5).unwrap();
        assert!(rel_close(pos.root, 1.0), "got {}", pos.root);
        let neg = solve_str("x^3-x=0", -1.5).unwrap();
        assert!(rel_close(neg.root, -1.0), "got {}", neg.root);
        let zero = solve_str("x^3-x=0", 0.25).unwrap();
        assert!(rel_close(zero.root, 0.0), "got {}", zero.root);
    }

    /// Transcendental anchor (brief Step 1): x = e^(−x) ⇔ f(x) =
    /// x − e^(−x) = 0, whose root is the omega constant W(1).
    /// Independently re-derived: an f64 Newton run on f lands exactly
    /// on 0.5671432904097838 (residual 0.0), matching the brief's
    /// Wolfram-verified value and the high-precision
    /// W(1) = 0.56714329040978387299996866… to the last ULP (rel
    /// diff 0.0). The doc value is pinned within the relative
    /// tolerance.
    #[test]
    fn anchor_omega_constant() {
        let got = solve_str("x = e^(-x)", 1.0).unwrap();
        assert!(rel_close(got.root, 0.5671432904097838), "got {}", got.root);
    }

    /// Bounds (S1 p. 44) under the hard-constraint contract
    /// (controller ruling, fix round 1): with both bounds given, the
    /// solver never returns a root outside them. POSITIVE: x²−4 on
    /// [−3, 1] brackets −2 (f(−3)=5>0, f(1)=−3<0 → sign change, the
    /// bracket arms); the guess 0.5 is in bounds, the bracket tightens
    /// on sign changes and bisection replaces the Newton step (4.25)
    /// that leaves it → Ok(−2), in bounds. NEGATIVE: the guess 5 is
    /// out of bounds, so the bracket stays disabled (Newton-only from
    /// 5), converges to 2 — outside [−3, 1] — and the root is
    /// rejected → Err(NoConvergence). TI correspondence: BAD GUESS
    /// for an out-of-range guess (S1 p. 394); the brief's SolveError
    /// has no BadGuess variant, so NoConvergence is the in-interface
    /// error — task 10's UI pre-validates the guess to render the
    /// TI-faithful BAD GUESS message.
    #[test]
    fn bounds_bracket_finds_root() {
        let bracketed = solve_equation(
            "x^2-4",
            Limits::default(),
            AngleUnit::Rad,
            0.5,
            Some(-3.0),
            Some(1.0),
        )
        .unwrap();
        assert!(rel_close(bracketed.root, -2.0), "got {}", bracketed.root);
        let outside = solve_equation(
            "x^2-4",
            Limits::default(),
            AngleUnit::Rad,
            5.0,
            Some(-3.0),
            Some(1.0),
        );
        assert!(
            matches!(outside, Err(SolveError::NoConvergence)),
            "got {outside:?}"
        );
    }

    /// The closed leak (review finding Important #1, second case):
    /// bounds given, the guess INSIDE them, but no sign change in the
    /// bounds and no root in them — the bracket does not arm, the
    /// Newton-only path converges to a root OUTSIDE the bounds, which
    /// the hard-constraint contract rejects → Err(NoConvergence) (TI
    /// would report NO SIGN CHNG, S1 p. 396). f(x)=x²−25 (roots ±5)
    /// on [−3, 1]: f(−3)=−16, f(1)=−24 — both negative, no sign
    /// change; the guess 0.5 is in bounds. Newton (traced
    /// independently): 0.5 → 25.25 → 13.12 → 7.51 → 5.42 → 5.016 →
    /// 5.000027 → 5.0, converging to 5, outside the bounds →
    /// rejected. Before the fix this returned Ok(5.0). The second
    /// assertion pins the same constraint at the guess-is-a-root
    /// return: f(5)=0 exactly, but 5 is outside [−3, 1] → rejected
    /// (TI's BAD GUESS fires before any iteration; task 10
    /// pre-validates the guess for that message).
    #[test]
    fn bounds_reject_outside_roots() {
        let no_sign_change = solve_equation(
            "x^2-25",
            Limits::default(),
            AngleUnit::Rad,
            0.5,
            Some(-3.0),
            Some(1.0),
        );
        assert!(
            matches!(no_sign_change, Err(SolveError::NoConvergence)),
            "got {no_sign_change:?}"
        );
        let guess_is_root = solve_equation(
            "x^2-25",
            Limits::default(),
            AngleUnit::Rad,
            5.0,
            Some(-3.0),
            Some(1.0),
        );
        assert!(
            matches!(guess_is_root, Err(SolveError::NoConvergence)),
            "got {guess_is_root:?}"
        );
    }

    /// A guess that is already a root returns immediately: the exact
    /// value and 0 iterations (the iteration count is an OxiCalc
    /// addition, DC-5).
    #[test]
    fn guess_at_root_zero_iterations() {
        let got = solve_str("x^2-4", 2.0).unwrap();
        assert_eq!(got.root, 2.0);
        assert_eq!(got.iterations, 0);
    }

    /// The function-level [`solve`] API (brief interface): a raw
    /// closure, no parsing. f(x) = x²−4 from guess 1 → 2.
    #[test]
    fn direct_solve_api() {
        let got = solve(&(|x| Ok(x * x - 4.0)), 1.0, None, None).unwrap();
        assert!(rel_close(got.root, 2.0), "got {}", got.root);
    }

    /// Review Focus #4 (refined per controller ruling (e)): the
    /// brief's literal case — f(x)=x² at guess 0 — is flawed: f(0)=0
    /// is already a root (the solver returns it at 0 iterations), and
    /// Newton on x² converges (linearly) from any guess, so neither
    /// can demonstrate non-convergence. The INTENT is honored
    /// instead:
    /// (1) a function whose numerical derivative vanishes at the
    ///     guess, with no bracket: f(x)=x³+1 at x=0 has f(0)=1≠0 and
    ///     f′(0)=0 (the central difference is exactly 0.0 in f64).
    ///     The solver must not divide by ~0, panic, or emit NaN/inf.
    ///     With no bracket and no secant history there is no valid
    ///     first step, so it returns Err(NoConvergence) cleanly
    ///     (ruling (e) sanctions this; the root −1 exists but is
    ///     unreachable from a flat point by any local method, and
    ///     DC-4's hybrid includes no bracket scan).
    /// (2) genuine non-convergence: f(x)=x²+1 has no real root (S1
    ///     p. 296 precedent: "does not cross the x-axis … complex
    ///     solution"); Newton oscillates 1 → 0 → −1 → 0 → … forever,
    ///     so the iteration cap fires → Err(NoConvergence), never
    ///     Ok(NaN/inf), never a hang.
    /// ANS/history: the solver is pure (ruling f) — it cannot touch
    /// app state on either path, so there is no state to assert
    /// beyond purity itself.
    #[test]
    fn non_convergence_is_error() {
        // (1) derivative ≈ 0 at the guess, no bracket: a clean error,
        // no panic, no NaN/inf (the Err variant carries no value).
        let flat = solve(&(|x: f64| Ok(x * x * x + 1.0)), 0.0, None, None);
        assert!(
            matches!(flat, Err(SolveError::NoConvergence)),
            "got {flat:?}"
        );
        // (2) no real root: the oscillation hits the iteration cap.
        let no_root = solve(&(|x: f64| Ok(x * x + 1.0)), 1.0, None, None);
        assert!(
            matches!(no_root, Err(SolveError::NoConvergence)),
            "got {no_root:?}"
        );
    }

    /// Input errors surface as [`SolveError::Parse`], never
    /// NoConvergence: an empty side of an `=` is an empty expression;
    /// a character outside the grammar is InvalidCharacter (the core
    /// tokenizer has no `$`, and `=` only survives via the DC-5
    /// split); an identifier other than `x`/`pi`/`e` fails the
    /// up-front single-variable check (S1 p. 42). A parseable
    /// equation that merely fails to converge is NoConvergence —
    /// the two error classes stay distinct.
    #[test]
    fn parse_errors_map_to_parse() {
        assert!(matches!(solve_str("x =", 1.0), Err(SolveError::Parse(_))));
        assert!(matches!(solve_str("x $ 2", 1.0), Err(SolveError::Parse(_))));
        assert!(matches!(solve_str("y = x", 1.0), Err(SolveError::Parse(_))));
        assert!(matches!(
            solve(&(|x: f64| Ok(x * x + 1.0)), 1.0, None, None),
            Err(SolveError::NoConvergence)
        ));
    }
}
