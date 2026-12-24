//! Time value of money and interest.
//!
//! The worksheet satisfies `PV + PMT·a + FV·e^(−g·N) = 0` with payments at the
//! end of each period, where g is the log-growth per payment period and
//! `a = (1 − e^(−g·N)) / (e^g − 1)`. Working in g with `ln_1p`/`exp_m1` keeps
//! full precision at small rates, where `(1+i)^N − 1` cancels. Money received
//! is positive, money paid is negative.

use super::MathError;
use super::roots::brent;

/// A TVM worksheet variable that can be solved for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TvmVariable {
    N,
    Rate,
    Pv,
    Pmt,
    Fv,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tvm {
    /// Number of payment periods; may be fractional.
    pub n: f64,
    /// Nominal annual rate in percent.
    pub rate: f64,
    pub pv: f64,
    pub pmt: f64,
    pub fv: f64,
    /// Payments per year.
    pub ppy: f64,
    /// Compounding periods per year.
    pub cpy: f64,
}

/// Largest log-growth per period searched when solving for the rate; e^30 is
/// a gain of 10¹³ per period.
const MAX_GROWTH: f64 = 30.0;

impl Tvm {
    /// Solve for one variable; its current value is ignored.
    pub fn solve(&self, variable: TvmVariable) -> Result<f64, MathError> {
        let mut known = *self;
        *known.variable_mut(variable) = 0.0;
        known.validate()?;
        if variable == TvmVariable::Rate {
            return known.solve_rate();
        }
        let g = known.growth();
        let i = g.exp_m1();
        let Self { n, pv, pmt, fv, .. } = known;
        let annuity = annuity(g, n);
        Ok(match variable {
            TvmVariable::Pv => -(pmt * annuity + fv * (-g * n).exp()),
            TvmVariable::Fv => -(pv + pmt * annuity) * (g * n).exp(),
            TvmVariable::Pmt => -(pv + fv * (-g * n).exp()) / annuity,
            TvmVariable::N if g == 0.0 => -(pv + fv) / pmt,
            _ => (-(pv + fv) * i / (pv * i + pmt)).ln_1p() / g,
        })
    }

    pub fn variable_mut(&mut self, variable: TvmVariable) -> &mut f64 {
        match variable {
            TvmVariable::N => &mut self.n,
            TvmVariable::Rate => &mut self.rate,
            TvmVariable::Pv => &mut self.pv,
            TvmVariable::Pmt => &mut self.pmt,
            TvmVariable::Fv => &mut self.fv,
        }
    }

    fn validate(&self) -> Result<(), MathError> {
        let fields = [
            self.n, self.rate, self.pv, self.pmt, self.fv, self.ppy, self.cpy,
        ];
        let rule = if !fields.iter().all(|v| v.is_finite()) {
            "VALUES MUST BE FINITE"
        } else if self.ppy <= 0.0 || self.cpy <= 0.0 {
            "P/Y AND C/Y MUST BE > 0"
        } else if self.rate / 100.0 / self.cpy <= -1.0 {
            "I% LOSES MORE THAN EVERYTHING"
        } else {
            return Ok(());
        };
        Err(MathError::InvalidInput(rule))
    }

    /// Log-growth per payment period for the nominal annual rate.
    fn growth(&self) -> f64 {
        (self.rate / 100.0 / self.cpy).ln_1p() * self.cpy / self.ppy
    }

    /// The rate closest to zero that balances the worksheet, trying gains
    /// before losses.
    fn solve_rate(&self) -> Result<f64, MathError> {
        let balance = |g: f64| {
            Some(self.pv + self.pmt * annuity(g, self.n) + self.fv * (-g * self.n).exp())
                .filter(|v| v.is_finite())
        };
        for direction in [1.0_f64, -1.0] {
            let mut near = 0.0_f64;
            let mut far = 1e-3 * direction;
            while far.abs() <= MAX_GROWTH && balance(far).is_some() {
                if let Some(root) = brent(&balance, near, far) {
                    return Ok(100.0 * self.cpy * (root.x * self.ppy / self.cpy).exp_m1());
                }
                near = far;
                far *= 2.0;
            }
        }
        Err(MathError::NoSolution)
    }
}

/// Present value of `n` unit payments at log-growth `g`.
fn annuity(g: f64, n: f64) -> f64 {
    if g == 0.0 {
        n
    } else {
        -(-g * n).exp_m1() / g.exp_m1()
    }
}

/// Interest earned: P·r·t. `rate` is a fraction, `years` in years.
pub fn simple_interest(principal: f64, rate: f64, years: f64) -> f64 {
    principal * rate * years
}

/// Accumulated amount P·(1 + r/n)^(n·t) with `periods` compoundings a year.
pub fn compound_amount(principal: f64, rate: f64, periods: f64, years: f64) -> f64 {
    principal * (periods * years * (rate / periods).ln_1p()).exp()
}

