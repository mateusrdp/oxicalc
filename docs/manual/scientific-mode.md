# Scientific mode

Scientific mode (**ƒ**) holds everything for science, engineering and mathematics. Four buttons next to the modes
choose a topic:

| Button | Topic | Chapter |
|---|---|---|
| **√** | Calculator | [Functions, exact results, constants, variables, solver, polynomials, derivatives, integrals](scientific-calculator.md) |
| **σ** | Statistics | [Lists, summaries, regression, distributions](scientific-statistics.md) |
| **[ ]** | Matrices | [Editor and operations](scientific-matrices.md) |
| **∿** | Graphs | [Functions, window, tracing, table](scientific-graphs.md), and [3D](scientific-surfaces.md) |

The input line, the history, `ans` and the variables are shared by the first three topics, so you can carry a result from
one to the next. The graph topic uses the display for the plot; the functions there can use `ans` and the variables.

## The settings row

The row below the topics has three buttons. A click moves each on to its next choice, and the results on screen
follow at once. On small phones the row is hidden; the same settings are in Setup (**Ctrl+M**).

| Button shows | Setting |
|---|---|
| **360°** or **2π** | Angles in degrees or in radians |
| **0.5** or **½** | Results as decimals or in exact form. **a/b** on the keypad and **Ctrl+F** do the same |
| **1000**, **10ⁿ** or **10³ⁿ** | Decimals written normally, in scientific or in engineering notation |

### Degrees and radians

A full turn is 360 degrees or 2π radians. Geometry, surveying and construction mostly use degrees. Calculus, oscillations
and waves use radians. The setting applies to `sin`, `cos`, `tan` and their inverses, and to graphs. It does not
change what is already in the history.

### Decimal or exact

OxiCalc calculates with fractions, square roots and multiples of π exactly. This setting only decides how such a
result is written:

| Calculation | **0.5** | **½** |
|---|---|---|
| `1/3+1/2` | 0.8333333333 | 5/6 |
| `sqrt(12)` | 3.464101615 | 2√3 |
| `ln(2)` | 0.6931471806 | 0.6931471806 |

With **½**, a decimal therefore tells you that the number was rounded.

### Notations

| Notation | 0.000047 | 12345.67 | Good for |
|---|---|---|---|
| **1000** Normal | 4.7E-5 | 12345.67 | Everyday numbers. Below 0.001 and from 10¹⁰ on it uses an exponent |
| **10ⁿ** Scientific | 4.7E-5 | 1.234567E4 | Comparing sizes |
| **10³ⁿ** Engineering | 47E-6 | 12.34567E3 | Units with prefixes: E-6 is micro, E3 is kilo |

## The bottom row of the keypad

These keys are there in the calculator, statistics and matrix topics.

| Key | Keyboard | What it does | Explained in |
|---|---|---|---|
| **▶x** | **Ctrl+S** | Stores the last result in a variable | [Variables](scientific-calculator.md#variables) |
| **x▶** | type the letter | Inserts a variable | [Variables](scientific-calculator.md#variables) |
| **a/b** | **Ctrl+F** | Switches between exact and decimal results | [Exact results](scientific-calculator.md#exact-results) |
| **x** | type it | The usual variable in derivatives and integrals | [Derivatives and integrals](scientific-calculator.md#derivatives-and-integrals) |
| **x=?** | **Ctrl+E** | Equation solver | [Solving equations](scientific-calculator.md#solving-equations) |
| **xⁿ** | **Ctrl+P** | Polynomials | [Polynomials](scientific-calculator.md#polynomials) |

## Compact or full keypad

The calculator topic always shows every function key, including those for [complex numbers](scientific-calculator.md#complex-numbers) while these are on; **10ˣ** then makes room for them and is typed `10^(`. In statistics, matrices and the editor of graph functions, Setup → Keypad
decides: COMPACT leaves more room for the display, FULL shows all function keys. A function can be typed even when it has no
key on screen.

## Shortcuts

All of them work in every topic except graphs, which has [its own](scientific-graphs.md#the-keys).

| Keys | Opens |
|---|---|
| **Ctrl+K** | Constants |
| **Ctrl+E**, **Ctrl+P** | Equation solver, polynomials |
| **Ctrl+F** | Exact or decimal results |
| **Ctrl+S**, then a letter | Store in a variable |
| **Ctrl+L**, **Ctrl+1**, **Ctrl+R**, **Ctrl+D** | Lists, summary, regression, distributions |
| **Ctrl+G**, **Ctrl+O** | Edit matrices, matrix operations |
| **Ctrl+M**, **Ctrl+H** | Setup, fold the keypad |
