# Getting started

How to install OxiCalc is described in the [README](../../README.md#installing). This chapter shows the
parts that are the same in every mode.

- [The window](#the-window)
- [Your first calculation](#your-first-calculation)
- [Typing and correcting](#typing-and-correcting)
- [History and the last result](#history-and-the-last-result)
- [Panels](#panels)
- [Setup](#setup)
- [On a phone or tablet](#on-a-phone-or-tablet)
- [What is saved, and where](#what-is-saved-and-where)
- [When something goes wrong](#when-something-goes-wrong)

## The window

<img align="right" width="300" src="images/window-light.png" alt="The window in Basic mode with the light theme: mode buttons on top, the display with 12*7.5 = 90, the input line, and the keypad">

From top to bottom:

1. **Modes and Setup.** **±** is Basic, **ƒ** Scientific and **$** Finance. The button with the sliders
   on the right is Setup. In Scientific mode, four more buttons choose a topic.
2. **The display.** Past calculations are at the top, the latest result in large digits below them, and
   the input line at the bottom.
3. **The strip between display and keypad.** In Scientific and Finance mode the list of constants is on
   the left. Drag the short line in the middle to make the keypad larger or smaller. The arrow on the
   right folds the keypad away.
4. **The keypad.** Digits are the largest keys. The colours tell the groups apart: orange for
   operators, teal for functions, purple for memory and variables, blue for moving, red for erasing,
   and green for tools that open a panel.

Everything works with the mouse, by touch and from the keyboard. If you prefer to type, fold the keypad
away with **Ctrl+H** and give the whole window to the display:

<img width="300" src="images/keypad-folded.png" alt="The window with the keypad folded away, showing 1/3*3 = 1, 0.1+0.2-0.3 = 0 and 2^100 = 1.2676506E30">

<br clear="right">

## Your first calculation

1. Type `12*7.5`, or press **1 2 × 7 . 5**. You do not have to click the input line first.
2. Press **Enter** or **=**.
3. The result, 90, appears in large digits, and the calculation moves up into the history.

You write a calculation the way you would on paper, all in one line, and get one answer. There is no need
to work out parts of it first: `*` and `/` come before `+` and `-`, and parentheses come before
everything.

Results show up to ten digits. Very large and very small ones use an exponent: `1.2676506E30` means
1.2676506 × 10³⁰. The calculator keeps more digits than it shows and calculates on with all of them.

## Typing and correcting

| To do this | Keyboard | Keypad |
|---|---|---|
| Multiply, divide | `*`, `/` | **×**, **÷** |
| Power, square root | `^`, `sqrt(` or `√` | **^**, **√** |
| Start with a negative number | `-` | **(−)** |
| Move the caret | **←**, **→** | **◀**, **▶** |
| Delete one character | **Backspace** | **⌫** |
| Clear the line, the result and the card | **Esc** | **AC** |

- **Parentheses you leave open** at the end close themselves: `sqrt(2+7` is 3.
- **You may leave out the multiplication sign** before a parenthesis, a name or a root: `2(3+4)`, `2π`
  and `3√2` multiply. A name followed by a number does not, so `x2` is an error and not 2x.
- **Upper and lower case do not matter**, except in the names of [constants](reference.md#constants).
- The decimal separator is always a point. The comma separates the arguments of a function.

> **Take care with a division before an implied product.** `1/2π` means (1/2)·π, because
> multiplication and division have the same rank and run from left to right. Write `1/(2π)` if both
> belong under the fraction bar.

## History and the last result

- **Reuse a result.** The name `ans` stands for the last result. An operator on an empty line continues from
  it, so after 90, typing `/4` gives `ans/4` = 22.5.
- **Minus is different.** On the keyboard, `-` on an empty line starts a negative number. To subtract from
  the last result, press **−** on the keypad or type `ans-`.
- **Bring back a line.** **↑** and **↓** go through earlier calculations, or click one. It comes back to the
  input line, where you can change it and press **Enter** again.
- **Scroll** with the wheel, a finger, or **Page Up** and **Page Down**.

The history lasts until you close the app.

## Panels

Tools such as the equation solver, the loan calculator or Setup itself open a **panel**: a form over the
display. All of them work alike:

| To do this | Keyboard | Mouse or touch |
|---|---|---|
| Go to another row | **↑**, **↓** or **Tab** | Tap the row |
| Change a choice (blue text) | **←**, **→** | Tap it, or **‹** and **›** |
| Fill in a value | Type it | Use the keypad |
| Empty the row | | **AC** |
| Calculate or save | **Enter** | **✓** |
| Close without calculating | **Esc** | **✕** |

- A value can be a calculation: `30*12`, `45/365` or `ans/2`.
- Typing into a number you have just selected replaces it.
- If something is missing, **Enter** goes to that row instead of calculating.
- The result appears on a **card** above the input line. If it is a single number, it also becomes `ans`.
- A panel remembers what you entered until you close the app.

## Setup

Open it with the sliders button or **Ctrl+M**.

<img width="300" src="images/setup.png" alt="The Setup panel with its rows: mode, scientific topic, angle, numbers, notation, complex results, keypad, theme, two limits and the link to the manual">

| Row | Choices | Meaning |
|---|---|---|
| Mode | BASIC, SCIENTIFIC, FINANCE | The same as the buttons at the top |
| Scientific topic | CALC, STAT, MATRIX, GRAPH | What Scientific mode shows |
| Angle | DEG, RAD | Whether angles are in degrees or radians, in every mode |
| Numbers | DECIMAL, FRACTION | How Scientific mode writes exact results: `0.8333333333` or `5/6` |
| Notation | NORMAL, SCI, ENG | How Scientific mode writes decimals: `12345.67`, `1.234567E4` or `12.34567E3` |
| Complex results | OFF, a+bi, r∠θ | Whether results may be [complex numbers](scientific-calculator.md#complex-numbers), and how they are written, in every mode |
| Keypad | COMPACT, FULL | Whether the function keys also appear in the topics other than the calculator |
| Theme | SYSTEM, DARK, LIGHT | SYSTEM follows your desktop |
| Max input length | 1 to 1024 | Longest line, in characters |
| Max nesting | 1 to 512 | How many parentheses may be inside each other |
| Manual | | Opens this manual in your browser |

Choices take effect at once. The two limits take effect with **Enter** or **✓**. On the row **Manual**,
**Enter** opens the manual instead.

## On a phone or tablet

<img width="260" src="images/phone-upright.png" alt="OxiCalc on an upright phone in Scientific mode, showing 1/3+1/4 = 7/12"> <img width="460" src="images/phone-sideways.png" alt="OxiCalc on a phone lying on its side, with the keypad to the right of the display">

- Turn the phone on its side to have the keypad next to the display. Folding the keypad gives the display
  the whole width.
- On small screens the row with angle and number format is left out. The same settings are in Setup, and
  **a/b** switches between exact and decimal results.
- The system's keyboard never opens, because the keypad has everything the calculator reads. For that
  reason you cannot paste text on a phone. An attached keyboard works like on a computer.
- The back button or gesture closes what is open first, and then the app.

## What is saved, and where

Settings, variables, the memory, lists, matrices, graph functions, the graph windows and the table setup
are saved at once and are there the next time. The history, `ans` and what you typed into panels are not.

| System | Folder |
|---|---|
| Linux | `~/.config/oxicalc`, or `oxicalc` in `$XDG_CONFIG_HOME` |
| Flatpak | `~/.var/app/io.github.mateusrdp.oxicalc/config/oxicalc` |
| Windows | `%APPDATA%\oxicalc` |
| macOS | `~/Library/Application Support/oxicalc` |
| Android, iOS | Private to the app |

The files are plain text: `config.toml`, `variables.toml`, `lists.toml`, `matrices.toml` and `graph.toml`.
You can edit them while the app is closed. Deleting one resets what it holds. If a file is damaged, the app
starts with the defaults and overwrites the file at the next change, so copy it first if it matters. The
[architecture chapter](architecture.md#state-files) describes the format.

## When something goes wrong

An error is shown in red and your line stays as it was. If the calculator knows where the mistake is, the
caret moves there.

<img width="300" src="images/basic-error.png" alt="The line 240/(12-3*4) with the message ERR: DIVIDE BY 0">

| Message | Usual cause |
|---|---|
| `ERR: SYNTAX` | Something is missing or misplaced, such as two operators in a row |
| `ERR: UNDEFINED` | A name that is not known, or a variable without a value |
| `ERR: DIVIDE BY 0` | A divisor that works out as 0 |
| `ERR: DOMAIN` | A value the function does not take, such as `ln(0)`, `2.5!` or `tan(90)` |
| `ERR: NONREAL ANS` | The result would be a complex number, such as `sqrt(-4)`. Setup can [allow them](scientific-calculator.md#complex-numbers) |
| `ERR: OVERFLOW` | The result is too large |
| `ERR: ARGUMENT` | A function with too many or too few values, such as `log(8,2)` |

The messages of the panels are in the [reference](reference.md#error-messages).

**Sine and cosine look wrong?** Check the angle setting. In degrees `sin(30)` is 0.5, in radians it is
−0.988. The button at the top left of Scientific mode shows **360°** or **2π**.