/// Accumulated amount P·e^(r·t).
pub fn continuous_amount(principal: f64, rate: f64, years: f64) -> f64 {
    principal * (rate * years).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tvm([n, rate, pv, pmt, fv, ppy, cpy]: [f64; 7]) -> Tvm {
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

    #[track_caller]
    fn close(got: f64, want: f64) {
        assert!(
            (got - want).abs() <= 1e-12 * want.abs().max(1.0),
            "got {got}, want {want}"
        );
    }

    /// Sources: TI-84 Plus guidebook pp. 253–254 and 387–388 for the model and
    /// row 2 (published as 6.73%); the others are residual-checked against the
    /// equation of value.
    #[test]
    fn published_and_residual_checked_anchors() {
        use TvmVariable::*;
        for (sheet, variable, want) in [
            (
                [48.0, 5.0, 9000.0, 0.0, 0.0, 12.0, 12.0],
                Pmt,
                -207.26364213581928,
            ),
            (
                [7.0, 0.0, -1250.0, 0.0, 2000.0, 1.0, 12.0],
                Rate,
                6.733156947902419,
            ),
            (
                [360.0, 7.0, 250000.0, 0.0, 0.0, 12.0, 12.0],
                Pmt,
                -1663.2562379479625,
            ),
            (
                [360.0, 7.0, 0.0, -1663.2562379479625, 0.0, 12.0, 12.0],
                Pv,
                250000.0,
            ),
            (
                [0.0, 5.0, -1000.0, 100.0, 0.0, 12.0, 12.0],
                N,
                10.235572520782311,
            ),
            (
                [12.0, 0.0, -1000.0, 100.0, 0.0, 12.0, 12.0],
                Rate,
                35.07424892296047,
            ),
            ([5.0, 10.0, -100.0, 0.0, 0.0, 1.0, 1.0], Fv, 161.051),
            // P/Y ≠ C/Y: 1000·1.03¹⁰.
            (
                [5.0, 6.0, -1000.0, 0.0, 0.0, 1.0, 2.0],
                Fv,
                1343.9163793441223,
            ),
        ] {
            close(tvm(sheet).solve(variable).unwrap(), want);
        }
    }

    #[test]
    fn zero_rate_is_plain_arithmetic() {
        use TvmVariable::*;
        for (sheet, variable, want) in [
            ([12.0, 0.0, -1000.0, 100.0, 0.0, 1.0, 1.0], Fv, -200.0),
            ([0.0, 0.0, -1000.0, 100.0, 0.0, 1.0, 1.0], N, 10.0),
            ([10.0, 0.0, -1000.0, 0.0, 0.0, 1.0, 1.0], Pmt, 100.0),
            ([10.0, 0.0, 0.0, 100.0, 0.0, 1.0, 1.0], Pv, -1000.0),
            ([5.0, 0.0, -100.0, 0.0, 100.0, 1.0, 1.0], Rate, 0.0),
        ] {
            assert_eq!(tvm(sheet).solve(variable).unwrap(), want);
        }
    }

    #[test]
    fn small_rates_keep_their_precision() {
        // i = 1e-9/100/365 over 10⁶ payments: FV ≈ N·(1 + (N−1)·i/2).
        let i = 1e-11 / 365.0;
        let sheet = tvm([1e6, 1e-9, 0.0, -1.0, 0.0, 365.0, 365.0]);
        let want = 1e6 * (1.0 + 999_999.0 * i / 2.0);
        close(sheet.solve(TvmVariable::Fv).unwrap(), want);
    }

    #[test]
    fn losses_give_negative_rates() {
        let sheet = tvm([1.0, 0.0, -100.0, 0.0, 90.0, 1.0, 1.0]);
        close(sheet.solve(TvmVariable::Rate).unwrap(), -10.0);
    }

    #[test]
    fn the_solved_field_is_ignored() {
        let mut sheet = tvm([5.0, f64::NAN, -100.0, 0.0, 100.0, 1.0, 1.0]);
        assert_eq!(sheet.solve(TvmVariable::Rate), Ok(0.0));
        sheet.rate = -500.0;
        assert_eq!(sheet.solve(TvmVariable::Rate), Ok(0.0));
    }

    #[test]
    fn invalid_sheets_are_rejected() {
        let good = [12.0, 5.0, -1000.0, 100.0, 0.0, 12.0, 12.0];
        for (field, value) in [
            (0, f64::NAN),
            (1, f64::INFINITY),
            (2, f64::NAN),
            (1, -1200.0),
            (5, 0.0),
            (6, -2.0),
        ] {
            let mut sheet = good;
            sheet[field] = value;
            assert!(
                matches!(
                    tvm(sheet).solve(TvmVariable::Fv),
                    Err(MathError::InvalidInput(_))
                ),
                "{sheet:?}"
            );
        }
        // Nothing but a positive balance: no rate can offset it.
        assert_eq!(
            tvm([5.0, 0.0, 100.0, 0.0, 0.0, 1.0, 1.0]).solve(TvmVariable::Rate),
            Err(MathError::NoSolution)
        );
    }

    /// Closed forms recomputed independently.
    #[test]
    fn interest() {
        assert_eq!(simple_interest(1000.0, 0.05, 3.0), 150.0);
        close(compound_amount(20000.0, 0.02, 4.0, 3.0), 21233.556237289966);
        close(compound_amount(1000.0, 0.05, 12.0, 3.0), 1161.4722313334678);
        close(continuous_amount(1000.0, 0.05, 10.0), 1648.7212707001281);
        close(continuous_amount(1000.0, 0.05, 3.0), 1161.834242728283);
    }
}
