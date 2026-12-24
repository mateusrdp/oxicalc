# Journal 011 — three modes

Branch `feat/three-modes`, stacked on `feat/gui-pass` (PR #9). Merge #5 to #9 first.

**Done**

- Modes reduced to basic, scientific and finance; statistics, matrices and graphs are
  topics of scientific mode. See D-058.
- Pocket calculator memory in basic and finance mode.
- Finance: amortization, NPV/IRR, depreciation, pricing and tax. See D-059.

**Known limits**

- Fractions are found from the floating-point result; exact arithmetic is still v0.9.
- Checked on Xvfb at 420x820 and 320x600, light and dark. Not on a real desktop.
