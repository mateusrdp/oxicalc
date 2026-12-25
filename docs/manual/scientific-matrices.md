# Matrices

Choose **ƒ**, then **[ ]**. A matrix is a table of numbers that is calculated with as a whole. Matrices solve systems of equations,
combine tables such as quantities and prices, and describe rotations and networks.

- [Before you start](#before-you-start)
- [Entering a matrix](#entering-a-matrix)
- [Operations](#operations)
- [Solving a system of equations: RREF](#solving-a-system-of-equations-rref)
- [Multiplying](#multiplying)
- [Transpose](#transpose)
- [Inverse](#inverse)
- [Division](#division)
- [Determinant](#determinant)
- [Adding and subtracting](#adding-and-subtracting)
- [Identity](#identity)
- [Exact and decimal results](#exact-and-decimal-results)

## Before you start

| Key | Keyboard | Opens |
|---|---|---|
| **[ ]** on the keypad | **Ctrl+G** | The editor |
| **A×B** | **Ctrl+O** | The operations |

- There are ten matrices, `[A]` to `[J]`, with up to 10 rows and 10 columns. They are saved when you close the app.
- The result of every operation is kept in `[Ans]`, and in another matrix too if you choose one. A determinant is a single number and becomes `ans`.
- Both keys open a **panel**. Go through its rows with **↑** and **↓** or by tapping, change blue choices with **←** and **→** or **‹ ›**, press **Enter** or **✓** to finish, and
  **Esc** or **✕** to close.
- Matrices are used in these two panels. They cannot be part of a calculation on the input line.

A size is always written as rows × columns: 2×3 has two rows and three columns.

## Entering a matrix

1. Press **[ ]** on the keypad.
2. Choose the matrix, then the number of rows and of columns.
3. Type each row in one line, with commas or spaces between the values. `1/3`, `√2/2` and `cos(30)` are fine.
4. To enter another one, go back to the first row and choose it. What you typed so far is kept.
5. Press **✓** to save them all. If a value is missing or cannot be read, the message names the matrix and the row, and nothing is saved.

`[Ans]` can be opened here as well, for instance to read a large result in full.

## Operations

Press **A×B** and choose an operation. The panel then asks for what it needs.

| Operation | Needs | Gives |
|---|---|---|
| L + R, L − R | Two matrices of the same size | Sum and difference, value by value |
| L × R | As many columns in L as rows in R | Product |
| L ÷ R | R square, L with as many columns | L·R⁻¹ |
| Transpose | Any matrix | Rows and columns swapped |
| Determinant | A square matrix | A number |
| Inverse | A square matrix | The matrix that undoes it |
| RREF | Any matrix | Reduced row echelon form: the solved system |
| Identity | A size | 1 on the diagonal, 0 elsewhere |

If the sizes do not fit, the message names them, for example `[A] is 2×3`. `ERR: SINGULAR` means that a matrix has no inverse: its rows depend on each other, so a system with it has no solution or
more than one.

## Solving a system of equations: RREF

Write each equation as a row: the coefficients of the unknowns, then the number on the right. **RREF** (reduced row echelon form) rearranges the rows until each contains one unknown.

- **One solution:** the left part becomes 1 on the diagonal and 0 elsewhere. The last column is the solution.
- **No solution:** a row reads `0 0 0 1`, which would mean 0 = 1.
- **Many solutions:** a row is all 0. The remaining rows say how the unknowns depend on each other.

### Example: what does a coffee cost?

**The setting.** A canteen noted what it sold and the takings of three days, but not the prices:

| Coffees | Sandwiches | Cakes | Takings |
|---|---|---|---|
| 12 | 8 | 5 | 118 |
| 20 | 10 | 8 | 172 |
| 15 | 12 | 6 | 160.50 |

**The solution.** Three unknown prices and three equations, such as 12c + 8s + 5k = 118. The table already is the matrix.

**With the calculator.**

1. Press **[ ]**. Matrix [A], 3 rows, 4 columns.
2. Row 1: `12, 8, 5, 118`. Row 2: `20, 10, 8, 172`. Row 3: `15, 12, 6, 160.5`. Press **✓**.
3. Press **A×B**, choose RREF and [A], and press **✓**.

<img width="300" src="images/matrix-editor.png" alt="The editor with [A], 3 rows and 4 columns, and the three rows of numbers"> <img width="300" src="images/matrix-rref.png" alt="rref [A]: the identity with a last column of 7/2, 7 and 4">

**The answer.** A coffee costs 3.50 (7/2), a sandwich 7 and a cake 4.

## Multiplying

Each value of L × R combines a **row** of L with a **column** of R: multiply pairs and add them up. That is what you do when you multiply quantities by prices and add. The order matters: L × R and R × L
are different, and often only one of them exists.

### Example: comparing suppliers

**The setting.** Two sheds need timber, panels and boxes of screws. Two suppliers have different prices. What does each shed cost at each supplier?

| | Timber | Panels | Screws | | | Supplier 1 | Supplier 2 |
|---|---|---|---|---|---|---|---|
| Shed 1 | 14 | 6 | 3 | | Timber | 8.50 | 7.90 |
| Shed 2 | 9 | 10 | 4 | | Panels | 31 | 33.50 |
| | | | | | Screws | 12 | 10.50 |

**The solution.** Quantities (2×3) times prices (3×2) gives costs (2×2): sheds as rows and suppliers as columns.

**With the calculator.**

1. In the editor, [A] with 2 rows and 3 columns: `14, 6, 3` and `9, 10, 4`.
2. Go back to the first row and choose [B] with 3 rows and 2 columns: `8.5, 7.9`, `31, 33.5` and `12, 10.5`. Press **✓**.
3. Press **A×B**, choose L × R with [A] and [B], and press **✓**.

<img width="300" src="images/matrix-operation-form.png" alt="The operation panel: L × R, left [A], right [B], store in [Ans]"> <img width="300" src="images/matrix-product.png" alt="[A] × [B]: 341 and 343.1, 434.5 and 448.1">

**The answer.** Supplier 1 is cheaper for both sheds: 341 against 343.10, and 434.50 against 448.10.

## Transpose

Transposing swaps rows and columns. You need it when a table is the wrong way round for a multiplication, or simply for reading.

### Example: the other way round

**The setting.** You want the costs of the previous example listed by supplier instead of by shed.

**With the calculator.** Press **A×B**, choose Transpose and the matrix [Ans], and press **✓**.

<img width="300" src="images/matrix-transpose.png" alt="transpose [Ans]: 341 and 434.5, 343.1 and 448.1">

**The answer.** Each row is now a supplier: 341 and 434.50 for the first, 343.10 and 448.10 for the second.

## Inverse

The inverse of A undoes a multiplication by A. If A·x = b, then x = A⁻¹·b. RREF is quicker for one system. The inverse pays off when the left side stays the same and only the right side changes.

### Example: mixing solutions

**The setting.** A laboratory has acid at 20 % and at 50 %, and needs different mixtures every day. Today: 600 ml at 30 %.

**The solution.** With x ml of the weak and y ml of the strong acid, the volumes give x + y = 600, and the pure acid gives 0.2x + 0.5y = 0.3·600 = 180. The coefficients never change.

**With the calculator.**

1. In the editor, [A] with 2 rows and 2 columns: `1, 1` and `0.2, 0.5`. [B] with 2 rows and 1 column: `600` and `180`. Press **✓**.
2. Press **A×B**, choose Inverse and [A], and store the result in [C]. Press **✓**.
3. Press **A×B**, choose L × R with [C] on the left and [B] on the right, and press **✓**.

<img width="300" src="images/matrix-inverse.png" alt="inverse [A]: 5/3 and -10/3, -2/3 and 10/3"> <img width="300" src="images/matrix-solution.png" alt="[C] × [B]: 400 and 200">

**The answer.** 400 ml of the weak and 200 ml of the strong acid. Tomorrow, change only [B] and repeat step 3.

## Division

`L ÷ R` means L·R⁻¹. It solves X·R = L for the matrix X **on the left** of the multiplication. For the more common A·x = b, with x on the right, use RREF or the inverse.

### Example: two receipts

**The setting.** One receipt lists 3 teas and 2 cakes for 17, another 1 tea and 4 cakes for 19. What are the prices?

**The solution.** Write each receipt as a **column**. Then (tea, cake) × quantities = totals, and the prices are totals ÷ quantities.

**With the calculator.**

1. In the editor, [A] with 1 row and 2 columns, the totals: `17, 19`. [B] with 2 rows and 2 columns, the quantities: teas `3, 1` and cakes `2, 4`. Press **✓**.
2. Press **A×B**, choose L ÷ R with [A] and [B], and press **✓**.

<img width="300" src="images/matrix-division.png" alt="[A] ÷ [B]: 3 and 4">

**The answer.** A tea costs 3 and a cake 4.

## Determinant

The determinant is one number for a square matrix. If it is 0, the matrix has no inverse. In two dimensions, its size is the area of the parallelogram that the two rows span, and half of that is a triangle.

### Example: the area of a plot of land

**The setting.** A triangular plot has one corner at a surveying mark. The others are 80 m east and 10 m north of it, and 35 m east and 60 m north. How large is it?

**The solution.** The corners seen from the mark are the rows. The area is half the determinant.

**With the calculator.**

1. In the editor, [A] with 2 rows and 2 columns: `80, 10` and `35, 60`. Press **✓**.
2. Press **A×B**, choose Determinant and [A], and press **✓**.
3. Type `/2` and press **Enter**. The line shows `ans/2`.

<img width="300" src="images/matrix-determinant.png" alt="det [A] = 4450">

**The answer.** 2225 m². If the result is negative, the corners were listed clockwise; ignore the sign.

## Adding and subtracting

These work value by value and suit tables with the same layout.

### Example: two weeks of sales

**The setting.** Two shops sold three products. Week 1: 31, 18, 22 and 24, 27, 15. Week 2: 28, 21, 25 and 30, 19, 17. What changed?

**The solution.** Subtract week 2 from week 1, or add both for the total.

**With the calculator.**

1. In the editor, [A] with 2 rows and 3 columns: `31, 18, 22` and `24, 27, 15`. [B] of the same size: `28, 21, 25` and `30, 19, 17`. Press **✓**.
2. Press **A×B**, choose L − R with [A] and [B], and press **✓**. Choose L + R for the total.

<img width="300" src="images/matrix-difference.png" alt="[A] − [B]: 3, -3, -3 and -6, 8, -2">

**The answer.** Shop 1 sold 3 more of the first product in week 1 and 3 fewer of the others. In shop 2, the second product fell from 27 to 19.

## Identity

The identity matrix is the 1 of matrices: multiplying by it changes nothing. You need it in formulas that contain 1 − A.

### Example: a farm and a workshop that supply each other

**The setting.** For every euro it produces, a farm uses 0.10 of its own goods and 0.20 from the workshop. The workshop uses 0.30 from the farm and 0.40 of its own. Customers want goods for 100 from the farm and 50 from the workshop. How much must each produce?

**The solution.** Production x has to cover the customers' demand d and what the two use themselves: x = A·x + d, so x = (I − A)⁻¹·d. Economists call this the Leontief model.

**With the calculator.**

1. In the editor, [A] with 2 rows and 2 columns: `0.1, 0.3` and `0.2, 0.4`. [B] with 2 rows and 1 column: `100` and `50`. Press **✓**.
2. Press **A×B**, choose Identity with size 2, and store it in [C].
3. Choose L − R with [C] and [A].
4. Choose Inverse of [Ans].
5. Choose L × R with [Ans] and [B].

<img width="300" src="images/matrix-identity.png" alt="[Ans] × [B]: 156.25 and 135.4166667">

**The answer.** The farm produces 156.25 and the workshop 135.42. The difference to the demand is what they use themselves.

## Exact and decimal results

If all values of a matrix are exact, meaning whole numbers, decimals you typed, fractions, square roots or multiples of π, so is the result. **a/b** or **Ctrl+F** switches the card between fractions and decimals.

- `≈` in front of a value marks an exact one that is too long for the table. Open `[Ans]` in the editor to see it in full.
- One value that is not exact, such as `ln(2)` or a constant in braces, makes the whole result decimal.
- With decimals, a matrix counts as singular when it is so close to it that no digit of the inverse would be right.
