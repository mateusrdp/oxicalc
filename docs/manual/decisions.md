# Implementation decisions

Every choice has a price. This chapter lists what each one gains and what it costs. The numbers lead to the [registry](../DECISIONS.md), which has the alternatives, the measurements and the dates. Decisions that were replaced later are not repeated here;
the registry marks them.

- [Principles](#principles)
- [Technology and licence](#technology-and-licence)
- [The engine](#the-engine)
- [Exact arithmetic](#exact-arithmetic)
- [Derivatives and integrals](#derivatives-and-integrals)
- [How results are shown](#how-results-are-shown)
- [State and files](#state-and-files)
- [Interface](#interface)
- [Statistics, solver, polynomials](#statistics-solver-polynomials)
- [Finance](#finance)
- [Matrices](#matrices)
- [Graphs](#graphs)
- [Mobile](#mobile)
- [Packages and releases](#packages-and-releases)
- [Testing](#testing)

## Principles

| Decision | Benefit | Limitation |
|---|---|---|
| The TI-84 is an inspiration, not a specification. Where it is less precise, precision wins (D-020, D-021, D-022) | Better results: factorials up to 1000! and beyond instead of 69!, π with 16 digits instead of 14 | Results can differ from a TI-84 in the last digits, and key presses from a textbook do not apply |
| Percent, precedence and error messages follow the TI-84 (D-010, D-014) | Predictable: the same text always means the same | `200+10%` is 200.1, which surprises users of pocket calculators |
| Keyboard, mouse and touch are equal (D-036) | Fast for those who type, and usable on a phone | Every feature has to be built and tested for all of them |
| Three modes, with topics in Scientific (D-058) | Everyday users see a simple calculator | One more step to reach a graph or a list |

## Technology and licence

| Decision | Benefit | Limitation |
|---|---|---|
| Rust (D-002) | Fast, no garbage collector, memory errors ruled out by the compiler | Long builds; fewer people know it than JavaScript |
| Slint (D-002) | One interface for all systems, compiled to native code; starts quickly and needs no browser engine | A young toolkit: some platform features, such as screen readers on Android, are missing. Controls do not look like those of the system |
| GPL, version 3 or later (D-001) | Improvements stay free | The code cannot be used in closed programs |
| Slint under its royalty-free licence (D-003, D-055) | No fee, any platform | Slint's badge has to be on the download page. F-Droid does not accept this licence |
| Few dependencies, none in the engine (D-007, D-025, D-037, D-047, D-066) | Less to audit, faster builds, no surprises from others' updates | More code of our own to maintain |

## The engine

| Decision | Benefit | Limitation |
|---|---|---|
| Hand-written Pratt parser (D-007) | Small, full control over rules such as `%` and implied multiplication | No grammar file; stops at the first mistake |
| Evaluator generic over the kind of number (D-008) | Exact numbers were added without changing it | A little more abstract to read |
| Values are read once, while parsing (D-042) | Graphs and the solver evaluate a tree thousands of times without reading text | A tree belongs to one kind of number |
| Degrees are reduced before they become radians (D-042) | `cos(90)` is exactly 0 | Radians cannot profit: π/2 has no exact float. The exact domain solves that |
| Open parentheses close themselves; `x(x+1)` multiplies (D-042) | Less to type | A forgotten parenthesis in the middle is not noticed. `x2` has to stay an error |
| `nPr` and `nCr` are words between two numbers (D-018) | Written as in textbooks | The names cannot be used for anything else |
| Length, nesting and height of the tree are limited (D-013, D-043, D-093) | No input can crash the app | Extremely long formulas have to be split |

## Exact arithmetic

| Decision | Benefit | Limitation |
|---|---|---|
| Our own integers and fractions (D-066) | Small numbers three times as fast as with GMP, 30 KB instead of 329 KB, plain Rust on every platform | About 2200 lines to maintain; slower than GMP for huge numbers |
| At most 10 000 bits (D-067) | No calculation freezes the app; 1000! still fits | Larger results are rounded |
| Only the input line, panel fields and matrices are exact (D-067) | Graphs and the solver stay as fast as they were | Lists, finance and curves are floats |
| Sums of up to four square roots (D-071) | Everything that two roots can produce, at almost no cost | A third independent root, cube roots and nested roots become decimals |
| Tables for exact angles (D-072) | Complete, and fast | Covers rational degrees only |
| Signs and rounding by enclosing (D-073) | Never wrong, even where large parts cancel | Slower than a float comparison, though not noticeably |
| `√` is an operator that can be typed (D-074) | Every result can be typed, copied and stored as shown | Versions before 0.10 cannot read files that contain it |

## Complex numbers

| Decision | Benefit | Limitation |
|---|---|---|
| Off until switched on in Setup (D-080) | `i` stays a variable, and a mistyped root is still an error | One more setting |
| Two real numbers, each exact or not on its own (D-081) | `e^(iπ)` is −1, and 1/2+0.7i keeps its 1/2 | An exact part can make the other one look less precise than it is |
| Real numbers take the old path first (D-081) | Real calculations are as fast as before | Two domains to keep in step |
| Mathematica's principal values (D-082) | Agrees with books, mpmath and the TI-84 | `(-8)^(1/3)` differs from `nthroot(3,-8)` |
| Only the display has r∠θ (D-084) | Files and typed input have one form | `5∠53°` cannot be typed |

## Derivatives and integrals

| Decision | Benefit | Limitation |
|---|---|---|
| A node of their own in the tree (D-086) | The variable is bound like in mathematics, and mistakes have a place in the input | A new kind of node in every walk over the tree |
| Automatic differentiation (D-087) | Exact slopes, no step size, two to four times the cost of the function | No derivatives of derivatives or integrals |
| An error at every kink and jump (D-088) | No slope that is only a guess | `x*abs(x)` at 0 is refused although it has one |
| Real functions only (D-089) | One meaning, also with complex results on | No complex derivatives or contour integrals |
| Gauss–Kronrod with a substitution (D-090) | Singular ends work, smooth functions take 21 values | Decimals only; a very narrow peak can be missed |
| Work is counted, not timed (D-091) | The same result on every device, and nothing freezes | A hard integral is refused although more time would solve it |

## How results are shown

| Decision | Benefit | Limitation |
|---|---|---|
| Ten significant digits (D-011) | Readable, hides rounding noise | More digits exist but cannot be displayed |
| In exact form, a decimal means "rounded" (D-068) | You can trust a fraction | `e` or a measured constant never appears as a fraction |
| Results of panels are matched with a fraction if one fits to 12 digits (D-016) | 0.75 from the solver shows as 3/4 | A coincidence is possible: such a fraction is a very good guess, not a proof |
| Exact results over 400 digits become decimals (D-068) | The display stays usable | The full digits cannot be seen |
| Basic and Finance always show decimals (D-058) | Nothing to explain | Fractions need Scientific mode |
| Constants are written in braces (D-056) | `c` can be a variable and `{c}` the speed of light | Two more characters to type, and capitals matter |

## State and files

| Decision | Benefit | Limitation |
|---|---|---|
| Text files in TOML, one for each kind of data (D-009, D-017, D-026) | Can be read, edited and backed up; damage to one spares the others | Slower than a binary format, which does not matter at this size |
| A damaged file is replaced by defaults with a warning (D-012) | The calculator always starts | The warning only shows in a terminal, and the next change overwrites the file |
| Written to a second file, then renamed (D-043) | A crash cannot truncate data | None in practice |
| Exact numbers are stored as text (D-070, D-074) | Nothing is lost, and the format is readable | Older versions start with empty variables |
| The history is not saved | Nothing private stays on disk | It is gone when you close the app |

## Interface

| Decision | Benefit | Limitation |
|---|---|---|
| Every tool is a form with rows (D-045) | A new tool is one type; all behave alike | No free layouts, such as a grid for matrices |
| Keypad keys become key events (D-045) | Keyboard and keypad cannot differ | The order of events needs care, because a handler cannot be entered twice |
| The keypad is data (D-045) | Changing it means editing a list | Unusual keys need a new field in that list |
| A panel's single result becomes `ans` (D-045) | It can be used right away | It replaces the last result |
| The keypad folds and its height can be changed (D-057) | More room for the display | One more control to discover |
| Symbols on keys, words as names (D-065) | Fits small screens and needs no translation | Some symbols have to be learned; tooltips help only on a computer |
| Modes, topics and setup in one row (D-077) | More room for the display | Buttons of 36 pixels on phones, below the usual 44 |
| The manual is a web page opened by a link in Setup (D-078) | Always current, no space in the app, readable on GitHub | Needs a connection |

## Statistics, solver, polynomials

| Decision | Benefit | Limitation |
|---|---|---|
| One root finder, Brent's method, for everything (D-044) | One place to test | Needs a change of sign |
| The solver starts with Newton's method (D-044) | Fast; no limits have to be given | Finds the solution near the guess, not all |
| The limits are strict (D-034) | You decide which solution you get | A solution just outside is not reported |
| Complex roots only with complex results on (D-035, D-085) | Simple display for everyone else | A setting to find |
| Complete factoring by Zassenhaus' method (D-069) | "Irreducible" is a fact and not a guess | Limited to degree 40; about 800 lines of code |
| Quadratic fit with orthogonal polynomials (D-044) | Right for data such as years | Harder to follow than the textbook formula |
| Exponential fit through logarithms (D-044) | The same result as a TI-84 | Not the smallest absolute error |
| A single value has no sample deviation, an empty list is an error (D-032) | Honest | None |

## Finance

| Decision | Benefit | Limitation |
|---|---|---|
| Calculating with logarithms of growth (D-044) | Precise for tiny and for negative rates | Less obvious than the usual formula |
| Amounts are not rounded in between (D-059) | Mathematically right | Can differ by a cent from a bank |
| Payments at the end of the period (D-059) | One setting less | Leases paid in advance need a workaround |
| The first flow is not discounted (D-059) | Matches how projects are described | Differs from Excel's `NPV` |
| Declining balance does not switch to straight line (D-059) | Simple and predictable | Some tax rules require the switch |

## Matrices

| Decision | Benefit | Limitation |
|---|---|---|
| Up to 10×10, one line per row (D-048) | Readable on a phone, no grid to operate | Not for large data |
| `L ÷ R` is L·R⁻¹ (D-048) | Reads from left to right | Solving A·x = b needs RREF or the inverse |
| Exact if all entries are (D-075) | No rounding at all; singular is certain | Up to 30 ms for the worst case, and a float entry makes everything float |
| Floats: singular by condition number (D-049) | Separated every case that was tried | An almost singular matrix is calculated without a warning |
| Long exact entries appear as ≈ decimals (D-076) | The table stays readable | The full value has to be opened in the editor |

## Graphs

| Decision | Benefit | Limitation |
|---|---|---|
| Drawn with Slint's `Path` (D-050) | Sharp, fast in large windows, no other library | An own rasterizer would be faster in small windows without a graphics card |
| Points that cannot be seen are left out (D-050) | Two to five times as fast | None that can be seen |
| Curves are fetched when a frame is drawn (D-050) | No timers; unchanged plots cost nothing | The view has to know when they are out of date, hence the revision number |
| Breaks at poles and jumps (D-052) | No false vertical lines | More calculation at steep places; spikes thinner than a pixel can be missed |
| Two windows: the one you set and the one you see (D-051) | You can always go back; dragging never writes to disk | A view reached by dragging is not saved |
| Slope and area belong to the trace cursor (D-092) | One key more, and both follow the cursor | One area at a time |
| Grid spacing is automatic (D-051) | Always readable | It cannot be set |
| Every value of a curve counts as work, not only integrals (D-100) | No function can hold up the app | Extremely long ones are drawn coarsely |
| Fit changes the view and not the window (D-101) | Trying it costs nothing | To keep it, the window has to be confirmed |
| One key for zeros, extremes and intersections (D-102) | Nothing to choose, no limits to type as on the TI-84 | Several presses where there are many points |
| 3D has functions and a window of its own (D-095) | `y` stays a variable in 2D, and old files load unchanged | One switch more |
| Own renderer for surfaces, without the graphics card (D-094) | No new library, the same picture everywhere, tested without a screen | Outlines are not smoothed |
| The same quality while turning (D-094) | No timers, and nothing jumps when you let go | Four very wavy surfaces turn at less than 60 frames a second in a large window |
| Surfaces end where they leave the box (D-096) | Poles become openings instead of walls | A steep surface can seem to have holes |
| Arrows follow the screen (D-098) | ▲ always leads away from you | The axis they move along depends on the view |

## Mobile

| Decision | Benefit | Limitation |
|---|---|---|
| The app is a library with a thin program per platform (D-060) | The same code everywhere | One crate more |
| Android package without Gradle or Java (D-061) | 60 lines of script instead of a build system | Android features that need Java are out of reach |
| 64-bit ARM only (D-061) | Half the download | Old 32-bit phones are left out |
| Hand-written Xcode project (D-062) | Opens in Xcode without another tool | Changes to it are made by hand |
| No App Store (D-062) | No yearly fee | iPhone users have to build it themselves, and a free account makes them repeat it every seven days |
| The system's keyboard never opens (D-063) | It cannot cover the keypad | No pasting on a phone |
| GitHub and Obtainium instead of F-Droid or Google Play (D-064) | Updates straight from the source | Harder to find; F-Droid needs work on Skia and the licence |

## Packages and releases

| Decision | Benefit | Limitation |
|---|---|---|
| One binary for all Linux packages, built on Debian 12 (D-053) | What was tested is what everyone gets; runs on systems from 2022 on | x86-64 only, and nothing older |
| Each system's own packaging tools (D-053) | Nothing extra to trust | More scripts than with a ready-made helper |
| Signed repositories on GitHub Pages (D-054) | Free, updates with the system, no third party | Only the newest version is offered there |
| One key without passphrase or expiry (D-054) | Users add the repository once | If it leaks, everybody has to add it again |
| Releases are started by hand and create the tag (D-054) | A tag always means a finished release | One manual step |

## Testing

| Decision | Benefit | Limitation |
|---|---|---|
| Expected results come from published sources | A wrong formula cannot confirm itself | Finding sources takes time |
| Tests click and type like a user, without a screen (D-023, D-046) | They notice a key that enters the wrong sign | An internal crate of Slint has to match its version exactly |
| The examples of this manual are tests, and draw its pictures (D-079) | The manual cannot promise what the app does not do | An example lives in two places, the text and the test |
