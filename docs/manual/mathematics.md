# Numerical methods

Everything in `oxicalc-app/src/math` is a pure function: numbers in, numbers or a `MathError` out. This chapter says which method is behind each tool, why it was chosen, and where it ends.

- [Finding roots: Brent's method](#finding-roots-brents-method)
- [Equation solver](#equation-solver)
- [Polynomials](#polynomials)
- [Statistics](#statistics)
- [Finance](#finance)
- [Matrices](#matrices)
- [Graphs](#graphs)

## Finding roots: Brent's method

`roots.rs` · Given two points where a function has opposite signs, Brent's method closes in on the zero between them. It is as safe as halving the interval and usually nearly as fast as Newton's method. The solver, the polynomials and the finance
tools all use this one function.

**Limitation.** It needs a change of sign. Each caller has its own way of finding one.

## Equation solver

`solver.rs`

1. `f = g` becomes `f − g`, parsed once as a tree of floats.
2. If a limit lies across zero from the guess, that interval is searched first.
3. Otherwise Newton's method starts at the guess, with a slope from two neighbouring points. A step that makes things worse is halved. As soon as the sign changes, Brent's method takes over.
4. If Newton gets stuck, the search widens around the guess in doubling steps.
5. A sign change across a pole, such as 1/x at 0, is recognised because the function gets larger there, and rejected.

| Benefits | Limitations |
|---|---|
| No derivative is needed from the user | Finds one solution per run, near the guess |
| Never leaves the limits | Only `x` is accepted as a name |
| Finds solutions where the curve only touches zero | Those have about half the usual digits |

## Polynomials

Coefficients that are all fractions are solved exactly, others numerically.

**Factoring** (`factor.rs`, `modular.rs`, `polynomial.rs`) uses the method of Zassenhaus:

1. Repeated factors are separated by common divisors with the derivative.
2. Each part is factored modulo a prime, for which there are fast methods (Cantor and Zassenhaus).
3. These factors are lifted to a high power of that prime (Hensel), beyond the size any true coefficient can have.
4. Products of them are tried as true factors, the smallest first. A check of one coefficient rules out nearly all wrong ones.

It is complete: what it calls irreducible cannot be factored over the rationals. The number of products to try can grow exponentially, hence the limits of degree 40 and 512 bits. The slowest case found takes 0.2 s.

**Roots** (`radicals.rs`) come from the factors, in which every root is simple:

| Degree of the factor | Written as |
|---|---|
| 1 | A fraction |
| 2 | Always with a square root |
| 3 | With cube roots (Cardano), if there is only one real root. Three irrational ones cannot be written with real roots at all |
| 4 | With square roots (Ferrari), if a helper equation has a rational root |
| Higher | As a decimal |

**Numerically** (`poly.rs`), the derivative is solved first, down to a straight line. Between two neighbouring extremes a polynomial crosses zero at most once, so every root is found, however close together or far out they are. Repeated roots have
about half the digits then, and the card says so.

**Complex roots** are looked for if the setting allows them. A quadratic factor is solved by its formula in the complex domain, which is exact. For higher degrees, `complex_roots.rs` finds all roots at once with the method
of Aberth and Ehrlich: Newton's method, in which the approximations push each other away so that no two end at the same root. It starts on circles whose radii are estimated from the coefficients, and stops where the value drowns in
rounding error. Of 1500 random polynomials up to degree 30, all roots agreed with mpmath to 1 part in 10¹³. Degree 200 takes about 5 ms.

## Statistics

- **Sums** (`mod.rs`) carry along what rounding loses (Neumaier). The deviation is calculated from the distances to the mean and not from Σx² − n·x̄², which loses all digits when the spread is small.
- **Quadratic regression** works on centred data with orthogonal polynomials. The textbook equations were off by 3 in the constant term for the years 2000 to 2020.
- **Exponential and logarithmic regression** fit a straight line to logarithms, as the TI-84 does. **Limitation:** that minimises relative errors, not absolute ones, so the result differs from a direct fit.
- **Distributions** come from `statrs`, except for the normal distribution's CDF, which uses `libm::erfc` for full precision.

## Finance

**TVM.** All five values satisfy one equation: PV + PMT·a + FV·e^(−gN) = 0, with a the value of N payments of 1. OxiCalc works with g, the logarithm of the growth per period. `ln_1p` and `exp_m1` keep full precision for tiny rates, where (1+i)^N − 1
loses digits. The rate has no formula and is searched from 0 outwards, gains before losses.

**IRR** uses the same search. **Amortization** takes each balance from the formula instead of adding up, so nothing drifts over 1200 rows.

| Benefits | Limitations |
|---|---|
| Negative rates work | Payments are at the end of a period only |
| Nothing is rounded in between | Differs by a cent from banks that round every payment |
| | Several IRRs are possible; the one closest to 0 is shown |

## Matrices

`matrix/mod.rs` tries the exact method and falls back to floats.

| | Exact (`exact.rs`) | Floats (`float.rs`) |
|---|---|---|
| Method | Elimination without fractions (Bareiss) for rational entries; ordinary elimination with square roots | LU factorization by `nalgebra` |
| Singular | The determinant is 0 | The condition number reaches 1/(n·ε): no digit of the inverse would be right |
| RREF | No tolerance | Entries below max(m, n)·ε·‖A‖ count as 0, as in MATLAB |

Bareiss' method keeps every intermediate value a whole number of known size. It is about five times as fast as calculating with fractions.

**Why not look at the pivots to find singular matrices?** That was tried. Rounding noise hid up to 3 % of singular random matrices, whereas the condition number separated all of them.

**Limitations.** Ten rows and columns; the slowest exact 10×10 inverse found takes 30 ms. A float matrix is converted to `nalgebra`'s form and back, which costs about a microsecond. An almost singular matrix is calculated without a warning.

## Graphs

- **Sampling** (`curve.rs`): one value per column of pixels. Where neighbours are more than two pixels apart, the steeper half is halved again and again. In a continuous function the step shrinks. If it does not, there is a pole or a jump, and the line
  breaks there. Where only one neighbour is defined, the end of the domain is located the same way.
- **Simplification:** points that lie within a tenth of a pixel of the line are left out. It cannot be seen and makes drawing two to five times as fast.
- **Window** (`window.rs`): grid lines are 1, 2 or 5 times a power of ten apart. Values such as 3·0.1 are shown as 0.3 and not 0.30000000000000004.

- **Slope and area** (`curve.rs`, `plot.rs`): the engine's `deriv` and `integral` around the traced function. What is shaded is sampled per column, like the curve.
- **Limited work:** all curves together may take 24 million steps, and integrals in them have a relative error of 10⁻⁶. Every column gets the same share of two thirds of the steps, so a part that diverges cannot use up what the rest needs. The last third is for looking between the columns. A function that is too long for one sample per pixel gets fewer, but at least 16.
- **Points of interest** (`points.rs`): 500 samples of the curve, its slope, and its distance from the others. A change of sign leads to the point by Brent's method. It counts if the function has really become small there, which it does not at a pole or a jump; an extreme counts if values nearby come close to it. If a round number is as good a root, it is taken.
- **Fit** (`fit.rs`): the range from the least to the greatest of 400 samples. If a value is far beyond the middle nine tenths of them and the function grows more than a hundredfold next to it, it belongs to a pole, and the range ends shortly beyond the middle.

Ten curves take 0.1 to 0.6 ms to sample. Integrals that never converge, in all ten of them, take under 0.1 s. **Limitation:** a spike thinner than a pixel, with both ends at the same height, is not noticed.

### Surfaces

- **Sampling** (`surface.rs`): the corners of 64 by 64 cells. Along the edges between them, breaks and the ends of the domain are found by bisection, as for curves, and so are the places where the surface leaves the plot. The triangles of a cell connect the points around it; where an edge is broken, they form separate pieces.
- **Limited work:** corners share two thirds of the 24 million steps equally, and looking between them gets the rest. Here the functions themselves count as well as their integrals. One that is too long for 64 by 64 cells gets fewer, down to 4 by 4.
- **Projection** (`camera.rs`): parallel, so that depth and everything else is linear over a triangle.
- **Renderer** (`raster.rs`): one sample per pixel with a depth buffer. Each core draws a band of rows. The lines on a surface are not drawn afterwards but found in each pixel from its place on the surface, which makes them smooth and never hides them wrongly.
- **Box** (`frame.rs`): grid lines on the three far sides, and numbers at the edges of its outline.

One surface takes 0.3 to 1.2 ms to sample and 1 to 4 ms to draw at 1200×700 on two cores. Turning the plot only draws again. **Limitations:** what fits between the corners of a cell is not noticed, and outlines are not smoothed.
