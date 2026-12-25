# Reference

- [Operators](#operators)
- [Functions](#functions)
- [Names](#names)
- [What is exact](#what-is-exact)
- [Limits](#limits)
- [Error messages](#error-messages)
- [Keyboard shortcuts](#keyboard-shortcuts)
- [Symbols on the keys](#symbols-on-the-keys)
- [Constants](#constants)

## Operators

From the first to be applied to the last. Operators in the same row run from left to right, except `^`.

| Rank | Operator | Meaning | Note |
|---|---|---|---|
| 1 | `√` in front | Square root | Applies to the next number, name or parenthesis: `√2^2` is 2. `√4!` is √24 |
| 2 | `%`, `!` behind | Divide by 100, factorial | `50%` is 0.5; `50%%` is 0.005 |
| 3 | `^` | Power | From the right: `2^3^2` is 512. `0^0` is 1 |
| 4 | `nPr`, `nCr` | Permutations, combinations | `2*3nCr2` is 6 |
| 5 | `-` in front | Negative | `-2^2` is −4; `-5nCr2` is −10 |
| 6 | `*`, `/`, nothing | Multiply, divide | `×`, `÷` work too. `1/2π` is π/2 |
| 7 | `+`, `-` | Add, subtract | `−` works too |

**Left-out multiplication.** Two things side by side multiply: `2(3+4)`, `(2)(3)`, `2π`, `3sin(30)`, `x(x+1)`, `5!2`, `2 3`. A name followed by a number is an error: `x2`.

**Parentheses** that are open at the end of the line close themselves.

**Numbers:** `12`, `.5`, `1.5E-3`. An `E` counts as an exponent only when digits follow; `2E` is 2·e.

## Functions

| Function | Result | Accepts |
|---|---|---|
| `sin(x)`, `cos(x)`, `tan(x)` | Trigonometric functions, in the current angle unit | Any x; `tan` not at odd multiples of 90° |
| `asin(x)`, `acos(x)` | Angle in the current unit | −1 to 1 * |
| `atan(x)` | Angle in the current unit | Any x |
| `ln(x)`, `log(x)` | Logarithm to base e, base 10 | x > 0 * |
| `exp(x)` | eˣ | Any x |
| `sqrt(x)` | Square root | x ≥ 0 * |
| `nthroot(n,x)` | n-th root | n ≠ 0; negative x only with odd n * |
| `abs(x)` | Size without sign; the modulus of a complex number | Any x |
| `conj(z)`, `real(z)`, `imag(z)` | Conjugate, real part, imaginary part | Any z |
| `arg(z)` | Angle in the current unit, above −180° and up to 180°. `arg(0)` is 0 | Any z |
| `int(x)` | Greatest whole number that is not above x | Any x |
| `round(x)`, `round(x,d)` | x to d digits after the point; without d, a whole number | d from −15 to 15 |
| `min(a,b)`, `max(a,b)` | Smaller, larger | Exactly two values |
| `deriv(f,x,a)`, `deriv(f,x,a,2)` | Slope of f where the variable x is a, and slope of the slope | An expression, a name, a number. [Not everywhere](scientific-calculator.md#when-there-is-no-result) |
| `integral(f,x,a,b)` | Integral of f from a to b | An expression, a name, two finite numbers |

\* With [complex results](scientific-calculator.md#complex-numbers), these take every number, and all but `int`, `round`, `min` and `max` take complex ones. `ln(0)`, `log(0)`, `atan(i)` and `atan(-i)` remain errors.

Where a complex function has several values, the result is the principal one. The cuts, along which it jumps, are those of Mathematica:

| Function | Cut | On the cut |
|---|---|---|
| `sqrt`, `ln`, `log`, `arg`, and `^` with a fraction | Negative real numbers | As just above it: `ln(-1)` is πi |
| `asin`, `acos` | Real numbers beyond −1 and 1 | `asin(2)` is 1.57−1.32i, `asin(-2)` is −1.57+1.32i |
| `atan` | Multiples of i beyond −i and i | `atan(2i)` is 1.57+0.55i, `atan(-2i)` is −1.57−0.55i |

Halves round away from zero: `round(2.5)` is 3 and `round(-2.5)` is −3.

## Names

| Name | Meaning |
|---|---|
| `ans` | The last result, except errors. Numbers calculated in panels count too |
| `π`, `pi` | π, exact |
| `e` | Euler's number |
| `i` | The imaginary unit while complex results are on, otherwise a variable |
| `a`–`z` | Variables, except `e` |
| `m` | The memory, and also a variable |
| `x` | A variable on the input line; the unknown in the solver and in graphs |
| `y` | A variable; in 3D graphs the second direction |
| `{name}` | A [constant](#constants). Capitals matter here and nowhere else |

## What is exact

| Exact | Limit |
|---|---|
| Fractions | 10 000 bits, about 3000 digits, above and below the bar |
| Sums of square roots of fractions | Four terms, 1000 bits (about 300 digits) each, 64 bits under a root |
| Fractions of π | As fractions |
| Complex numbers | Each part on its own, as above |

Results beyond that, and all others, are double-precision numbers with 15 to 17 significant digits. Where such a number takes part, the result is one as well.

## Limits

| What | Limit |
|---|---|
| Input line | 256 characters; up to 1024 in Setup. Typing and pasting beyond it are ignored |
| Nesting | 256 levels; up to 512 in Setup, and about 50 derivatives or integrals |
| Operations in a row, such as `1+1+1` | 1024; 512 in a derivative or an integral |
| Integrals | A quarter of a second for a line or a panel. In plots, a tenth for all functions together |
| Long functions in plots | Drawn from fewer points, 16 at the least |
| Row of a panel | 8192 bytes |
| Decimal numbers | About ±1.8·10³⁰⁸. Exact numbers go beyond |
| Exact results shown in full | 400 digits; 20 characters in a matrix |
| Matrices | 10×10 |
| Exact polynomials | Degree 40, 512 bits per coefficient |
| Complex roots of polynomials | Degree 200 |
| Loan payments, years of depreciation | 1200 |

## Error messages

| Message | Where | Meaning |
|---|---|---|
| `ERR: SYNTAX` | Everywhere | The expression is incomplete or something is misplaced |
| `ERR: UNDEFINED` | Everywhere | Unknown name, or a variable without a value. In the solver, any name but `x` |
| `ERR: ARGUMENT` | Everywhere | Wrong number of values for a function |
| `ERR: DIVIDE BY 0` | Everywhere | Division by zero, or a price or cost of 0 |
| `ERR: DOMAIN` | Everywhere | A value the function does not accept |
| `ERR: NONREAL ANS` | Everywhere | The result is not a real number, or a complex one is used where only real ones are possible |
| `ERR: NO DERIVATIVE`, `ERR: NESTED DERIVATIVE`, `ERR: NO CONVERGENCE` | Derivatives, integrals | [See there](scientific-calculator.md#when-there-is-no-result) |
| `ERR: OVERFLOW` | Everywhere | The result is too large |
| `ERR: EXPRESSION TOO DEEP` | Everywhere | More nesting than Setup allows, or too many operations in a row |
| `ERR: NOTHING TO STORE` | Variables | There is no last result yet |
| `ERR: GUESS OUTSIDE THE LIMITS` | Solver | The guess has to lie between the lowest and the highest x |
| `ERR: NO SOLUTION FOUND` | Solver, TVM | There is none, or the guess is too far away. In TVM, check the signs |
| `ERR: EMPTY LIST`, `ERR: LISTS DIFFER IN LENGTH`, `ERR: TOO FEW DISTINCT POINTS` | Statistics | The lists do not suit the calculation |
| `ERR: … MUST BE …` | Statistics, finance | The rule for the value that was broken |
| `ERR: [A] IS EMPTY` | Matrices | Enter it first |
| `ERR: NEEDS 3 VALUES` | Matrices | A row does not have as many values as there are columns |
| `ERR: SIZE MISMATCH`, `ERR: NOT SQUARE`, `ERR: SINGULAR` | Matrices | The operation is not possible with these matrices |
| `ERR: WINDOW RANGE` | Graphs | The minimum has to be below the maximum, and not almost the same |
| `ERR: WHOLE NUMBER NEEDED` | Setup | The two limits are whole numbers |
| `ERR: NO BROWSER FOUND` | Setup | The manual could not be opened; its address follows |

## Keyboard shortcuts

On a Mac, use **⌘** instead of **Ctrl**.

| Everywhere | |
|---|---|
| **Enter** | Calculate, submit a panel, insert a constant, open a link |
| **Esc** | Clear, or close what is open |
| **↑**, **↓** | Earlier and later lines, or panel rows |
| **←**, **→** | Move the caret, or change a choice |
| **Tab**, **Shift+Tab** | Next and previous panel row |
| **Page Up**, **Page Down** | Scroll the history, the constants or the table |
| **Ctrl+M** | Setup |
| **Ctrl+H** | Fold the keypad away or bring it back |

| Basic and Finance | |
|---|---|
| **Ctrl++**, **Ctrl+−**, **Ctrl+0** | Add to memory, subtract, clear |

| Scientific, except graphs | |
|---|---|
| **Ctrl+K** | Constants |
| **Ctrl+F** | Exact or decimal results |
| **Ctrl+S**, then a letter | Store the last result |
| **Ctrl+E**, **Ctrl+P** | Equation solver, polynomials |
| **Ctrl+L**, **Ctrl+1**, **Ctrl+R**, **Ctrl+D** | Lists, summary, regression, distributions |
| **Ctrl+G**, **Ctrl+O** | Edit matrices, matrix operations |

| Graphs | |
|---|---|
| **Ctrl+Y**, **Ctrl+W**, **Ctrl+B**, **Ctrl+T** | Functions, window, table setup, table |
| **2**, **3** | 2D, 3D |
| **T**, **A** | Trace, area (2D) |
| **P** | Next zero, maximum, minimum or intersection (2D) |
| **N** | Trace the next surface (3D) |
| **F** | Fit the range of y or z |
| **+**, **−**, **0**, **S** | Zoom in, zoom out, reset, standard window |
| Arrow keys | Move the plot or the cursor, scroll the table, turn the plot in 3D |

| Finance | |
|---|---|
| **Ctrl+K** | Constants |
| **Ctrl+T**, **Ctrl+L**, **Ctrl+I** | TVM, amortization, interest |
| **Ctrl+N**, **Ctrl+D**, **Ctrl+P** | NPV and IRR, depreciation, prices and tax |

## Symbols on the keys

On a computer, rest the pointer on a key to see its name. Screen readers read the name.

| Symbol | Name | Symbol | Name |
|---|---|---|---|
| ± ƒ $ | Basic, Scientific, Finance | sliders | Setup |
| √ σ [ ] ∿ | Calculator, statistics, matrices, graphs | 360°, 2π | Degrees, radians |
| 0.5, ½ | Decimals, exact form | 1000, 10ⁿ, 10³ⁿ | Normal, scientific, engineering |
| ▶x, x▶ | Store, recall | a/b | Exact or decimal |
| x=?, xⁿ | Equation solver, polynomials | E | Times ten to the power of |
| { }, Σ, points, bell | Lists, 1-Var, regression, distributions | [ ], A×B | Edit matrices, operations |
| Y=, frame, Δx, ▦ | Functions, window, table setup, table | crosshair, 1:1, ±10 | Trace, reset, standard window |
| clock, bars, i% | TVM, amortization, interest | NPV, $▼, $+% | NPV and IRR, depreciation, prices |
| ⌫, AC | Delete, clear | (−) | Negative number |
| ≈, \|x\|, ⁿ√ | round, abs, nthroot | ␣ | Space |
| z\* | conj | Re, Im | real, imag |
| d/dx | deriv | ∫ | integral; area in graphs |
| Z= | Functions in 3D | Z▶ | Next surface |
| Peak with a dot | Next zero, extreme or intersection | ↕ | Fit |

## Constants

Open the list with **Ctrl+K**, or type a constant with its braces. Every constant works in every mode; the list shows those that belong to the mode.

Sources: CODATA 2022 for physics and chemistry; ISO 2533, the definitions of standard gravity, inch and pound for engineering; IAU resolutions and WGS 84 for astronomy. Values that follow from
others are calculated from them, so they show more digits than are known.

### In Scientific mode

**Mathematics**

| Type | Constant | Value |
|---|---|---|
| `π` | Pi, π | 3.141592653589793 |
| `{e}` | Euler’s number | 2.718281828459045 |
| `{tau}` | Full turn, 2π | 6.283185307179586 |
| `{phi}` | Golden ratio, φ | 1.618033988749895 |
| `{gamma}` | Euler–Mascheroni constant, γ | 0.5772156649015329 |
| `{sqrt2}` | Square root of 2 | 1.4142135623730951 |
| `{sqrt3}` | Square root of 3 | 1.7320508075688772 |
| `{ln2}` | Natural logarithm of 2 | 0.6931471805599453 |
| `{ln10}` | Natural logarithm of 10 | 2.302585092994046 |
| `{catalan}` | Catalan’s constant | 0.915965594177219 |
| `{zeta3}` | Apéry’s constant, ζ(3) | 1.2020569031595942 |
| `{rad}` | Degrees in a radian | 57.29577951308232 ° |

**Universal**

| Type | Constant | Value |
|---|---|---|
| `{c}` | Speed of light in vacuum | 2.99792458E8 m·s⁻¹ |
| `{h}` | Planck constant | 6.62607015E-34 J·Hz⁻¹ |
| `{hbar}` | Reduced Planck constant, ħ | 1.0545718176461565E-34 J·s |
| `{G}` | Gravitational constant | 6.6743E-11 m³·kg⁻¹·s⁻² |
| `{eps0}` | Vacuum permittivity, ε₀ | 8.8541878188E-12 F·m⁻¹ |
| `{mu0}` | Vacuum permeability, μ₀ | 1.25663706127E-6 N·A⁻² |
| `{Z0}` | Impedance of vacuum | 376.730313412 Ω |
| `{ke}` | Coulomb constant, 1/(4πε₀) | 8.987551786170797E9 N·m²·C⁻² |
| `{mPl}` | Planck mass | 2.176434E-8 kg |
| `{lPl}` | Planck length | 1.616255E-35 m |
| `{tPl}` | Planck time | 5.391247E-44 s |
| `{TPl}` | Planck temperature | 1.416784E32 K |

**Electromagnetism**

| Type | Constant | Value |
|---|---|---|
| `{qe}` | Elementary charge | 1.602176634E-19 C |
| `{eV}` | Electronvolt | 1.602176634E-19 J |
| `{Phi0}` | Magnetic flux quantum, Φ₀ | 2.0678338484619295E-15 Wb |
| `{G0}` | Conductance quantum | 7.748091729863649E-5 S |
| `{KJ}` | Josephson constant | 4.835978484169836E14 Hz·V⁻¹ |
| `{RK}` | Von Klitzing constant | 25812.807459304513 Ω |
| `{muB}` | Bohr magneton | 9.2740100657E-24 J·T⁻¹ |
| `{muN}` | Nuclear magneton | 5.0507837393E-27 J·T⁻¹ |

**Atoms and particles**

| Type | Constant | Value |
|---|---|---|
| `{alpha}` | Fine-structure constant, α | 0.0072973525643 |
| `{alphainv}` | Inverse fine-structure constant | 137.035999177 |
| `{Rinf}` | Rydberg constant | 1.0973731568157E7 m⁻¹ |
| `{Ry}` | Rydberg energy | 2.179872361103E-18 J |
| `{Eh}` | Hartree energy | 4.359744722206E-18 J |
| `{a0}` | Bohr radius | 5.29177210544E-11 m |
| `{re}` | Classical electron radius | 2.8179403205E-15 m |
| `{sigmaT}` | Thomson cross section | 6.6524587051E-29 m² |
| `{u}` | Atomic mass constant | 1.66053906892E-27 kg |
| `{me}` | Electron mass | 9.1093837139E-31 kg |
| `{mp}` | Proton mass | 1.67262192595E-27 kg |
| `{mn}` | Neutron mass | 1.67492750056E-27 kg |
| `{mmu}` | Muon mass | 1.883531627E-28 kg |
| `{mtau}` | Tau mass | 3.16754E-27 kg |
| `{md}` | Deuteron mass | 3.3435837768E-27 kg |
| `{mt}` | Triton mass | 5.0073567512E-27 kg |
| `{mhe3}` | Helion mass | 5.0064127862E-27 kg |
| `{malpha}` | Alpha particle mass | 6.644657345E-27 kg |
| `{mpme}` | Proton–electron mass ratio | 1836.152673426 |
| `{qme}` | Electron charge to mass quotient | -1.75882000838E11 C·kg⁻¹ |
| `{lambdaC}` | Compton wavelength, electron | 2.42631023538E-12 m |
| `{lambdaCp}` | Compton wavelength, proton | 1.3214098536E-15 m |
| `{lambdaCn}` | Compton wavelength, neutron | 1.31959090382E-15 m |
| `{mue}` | Electron magnetic moment | -9.2847646917E-24 J·T⁻¹ |
| `{mup}` | Proton magnetic moment | 1.41060679545E-26 J·T⁻¹ |
| `{mun}` | Neutron magnetic moment | -9.6623653E-27 J·T⁻¹ |
| `{mumu}` | Muon magnetic moment | -4.4904483E-26 J·T⁻¹ |
| `{ge}` | Electron g factor | -2.00231930436092 |
| `{gp}` | Proton g factor | 5.5856946893 |
| `{gn}` | Neutron g factor | -3.82608552 |
| `{gmu}` | Muon g factor | -2.00233184123 |
| `{ae}` | Electron moment anomaly | 0.00115965218046 |
| `{gammae}` | Electron gyromagnetic ratio | 1.76085962784E11 s⁻¹·T⁻¹ |
| `{gammap}` | Proton gyromagnetic ratio | 2.6752218708E8 s⁻¹·T⁻¹ |
| `{gamman}` | Neutron gyromagnetic ratio | 1.83247174E8 s⁻¹·T⁻¹ |
| `{rp}` | Proton charge radius | 8.4075E-16 m |
| `{kappa}` | Quantum of circulation | 3.6369475467E-4 m²·s⁻¹ |
| `{GF}` | Fermi coupling constant | 1.1663787E-5 GeV⁻² |
| `{sin2W}` | Weak mixing angle, sin²θ | 0.22305 |
| `{dnuCs}` | Caesium-133 hyperfine frequency | 9.19263177E9 Hz |

**Thermodynamics and chemistry**

| Type | Constant | Value |
|---|---|---|
| `{NA}` | Avogadro constant | 6.02214076E23 mol⁻¹ |
| `{kB}` | Boltzmann constant | 1.380649E-23 J·K⁻¹ |
| `{kBeV}` | Boltzmann constant in eV/K | 8.617333262145179E-5 eV·K⁻¹ |
| `{R}` | Molar gas constant | 8.31446261815324 J·mol⁻¹·K⁻¹ |
| `{F}` | Faraday constant | 96485.33212331001 C·mol⁻¹ |
| `{sigma}` | Stefan–Boltzmann constant, σ | 5.6703744191844314E-8 W·m⁻²·K⁻⁴ |
| `{b}` | Wien wavelength displacement | 0.0028977719551851727 m·K |
| `{bf}` | Wien frequency displacement | 5.8789257576468254E10 Hz·K⁻¹ |
| `{c1}` | First radiation constant | 3.7417718521927573E-16 W·m² |
| `{c2}` | Second radiation constant | 0.014387768775039337 m·K |
| `{Vm}` | Molar volume, 0 °C and 1 atm | 0.022413969545014137 m³·mol⁻¹ |
| `{Vmbar}` | Molar volume, 0 °C and 1 bar | 0.02271095464148557 m³·mol⁻¹ |
| `{n0}` | Loschmidt constant, 0 °C and 1 atm | 2.686780111798444E25 m⁻³ |
| `{Mu}` | Molar mass constant | 0.00100000000105 kg·mol⁻¹ |
| `{MC12}` | Molar mass of carbon-12 | 0.0120000000126 kg·mol⁻¹ |
| `{S0R}` | Sackur–Tetrode constant, 1 K and 1 bar | -1.15170753496 |
| `{Kcd}` | Luminous efficacy, 540 THz | 683 lm·W⁻¹ |

**Engineering standards**

| Type | Constant | Value |
|---|---|---|
| `{g}` | Standard gravity | 9.80665 m·s⁻² |
| `{atm}` | Standard atmosphere | 101325 Pa |
| `{bar}` | Bar, standard-state pressure | 100000 Pa |
| `{T0}` | Ice point, 0 °C | 273.15 K |
| `{T25}` | Standard ambient temperature, 25 °C | 298.15 K |
| `{Tisa}` | ISA sea-level temperature | 288.15 K |
| `{rhoisa}` | ISA sea-level air density | 1.225 kg·m⁻³ |
| `{aisa}` | ISA sea-level speed of sound | 340.294 m·s⁻¹ |
| `{Lisa}` | ISA temperature lapse rate | 0.0065 K·m⁻¹ |
| `{Rair}` | Gas constant of dry air | 287.05287 J·kg⁻¹·K⁻¹ |
| `{kair}` | Heat capacity ratio of air | 1.4 |
| `{Mair}` | Molar mass of dry air | 0.0289644 kg·mol⁻¹ |
| `{rhow}` | Density of water, conventional | 1000 kg·m⁻³ |
| `{rhoHg}` | Density of mercury, conventional | 13595.1 kg·m⁻³ |
| `{cw}` | Specific heat of water | 4186.8 J·kg⁻¹·K⁻¹ |
| `{Lf}` | Heat of fusion of ice | 333550 J·kg⁻¹ |
| `{Lv}` | Heat of vaporization of water, 100 °C | 2256500 J·kg⁻¹ |
| `{cal}` | Calorie, thermochemical | 4.184 J |
| `{BTU}` | British thermal unit, IT | 1055.05585262 J |
| `{kWh}` | Kilowatt-hour | 3600000 J |
| `{hp}` | Horsepower, mechanical | 745.6998715822702 W |
| `{hpM}` | Horsepower, metric | 735.49875 W |
| `{psi}` | Pound per square inch | 6894.757293168361 Pa |
| `{mmHg}` | Millimetre of mercury | 133.322387415 Pa |
| `{lbf}` | Pound-force | 4.4482216152605 N |

**Earth and space**

| Type | Constant | Value |
|---|---|---|
| `{au}` | Astronomical unit | 1.495978707E11 m |
| `{ly}` | Light-year | 9.4607304725808E15 m |
| `{pc}` | Parsec | 3.085677581491367E16 m |
| `{yr}` | Julian year | 3.15576E7 s |
| `{dsid}` | Sidereal day | 86164.0905 s |
| `{omegaE}` | Earth’s angular velocity | 7.292115E-5 rad·s⁻¹ |
| `{GME}` | Earth, GM | 3.986004418E14 m³·s⁻² |
| `{ME}` | Earth mass | 5.9722E24 kg |
| `{RE}` | Earth radius, mean | 6371008.8 m |
| `{REeq}` | Earth radius, equatorial | 6378137 m |
| `{MM}` | Moon mass | 7.346E22 kg |
| `{RM}` | Moon radius, mean | 1737400 m |
| `{dM}` | Earth–Moon distance, mean | 3.844E8 m |
| `{GMS}` | Sun, GM | 1.3271244E20 m³·s⁻² |
| `{MS}` | Sun mass | 1.988409870698051E30 kg |
| `{RS}` | Sun radius | 6.957E8 m |
| `{LS}` | Sun luminosity | 3.828E26 W |
| `{TS}` | Sun effective temperature | 5772 K |
| `{S0}` | Solar constant at 1 au | 1361 W·m⁻² |

### In Finance mode

**Day counts and periods**

| Type | Constant | Value |
|---|---|---|
| `{d360}` | Days in a year, 30/360 and Actual/360 | 360 days |
| `{d365}` | Days in a year, Actual/365 | 365 days |
| `{d366}` | Days in a leap year | 366 days |
| `{davg}` | Days in a year, average | 365.25 days |
| `{d30}` | Days in a month, 30/360 | 30 days |
| `{dm}` | Days in a month, average | 30.4375 days |
| `{td}` | Trading days in a year | 252 days |
| `{tm}` | Trading days in a month | 21 days |
| `{daily}` | Payments a year, daily | 365 |
| `{weekly}` | Payments a year, weekly | 52 |
| `{biweekly}` | Payments a year, every two weeks | 26 |
| `{semimonthly}` | Payments a year, twice a month | 24 |
| `{monthly}` | Payments a year, monthly | 12 |
| `{quarterly}` | Payments a year, quarterly | 4 |
| `{semiannual}` | Payments a year, twice a year | 2 |

**Rates and bonds**

| Type | Constant | Value |
|---|---|---|
| `{bp}` | Basis point | 1E-4 |
| `{tick}` | Bond price tick, 1/32 | 0.03125 |
| `{par}` | Bond par value, per 100 | 100 |
| `{e}` | Euler’s number | 2.718281828459045 |
| `{r72}` | Rule of 72, doubling time × rate % | 72 |
| `{r69}` | Doubling, continuous compounding, 100·ln 2 | 69.31471805599453 |
| `{r114}` | Rule of 114, tripling | 114 |
| `{r144}` | Rule of 144, quadrupling | 144 |

**Risk**

| Type | Constant | Value |
|---|---|---|
| `{volday}` | Annual volatility from daily, √252 | 15.874507866387544 |
| `{volweek}` | Annual volatility from weekly, √52 | 7.211102550927978 |
| `{volmonth}` | Annual volatility from monthly, √12 | 3.4641016151377544 |
| `{z90}` | Normal quantile, 90 % one-sided | 1.2815515655446004 |
| `{z95}` | Normal quantile, 95 % one-sided | 1.6448536269514722 |
| `{z975}` | Normal quantile, 97.5 % one-sided | 1.959963984540054 |
| `{z99}` | Normal quantile, 99 % one-sided | 2.3263478740408408 |
| `{z995}` | Normal quantile, 99.5 % one-sided | 2.5758293035489004 |
| `{z999}` | Normal quantile, 99.9 % one-sided | 3.090232306167846 |
