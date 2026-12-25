//! Numerical integration: the adaptive method of Gauss and Kronrod, on floats.
//!
//! The rule and its error estimate are those of QUADPACK's `dqk21` (Piessens et al.,
//! 1983). Before it, a substitution takes the edge off singular ends, as in the
//! calculators of Hewlett-Packard (Kahan, 1980).

use crate::error::CalcError;

/// Places at which the rule looks, relative to the middle, from the outside in. Every
/// second one belongs to Gauss' rule with 10 points.
const NODES: [f64; 10] = [
    0.995_657_163_025_808_1,
    0.973_906_528_517_171_7,
    0.930_157_491_355_708_2,
    0.865_063_366_688_984_5,
    0.780_817_726_586_416_9,
    0.679_409_568_299_024_4,
    0.562_757_134_668_604_7,
    0.433_395_394_129_247_2,
    0.294_392_862_701_460_2,
    0.148_874_338_981_631_22,
];
const KRONROD_WEIGHTS: [f64; 10] = [
    0.011_694_638_867_371_874,
    0.032_558_162_307_964_725,
    0.054_755_896_574_351_995,
    0.075_039_674_810_919_96,
    0.093_125_454_583_697_6,
    0.109_387_158_802_297_64,
    0.123_491_976_262_065_84,
    0.134_709_217_311_473_34,
    0.142_775_938_577_060_09,
    0.147_739_104_901_338_49,
];
const KRONROD_MIDDLE: f64 = 0.149_445_554_002_916_9;
const GAUSS_WEIGHTS: [f64; 5] = [
    0.066_671_344_308_688_14,
    0.149_451_349_150_580_6,
    0.219_086_362_515_982_04,
    0.269_266_719_309_996_35,
    0.295_524_224_714_752_9,
];

/// Weights that give the value at an end of a piece, as the polynomial through all points
/// has it: for the nodes on the side of that end, on the other side, and in the middle.
const NEAR_WEIGHTS: [f64; 10] = [
    1.4519157452043354,
    -0.704885368800862,
    0.42270675752632075,
    -0.2973304121440102,
    0.22908207321981036,
    -0.18449348950793468,
    0.15228044438094668,
    -0.1280430297573559,
    0.10909885309779642,
    -0.0936192483448126,
];
const FAR_WEIGHTS: [f64; 10] = [
    0.003159577455741209,
    -0.009318022917369455,
    0.015295591421297048,
    -0.02151174352157006,
    0.028195322214622166,
    -0.035218834383130594,
    0.04260645263295047,
    -0.05061392739735705,
    0.05947261579936957,
    -0.06935636207363793,
];
const MIDDLE_WEIGHT: f64 = 0.08057700589485046;

/// What the rule costs for each point besides the function, in steps of an effort.
pub const STEPS_PER_POINT: u64 = 8;

/// Halvings of the same place before giving up. A singularity such as x^-0.9 takes 180.
const MAX_ROUNDS: usize = 200;
/// Enough for about 3000 periods of a sine.
const MAX_PIECES: usize = 2000;
/// Places without a value before the function counts as having none on a part of the way.
/// A single point is met once, because the pieces end there afterwards.
const MAX_UNDEFINED: usize = 10;
/// Rounding errors of a sum, relative to the sum of the magnitudes. A smaller result has
/// no correct digit: it is what is left of an integral of 0.
const NOISE: f64 = 1e-15;

/// A stretch of x on which x = from + (to − from)·s²(3−s)/4, with s from 0 to 2. The
/// slope of that is 0 at both ends, which turns 1/√x into a constant.
#[derive(Debug, Clone, Copy)]
struct Stretch {
    from: f64,
    to: f64,
}

impl Stretch {
    /// Each half is measured from its own end, to keep all digits there.
    fn x(self, s: f64) -> f64 {
        let part = |s: f64| (self.to - self.from) * s * s * (3.0 - s) / 4.0;
        if s <= 1.0 {
            self.from + part(s)
        } else {
            self.to - part(2.0 - s)
        }
    }

