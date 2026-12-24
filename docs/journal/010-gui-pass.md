# Journal 010 — GUI pass

Branch `feat/gui-pass`, stacked on `feat/v0.7-packaging` (PRs #5 to #8 were still
open). Merge those first.

**Done**

- Constants combo box with search (Ctrl+K): `constants.rs`, `picker.rs`,
  `ui/constants.slint`. See D-056.
- Compact keypad in colour groups, folding away with Ctrl+H; splitter between canvas
  and keypad; scroll bars on history, panels and result card. See D-057.
- Fixed: RCL followed by a letter on the keyboard did not reach an open panel.

**Known limits**

- There is no separate engineering mode: ENG is a notation. All modes but finance
  list the engineering constants.
- Checked on Xvfb at 420x820 and 320x600, light and dark. Not on a real desktop.
