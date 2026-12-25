# Basic mode

Basic mode (**±**) is a pocket calculator that shows its work: you see the whole calculation, not just the
last number, and can go back and change it. It is what the app opens with.

- [The keys](#the-keys)
- [Adding, multiplying, parentheses](#adding-multiplying-parentheses)
- [Percent](#percent)
- [Powers and roots](#powers-and-roots)
- [Factorial](#factorial)
- [Continuing from the last result](#continuing-from-the-last-result)
- [Changing an earlier line](#changing-an-earlier-line)
- [The memory](#the-memory)
- [Tips](#tips)

## The keys

| Key | Keyboard | What it does |
|---|---|---|
| **0**–**9**, **.** | the same | Digits and decimal point |
| **+ − × ÷** | `+ - * /` | Arithmetic. On an empty line they continue from the last result |
| **(−)** | `-` | Starts a negative number, as in `(−)5+8` |
| **( )** | `( )` | Parentheses |
| **%** | `%` | Divides the number before it by 100 |
| **^** | `^` | Power |
| **√** | `√` or `sqrt(` | Square root |
| **!** | `!` | Factorial |
| **ans** | `ans` | The last result |
| **◀ ▶** | **← →** | Move the caret |
| **⌫** | **Backspace** | Deletes one character |
| **AC** | **Esc** | Clears the line and the result, but not the memory |
| **=** | **Enter** | Calculates |
| **M+**, **M−** | **Ctrl++**, **Ctrl+−** | Calculates the line, then adds it to the memory or subtracts it |
| **MR** | `m` | Inserts the memory |
| **MC** | **Ctrl+0** | Clears the memory |

**↑** and **↓** bring back earlier lines, **Ctrl+H** folds the keypad away and **Ctrl+M** opens Setup.

## Adding, multiplying, parentheses

Write the calculation in one line and press **=**. Multiplication and division come first, then addition and
subtraction. Parentheses change that order. Before a parenthesis you may leave out the `×`.

### Example: splitting a restaurant bill

**The setting.** Three orders came to 84.50, 36.20 and 12.80. You want to add 15 % for the staff and share
the total among four people.

**The solution.** Add the orders, multiply by 1.15 to include the tip, and divide by 4.

**With the calculator.**

1. Type `(84.5+36.2+12.8)*1.15/4`. On the keypad: **( 8 4 . 5 + 3 6 . 2 + 1 2 . 8 ) × 1 . 1 5 ÷ 4**.
2. Press **=**.

<img width="300" src="images/basic-bill.png" alt="Basic mode with (84.5+36.2+12.8)*1.15/4 = 38.38125">

**The answer.** Each pays 38.38.

**Why the parentheses?** Without them, only the last order would be multiplied and divided.

## Percent

`%` means "divided by 100", nothing more: `15%` is 0.15. To take a share of something, multiply by it.

| You want | Type | Result for 200 |
|---|---|---|
| 10 % of it | `200*10%` | 20 |
| 10 % more | `200*110%` | 220 |
| 10 % less | `200*90%` | 180 |

> **`200+10%` is 200.1, not 220.** Many pocket calculators guess that you mean 10 % *of the 200*. OxiCalc, like the
> TI-84, always reads `10%` as 0.1, so the same text means the same everywhere. Multiply instead.

### Example: two discounts on a jacket

**The setting.** A jacket costs 129.95. It is 30 % off, and your loyalty card takes another 10 % off the reduced
price. Is that the same as 40 % off?

**The solution.** After 30 % off, 70 % remains; of that, 90 % remains after the second discount.

**With the calculator.**

1. Type `129.95*70%*90%` and press **=**.
2. To see what goes wrong otherwise, try `129.95-10%`.

<img width="300" src="images/basic-percent.png" alt="129.95*70%*90% = 81.8685 and, below it, 129.95-10% = 129.85">

**The answer.** You pay 81.87. A single discount of 40 % would have made it 77.97, so no, it is not the same.
The second line took off 10 cents instead of 10 %.

## Powers and roots

- `^` raises to a power: `1.05^10`. Powers in a row run from the right: `2^3^2` is 2⁹ = 512.
- **√** types `sqrt(`. The closing parenthesis may be left out at the end of the line.
- A minus in front of a power is applied last: `-3^2` is −9. For the square of −3, type `(-3)^2`.
- Other roots are powers with a fraction: the cube root of 20 is `20^(1/3)`.

### Example: standing up a wardrobe

**The setting.** A flat-pack wardrobe is 2.36 m high and 0.58 m deep. You assembled it lying on its back. The
ceiling is at 2.42 m. Can you tip it upright?

**The solution.** While it is being tipped, its diagonal has to pass under the ceiling. By Pythagoras, the diagonal is
√(2.36² + 0.58²).

**With the calculator.**

1. Press **√**, then **2 . 3 6 ^ 2 + . 5 8 ^ 2**, or type `sqrt(2.36^2+0.58^2)`.
2. Press **=**.

<img width="300" src="images/basic-root.png" alt="sqrt(2.36^2+0.58^2) = 2.430226327">

**The answer.** The diagonal is 2.43 m, one centimetre too much. Assemble it standing.

## Factorial

`n!` multiplies all whole numbers from 1 to n. It counts in how many orders n things can be arranged. It takes
whole numbers from 0 up; `0!` is 1.

### Example: a seating plan

**The setting.** Eight guests, eight chairs in a row. How many seating plans are there?

**The solution.** Any of 8 can take the first chair, any of the remaining 7 the second, and so on: 8!.

**With the calculator.** Type `8!` and press **=**.

<img width="300" src="images/basic-factorial.png" alt="8! = 40320">

**The answer.** 40 320, so trying them all is not an option.

## Continuing from the last result

The last result is called `ans`. When the input line is empty and you type `*`, `/`, `+`, `^`, `%` or `!`, the calculator
puts `ans` in front. The **−** key on the keypad does the same. On the keyboard `-` starts a negative number, so
type `ans-` there.

`ans` keeps all digits, not only those shown. That is more precise than typing the result again.

### Example: what does a journey cost?

**The setting.** You refuelled 38.9 litres after 612 km. A litre costs 1.89. What does the car use per 100 km, and what does that cost?

**The solution.** Litres divided by kilometres, times 100, is the consumption. Multiplied by the price, it is the cost.

**With the calculator.**

1. Type `38.9/612*100` and press **=**: 6.36 litres per 100 km.
2. Type `*1.89`. The line shows `ans*1.89`. Press **=**.

<img width="300" src="images/basic-ans.png" alt="38.9/612*100 = 6.35620915, then ans*1.89 = 12.01323529">

**The answer.** 100 km cost 12.01. For a trip of 350 km, go on with `*3.5`.

## Changing an earlier line

Press **↑** until the line you want is back, or click it in the history. Change it and press **=**. The original stays in the history,
so you can compare both.

### Example: paint for a room

**The setting.** A room is 4.2 m by 3.6 m and 2.5 m high, with 1.9 m² of doors and windows. How much wall is there to paint? And if the
second side is really 4.1 m?

**The solution.** The walls are 2·(length + width)·height, less the openings.

**With the calculator.**

1. Type `2(4.2+3.6)*2.5-1.9` and press **=**: 37.1 m².
2. Press **↑**. The line is back.
3. Move the caret behind `3.6` with **◀**, delete it with **⌫**, and type `4.1`.
4. Press **=**: 39.6 m².

<img width="300" src="images/basic-recall.png" alt="The first result, 37.1, in the history, and the changed line 2(4.2+4.1)*2.5-1.9 in the input line">

**The answer.** The mistake in measuring is worth 2.5 m² of paint.

## The memory

The memory is one number that you add to and subtract from while you calculate other things. While it holds something, it is shown next to the
result as **M = …**. It stays when you clear the line, change the mode or close the app.

- **M+** calculates what is on the line and adds the result. On an empty line it adds the last result again.
- **M−** does the same but subtracts.
- **MR** inserts `m`, the memory's name, wherever the caret is, so it can be part of a calculation: `m*1.2`.
- **MC** clears it. Do this before you start a new sum.

### Example: a shopping total with quantities

**The setting.** Three packs of coffee at 4.75, two cheeses at 12.40, six yoghurts at 1.35, and a voucher for 10. What do you pay, and what did each
item come to?

**The solution.** Work out each item, add it to the memory, and subtract the voucher.

**With the calculator.**

1. Press **MC** if **M =** is showing.
2. Type `3*4.75`, press **M+**. The item's price, 14.25, is shown.
3. Type `2*12.4`, press **M+**; then `6*1.35`, press **M+**.
4. Type `10`, press **M−**.

<img width="300" src="images/basic-memory.png" alt="The four items in the history and M = 37.15 next to the last result">

**The answer.** You pay 37.15, shown as **M = 37.15**. To go on calculating with it, press **MR**.

## Tips

- Functions such as `sin(30)` or `ln(5)` work here too if you type them. The mode only decides which keys you see.
- Basic mode always writes decimals. To see `1/3` as a fraction, use [Scientific mode](scientific-mode.md).
- If a result looks odd, look at the line in the history: it shows exactly what was calculated.
