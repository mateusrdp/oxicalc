# Finance mode

Finance mode (**$**) answers questions about loans, savings, investments and prices. It keeps the pocket calculator of Basic mode and adds six tools.

- [Before you start](#before-you-start)
- [The keys](#the-keys)
- [Loans and savings: TVM](#loans-and-savings-tvm)
- [Repayment schedule: amortization](#repayment-schedule-amortization)
- [Interest](#interest)
- [Judging an investment: NPV, IRR and payback](#judging-an-investment-npv-irr-and-payback)
- [Depreciation](#depreciation)
- [Prices, margins and tax](#prices-margins-and-tax)
- [Finance constants](#finance-constants)
- [The memory](#the-memory)

## Before you start

- Each tool opens a **panel**. Go through its rows with **↑** and **↓** or by tapping, change blue choices with **←** and **→** or **‹ ›**, and press **Enter** or **✓** to calculate. **Esc** or
  **✕** closes it.
- Values can be calculations: `30*12` months, `45/365` years.
- The result appears on a card. If it is a single number, it also becomes `ans`, the last result, with which you can go on calculating.
- **Percentages are entered as percentages:** 5.4 % is `5.4`, not `0.054`.
- Amounts are shown to the cent where they are money, but not rounded in between. A bank that rounds every payment can differ by a cent.
- A panel keeps your entries until you close the app, so you can change one value and calculate again.

This manual explains how to use the tools. It is not financial or tax advice.

## The keys

| Key | Keyboard | What it does |
|---|---|---|
| Clock | **Ctrl+T** | TVM: loans and savings |
| Falling bars | **Ctrl+L** | Amortization |
| **i%** | **Ctrl+I** | Interest |
| **NPV** | **Ctrl+N** | NPV, IRR and payback |
| **$▼** | **Ctrl+D** | Depreciation |
| **$+%** | **Ctrl+P** | Prices, margins and tax |
| **π e c…** | **Ctrl+K** | Finance constants |
| **M+**, **M−**, **MR**, **MC** | **Ctrl++**, **Ctrl+−**, `m`, **Ctrl+0** | The memory |
| **≈** | `round(` | Rounds: `round(66.4705,2)` is 66.47 |
| **%** | `%` | Divides by 100, so `200*110%` adds 10 %. `200+10%` is 200.1 |

The other keys are those of a pocket calculator. **√**, **^** and parentheses work as usual, **ans** is the last result, **AC** or **Esc** clears, and **↑** brings back earlier lines.

## Loans and savings: TVM

TVM stands for *time value of money*: 100 today is worth more than 100 in a year, because it can earn interest until then. A loan or savings plan is described by five numbers. Know four, and the tool finds the fifth.

| Row | Meaning |
|---|---|
| Solve for | The number you are looking for. Its own row is ignored |
| N | Number of payments |
| I% | Interest rate **per year**, in percent |
| PV | Present value: the amount at the beginning |
| PMT | The regular payment |
| FV | Future value: the amount at the end. 0 for a loan that is paid off |
| P/Y | Payments a year: 12 for monthly |
| C/Y | How often a year interest is added. Usually the same as P/Y |

**The signs decide.** Money you **receive** is positive and money you **pay** is negative. For a loan you receive PV and pay PMT. For savings you pay PV and PMT and receive FV. If every amount has the same sign, there is
no answer for N or I%, because nobody would get anything back.

Payments are at the end of each period.

### Example: the monthly payment of a mortgage

**The setting.** You borrow 320 000 for 30 years at 5.4 %. What do you pay each month?

**The solution.** 30·12 payments. You receive the loan now, and at the end nothing is left.

**With the calculator.**

1. Press the clock. Set *Solve for* to PMT.
2. N: `30*12`. I%: `5.4`. PV: `320000`. FV: `0`. P/Y: `12`. C/Y: `12`. Leave PMT as it is.
3. Press **✓**.

<img width="300" src="images/finance-tvm-form.png" alt="The TVM panel: solve for PMT, N = 30*12, I% = 5.4, PV = 320000, FV = 0, P/Y = 12, C/Y = 12"> <img width="300" src="images/finance-tvm-payment.png" alt="PMT = -1796.898534">

**The answer.** 1796.90 a month. The minus sign says that you pay it. To see what it all costs, type `-ans*360-320000`: 326 883 in interest, more than the loan itself.

### Example: what does the dealer really charge?

**The setting.** A car costs 18 500, or 48 monthly payments of 449 with "easy financing". What interest rate is that?

**The solution.** You receive a car worth 18 500 and pay 449 a month. Solve for the rate.

**With the calculator.** Solve for I%. N: `48`. PV: `18500`. PMT: `-449`. FV: `0`. P/Y and C/Y: `12`. Press **✓**.

<img width="300" src="images/finance-tvm-rate.png" alt="I% = 7.695560955">

**The answer.** 7.7 % a year. If your bank offers less, borrow there and pay the dealer in cash.

### Example: how long until the kitchen?

**The setting.** You have 2500 and save 350 a month at 3.6 %. When do you have 20 000 for a new kitchen?

**The solution.** You pay in both amounts, so they are negative, and get 20 000 back at the end.

**With the calculator.** Solve for N. I%: `3.6`. PV: `-2500`. PMT: `-350`. FV: `20000`. P/Y and C/Y: `12`. Press **✓**.

<img width="300" src="images/finance-tvm-periods.png" alt="N = 45.74240922">

**The answer.** After 46 months, not quite four years.

### Example: a pension or a lump sum?

**The setting.** You can have 50 000 a year for 20 years, or 600 000 now. You could invest money at 5 %.

**The solution.** Work out what the 20 payments are worth today.

**With the calculator.** Solve for PV. N: `20`. I%: `5`. PMT: `50000`. FV: `0`. P/Y and C/Y: `1`. Press **✓**. The result is −623110.52: what you would have to pay in today to receive these payments.

**The answer.** The payments are worth 623 111 today, more than the lump sum, as long as 5 % is realistic.

## Repayment schedule: amortization

Early in a loan, most of a payment is interest. The schedule shows it payment by payment.

| Row | Meaning |
|---|---|
| Loan | The amount borrowed |
| I% per year | Interest rate |
| Payments | How many in total, up to 1200 |
| Payments a year | 12 for monthly |
| From payment, To payment | The part of the schedule you want to see |

The card shows the payment, the interest and the principal **within the part you chose**, and below that a table with the balance after each payment. It scrolls if it is long.

### Example: the first year of the mortgage

**The setting.** How much of the loan above have you paid off after a year?

**With the calculator.** Press the falling bars. Loan: `320000`. I%: `5.4`. Payments: `360`. Leave 12 payments a year and the range 1 to 12. Press **✓**.

<img width="300" src="images/finance-amortization-form.png" alt="The amortization panel with 320000, 5.4, 360, 12, 1 and 12"> <img width="300" src="images/finance-amortization.png" alt="Payment 1796.90, interest 17172.39, principal 4390.39, and a table of twelve payments">

**The answer.** You paid 21 562.78, of which 17 172.39 is interest. Only 4390.39 went into the house, and you still owe 315 609.61. For the last year, enter 349 to 360 and the picture is reversed.

## Interest

For a single amount without regular payments.

| Kind | Interest is earned on | Used for |
|---|---|---|
| Simple | The original amount only | Late payment, short periods |
| Compound | The amount and earlier interest, added *per year* so many times | Savings accounts, bonds |
| Continuous | As compound, added at every instant | Theory and derivatives |

Rows: Principal (the amount), I% (per year), Per year (only for compound: 1 yearly, 12 monthly, 365 daily) and Years. Parts of a year are fractions, such as `7/12` for seven months.

### Example: an invoice paid late

**The setting.** A customer pays an invoice of 4800 45 days late. The contract says 8 % a year. What can you charge?

**The solution.** Simple interest for 45/365 of a year.

**With the calculator.**

1. Press **i%** and choose Simple. Principal: `4800`. I%: `8`.
2. Years: `45/365`. The days of a year are also in the list of constants as `{d365}`, next to `{d360}` for contracts that count 360 days.
3. Press **✓**.

<img width="300" src="images/finance-interest-form.png" alt="The interest panel: Simple, 4800, 8, 45/{d365}"> <img width="300" src="images/finance-interest-simple.png" alt="Interest = 47.34246575, total = 4847.342466">

**The answer.** 47.34, so 4847.34 in all.

### Example: a savings account

**The setting.** You put 10 000 into an account for 5 years at 3.2 %, with interest added every month. What do you have at the end?

**With the calculator.** Press **i%** and choose Compound. Principal: `10000`. I%: `3.2`. Per year: `12`. Years: `5`. Press **✓**.

<img width="300" src="images/finance-interest-compound.png" alt="Interest = 1732.609928, total = 11732.60993">

**The answer.** 11 732.61. With simple interest it would be 11 600. Continuous compounding would give 11 735.11, hardly more than monthly.

## Judging an investment: NPV, IRR and payback

These compare money you spend now with money that comes back in different amounts over time.

| Result | Meaning |
|---|---|
| NPV, net present value | What the project is worth today if your money could otherwise earn the rate you enter. Above 0, it is worth doing |
| IRR, internal rate of return | The rate at which the NPV is exactly 0: the interest the project earns |
| Payback | After how many periods you have your money back, without interest |

Rows: *Rate % per period* (your alternative), *Flow now* (what you spend, negative) and *Later flows* (one for each period, separated by commas, 0 if there is none). The periods can be years or months, but the rate has to match.

- `none` for the IRR means that all flows have the same sign. `none` for the payback means that the money does not come back.
- If flows change sign more than once, there can be several IRRs. The one closest to 0 is shown.
- The first flow is not discounted. Excel's `NPV` function discounts it, so leave the first flow out there and add it afterwards.

### Example: should the workshop buy the machine?

**The setting.** A machine costs 42 000 and should bring in 9000, 12 000, 14 000, 14 000 and 11 000 over five years. The money could earn 8 % elsewhere.

**The solution.** The NPV discounts each year's income at 8 % and subtracts the price.

**With the calculator.** Press **NPV**. Rate: `8`. Flow now: `-42000`. Later flows: `9000, 12000, 14000, 14000, 11000`. Press **✓**.

<img width="300" src="images/finance-npv-form.png" alt="The NPV panel with 8, -42000 and the five flows"> <img width="300" src="images/finance-npv.png" alt="NPV = 5511.88, IRR = 12.6466359 %, payback = 3.5 periods">

**The answer.** Yes. It is worth 5511.88 more than the alternative and earns 12.6 % a year. The money is back after three and a half years.

## Depreciation

Depreciation spreads the cost of something over the years it is used.

| Method | Charge | Suits |
|---|---|---|
| Straight line | The same every year | Buildings, furniture |
| Declining balance | A fixed share of what is left, never below the salvage value | Things that lose most of their value early |
| Sum of years | Falls by the same amount every year | In between |

Rows: Cost, Salvage value (what it is worth at the end), Life in years and, for the declining balance, Rate in percent of the straight line: `200` is "double declining", `150` is common too.

Which method you may use is a matter of tax law. The declining balance stops at the salvage value and does not change over to straight line, which some tax rules require.

### Example: a delivery van

**The setting.** A van costs 36 000, is used for 5 years and is then worth 6000. Compare the methods.

**With the calculator.** Press **$▼**. Choose a method. Cost: `36000`. Salvage value: `6000`. Life: `5`. Press **✓**. Open the panel again and change the method; the values stay.

<img width="300" src="images/finance-depreciation-form.png" alt="The depreciation panel: declining balance, 36000, 6000, 5, 200"> <img width="300" src="images/finance-straight-line.png" alt="Straight line: 6000 each year"> <img width="300" src="images/finance-declining.png" alt="Declining balance: 14400, 8640, 5184, 1776, 0"> <img width="300" src="images/finance-sum-of-years.png" alt="Sum of years: 10000, 8000, 6000, 4000, 2000">

**The answer.** All methods write off 30 000. In the first year it is 6000, 14 400 or 10 000. With the declining balance, the van is at its salvage value after the fourth year, so nothing is left for the fifth.

## Prices, margins and tax

Margin and markup both describe profit and are often confused:

- **Margin** is the profit as a share of the **price**.
- **Markup** is the profit as a share of the **cost**.

An item that costs 50 and sells for 100 has a margin of 50 % and a markup of 100 %.

| Find | You enter | You get |
|---|---|---|
| Margin, markup | Cost, price | Profit, margin and markup |
| Price by margin | Cost, margin % | Price, profit and markup |
| Price by markup | Cost, markup % | Price, profit and margin |
| Add tax | Net, tax % | Gross and tax |
| Take tax out | Gross, tax % | Net and tax |

### Example: pricing in a gift shop

**The setting.** A vase costs you 14.20 and sells for 24.90. What do you earn? And what price would give a margin of 45 %?

**With the calculator.**

1. Press **$+%**. Find: *Margin, markup*. Cost: `14.2`. Price: `24.9`. Press **✓**.
2. Press **$+%** again. Find: *Price by margin*. The cost is still there. Margin: `45`. Press **✓**.

<img width="300" src="images/finance-margin.png" alt="Price 24.90, profit 10.70, margin 42.97 %, markup 75.35 %"> <img width="300" src="images/finance-pricing-form.png" alt="The pricing panel: Price by margin, 14.2, 45"> <img width="300" src="images/finance-price.png" alt="Price 25.82, profit 11.62, margin 45 %, markup 81.82 %">

**The answer.** Now you earn 10.70, a margin of 43 %. For 45 %, charge 25.82. Adding 45 % to the cost, which is a markup, would give only 20.59 and a margin of 31 %.

### Example: how much tax is in the price?

**The setting.** A laptop costs 1290 including 19 % tax. How much of that is tax?

**The solution.** Not 19 % of 1290: the tax was added to the smaller net price. The net price is 1290/1.19.

**With the calculator.** Find: *Take tax out*. Gross: `1290`. Tax: `19`. Press **✓**. *Add tax* goes the other way: a net price of 850 becomes 1011.50.

<img width="300" src="images/finance-tax.png" alt="Net = 1084.03, tax = 205.97">

**The answer.** 205.97.

## Finance constants

The list **π e c…** (**Ctrl+K**) has numbers that finance uses again and again. Type to search and press **Enter** to insert. They are written in braces, and capitals matter.

- **Day counts and periods:** `{d360}`, `{d365}`, `{td}` = 252 trading days, `{monthly}` = 12, `{quarterly}` = 4 and more.
- **Rates and bonds:** `{bp}` = one basis point, `{r72}` = rule of 72 and more.
- **Risk:** `{volday}` = √252 to turn daily into annual volatility, and normal quantiles such as `{z95}`.

The full list is in the [reference](reference.md#constants). Exchange and interest rates are not in it, because they change.

### Example: what is 5.4 % a year, really?

**The setting.** The mortgage at 5.4 % is charged monthly. What does that make in a year? And how long does it take money to double at 3.2 %?

**The solution.** The effective rate is (1 + rate/12)¹² − 1. By the rule of 72, money doubles in about 72/rate years.

**With the calculator.** Type `100((1+5.4%/{monthly})^{monthly}-1)` and press **Enter**; then `{r72}/3.2`.

<img width="300" src="images/finance-constants.png" alt="The list of finance constants, open at day counts and periods">

**The answer.** 5.54 %, and 22.5 years.

## The memory

The memory is one number that you add to and subtract from while you calculate. It is shown next to the result as **M = …** and stays when you close the app. It is the same as in Basic mode.

- **M+** calculates the line and adds the result; **M−** subtracts it.
- **MR** inserts `m`, the memory's name, into a line or a panel.
- **MC** clears it. Do that before a new sum.

### Example: receipts with tax

**The setting.** Three receipts, 18.40, three times 6.25, and 41.95, all include 19 % tax. What is the net total?

**With the calculator.**

1. Press **MC** if **M =** is showing.
2. Type `18.4`, press **M+**; `3*6.25`, press **M+**; `41.95`, press **M+**. The memory holds 79.1.
3. Type `round(m/119%,2)` and press **Enter**. **MR** types the `m`, and **≈** the `round(`.

<img width="300" src="images/finance-memory.png" alt="The three receipts in the history, M = 79.1, and round(m/119%,2) = 66.47">

**The answer.** 66.47 net.
