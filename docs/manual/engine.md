# The engine

`oxicalc-core` turns text into a number. It has no dependencies and about 5000 lines without its tests, more than half of which are the exact arithmetic.

```mermaid
flowchart LR
    text["#quot;1/3+1/4#quot;"] --> tokenizer --> tokens --> parser --> tree["Expr&lt;V&gt;"] --> eval["eval in a Domain"] --> value["7/12"]
```

## Tokenizer

`tokenizer.rs` splits the text into numbers, names and symbols, each with its position for error messages.

- **Numbers stay text.** Only the numeric domain knows how to read them: `0.1` is 1/10 for the exact one and the nearest binary number for floats.
- **Names are turned into lower case**, except constants in braces, where `{g}` and `{G}` differ.
- The typographic signs `×`, `÷`, `−`, `√` and `π` are accepted, so results and copied formulas can be typed back in.
- `E` starts an exponent only if digits follow. `2E` is therefore 2·e and `2E3` is 2000.

## Parser

`parser.rs` is a [Pratt parser](https://en.wikipedia.org/wiki/Operator-precedence_parser#Pratt_parsing): one short loop in which every operator has a binding power on its left and right. The whole grammar fits in one table:

| Operator | Left | Right |
|---|---|---|
| `+ -` | 1 | 2 |
| `* /` and implied multiplication | 2 | 3 |
| `nPr nCr` | 3 | 4 |
| `^` | 4 | 4, which makes it group from the right |
| `√` in front | | 5 |
| `% !` behind | binds tightest | |

- **Implied multiplication** is decided from the next token: an opening parenthesis, a root or a name starts a new factor. A number after a name does not, so `x2` stays an error.
- **Open parentheses** are closed by the end of the input.
- **All recursion** passes through one function, `expression`. One depth check there protects the stack from nesting. The height of the tree is counted too, because a flat chain such as `1+1+1` recurses when it is evaluated.

The result is `Expr<V>`, a tree that already holds values of the domain instead of text. Evaluating it thousands of times, as graphs do, never reads a number again. `bind` replaces variables by their
values for the same reason, and `check_variables` finds unknown names before a long calculation starts.

**Benefits.** The parser is about 300 lines, has no build step, and its rules can be changed in one place. **Limitations.** It stops at the first error, and there is no formal grammar file to
generate other tools from.

## Domains

The parser and evaluator do not know what a number is. They work with any type that implements `Domain`:

```rust
pub trait Domain {
    type Constant: Clone;
    type Value: Clone;
    fn literal(text: &str) -> Option<Self::Constant>;
    fn pi() -> Option<Self::Constant>;
    fn e() -> Option<Self::Constant>;
    fn imaginary_unit() -> Option<Self::Constant> { None }
    fn constant(constant: &Self::Constant) -> Self::Value;
    fn integer(value: i32) -> Self::Value;
    fn sign(x: &Self::Value) -> Result<Ordering, CalcError>;
    fn unary(op: UnaryOp, x: &Self::Value) -> Result<Self::Value, CalcError>;
    fn binary(op: BinaryOp, a: &Self::Value, b: &Self::Value) -> Result<Self::Value, CalcError>;
    fn call(function: Function, args: &[Self::Value], angle: AngleUnit) -> Result<Self::Value, CalcError>;
    fn calculus(calculus: &Calculus<Self::Constant>, scope: &Scope<Self::Value>) -> Result<Self::Value, CalcError>;
}
```

A tree holds constants. They are the domain's values, except in `Dual`, which can so evaluate a tree of the domain below it.

`call` receives the angle unit because only the domain can reduce an angle without losing precision.

| | `FloatDomain` | `ExactDomain` | `ComplexDomain` |
|---|---|---|---|
| Value | `f64` | `Number` | `Number` |
| Used for | Graphs, the solver, anything evaluated many times | The input line, panel fields, variables, matrices | The input line and panel fields with complex results on |
| `i` | A variable | A variable | The imaginary unit |
| One value of a graphed function | 34 to 51 ns | | |
| `1/3+5/7`, parsing included | | about 0.5 µs | the same |

The times were measured on the maintainer's desktop computer with `cargo bench -p oxicalc-core`.

**Benefit.** The exact arithmetic was added in version 0.9 without touching the tokenizer, the parser or the evaluator. **Limitation.** A domain cannot add operators or functions of its own.

### Floats done carefully

- **Degrees** are reduced to within 45° before they are converted to radians. Every step of that is exact, so `cos(90)` is 0 and `sin(1E10)` is still correct.
- **Factorials and permutations** carry an error term along, which keeps 170! correctly rounded.
- **Combinations** round every partial result, which is a whole number by nature.
- **`nthroot`** adds one step of Newton's method, because 1/3 is not exact: ∛64 would be 3.9999999999999996.

## Exact arithmetic

`exact/` represents a real value in one of four ways, and a complex one by two of those:

```rust
pub enum Number {
    Exact(Rational),   // 5/6
    Root(Box<Surd>),   // (1+√5)/2
    Pi(Rational),      // 2π/3
    Float(f64),        // everything else
    Complex(Box<Complex>),
}
```

Each operation first tries to stay exact and otherwise falls back to `FloatDomain`, starting from the nearest floats. Nothing is lost by trying: a result that is not exact is the same as before, or better.

| Module | Content |
|---|---|
| `natural` | Magnitudes of any size, as 64-bit digits: school multiplication, Knuth's division, Lehmer's gcd |
| `integer` | Signed integers. Up to 64 bits they are stored inline, without the heap |
| `rational` | Fractions in lowest terms |
| `surd` | Sums of up to four square roots over a common denominator |
| `enclosure` | Signs, order and rounding of irrational numbers |
| `trigonometry` | Tables of the angles whose sine, cosine or tangent is a sum of square roots |
| `complex` | The complex domain |
| `written` | Reading a number as it was written |

**Why sums of four terms?** Two different roots √a and √b need 1, √a, √b and √ab. Any calculation with two roots stays within that form, and so do all exact trigonometric values.

**How is the sign of 1 + √2 − √3 decided?** Floats could be wrong when large parts cancel. `enclosure` puts the number between two integers over a power of two and doubles the precision until both ends agree. That always ends, because a sum
of different square roots is only zero if it has no terms.

**Which angles are exact?** Sine and cosine at multiples of 15° and at those multiples of 18° that need no nested root, and tangents at multiples of 7.5°. These are all there are among rational degrees (D-072).

**Limits keep it fast.** Fractions stop at 10 000 bits and numbers with roots at 1000. A power is refused by its expected size before it is computed. The slowest line of 1024 characters that was found takes about 0.1 s.

| Benefits | Limitations |
|---|---|
| `1/3*3` is 1 and `√2²` is 2 | Cube roots, logarithms and e are not exact |
| No C library, so it builds for Android and iOS without trouble | About 2200 lines of our own to maintain |
| Small fractions are three times as fast as with GMP, because they stay off the heap | Beyond a few thousand digits GMP would win, which is why there is a limit |

It was checked against `num-bigint`, SymPy and mpmath with hundreds of thousands of random calculations.

## Complex numbers

`ComplexDomain` works with the same `Number`. It leaves everything to `ExactDomain` unless an operand is complex, or a function has no real result, such as the root of a negative number.

- **Two real parts.** Each is exact or a float on its own. An exact 0 counts as nothing: multiplied by a float it stays 0, and added to one it changes nothing. That is why `i*e` has no real part, and not one of 0.0.
- **No imaginary part, no complex number.** `Number::complex` returns the real part then, so (1+i)(1−i) is an ordinary 2. If a part overflows, the whole number does.
- **Powers** with whole and half exponents are products and square roots, which stay exact. All others use r^c·e^(−dθ) as the size and cθ + d·ln r as the angle. The angle is an exact multiple of π where the tables know it, so `(-8)^(1/3)` is 1+√3i.
- **e** is only known as a float. A power of exactly that float is calculated as `exp`; otherwise `e^(iπ)` would miss −1 by 10⁻¹⁶.
- **Inverse sine, cosine and tangent** use Kahan's formulas, which keep their digits near ±1 and ±i, where the usual ones with logarithms cancel.
- **The other domains refuse complex numbers** with `NonReal`. As floats they are NaN, but `min` and `max` ignore a NaN.

It was compared with mpmath on 45 000 random expressions, in degrees and in radians. They only differed where a result lies exactly on a cut because π is exact here.

## Derivatives and integrals

Functions get values, but `deriv` and `integral` need the expression. They are a node of their own in the tree, `Expr::Calculus`, with a body, the name of its variable, and where to evaluate. `bind` and `check_variables` leave that name alone inside of the body, and evaluating
looks it up from the inside out.

**Derivatives** (`dual.rs`) are automatic: `Dual<D>` is a domain over any other one, whose values carry their slope along. Each operation applies the rule for its slope, with the operations of `D`. So `ExactDomain` gives exact slopes without another line of code, and `Dual<Dual<D>>` gives
second derivatives.

- **A missing slope is not a slope of 0.** What does not depend on the variable has none, which saves work and lets `abs(0)` or `5!` be used in a derivative.
- **Where the value exists and the rule fails,** there is no derivative: 1/(2√x) divides by zero at 0. At kinks and jumps the rules ask `Domain::sign`.
- **The types would never end** if `Dual<D>` calculated derivatives itself, because that takes `Dual<Dual<D>>`. A nested one is therefore refused, unless it does not depend on the variable: then `D` calculates it.

**Integrals** (`quadrature.rs`) are calculated with floats, by the rule of Gauss and Kronrod with 10 and 21 points. The difference between the two tells the error. The parts with more than their share of it are halved, until the sum is within 10⁻¹¹ of ∫|f|.

- **A substitution** (Kahan's, from the HP-34C) flattens both ends, so that 1/√x becomes a constant.
- **A point without a value** becomes the end of two parts, which gets the same treatment. More than ten of them mean that the function is undefined on a part of the way.
- **The ends of each part are checked** against the polynomial through its points. A jump between the last point and the end would otherwise go unnoticed.
- **Where floats are too coarse** to tell places apart, the integral is refused. A pole looks like a harmless staircase there.

**Effort.** Integrals inside of each other multiply their work: five of them take 21⁵ values at least. Everything that is calculated together shares an `Effort`, a number of steps that each value costs. It belongs to the `Scope`, next to the variables. Steps are counted, not timed, so a result does not depend
on the device.

| | Time |
|---|---|
| `deriv(x^3/3,x,2/3)`, exact, parsing included | 1.2 µs |
| `integral(x^2,x,0,1)` | 1.3 µs |
| `integral(sin(1000x),x,0,10)`, 1600 periods | 2.4 ms |
| The slowest derivative found, 1024 characters | 0.22 s |
| An integral that runs out of steps | 0.2 s |

These were measured on two cloud cores. About 110 000 random derivatives and over 20 000 integrals were compared with mpmath.

## Errors

`CalcError` lists everything that can go wrong. Errors of reading carry a position, to which the app moves the caret. Overflow and missing real results are not errors here but `inf` and `NaN`, as usual for floats; the app turns them into messages.

## Adding a function

1. Add a variant to `Function` in `function.rs`, its name in `from_name`, and its number of arguments in `check_arity` if it is not one.
2. Implement it in `FloatDomain::call`.
3. If some results are exact, add them to `exact_call` in `exact/mod.rs`. Returning `None` means "use the floats".
4. Say in `ComplexDomain::call` what it does with complex numbers.
5. Add rows with a published source to `tests/golden.rs`.
6. Give it a key in `keypad.rs`, if it deserves one, and a line in the [reference](reference.md#functions).