    /// Whether there are enough floats from one place to the other.
    fn can_resolve(self, start: f64, end: f64) -> bool {
        // x is rounded once relative to the end that it is measured from.
        let step = f64::EPSILON * self.from.abs().max(self.x(end).abs());
        (self.x(end) - self.x(start)).abs() > LEAST_STEPS * step
    }

    /// The size of dx/ds. Which way a stretch runs does not matter to its integral.
    fn slope(self, s: f64) -> f64 {
        (self.to - self.from).abs() * 0.75 * s * (2.0 - s)
    }

    fn reversed(self) -> Self {
        Self {
            from: self.to,
            to: self.from,
        }
    }
}

/// Where a piece is not wider than this many of the steps between floats, the function is
/// a staircase, and even a pole looks flat.
const LEAST_STEPS: f64 = 100.0;

/// A part of a stretch, from one s to another, and what the rule says about it.
#[derive(Debug, Clone, Copy)]
struct Piece {
    stretch: Stretch,
    start: f64,
    end: f64,
    integral: f64,
    /// The integral of |f|, which errors are relative to.
    magnitude: f64,
    error: f64,
}

/// What a function gave instead of a finite number.
type Reason = Result<f64, CalcError>;

/// A place where the function has no finite value.
struct Undefined {
    x: f64,
    reason: Reason,
}

/// The pieces that make up the interval so far.
struct Pieces<F> {
    f: F,
    list: Vec<Piece>,
    /// Places without a value that were met.
    undefined: usize,
}

impl<F: Fn(f64) -> Result<f64, CalcError>> Pieces<F> {
    /// Add a piece, or two that leave out a point without a value. That goes on for
    /// [`MAX_UNDEFINED`] points at most.
    fn add(&mut self, stretch: Stretch, start: f64, end: f64) -> Result<(), Reason> {
        let Undefined { x, reason } = match estimate(&self.f, stretch, start, end) {
            Ok(piece) => {
                self.list.push(piece);
                return Ok(());
            }
            Err(undefined) => undefined,
        };
        self.undefined += 1;
        // What concerns more than a point, such as the end of the effort, ends the
        // integrals around this one too.
        let is_local = reason.as_ref().map_or_else(CalcError::is_local, |_| true);
        if !is_local || self.undefined > MAX_UNDEFINED {
            return Err(reason);
        }
        let (from, to) = (stretch.x(start), stretch.x(end));
        if x == from || x == to {
            // Floats have no numbers in between to get closer with.
            return Err(Err(CalcError::NoConvergence));
        }
        self.add(Stretch { from, to: x }, 0.0, 2.0)?;
        self.add(Stretch { from: x, to }, 0.0, 2.0)
    }

    fn total(&self, part: fn(&Piece) -> f64) -> f64 {
        self.list.iter().map(part).sum()
    }

    fn refine(&mut self, tolerance: f64) -> Result<f64, Reason> {
        for _ in 0..MAX_ROUNDS {
            let integral = self.total(|piece| piece.integral);
            let magnitude = self.total(|piece| piece.magnitude);
            let allowed = tolerance * magnitude;
            if self.total(|piece| piece.error) <= allowed {
                let is_noise = integral.abs() <= NOISE * magnitude;
                return Ok(if is_noise { 0.0 } else { integral });
            }
            let count = self.list.len();
            if count > MAX_PIECES || !magnitude.is_finite() {
                break;
            }
            // At least one piece is not below the average, so every round gets closer.
            let share = allowed / count as f64;
            for piece in std::mem::take(&mut self.list) {
                if piece.error < share {
                    self.list.push(piece);
                    continue;
                }
                let Piece {
                    stretch,
                    start,
                    end,
                    ..
                } = piece;
                if end > 1.0 {
                    // Floats are finest around 0, so each half counts from its own end.
                    self.add(stretch, 0.0, 1.0)?;
                    self.add(stretch.reversed(), 0.0, 1.0)?;
                    continue;
                }
                if !stretch.can_resolve(start, end) {
                    return Err(Err(CalcError::NoConvergence));
                }
                let middle = start.midpoint(end);
                self.add(stretch, start, middle)?;
                self.add(stretch, middle, end)?;
            }
        }
        Err(Err(CalcError::NoConvergence))
    }
}

