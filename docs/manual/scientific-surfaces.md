# Graphs in 3D

Choose **ƒ**, then **∿**, then **3D**. A 3D graph shows how one quantity depends on two others: where a cost is lowest, or which of two offers is better for which use.

- [Before you start](#before-you-start)
- [The keys](#the-keys)
- [Entering functions: Z=](#entering-functions-z)
- [Turning and zooming](#turning-and-zooming)
- [Choosing what to see: the window](#choosing-what-to-see-the-window)
- [Reading values: trace](#reading-values-trace)
- [Example: the aquarium that needs the least glass](#example-the-aquarium-that-needs-the-least-glass)
- [Example: which car for the trip?](#example-which-car-for-the-trip)
- [How surfaces are drawn](#how-surfaces-are-drawn)

## Before you start

- A function is an expression with `x` and `y`, such as `x^2-y^2`. Its value is the height z of a surface over the point (x, y).
- **3D** and **2D** switch between this plot and the [graphs of one variable](scientific-graphs.md). Each keeps its own functions and its own window. The app opens with the one you used last.
- `x` and `y` always mean the place on the plot here. In **Y=**, `y` is a variable like any other.
- The angle setting (**360°** or **2π**) applies here too. Formulas with waves nearly always mean radians.

## The keys

| Key | Keyboard | What it does |
|---|---|---|
| **Z=** | **Ctrl+Y** | Enter functions |
| Frame | **Ctrl+W** | Window: the range of x, y and z |
| **2D** | `2` | Back to graphs of one variable. There, **3D** or `3` leads here |
| Crosshair | **T** | Trace on or off |
| **Z▶** | **N** | Trace the next surface |
| **+**, **−** | `+`, `-` | Zoom in or out by a factor of 2 |
| **1:1** | `0` | Back to the window you set last, seen from the usual side |
| **↕** | **F** | Fit: chooses the range of z so that all surfaces can be seen |
| **±10** | `S` | Standard window: −10 to 10 in all directions |
| **◀ ▲ ▼ ▶** | Arrow keys | Turn the plot; with trace on, move the cursor |
| | **Esc** | Ends the trace |

## Entering functions: Z=

1. Press **Z=**.
2. Type a function into one of the rows Z1 to Z4. The keypad has keys for **x** and **y**.
3. Press **∿** or **Enter** to draw.

**ON** and **OFF** show or hide a function, as in 2D. Functions can contain `ans`, variables, constants in braces, `deriv` and `integral`.

<img width="300" src="images/space-functions.png" alt="The editor with Z1 = 10sin(sqrt(x^2+y^2))/sqrt(x^2+y^2)"> <img width="300" src="images/space-ripple.png" alt="A round hill with a ring of waves around it, in a box with numbers for x, y and z">

*Ripples around a point, in radians and the standard window.*

## Turning and zooming

| To do this | Mouse | Touch | Keyboard |
|---|---|---|---|
| Turn, tilt | Drag | Drag with one finger | Arrow keys, without trace |
| Zoom | Wheel | Two fingers | `+`, `-` |
| Go back | **1:1** | **1:1** | `0` |

The front of the plot follows your finger. You can look at it from above, which makes it a map, and from below. Zooming keeps the middle in place, or the trace cursor if there is one.

## Choosing what to see: the window

The window has a range for z as well. A surface ends where it leaves the box, at the top and at the bottom too. If the plot is empty or flat, press **↕** or **F**: it finds the range of z for the x and y in view. Where a surface goes to infinity, the range is chosen for the rest of it.

## Reading values: trace

- Tap a surface to put the cursor there, or start in the middle with the crosshair or **T**.
- The arrow keys move the cursor in round steps, about 200 for the width of the window. They follow the screen: **▲** leads away from you, however the plot is turned.
- **Z▶** or **N** goes to the next surface at the same place, also if it is hidden. A cursor behind a surface is drawn pale.
- **dz/dx** is the slope in the direction of x, with y held still, and **dz/dy** the one in the direction of y. They are called partial derivatives.

Where a surface has a highest or a lowest point inside of the window, both slopes are 0. Both are 0 in the middle of a saddle too, so have a look at the shape.

## Example: the aquarium that needs the least glass

**The setting.** You want to build an open aquarium that holds 32 litres. Which size takes the least glass?

**The solution.** With a base of x times y decimetres, the height has to be 32/(xy). The glass is the base and four sides: xy + 2x·32/(xy) + 2y·32/(xy), which is xy + 64/y + 64/x.

**With the calculator.**

1. Press **3D**, then **Z=**. Z1: `x*y+64/x+64/y`. Press **∿**.
2. Open the window and enter `1`, `10`, `1`, `10`, `0` and `150`. Press **∿**.
3. Press **T** and go downhill until both slopes are 0. A negative slope means that it goes on downwards.

<img width="300" src="images/space-aquarium.png" alt="A surface like a hammock, with the cursor at its lowest point: x = 4, y = 4, z = 48, both slopes 0">

**The answer.** The base should be 4 by 4 dm, so the height is 32/16 = 2 dm. That takes 48 dm² of glass.

## Example: which car for the trip?

**The setting.** A rental car costs 45 a day plus 0.10 per kilometre. A shared car costs nothing per day but 0.55 per kilometre. When is which one cheaper?

**The solution.** The price depends on the days x and the kilometres y. The better offer is the lower surface.

**With the calculator.**

1. Press **3D**, then **Z=**. Z1: `45x+0.1y`. Z2: `0.55y`. Press **∿**.
2. Set the window to `1`, `7`, `0`, `700`, `0` and `400`.
3. Hold **▲** until you look at the plot from below: you see the cheaper one everywhere.

<img width="300" src="images/space-cars.png" alt="Two sloping planes that cut each other, with the cursor on the line where they meet: x = 3, y = 300, z = 165"> <img width="300" src="images/space-cars-below.png" alt="The same from below. A line from one corner upwards separates the two colours">

**The answer.** They cost the same along a straight line: 165 for 3 days and 300 km, for example. That is 100 km a day. If you drive more, rent; if you drive less, share.

## How surfaces are drawn

Each function is calculated on a grid of 64 by 64 squares. Where it jumps, goes to infinity or has no value, OxiCalc looks closer along the lines of the grid and ends the surface there. Details smaller than a square can be missed; zoom in if you suspect some.

Integrals get less time while the plot is drawn than on the input line. Where that is not enough, the surface has a gap and the plot says *no convergence in parts*. Very long functions are drawn on a coarser grid.

Only heights over x and y can be plotted: no sphere in one piece, no parametric surfaces, and no contour lines. For a sphere, plot the upper and the lower half: `sqrt(49-x^2-y^2)` and `-sqrt(49-x^2-y^2)`. There is no table in 3D.
