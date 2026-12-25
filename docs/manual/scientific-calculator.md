# Scientific calculator

Choose **ƒ**, then **√**. This is the scientific calculator proper: write an expression in one line and press **Enter**.

- [Before you start](#before-you-start)
- [Trigonometry](#trigonometry)
- [Exact results](#exact-results)
- [Logarithms and exponentials](#logarithms-and-exponentials)
- [Powers and roots](#powers-and-roots)
- [Complex numbers](#complex-numbers)
- [Counting: factorial, nPr, nCr](#counting-factorial-npr-ncr)
- [Rounding, absolute value, minimum, maximum](#rounding-absolute-value-minimum-maximum)
- [Exponents and notation](#exponents-and-notation)
- [Constants](#constants)
- [Variables](#variables)
- [Solving equations](#solving-equations)
- [Polynomials](#polynomials)
- [Derivatives and integrals](#derivatives-and-integrals)

## Before you start

- **Function keys** type the name and an opening parenthesis: **sin** gives `sin(`. Close the parenthesis when something
  follows; at the end of the line it closes itself.
- **`×` before a function, a name or a parenthesis** may be left out: `25tan(38)`, `2π`, `3(x+1)`.
- **Order:** functions and parentheses first, then `%` and `!`, then `^`, `nPr` and `nCr`, `×` and `÷`, and last `+` and `−`.
  `-3^2` is −9. `1/2π` is π/2; write `1/(2π)` for the other meaning.
- **`ans`** is the last result. **↑** brings back earlier lines. **Esc** or **AC** clears.
- **The settings row** shows the angle unit (**360°** or **2π**), the form of results (**0.5** or **½**) and the notation. Click to change them.
  The examples say which setting they need; where nothing is said, any will do.

## Trigonometry

| Key | Type | Gives |
|---|---|---|
| **sin**, **cos**, **tan** | `sin(30)` | The ratio of two sides for an angle |
| **asin**, **acos**, **atan** | `atan(1/12)` | The angle for a ratio |

In a right triangle, the sine is opposite ÷ hypotenuse, the cosine adjacent ÷ hypotenuse, and the tangent opposite ÷ adjacent. Use a
function to get a length from an angle, and an inverse to get the angle from lengths.

- `asin` and `acos` take values from −1 to 1. The results lie between −90° and 90° for `asin` and `atan`, and between 0° and 180° for `acos`.
- `tan(90)` has no value and gives `ERR: DOMAIN`.
- In degrees, angles are reduced exactly first, so `cos(90)` is 0 and not 0.00000000000000006.

### Example: a tree and a ramp

**The setting.** You stand 25 m from a tree and see its top 38° above the horizontal. Your eyes are 1.6 m above the ground. How tall is the tree?
Later you build a wheelchair ramp that rises 1 m over 12 m. What is its angle?

**The solution.** The tree above eye level is opposite the angle and the distance is adjacent to it, so its height is 25·tan 38° plus 1.6 m. For the
ramp, rise and run are known, and the angle is the inverse tangent of 1/12.

**With the calculator.** The settings row has to show **360°**.

1. Type `25tan(38)+1.6` and press **Enter**. This time the parenthesis has to be closed, because `+1.6` is not part of the angle.
2. Type `atan(1/12)` and press **Enter**.

<img width="300" src="images/sci-trig.png" alt="25tan(38)+1.6 = 21.13214066 and atan(1/12) = 4.763641691">

**The answer.** The tree is 21.1 m tall. The ramp rises at 4.8°.

## Exact results

Set the results to **½** with **a/b** or **Ctrl+F**. A result is then written as a fraction, with square roots or as a multiple of π, whenever it is exactly that.

| Stays exact | Examples |
|---|---|
| Fractions, with up to about 3000 digits | `1/3+0.5` = 5/6 |
| Square roots, and sums of up to four of them | `sqrt(8)` = 2√2, `1/(√2+√3)` = -√2+√3 |
| Multiples of π | `3π/4+π/12` = 5π/6 |
| Sine and cosine of multiples of 15° and of some multiples of 18°, tangent of multiples of 7.5° | `cos(30)` = √3/2 |
| Inverses of these | in radians, `atan(1)` = π/4 |
| Factorials, nPr, nCr, powers, up to about 3000 digits | `200!/198!` = 39800 |
| Logarithms of powers of ten | `log(1/100)` = -2 |

Anything else, such as `ln(2)` or a cube root of 2, becomes a decimal with about 15 digits, of which ten are shown. So does a calculation with a
[constant in braces](#constants), because most constants are measured. An exact result over 400 digits long is shown as a decimal, too.

### Example: cutting a shelf, and choosing a spanner

**The setting.** A cabinet is 23⅝ inches high inside and gets two shelves, each ¾ inch thick, that divide it into three equal openings. How high is each opening?
You also need the width across the corners of a 24 mm hexagon nut, to see whether a socket fits.

**The solution.** Take the two shelves off the height and divide by 3. A hexagon measures its flat width divided by cos 30° across the corners.

**With the calculator.** Results **½**, angles **360°**.

1. Type `(23+5/8-2*3/4)/3` and press **Enter**. A mixed number is a sum: 23⅝ is `23+5/8`, in parentheses if something is multiplied with it.
2. Type `24/cos(30)` and press **Enter**.
3. Press **a/b** to see the decimals, and again to go back.

<img width="300" src="images/sci-exact.png" alt="With fractions switched on: 59/8, 16√3, and 1/(√2+√3) = -√2+√3">

**The answer.** Each opening is 59/8 = 7⅜ inches, which you find on the tape measure right away. The nut measures 16√3 mm, or 27.7 mm.

## Logarithms and exponentials

| Key | Type | Meaning |
|---|---|---|
| **ln** | `ln(5)` | Natural logarithm: e to which power is 5? |
| **log** | `log(1000)` | Logarithm to base 10 |
| **eˣ** | `exp(2)` | e to a power. `e^2` works as well |
| **10ˣ** | `10^(3)` | 10 to a power |

For another base b, divide: log₂ 10 is `ln(10)/ln(2)`. Logarithms take numbers above 0.

### Example: four questions from science

**The setting and the solution.**

1. *Earthquakes.* How much more energy does a magnitude 7.8 earthquake release than one of 6.1? The energy grows as 10^(1.5·M), so the ratio is 10^(1.5·(7.8 − 6.1)).
2. *Radiocarbon dating.* A bone has 62 % of its original carbon-14, whose half-life is 5730 years. Its age is −5730·ln 0.62 / ln 2.
3. *Sound.* Four identical machines run instead of one. The level rises by 10·log 4 decibels.
4. *Cooling.* A drink at 22 °C is put into a fridge at 4 °C and cools at 5 % a minute. After 30 minutes it is at 4 + 18·e^(−0.05·30).

**With the calculator.** Type each line and press **Enter**:

1. `10^(1.5(7.8-6.1))`
2. `-5730ln(0.62)/ln(2)`
3. `10log(4)`
4. `4+18exp(-0.05*30)`

<img width="300" src="images/sci-logs.png" alt="The four results: 354.8133892, 3951.751109, 6.020599913 and 8.016342883">

**The answer.** 355 times the energy; about 3950 years; 6 dB louder; 8 °C.

## Powers and roots

| Key | Type | Meaning |
|---|---|---|
| **^** | `2^10` | Power. The exponent may be negative or a fraction |
| **√** | `sqrt(2)` or `√2` | Square root |
| **ⁿ√** | `nthroot(3,8)` | The third root of 8. First which root, then the number |

`√` applies to the one number, name or parenthesis behind it: `√2^2` is (√2)² = 2. `nthroot` with an odd first number also takes negative numbers:
`nthroot(3,-8)` is −2, whereas `(-8)^(1/3)` is `ERR: NONREAL ANS`, or 1+√3i with [complex results](#complex-numbers).

### Example: a cube-shaped tank

**The setting.** A water tank in the shape of a cube has to hold 500 litres. How long are its edges?

**The solution.** A litre is a cubic decimetre, so the edge in decimetres is the cube root of 500.

**With the calculator.** Press **ⁿ√**, then **3 , 5 0 0** and **Enter**.

<img width="300" src="images/sci-roots.png" alt="nthroot(3,500) = 7.93700526">

**The answer.** 7.94 dm, or 79.4 cm.

## Complex numbers

No real number has the square −4, so `sqrt(-4)` normally is `ERR: NONREAL ANS`. Complex numbers have such roots. Switch them on in
**Setup** (**Ctrl+M**) under **Complex results**:

| Choice | `sqrt(-4)` | `3+4i` | Meaning |
|---|---|---|---|
| OFF | `ERR: NONREAL ANS` | `ERR: UNDEFINED` | Real results only. `i` is a variable like any other |
| a+bi | 2i | 3+4i | Real and imaginary part |
| r∠θ | 2∠90° | 5∠53.13010235° | Distance from 0 and angle. The angle follows the angle unit; in radians it has no sign |

While they are on, `i` is the imaginary unit. A value you stored in the variable `i` is kept, but hidden until you switch them off. The two forms differ in the display only:
you type `3+4i` in both.

The keypad of the calculator topic then has five more keys:

| Key | Type | Meaning | For 3+4i |
|---|---|---|---|
| **i** | `i` | The imaginary unit | |
| **z\*** | `conj(z)` | Conjugate: the imaginary part changes its sign | 3−4i |
| **arg** | `arg(z)` | Angle, in the angle unit, above −180° and up to 180° | 53.1° |
| **Re**, **Im** | `real(z)`, `imag(z)` | Real part, imaginary part | 3, 4 |
| **\|x\|** | `abs(z)` | Distance from 0 | 5 |

- **What takes complex numbers:** `+ - * / ^ %`, roots, `exp`, `ln`, `log`, `abs`, and the trigonometric functions with their inverses. Factorials, `nPr`, `nCr`,
  `int`, `round`, `min` and `max` do not: `ERR: DOMAIN`.
- **Each part is exact on its own.** With results set to **½**, `e^(iπ/3)` is 1/2+√3i/2.
- **Several values.** A number has three cube roots, and infinitely many logarithms. You get the principal one, as in Mathematica and on a TI-84: `(-8)^(1/3)` is 1+√3i.
  `nthroot(3,-8)` stays −2.
- **Angles.** `sin`, `cos`, `tan` and their inverses use the angle unit for both parts. Powers of e always use radians, so `e^(iπ)` is −1 in degrees as well.
- **Where they work:** on the input line, in `ans`, in variables and in the memory. Statistics, matrices, the solver and graphs calculate with real numbers.
  [Polynomials](#polynomials) show their complex roots.

### Example: the current through a coil

**The setting.** The winding of a small motor has a resistance of 40 Ω and an inductance of 0.15 H. It is connected to 230 V at 50 Hz. How much current flows, and how much of
it does work?

**The solution.** With alternating current, a coil has the impedance R + 2πfL·i. Ohm's law holds as usual, I = U/Z. The angle of the result says by how much the current lags behind the
voltage, and the cosine of that angle is the power factor.

**With the calculator.** Setup → Complex results **r∠θ**, angles **360°**.

1. Type `40+2π*50*0.15i` and press **Enter**.
2. Type `230/ans` and press **Enter**.
3. Type `cos(arg(ans))` and press **Enter**.

<img width="300" src="images/sci-complex.png" alt="The three results: 61.81149562∠49.6745249°, 3.720990695∠-49.6745249° and 0.6471288164">

**The answer.** The impedance is 61.8 Ω, and 3.72 A flow. The current lags by 50°, so only 65 % of it does work.

## Counting: factorial, nPr, nCr

| Key | Type | Counts |
|---|---|---|
| **!** | `8!` | Orders of 8 things |
| **nPr** | `8nPr3` | Ways to choose 3 of 8 when the order matters |
| **nCr** | `49nCr6` | Ways to choose 6 of 49 when it does not |

The numbers go on either side of `nPr` and `nCr`. All three take whole numbers from 0 up.

### Example: a lottery and a podium

**The setting.** How likely is it to guess 6 numbers out of 49? And how many podiums are possible with eight runners?

**The solution.** In the lottery the order does not matter, so there are 49 nCr 6 tickets. On a podium it does: 8 nPr 3.

**With the calculator.** Press **4 9 nCr 6 Enter**, then **8 nPr 3 Enter**.

<img width="300" src="images/sci-counting.png" alt="49nCr6 = 13983816 and 8nPr3 = 336">

**The answer.** One in 13 983 816, and 336 podiums.

## Rounding, absolute value, minimum, maximum

| Key | Type | Gives |
|---|---|---|
| **≈** | `round(2.567,2)` | 2.57. Without the second number it rounds to a whole one; `round(1234,-2)` is 1200. Halves are rounded away from zero |
| **int** | `int(2.9)` | The next whole number **below**: 2. For −2.5 that is −3 |
| **\|x\|** | `abs(-7)` | The size without the sign: 7 |
| | `min(3,8)`, `max(3,8)` | The smaller or larger of **two** numbers. These have no key; type them |

To round **up**, turn the sign around twice: `-int(-x)`.

### Example: tiling a floor

**The setting.** A floor has 14.3 m². You want 10 % spare for cuts. A box covers 1.44 m² and costs 38.75, and the shop delivers free from 400 on. How many boxes, and is delivery free?

**The solution.** Boxes are only sold whole, so the number has to be rounded up. Multiply by the price, then compare with 400.

**With the calculator.**

1. Type `-int(-14.3*110%/1.44)` and press **Enter**: 11 boxes.
2. Type `round(11*38.75,1)` and press **Enter** for the price to ten cents.
3. Type `abs(21.4-22.1)` for the difference between two measurements of the same wall, whichever is larger.
4. Type `max(426.3,400)` to see what a minimum order of 400 would make you pay.

<img width="300" src="images/sci-rounding.png" alt="11, 426.3, 0.7 and 426.3">

**The answer.** 11 boxes for 426.30 with free delivery. The two measurements are 0.7 apart.

## Exponents and notation

The key **E** types "times ten to the power of": **2 2 E (−) 9** is `22E-9`, or 22·10⁻⁹. Use it instead of `*10^`, so that the number stays together in a
division. Between two numbers `E` is an exponent; on its own, `e` or `E` is Euler's number.

### Example: a filter circuit

**The setting.** A low-pass filter has a resistor of 4.7 kΩ and a capacitor of 22 nF. What is its cut-off frequency? And what current does the resistor take at 5 V?

**The solution.** f = 1/(2πRC) and I = U/R. Engineering notation gives the results in units with prefixes.

**With the calculator.**

1. Click the third button in the settings row until it shows **10³ⁿ**.
2. Type `1/(2π*4700*22E-9)` and press **Enter**. The parentheses keep everything below the fraction bar.
3. Type `5/4700` and press **Enter**.

<img width="300" src="images/sci-notation.png" alt="In engineering notation: 1.539216084E3 and 1.063829787E-3">

**The answer.** 1.54 kHz (E3 is kilo) and 1.06 mA (E-3 is milli).

## Constants

More than 130 constants of mathematics, physics, chemistry, engineering and astronomy are one search away.

**To insert one:**

1. Open the list with the button **π e c…** or **Ctrl+K**.
2. Type part of its name or description, such as `planck`, `mass` or `earth`. An exact short name such as `c` or `G` is selected first.
3. Choose with **↑** and **↓** and press **Enter**, or click it.

It appears in the line in braces: `{c}`. You can also type that yourself. The braces tell constants and variables apart, and **capitals matter**:
`{g}` is the acceleration of gravity, `{G}` the gravitational constant. `π` and `e` need no braces.

Values are those of CODATA 2022 and of the usual standards, in SI units. The full list is in the [reference](reference.md#constants).

### Example: a photon and a space station

**The setting.** A green laser has a wavelength of 532 nm. What energy, in electronvolts, does one photon have? And how strong is gravity on a space station 408 km above the ground?

**The solution.** E = hc/λ, divided by the size of an electronvolt. Gravity is GM/r², with r measured from the centre of the Earth. The list has the product GM of the Earth, which is known far more precisely than G and M.

**With the calculator.**

1. Type `{h}{c}/532E-9/{eV}`, or pick the constants from the list, and press **Enter**.
2. Type `{GME}/({RE}+408E3)^2` and press **Enter**.

<img width="300" src="images/sci-constants.png" alt="The list of constants, filtered by the word planck">

**The answer.** 2.33 eV and 8.67 m/s². That is 88 % of the gravity on the ground: astronauts float because they are falling, not because there is no gravity.

## Variables

There are 26 variables, `a` to `z`. They keep their values when you close the app.

- **To store:** calculate something, then press **▶x** or **Ctrl+S** and choose a letter. The *last result* is stored.
- **To use:** type the letter, or press **x▶** and choose. Letters without a value are greyed out.
- `m` is also the memory of Basic and Finance mode. `e` always means Euler's number, so a value stored there cannot be read back; choose another letter.
- `x` is the unknown in the solver and in graphs. You can store a value in it, but these two do not use it.
- Letters side by side are read as one name, so `ab` is `ERR: UNDEFINED`. Write `a*b` or `a b`.

### Example: comparing tins

**The setting.** A tin is 7.4 cm wide and 12 cm high. How much does it hold, and how much sheet metal does it take?

**The solution.** With the radius r, the volume is πr²h and the surface 2πr(r + h). The radius is used three times, so it is worth storing.

**With the calculator.**

1. Type `7.4/2` and press **Enter**.
2. Press **▶x** and choose **r**. The display confirms `r = 3.7`.
3. Type `π*r^2*12` and press **Enter**.
4. Type `2π*r*(r+12)` and press **Enter**.

<img width="300" src="images/sci-store.png" alt="Storing: the keypad shows letters and the line above it says: Store the last result as…"> <img width="300" src="images/sci-variables.png" alt="The two results, 516.1008411 and 364.9902345">

**The answer.** 516 ml and 365 cm². For the next tin, store a new radius, go back to the two lines with **↑** and press **Enter**.

## Solving equations

The solver finds a number x that makes an equation true, also where no formula exists. Open it with **x=?** or **Ctrl+E**.

| Row | What to enter |
|---|---|
| Equation in x | Both sides, such as `x^2=2`, or one side that should be 0: `x^2-2` |
| Guess | A number near the solution you expect. The search starts here |
| Lowest x, Highest x | Optional. The solution will lie between them |

- **It finds one solution.** If there are several, you get one near the guess. Change the guess or the limits to find others. A [graph](scientific-graphs.md) shows how many there are.
- `x` is the only name allowed. Write out variables and constants as numbers.
- `ERR: NO SOLUTION FOUND` can mean that there is none, or that the guess is too far off.
- The solution becomes `ans`.

### Example: how full is the tank?

**The setting.** A heating oil tank is a cylinder lying on its side, 1 m in diameter and 2 m long. A delivery is due when 1000 litres are left. Which mark on the dipstick is that?

**The solution.** Seen from the end, the oil fills a segment of the circle. If x is the angle at the centre in radians, its area is ½r²(x − sin x), and the volume is that times the length. With r = 0.5 m and 1 m³ of oil: 0.125·(x − sin x)·2 = 1. That cannot be rearranged for x. The depth then is r(1 − cos(x/2)).

**With the calculator.**

1. Set the angle to radians: the settings row has to show **2π**. The formula is only right in radians.
2. Press **x=?**.
3. Equation: `0.125(x-sin(x))*2=1`. Guess: `3`, about half full. Lowest: `0`. Highest: `2π`, a full circle.
4. Press **✓**. The card shows x = 3.5776.
5. Type `0.5(1-cos(ans/2))` and press **Enter**.

<img width="300" src="images/sci-solver-form.png" alt="The solver with the equation, the guess 3 and the limits 0 and 2π"> <img width="300" src="images/sci-solver.png" alt="The card with x = 3.577640012 after 7 iterations">

**The answer.** 0.608 m: order when the dipstick is wet up to 61 cm. Do not forget to set the angle back to degrees.

## Polynomials

This panel finds **all** real solutions of an equation like ax³ + bx² + cx + d = 0 at once, exactly where it can, and factors the polynomial. Open it with **xⁿ** or **Ctrl+P**.

- Enter the coefficients from the highest power down, separated by commas. **Write 0 for a power that is missing:** x² − 4 is `1, 0, -4`.
- Coefficients can be fractions or calculations, such as `1/2`.
- With results set to **½**, roots are written with radicals where possible. Quadratics always are, cubics and quartics often. Otherwise you see `≈` and a decimal.
- *Factored* shows the polynomial as a product, with fractions and whole numbers only. *Irreducible over the rationals* means that this is not possible.
- *No real roots* means that all solutions are complex. With [complex results](#complex-numbers) switched on, you see them too, after the real ones: with the parts in exact form for
  quadratics, and as decimals above.
- Exact work is limited to degree 40. Larger polynomials, and those with irrational coefficients, are solved with decimals.

### Example: a box from a sheet of cardboard

**The setting.** You cut a square out of each corner of a 30 cm × 20 cm sheet and fold up the sides. How large must the squares be for the box to hold one litre?

**The solution.** With squares of side x, the volume is x(30 − 2x)(20 − 2x) = 1000. Multiplied out: 4x³ − 100x² + 600x − 1000 = 0.

**With the calculator.** Results **½**.

1. Press **xⁿ**.
2. Type `4, -100, 600, -1000` and press **✓**.

<img width="300" src="images/sci-poly-form.png" alt="The panel with the coefficients 4, -100, 600, -1000"> <img width="300" src="images/sci-poly.png" alt="The card: 10-5√2, 5, 10+5√2 and the factored form 4(x-5)(x²-20x+50)">

**The answer.** There are three solutions, and the sheet decides which make sense. Squares of 5 cm give a box of 20 × 10 × 5 cm. Squares of 2.93 cm give a wide, flat box that holds just as much. Squares of 17.07 cm do not fit on the sheet.

### Example: does the door swing back and forth?

**The setting.** A swing door with a closer follows the equation x″ + 4x′ + 13x = 0. Does it swing past the frame, and how fast?

**The solution.** The behaviour follows from the solutions of r² + 4r + 13 = 0. Complex ones mean that it swings. The real part tells how quickly the movement dies down, and the imaginary part is
the speed of the swinging in radians per second.

**With the calculator.** Setup → Complex results **a+bi**. Press **xⁿ**, type `1, 4, 13` and press **✓**.

<img width="300" src="images/sci-poly-complex.png" alt="The card: -2+3i and -2-3i, irreducible over the rationals">

**The answer.** It swings, once in 2π/3 ≈ 2.1 seconds, and each second makes the swing e² ≈ 7 times smaller. You will hardly see the second one.

## Derivatives and integrals

| Key | Type | Gives |
|---|---|---|
| **d/dx** | `deriv(f,x,a)` | The slope of f where x is a: how fast f changes there |
| | `deriv(f,x,a,2)` | The second derivative: how fast the slope changes |
| **∫** | `integral(f,x,a,b)` | The integral of f from a to b: what adds up on the way |

- **f** is any expression, such as `x^2+1`, and **x** the name of its variable. Any variable does, and a value stored in it is neither used nor changed. The **x** key is in the bottom row.
- The result is a number, not a formula. `deriv(x^3,x,2)` is 12; OxiCalc does not tell you that the derivative is 3x².
- **Derivatives have no error of their own.** They follow the rules of calculus and no step size, so they are exact where f is: with results set to **½**, `deriv(x^3/3,x,2/3)` is 4/9.
- **Integrals are decimals** that are right to about ten digits. The ends may be singular, as in `integral(1/sqrt(x),x,0,1)`, and so may a point in between at which f has no value.
- **Angles:** in formulas of calculus, sine and cosine are in radians, so choose **2π**. In degrees, `deriv(sin(x),x,0)` is π/180, the slope per degree.
- Both can be used inside other expressions, integrals also inside of each other, and in [graphs](scientific-graphs.md#slope-and-area).

### When there is no result

| Message | Meaning |
|---|---|
| `ERR: NO DERIVATIVE` | f has a value there but no slope: the kink of `abs(x)` at 0, a jump of `int(x)` or `round(x)`, equal values in `min` and `max`, or a vertical tangent such as that of `sqrt(x)` at 0. Factorials, `nPr` and `nCr` of x have none anywhere |
| `ERR: NESTED DERIVATIVE` | The derivative of a derivative or an integral that depends on the same x. For a second derivative, use the fourth value |
| `ERR: NO CONVERGENCE` | The integral is infinite, as that of `1/x` from 0, or would take too long. Splitting it at difficult places can help |
| `ERR: NONREAL ANS` | f is not real there. Both work with real numbers only, also with [complex results](#complex-numbers) |

- At a kink, OxiCalc looks at the parts and not at the whole. `x*abs(x)` has the slope 0 at 0, but you get `ERR: NO DERIVATIVE`.
- A peak that is very narrow for the interval can be missed: `integral(e^(-(x-300)^2),x,0,5000)` gives 0, because no point that was looked at is near 300. Choose limits near what you want to measure, or look at the [graph](scientific-graphs.md) first.
- Infinite limits are not possible. Use a large one, and compare with a larger one.

### Example: a cooling drink and a draining tank

**The setting.** The drink from [above](#example-four-questions-from-science) is at 4 + 18·e^(−0.05·t) degrees after t minutes. How fast does it cool at the start, and how fast after half an hour?
And: a tank drains at 40·e^(−t/20) + 5 litres a minute. How much runs out within an hour?

**The solution.** The speed of cooling is the derivative of the temperature. What runs out is the integral of the flow over the time.

**With the calculator.** Results **0.5**.

1. Press **d/dx** and type `4+18exp(-0.05x),x,0)`. Press **Enter**.
2. Press **↑**, change the 0 to 30, and press **Enter**.
3. Press **∫**, type `40exp(-x/20)+5,x,0,60)` and press **Enter**.

<img width="300" src="images/sci-calculus.png" alt="The three results: -0.9, -0.2008171441 and 1060.170345">

**The answer.** It cools by 0.9 degrees a minute at first, and by 0.2 after half an hour. 1060 litres run out.
