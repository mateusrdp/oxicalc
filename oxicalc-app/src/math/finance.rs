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
        let growth = growth_near_zero(&balance).ok_or(MathError::NoSolution)?;
        Ok(100.0 * self.cpy * (growth * self.ppy / self.cpy).exp_m1())
    }
}

/// The log-growth closest to zero at which `balance` vanishes, trying gains
/// before losses.
fn growth_near_zero(balance: &dyn Fn(f64) -> Option<f64>) -> Option<f64> {
    for direction in [1.0_f64, -1.0] {
        let mut near = 0.0_f64;
        let mut far = 1e-3 * direction;
        while far.abs() <= MAX_GROWTH && balance(far).is_some() {
            if let Some(root) = brent(balance, near, far) {
                return Some(root.x);
            }
            near = far;
            far *= 2.0;
        }
    }
    None
}

/// Net present value of one flow per period, the first of them now. `rate` is
/// a fraction per period.
pub fn npv(rate: f64, flows: &[f64]) -> Result<f64, MathError> {
    if rate <= -1.0 {
        return Err(MathError::InvalidInput("RATE LOSES MORE THAN EVERYTHING"));
    }
    Ok(discounted(1.0 / (1.0 + rate), flows))
}

/// Sum of the flows, each multiplied by `factor` once per period of waiting.
fn discounted(factor: f64, flows: &[f64]) -> f64 {
    flows
        .iter()
        .rev()
        .fold(0.0, |sum, flow| sum * factor + flow)
}

/// Internal rate of return per period as a fraction. Flows that change sign
/// more than once can have several; this is the one closest to zero.
pub fn irr(flows: &[f64]) -> Option<f64> {
    let gains = flows.iter().any(|&flow| flow > 0.0);
    let losses = flows.iter().any(|&flow| flow < 0.0);
    if !(gains && losses) {
        return None;
    }
    let balance = |g: f64| Some(discounted((-g).exp(), flows)).filter(|v| v.is_finite());
    growth_near_zero(&balance).map(f64::exp_m1)
}

/// Periods until the undiscounted flows have paid back what came before, with
/// a flow spread evenly over its period.
pub fn payback(flows: &[f64]) -> Option<f64> {
    let (&first, later) = flows.split_first()?;
    if first >= 0.0 {
        return None;
    }
    let mut total = first;
    for (period, flow) in later.iter().enumerate() {
        if total + flow >= 0.0 {
            return Some(period as f64 - total / flow);
        }
        total += flow;
    }
    None
}

/// Longest schedule worked out, in rows.
const MAX_ROWS: f64 = 1200.0;

fn is_row_count(value: f64) -> bool {
    value.fract() == 0.0 && (1.0..=MAX_ROWS).contains(&value)
}

/// A loan repaid in equal payments at the end of each period.
pub struct Loan {
    sheet: Tvm,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Repayment {
    pub number: usize,
    pub interest: f64,
    pub principal: f64,
    /// Still owed after the payment.
    pub balance: f64,
}

impl Loan {
    /// `rate` is the nominal annual rate in percent, compounded per payment.
    pub fn new(amount: f64, rate: f64, payments: f64, per_year: f64) -> Result<Self, MathError> {
        if !is_row_count(payments) {
            return Err(MathError::InvalidInput("PAYMENTS MUST BE 1 TO 1200"));
        }
        let mut sheet = Tvm {
            n: payments,
            rate,
            pv: amount,
            pmt: 0.0,
            fv: 0.0,
            ppy: per_year,
            cpy: per_year,
        };
        sheet.pmt = sheet.solve(TvmVariable::Pmt)?;
        Ok(Self { sheet })
    }

    pub fn payment(&self) -> f64 {
        -self.sheet.pmt
    }

    /// Owed after `payments` payments, from the closed form: adding up rounded
    /// interest would drift over a long loan.
    fn balance(&self, payments: usize) -> Result<f64, MathError> {
        if payments as f64 == self.sheet.n {
            return Ok(0.0);
        }
        let sheet = Tvm {
            n: payments as f64,
            ..self.sheet
        };
        sheet.solve(TvmVariable::Fv).map(|owed| -owed)
    }

    /// The payments `from` to `to`, both included.
    pub fn schedule(&self, from: f64, to: f64) -> Result<Vec<Repayment>, MathError> {
        if !(is_row_count(from) && is_row_count(to) && from <= to && to <= self.sheet.n) {
            return Err(MathError::InvalidInput("NO SUCH PAYMENTS"));
        }
        let (from, to) = (from as usize, to as usize);
        let mut before = self.balance(from - 1)?;
        (from..=to)
            .map(|number| {
                let balance = self.balance(number)?;
                let principal = before - balance;
                before = balance;
                Ok(Repayment {
                    number,
                    interest: self.payment() - principal,
                    principal,
                    balance,
                })
            })
            .collect()
    }
}

/// How an asset loses its value over the years.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Depreciation {
    StraightLine,
    /// `factor` times the straight-line rate on what is left; 2 is double
    /// declining balance.
    DecliningBalance {
        factor: f64,
    },
    SumOfYears,
}

