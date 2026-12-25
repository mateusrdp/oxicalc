# Graphs

Choose **ƒ**, then **∿**. Graphs show how one quantity depends on another: where two curves meet, where one peaks, or when a value is reached.

- [Before you start](#before-you-start)
- [The keys](#the-keys)
- [Entering functions: Y=](#entering-functions-y)
- [Choosing what to see: the window](#choosing-what-to-see-the-window)
- [Moving and zooming](#moving-and-zooming)
- [Reading values: trace](#reading-values-trace)
- [Zeros, peaks and intersections](#zeros-peaks-and-intersections)
- [Slope and area](#slope-and-area)
- [The table](#the-table)
- [Example: can the boat leave the harbour?](#example-can-the-boat-leave-the-harbour)
- [How curves are drawn](#how-curves-are-drawn)

## Before you start

- A function is an expression with `x`, such as `x^2-3` or `2sin(x)`. You can leave out `×` before a name or a parenthesis.
- In this topic the display belongs to the plot. There is no input line; to calculate something, choose **√**.
- **Y=**, the window and the table setup are **panels**: go through the rows with **↑** and **↓** or by tapping, type a value, and press **Enter** or **✓**. **Esc** or **✕** closes them.
- The angle setting (**360°** or **2π**) applies to `sin`, `cos` and `tan` here too. Curves in textbooks nearly always mean radians.

## The keys

| Key | Keyboard | What it does |
|---|---|---|
| **Y=** | **Ctrl+Y** | Enter functions |
| Frame | **Ctrl+W** | Window: the range of x and y |
| **Δx** | **Ctrl+B** | Table setup |
| Table, or **∿** while the table is open | **Ctrl+T** | Switches between plot and table |
| **3D** | `3` | [Graphs in 3D](scientific-surfaces.md), for functions of x and y |
| Crosshair | **T** | Trace on or off |
| **∫** | **A** | Area from here on, or no area |
| Peak with a dot | **P** | Moves the cursor to the next zero, highest or lowest point, or intersection |
| **+**, **−** | `+`, `-` | Zoom in or out by a factor of 2 |
| **1:1** | `0` | Back to the window you set last |
| **↕** | **F** | Fit: chooses the range of y so that all curves can be seen |
| **±10** | `S` | Standard window: −10 to 10 in both directions |
| **◀ ▲ ▼ ▶** | Arrow keys | Move the plot; with trace on, move the cursor; in the table, scroll |
| | **Page Up**, **Page Down** | Ten table rows up or down |
| | **Esc** | Ends the area, then the trace, or closes the table |

## Entering functions: Y=

1. Press **Y=**.
2. Type a function into one of the rows Y1 to Y10. The keypad has an **x** key.
3. **ON** and **OFF** at the end of a row show or hide its function without deleting it. **←** and **→** do the same for the selected row.
4. Press **∿** or **Enter** to draw. If a function has a mistake, the message names it.

Every function has its own colour, which the text above the plot uses as well. Functions can contain `ans`, variables and constants in braces. When you
store a new value in a variable, the curve follows. That makes it easy to try out what a parameter does: plot `a*x^2` and store different values in `a`.

Functions are saved when you close the app.

## Choosing what to see: the window

The window is the part of the plane on display. If the plot looks empty, the curve is probably outside of it.

| Row | Meaning |
|---|---|
| Xmin, Xmax | Left and right edge |
| Ymin, Ymax | Lower and upper edge |

Choose x by what makes sense in your problem. For y, press **↕** or **F**: it finds the range that shows every curve over the x in view. Where a curve goes to infinity, as `1/x` does at 0, the range is chosen for the rest of it. Like zooming, this does not change the window you set; to keep the range, open the window afterwards and press **∿**.

### Example: when do T-shirts pay off?

**The setting.** You want to sell printed T-shirts for 18 each. The print shop charges 460 for the setup and 6.50 per shirt. How many do you have to sell to break even?

**The solution.** With x shirts, you take in 18x and pay 6.5x + 460. You break even where the two lines cross.

**With the calculator.**

1. Press **Y=**. Y1: `18x`. Y2: `6.5x+460`. Press **∿**.
2. In the standard window there is hardly anything to see. Open the window with the frame key and enter `0`, `80`, `0` and `1500`. Press **∿**.
3. Press the crosshair or **T**. The cursor starts in the middle, at x = 40.
4. Press **▼** to jump to the other line. It shows the same y.

<img width="300" src="images/graph-functions.png" alt="The function editor with Y1 = 18x and Y2 = 6.5x+460"> <img width="300" src="images/graph-window.png" alt="The window panel with 0, 80, 0 and 1500"> <img width="300" src="images/graph-break-even.png" alt="The two lines crossing at x = 40, y = 720">

**The answer.** At 40 shirts, both are 720. From the 41st on, each one earns 11.50.

## Moving and zooming

| To do this | Mouse | Touch | Keyboard |
|---|---|---|---|
| Move | Drag | Drag with one finger | Arrow keys, without trace |
| Zoom | Wheel, at the pointer | Two fingers | `+`, `-` |
| Go back | **1:1** | **1:1** | `0` |

Zooming with the keys keeps the middle in place, or the trace cursor if there is one. Moving and zooming do not change the window you set, so
**1:1** always takes you back to it. The range you see is written above the plot, and the grid lines adapt so that they always have round numbers.

<img width="300" src="images/graph-standard.png" alt="1/(x-2), sqrt(x+4) and x^3/9-3x in the standard window"> <img width="300" src="images/graph-zoomed.png" alt="The same functions, zoomed in and moved to the right">

*Left: `1/(x-2)`, `sqrt(x+4)` and `x^3/9-3x` in the standard window. Right: after `+` and **▶**.*

## Reading values: trace

Trace puts a cursor on a curve and shows its coordinates.

- Start it with the crosshair or **T**, or tap near a curve.
- **◀** and **▶** move along the curve in round steps, about 200 for the width of the window. For finer steps, zoom in.
- **▲** and **▼** jump to the next function at the same x.
- `y = undefined` means that the function has no value there, such as `1/x` at 0.

### Example: a throw at the basket

**The setting.** A basketball player releases the ball at a height of 2.1 m, at 7.6 m/s and an angle of 52°. The rim is 3.05 m high. How far away should she stand?

**The solution.** Without air resistance, the height at the distance x is 2.1 + x·tan 52° − 9.81x²/(2·7.6²·cos² 52°). The ball should come **down** through the height of the rim.

**With the calculator.** The settings row has to show **360°**.

1. Press **Y=**. Y1: `2.1+x*tan(52)-9.81x^2/(2*7.6^2*cos(52)^2)`. Y2: `3.05`. Press **∿**.
2. Set the window to `0`, `6`, `0` and `5`.
3. Press **T** and hold **▶** until the cursor reaches the second crossing.

<img width="300" src="images/graph-throw.png" alt="The parabola of the throw and the height of the rim. The cursor is at x = 4.85, y = 3.037708037">

**The answer.** At 4.80 m the ball is at 3.08 m, and at 4.85 m at 3.04 m. She should stand about 4.8 m from the rim.

## Zeros, peaks and intersections

Press the key with the peak or **P**, and the cursor goes to the next special point to the right. The plot says what it is:

- **zero**: the curve crosses the x axis.
- **maximum**, **minimum**: the highest or lowest point around, kinks included.
- **meets Y2**: the curve crosses another one.

After the last one in view comes the first again. **▲** and **▼** change to another curve, which has its own points. Unlike the steps of the arrow keys, these points are exact to all digits shown.

Only points in view are found, and only if they are further apart than about a five-hundredth of the window. Where curves touch without crossing, there is no *zero* and no *meets*; a curve that touches the x axis has a minimum or maximum there with y = 0. Functions that contain `deriv` or `integral` have no maximum and minimum here, because their slope is not calculated.

## Slope and area

While trace is on, the plot shows **dy/dx**, the slope of the curve at the cursor. It is the [derivative](scientific-calculator.md#derivatives-and-integrals), calculated without rounding steps, and *undefined* at kinks and jumps.

To measure an area:

1. Move the trace cursor to where the area starts, and press **∫** or **A**. Without a cursor, the area starts in the middle of the plot.
2. Move the cursor. What lies between the curve and the x axis is shaded, and its size is shown.
3. Press **∫** again, or **Esc**, to end it.

**P** moves the cursor exactly to a zero or an intersection. For the area between two zeros, press **P** at the first, then **∫**, then **P** until you reach the second.

The size is the integral: what lies below the axis counts as negative. For the area without signs, plot `abs(…)` of the function.

Functions can contain `deriv` and `integral` themselves. `deriv(x^3-3x,x,x)` draws the derivative of x³ − 3x, and `integral(sin(t),t,0,x)` the area under the sine from 0 to x. For such functions dy/dx is not shown.
While the plot is drawn, integrals get less time than on the input line. Where that is not enough, or an integral is infinite, the curve has a gap and the plot says *no convergence in parts*.

### Example: from one tram stop to the next

**The setting.** A tram takes 60 seconds to the next stop. Its speed after x seconds is about 15·sin²(πx/60) metres a second. How far is it, and how hard does the tram accelerate after 15 seconds?

**The solution.** The distance is the area under the speed, and the acceleration its slope.

**With the calculator.** The settings row has to show **2π**.

1. Press **Y=**. Y1: `15sin(πx/60)^2`. Press **∿**.
2. Set the window to `0`, `60`, `0` and `20`.
3. Press **T**, hold **◀** until x = 0, and press **A**.
4. Hold **▶** until x = 15, read the slope, and go on to x = 60.

<img width="300" src="images/graph-area.png" alt="The speed of the tram with the area from 0 to 15 shaded, dy/dx = 0.7853981634 and area 40.88027561">

**The answer.** After 15 seconds the tram accelerates by 0.79 m/s² and has gone 41 m. At x = 60 the area is 450: the stops are 450 m apart.

## The table

The table lists x and the value of every function that is switched on.

1. Press **Δx**. **TblStart** is the first x and **ΔTbl** the step from row to row. It may be negative, but not 0.
2. Press the table key **▦** or **Enter**.
3. Scroll with the arrow keys, the wheel or a finger, in both directions without end. If there are more functions than fit, scroll sideways.

### Example: which phone plan?

**The setting.** One plan costs 25 a month for everything, another 10 plus 3 for each gigabyte. Which one is better for you?

**The solution.** You only need whole gigabytes, so a table is clearer than a plot.

**With the calculator.**

1. Press **Y=**. Y1: `25`. Y2: `10+3x`. Press **∿**.
2. Press **Δx**, leave 0 and 1, and press **Enter**.

<img width="300" src="images/graph-table-setup.png" alt="The table setup with TblStart 0 and ΔTbl 1"> <img width="300" src="images/graph-table.png" alt="The table: at x = 5 both columns are 25">

**The answer.** Both cost 25 at 5 GB. Below that the second plan is cheaper, above it the first.

## Example: can the boat leave the harbour?

**The setting.** In a harbour, the water is 2.1 m deep on average and rises and falls by 1.4 m, with 12.4 hours from one high tide to the next. At 3:00 it is at its average and rising. Your boat needs 1.5 m. When can you not leave?

**The solution.** The depth is 2.1 + 1.4·sin(2π(t − 3)/12.4), with t in hours since midnight. You are stuck while the curve is below 1.5.

**With the calculator.**

1. Set the angle to radians: the settings row has to show **2π**, because the formula uses 2π for a full period.
2. Press **Y=**. Y1: `2.1+1.4sin(2π(x-3)/12.4)`. Y2: `1.5`. Press **∿**.
3. Set the window to `0`, `24`, `0` and `4`.
4. Press **P** again and again. The cursor stops where the curve meets the line and at high and low tide.

<img width="300" src="images/graph-tide.png" alt="The tide over 24 hours with the line at 1.5 m. The cursor is at x = 14.52590562 and the plot says: meets Y2">

**The answer.** The curve meets the line at x = 2.13, 10.07, 14.53 and 22.47. You are stuck from about 10:04 to 14:32, and also before 2:08 and after 22:28.

## How curves are drawn

Curves are calculated once for every column of pixels. Where a curve jumps or goes to infinity, as `1/(x-2)` does at 2, OxiCalc looks closer and leaves a gap instead of drawing a vertical line. Where a function
starts or ends, as `sqrt(x+4)` does at −4, the line goes right up to that point. A spike thinner than one pixel can be missed; zoom in if you suspect one. Functions that take very long to calculate are drawn from fewer points, so that the app stays quick.

Only functions of x can be plotted here ([3D](scientific-surfaces.md) has those of x and y): no circles in one piece, no parametric or polar curves. For a circle, plot the upper and the lower half: `sqrt(9-x^2)` and `-sqrt(9-x^2)`.
