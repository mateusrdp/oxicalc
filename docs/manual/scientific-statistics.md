# Statistics

Choose **ƒ**, then **σ**. Statistics works on lists of numbers: enter them once, then summarise them, fit a curve through them, or ask
how likely a value is.

- [Before you start](#before-you-start)
- [The keys](#the-keys)
- [Lists](#lists)
- [Summary of a list: 1-Var](#summary-of-a-list-1-var)
- [Regression](#regression)
- [Distributions](#distributions)

## Before you start

- Each tool opens a **panel**. Go through its rows with **↑** and **↓** or by tapping, change blue choices with **←** and **→** or **‹ ›**, and
  press **Enter** or **✓**. **Esc** or **✕** closes it.
- The result appears on a card above the input line. Below it you can go on calculating as usual.
- Values can be calculations, such as `4.1/sqrt(10)`.
- With results set to **½** in the settings row, the panels show a fraction where one matches the value. For statistics, **0.5** is
  usually easier to read.

## The keys

| Key | Keyboard | Opens |
|---|---|---|
| **{ }** | **Ctrl+L** | The lists |
| **Σ** | **Ctrl+1** | Summary of one list |
| Points with a line | **Ctrl+R** | Regression |
| Bell curve | **Ctrl+D** | Distributions |

## Lists

There are six lists, `L1` to `L6`. They are saved when you close the app.

1. Press **{ }**.
2. Choose a list and type its values, separated by commas or spaces. A long list wraps while its row is selected.
3. Press **✓** to save all six. If a value cannot be read, the message names the list and nothing is saved.

To empty a list, select its row and press **AC**. To correct a value, delete back to it with **⌫**; typing adds at the end.

Because a space separates values, write `1/3` and not `1 / 3`. Lists hold decimals: a fraction is converted when it is saved. Lists are used by the
panels only; `L1` cannot be part of a calculation on the input line.

## Summary of a list: 1-Var

| Shown | Meaning |
|---|---|
| n | How many values |
| x̄ | Mean: the sum divided by n |
| Med | Median: the middle value once they are sorted. Outliers hardly affect it |
| Sx | Standard deviation of a **sample**. Use this if the list is a selection, which it mostly is |
| σx | Standard deviation of a complete **population** |
| Σx, Σx² | Sum of the values and of their squares |
| Min, Max | Smallest and largest |

The standard deviation says how far values typically are from the mean. With a single value, Sx has no meaning and is shown as —.

### Example: how long is the way to work?

**The setting.** You timed ten trips to work, in minutes: 31, 28, 35, 42, 30, 29, 33, 55, 31, 30. How long does it usually take, and how reliable is that?

**The solution.** Compare the mean with the median, and look at the standard deviation.

**With the calculator.**

1. Press **{ }**, type `31, 28, 35, 42, 30, 29, 33, 55, 31, 30` in the row L1, and press **✓**.
2. Press **Σ**. The list is already L1. Press **✓**.

<img width="300" src="images/stat-lists.png" alt="The list editor with the ten times in L1"> <img width="300" src="images/stat-one-var.png" alt="The summary: mean 34.4, median 31, Sx 8.28, σx 7.85, sum 344, minimum 28, maximum 55">

**The answer.** The mean is 34.4 minutes, but the median only 31: one trip of 55 minutes pulls the mean up. Half an hour is typical, and with a standard deviation of 8 minutes it is wise
to leave earlier when it matters.

## Regression

Regression finds the curve of a given shape that lies closest to your points. Put the x values into one list and the y values into another, in the same order.

| Model | Equation | Fits when |
|---|---|---|
| LinReg | y = ax + b | y changes by the same amount for each step of x |
| QuadReg | y = ax² + bx + c | The curve bends one way, such as distances under acceleration |
| ExpReg | y = a·bˣ | y grows or shrinks by the same **percentage** for each step |
| LnReg | y = a + b·ln(x) | y grows fast at first and then more and more slowly |

**How good is the fit?** r² is the share of the variation that the curve explains: 1 is perfect, 0 useless. r, for the models that have it, also tells the direction: negative means that y
falls as x rises. A good fit does not prove that x causes y, and says nothing about values far outside your data.

LinReg needs at least two different x values and QuadReg three. ExpReg needs y values above 0, and LnReg x values above 0.

### Example: heating and the weather (LinReg)

**The setting.** You wrote down the outdoor temperature and the gas you used on seven days:

| °C | −2 | 0 | 3 | 5 | 8 | 11 | 14 |
|---|---|---|---|---|---|---|---|
| kWh | 92 | 85 | 74 | 68 | 55 | 46 | 33 |

How much will you need on a day with 6 °C?

**The solution.** The consumption falls evenly, so fit a straight line and put 6 into it.

**With the calculator.**

1. Press **{ }**. L1: `-2, 0, 3, 5, 8, 11, 14`. L2: `92, 85, 74, 68, 55, 46, 33`. Press **✓**.
2. Press the regression key. The model is LinReg, X is L1 and Y is L2. Press **✓**.
3. Type `-3.657932011*6+85.09419263` and press **Enter**: 63.1.

<img width="300" src="images/stat-regression-form.png" alt="The regression panel with LinReg, L1 and L2"> <img width="300" src="images/stat-linear.png" alt="LinReg: a = -3.657932011, b = 85.09419263, r = -0.9991863853, r² = 0.9983734326">

**The answer.** About 63 kWh. Every degree warmer saves 3.7 kWh (that is a), and at 0 °C you need 85 kWh (that is b). r² = 0.998 says that the line fits very well.

### Example: stopping distance (QuadReg)

**The setting.** A driving school measured stopping distances: 18 m at 30 km/h, 35 m at 50, 58 m at 70, 84 m at 90 and 116 m at 110. What should you expect at 100 km/h?

**The solution.** Kinetic energy grows with the square of the speed, so fit a parabola.

**With the calculator.**

1. In the lists, L3: `30, 50, 70, 90, 110`. L4: `18, 35, 58, 84, 116`.
2. In the regression panel, choose QuadReg, X list L3 and Y list L4, and press **✓**.
3. Type `0.005892857143*100^2+0.4*100+0.6107142857` and press **Enter**.

<img width="300" src="images/stat-quadratic.png" alt="QuadReg: a = 0.005892857143, b = 0.4, c = 0.6107142857, r² = 0.9999154247">

**The answer.** 99.5 m.

### Example: a growing audience (ExpReg)

**The setting.** A podcast had 120, 155, 198, 260, 335 and 430 listeners in its first six weeks. How fast is it growing, and what if it goes on like that until week 7, counting the first as week 0?

**The solution.** The increases get larger while the ratio stays about the same: exponential growth.

**With the calculator.**

1. L1: `0, 1, 2, 3, 4, 5`. L2: `120, 155, 198, 260, 335, 430`.
2. In the regression panel, choose ExpReg with L1 and L2, and press **✓**.
3. Type `119.8053612*1.291974123^7` and press **Enter**.

<img width="300" src="images/stat-exponential.png" alt="ExpReg: a = 119.8053612, b = 1.291974123, r² = 0.9998567319">

**The answer.** b = 1.292 means 29.2 % more each week, and about 720 listeners in week 7.

### Example: learning to type (LnReg)

**The setting.** After 1, 2, 4, 8 and 16 hours of practice, you type 22, 29, 37, 43 and 51 words a minute. What would 32 hours bring?

**The solution.** Every *doubling* of the practice adds about the same. That is a logarithm.

**With the calculator.**

1. L5: `1, 2, 4, 8, 16`. L6: `22, 29, 37, 43, 51`.
2. In the regression panel, choose LnReg with L5 and L6, and press **✓**.
3. Type `22+10.38740429ln(32)` and press **Enter**.

<img width="300" src="images/stat-logarithmic.png" alt="LnReg: a = 22, b = 10.38740429, r² = 0.998459168">

**The answer.** 58 words a minute. Each doubling adds 10.39·ln 2 = 7.2 words.

## Distributions

A distribution tells how likely the possible values of something random are. The panel asks for the distribution, the function, and the distribution's parameters.

| Distribution | Parameters | Describes |
|---|---|---|
| Normal | μ mean, σ standard deviation, x | Measurements that scatter evenly around a mean: sizes, errors, test scores |
| Binomial | n attempts, p chance of each, k successes | How many of n independent attempts succeed |
| Poisson | λ average count, k | How many events happen in a period, when they come independently |
| Student t | df degrees of freedom, x | Like the normal distribution, for means of small samples. df is the sample size less 1 |

| Function | Gives |
|---|---|
| CDF | The probability of **x or less** |
| PDF | For binomial and Poisson, the probability of **exactly** k. For normal and Student t, the height of the curve, which is not a probability |

Everything else follows from the CDF:

| You want | Calculate |
|---|---|
| More than x | 1 − CDF(x) |
| Between a and b | CDF(b) − CDF(a) |
| At least k, for counts | 1 − CDF(k − 1) |

The result becomes `ans`, so `1-ans` gives the first of these.

### Example: bolts within tolerance (Normal)

**The setting.** A machine turns bolts with a mean diameter of 10 mm and a standard deviation of 0.03 mm. Bolts between 9.95 and 10.05 mm are good. What share of the production is that?

**The solution.** The share between two limits is the CDF of the upper less the CDF of the lower.

**With the calculator.**

1. Press the bell curve. Choose Normal and CDF, and enter μ = `10`, σ = `0.03`, x = `9.95`. Press **✓**: 0.0478.
2. Press **▶x** and choose **a** to store it.
3. Press the bell curve again. The values are still there; change x to `10.05` and press **✓**: 0.9522.
4. Type `ans-a` and press **Enter**.

<img width="300" src="images/stat-normal-form.png" alt="The distribution panel with Normal, CDF, 10, 0.03 and 9.95"> <img width="300" src="images/stat-normal.png" alt="ans-a = 0.9044192955">

**The answer.** 90.4 % are good; almost one in ten is scrap.

### Example: an overbooked flight (Binomial)

**The setting.** A plane has 150 seats, and 160 tickets were sold because on average 8 % of the passengers do not show up. How likely is it that everyone who comes gets a seat?

**The solution.** Each of the 160 comes with a chance of 0.92. Everyone gets a seat if 150 or fewer come.

**With the calculator.** In the distribution panel choose Binomial and CDF, and enter n = `160`, p = `0.92`, k = `150`. Press **✓**.

<img width="300" src="images/stat-binomial.png" alt="Binomial CDF with n = 160, p = 0.92, k = 150: 0.8315979266">

**The answer.** 83 %. On one flight in six, somebody has to stay behind.

### Example: calls to a help desk (Poisson)

**The setting.** A help desk gets 4.2 calls an hour on average and can handle 6. How often is that enough?

**The solution.** Calls come independently at a steady average, so their number follows a Poisson distribution.

**With the calculator.** Choose Poisson and CDF, and enter λ = `4.2`, k = `6`. Press **✓**.

<img width="300" src="images/stat-poisson.png" alt="Poisson CDF with λ = 4.2, k = 6: 0.8674639959">

**The answer.** In 87 % of all hours.

### Example: are the bags underfilled? (Student t)

**The setting.** Coffee bags should hold 250 g. Ten bags you weighed have a mean of 246.5 g and a sample standard deviation of 4.1 g. Bad luck, or is the machine set too low?

**The solution.** Measure how many standard errors the mean is away from 250: t = (246.5 − 250)/(4.1/√10). Then ask how likely such a value or a lower one is if the machine is set correctly. Ten bags give 9 degrees of freedom.

**With the calculator.** Choose Student t and CDF, and enter df = `9` and x = `(246.5-250)/(4.1/sqrt(10))`. Press **✓**.

<img width="300" src="images/stat-student.png" alt="Student t CDF with df = 9, x = -2.69950532: 0.01220673346">

**The answer.** 1.2 %. That would be a rare coincidence, below the usual limit of 5 %, so the machine is probably set too low.