impl Depreciation {
    /// The charge of every year. The book value never falls below `salvage`.
    pub fn charges(self, cost: f64, salvage: f64, life: f64) -> Result<Vec<f64>, MathError> {
        if !is_row_count(life) {
            return Err(MathError::InvalidInput("LIFE MUST BE 1 TO 1200 YEARS"));
        }
        if !(0.0..=cost).contains(&salvage) {
            return Err(MathError::InvalidInput("SALVAGE MUST BE 0 TO COST"));
        }
        if matches!(self, Self::DecliningBalance { factor } if factor.is_nan() || factor <= 0.0) {
            return Err(MathError::InvalidInput("RATE MUST BE > 0"));
        }
        let loss = cost - salvage;
        let mut book = cost;
        Ok((0..life as usize)
            .map(|year| match self {
                Self::StraightLine => loss / life,
                Self::SumOfYears => loss * (life - year as f64) / (life * (life + 1.0) / 2.0),
                Self::DecliningBalance { factor } => {
                    let charge = (book * factor / life).min(book - salvage);
                    book -= charge;
                    charge
                }
            })
            .collect())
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

    #[track_caller]
    fn cents(got: f64, want: f64) {
        assert!((got - want).abs() < 0.005, "got {got}, want {want}");
    }

    /// Examples from Microsoft's documentation of Excel's NPV, which discounts
    /// the first flow too, and IRR (published as −2.1 % and 8.7 %).
    #[test]
    fn cash_flows() {
        let flows = [0.0, -10000.0, 3000.0, 4200.0, 6800.0];
        cents(npv(0.1, &flows).unwrap(), 1188.44);
        let mut flows = vec![-70000.0, 12000.0, 15000.0, 18000.0, 21000.0];
        assert!((irr(&flows).unwrap() + 0.021).abs() < 5e-4);
        flows.push(26000.0);
        let rate = irr(&flows).unwrap();
        assert!((rate - 0.087).abs() < 5e-4);
        assert!(npv(rate, &flows).unwrap().abs() < 1e-8);
        assert_eq!(payback(&flows), Some(4.0 + 4000.0 / 26000.0));
        assert_eq!(irr(&[-1.0, -2.0]), None);
        assert_eq!(payback(&[-3.0, 1.0]), None);
        assert_eq!(payback(&[-3.0, 1.0, 2.0]), Some(2.0));
        assert!(npv(-1.0, &flows).is_err());
    }

    /// Example from Microsoft's documentation of CUMIPMT and CUMPRINC:
    /// 125 000 at 9 % over 30 years, the second year.
    #[test]
    fn repayments() {
        let loan = Loan::new(125000.0, 9.0, 360.0, 12.0).unwrap();
        let year = loan.schedule(13.0, 24.0).unwrap();
        cents(year.iter().map(|row| row.interest).sum(), 11135.23);
        cents(year.iter().map(|row| row.principal).sum(), 934.11);
        let all = loan.schedule(1.0, 360.0).unwrap();
        close(all[0].interest, 937.5);
        assert_eq!(all[359].balance, 0.0);
        let free = Loan::new(1200.0, 0.0, 12.0, 12.0).unwrap();
        close(free.payment(), 100.0);
        close(free.schedule(6.0, 6.0).unwrap()[0].balance, 600.0);
        assert!(loan.schedule(5.0, 4.0).is_err());
        assert!(Loan::new(1.0, 5.0, 2.5, 12.0).is_err());
    }

    /// Examples from Microsoft's documentation of SLN, SYD and DDB.
    #[test]
    fn depreciation() {
        let line = Depreciation::StraightLine;
        assert_eq!(line.charges(30000.0, 7500.0, 10.0).unwrap(), [2250.0; 10]);
        let years = Depreciation::SumOfYears
            .charges(30000.0, 7500.0, 10.0)
            .unwrap();
        cents(years[0], 4090.91);
        cents(years[9], 409.09);
        let double = Depreciation::DecliningBalance { factor: 2.0 };
        let years = double.charges(2400.0, 300.0, 10.0).unwrap();
        cents(years[0], 480.0);
        cents(years[9], 22.12);
        close(years.iter().sum(), 2100.0);
        assert!(line.charges(100.0, 200.0, 5.0).is_err());
        assert!(line.charges(100.0, 0.0, 0.0).is_err());
    }
}