/// The integral of `f` from `from` to `to`. A single point without a value does not
/// matter; a function that has none on a part of the way gives what it gives there.
pub fn integrate(
    f: impl Fn(f64) -> Result<f64, CalcError>,
    from: f64,
    to: f64,
    tolerance: f64,
) -> Result<f64, CalcError> {
    if from.is_nan() || to.is_nan() {
        return Err(CalcError::NonReal);
    }
    if !(to - from).is_finite() {
        return Err(CalcError::DomainError);
    }
    if from == to {
        return Ok(0.0);
    }
    let mut pieces = Pieces {
        f,
        list: Vec::new(),
        undefined: 0,
    };
    let integral = pieces
        .add(Stretch { from, to }, 0.0, 2.0)
        .and_then(|()| pieces.refine(tolerance))
        .or_else(|reason| reason)?;
    Ok(if from < to { integral } else { -integral })
}

/// Both rules on one piece. How much they differ tells the error.
fn estimate(
    f: &impl Fn(f64) -> Result<f64, CalcError>,
    stretch: Stretch,
    start: f64,
    end: f64,
) -> Result<Piece, Undefined> {
    let (middle, half) = (start.midpoint(end), (end - start) / 2.0);
    let at = |s: f64| {
        let x = stretch.x(s);
        match f(x) {
            Ok(y) if y.is_finite() => Ok(y * stretch.slope(s)),
            reason => Err(Undefined { x, reason }),
        }
    };
    let center = at(middle)?;
    let mut values = [(0.0, 0.0); NODES.len()];
    let mut kronrod = KRONROD_MIDDLE * center;
    let mut magnitude = kronrod.abs();
    let mut gauss = 0.0;
    for (index, node) in NODES.iter().enumerate() {
        let (left, right) = (at(middle - half * node)?, at(middle + half * node)?);
        let weight = KRONROD_WEIGHTS[index];
        kronrod += weight * (left + right);
        magnitude += weight * (left.abs() + right.abs());
        if index % 2 == 1 {
            gauss += GAUSS_WEIGHTS[index / 2] * (left + right);
        }
        values[index] = (left, right);
    }
    // A jump beyond the outermost points would escape both rules.
    let mut missed = 0.0;
    for (end, is_right) in [(start, false), (end, true)] {
        // Where dx/ds is 0, not much can be missed, and singularities belong there.
        let is_edge = end != 0.0 && end != 2.0;
        if let Some(actual) = is_edge.then(|| at(end).ok()).flatten() {
            let mut expected = MIDDLE_WEIGHT * center;
            for (index, (left, right)) in values.into_iter().enumerate() {
                let (near, far) = if is_right {
                    (right, left)
                } else {
                    (left, right)
                };
                expected += NEAR_WEIGHTS[index] * near + FAR_WEIGHTS[index] * far;
            }
            missed += (1.0 - NODES[0]) * (actual - expected).abs();
        }
    }
    // How far the function strays from its mean says how much the difference means.
    let mean = kronrod / 2.0;
    let spread = KRONROD_MIDDLE * (center - mean).abs()
        + KRONROD_WEIGHTS
            .iter()
            .zip(values)
            .map(|(weight, (left, right))| weight * ((left - mean).abs() + (right - mean).abs()))
            .sum::<f64>();
    let difference = (kronrod - gauss).abs();
    let error = if spread > 0.0 {
        let ratio = 200.0 * difference / spread;
        spread * (ratio * ratio.sqrt()).min(1.0)
    } else {
        difference
    };
    Ok(Piece {
        stretch,
        start,
        end,
        integral: kronrod * half,
        magnitude: magnitude * half,
        // Below this, rounding decides what the rules differ by.
        error: (error + missed).max(50.0 * f64::EPSILON * magnitude) * half,
    })
}
