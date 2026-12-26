# Journal 019 — typing on Android

Branch `fix/android-panel-input`, off `develop` after v0.14.0.

**Done**

- Text typed on an attached keyboard reaches panels and prompts on Android (D-103).
- No title pushes a panel's ✕ out of the window. ROOTS AND FACTORS is shorter.
- `android.sh` checks the results of what it types, and that the system's keyboard is closed.

**Checked** on the emulator in CI. The extended test failed without D-103: the letter for "Store the last
result as…" was in the input line.

**Not checked**

- A real phone, with or without a keyboard.
- An attached keyboard on iOS. The simulator's test uses the keypad only.
