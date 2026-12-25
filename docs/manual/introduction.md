# Introduction

OxiCalc is a calculator for Linux, Android, iOS, Windows and macOS. It does everyday sums, and it
also does what usually needs a graphing calculator: functions, exact fractions and roots, equations,
statistics, matrices, graphs and finance. It is free software, works offline, and is written in
[Rust](https://www.rust-lang.org) with a [Slint](https://slint.dev) interface.

It has three modes, so that you only see what you need:

- **Basic**: arithmetic, percent, powers, roots and a memory.
- **Scientific**: functions, exact results, complex numbers, more than a hundred physical constants, an equation
  solver, polynomials, derivatives, integrals, statistics, matrices and graphs.
- **Finance**: loans and savings, amortization, interest, investments, depreciation, margins and tax.

## Where the idea comes from

<img align="right" width="190" src="images/ti-84-plus.jpg" alt="A TI-84 Plus: a black and silver graphing calculator with a grey-green screen and about fifty keys">

OxiCalc's set of features is inspired by the **TI-84 Plus**, the graphing calculator that a generation
of students learned with.

Texas Instruments made its first graphing calculator, the TI-81, in
[1990](https://education.ti.com/en/about/timeline.html). The TI-83 of 1996 added statistics and
finance, and the TI-83 Plus of 1999 added memory that could take new applications. The **TI-84 Plus**
followed in [June 2004](https://education.ti.com/en/customer-support/knowledge-base/ti-83-84-plus-family/general-information/12662)
with the same keys and menus, a faster processor and a USB port. By today's standards it is tiny: a
15 MHz Zilog Z80, 24 KB of memory for the user and a
[screen of 96×64 dots](https://en.wikipedia.org/wiki/TI-84_Plus_series). A colour screen came in 2013,
the slimmer TI-84 Plus CE in 2015, and Python in 2021. The family is still made and still taught.

Several things made it last:

- **Schools settled on it.** TI invested in
  [training for teachers and in textbook supplements](https://www.edweek.org/technology/four-decades-of-domination/2008/01)
  that show its key presses step by step. In the year to June 2014, TI had
  [93 % of graphing calculator sales in the United States](https://www.mentalfloss.com/article/73831/why-are-graphing-calculators-so-expensive),
  as The Washington Post reported.
- **Exams allow it.** It is
  [approved for the SAT, the ACT, AP and IB tests](https://education.ti.com/84-info), where a phone
  is not.
- **It stayed the same.** What you learned on a TI-83 in 1996 still works, and so do most programs.
- **It covers a whole course.** One device takes you from fractions to calculus, statistics and
  compound interest.

It also has limits. Results have about ten visible digits, the screen is small, many functions sit
behind a second key or three menus deep, and critics have long pointed out that its price
[hardly fell](https://thehustle.co/graphing-calculators-expensive) while everything else in electronics
got cheaper.

OxiCalc takes the breadth of the TI-84 and rethinks the rest. It does not imitate the keypad or the
menus, and where the original rounds, OxiCalc prefers the most precise answer. It is not an emulator
and does not run TI programs.

<br clear="right">

## Who it is for

- **Students and teachers** of mathematics, physics, chemistry, statistics and economics, from school
  to university. Check your exam's rules first: most exams that allow a TI-84 do not allow a phone.
- **Engineers, scientists and technicians** who want constants, engineering notation, matrices
  and quick plots without opening a computer algebra system.
- **People who work with money**: accountants, shop owners, and anyone comparing loans.
- **Everyone else.** You do not need any of the advanced features to benefit from them. The app opens
  in Basic mode, which looks like a pocket calculator and stays out of your way. What you get over the
  one that came with your phone is accuracy and speed:
  - **Accuracy.** Sums are calculated exactly wherever that is possible, not rounded at each step.
    `0.1+0.2-0.3` is 0 and `1/3*3` is 1. Ordinary floating-point arithmetic makes the first one
    about 5.6E-17.
  - **Speed.** A typical line takes about a millionth of a second to calculate on a desktop computer, so
    the answer is there as soon as you ask for it.
  - **Peace.** No advertisements, no account, no tracking, no permissions. The app itself never
    connects to the internet; the link to the manual opens your browser.

## What it does not do

OxiCalc is a calculator, not a computer algebra system: it calculates derivatives and integrals as
numbers, but does not simplify, differentiate or integrate formulas. It has no programming and no 3D graphs. Numerical
results that cannot be exact carry about 15 significant digits, of which ten are shown.

---

*Photo: [TI-84 Plus front](https://commons.wikimedia.org/wiki/File:TI-84_Plus_front.jpg) by Kevauto,
[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), reduced in size. TI-84 Plus is a
product of Texas Instruments, which has no connection with OxiCalc.*
