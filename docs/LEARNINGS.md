# LEARNINGS — stack & machine register

Reusable knowledge specific to this stack (Rust + Slint + Wayland) and this
machine. **Read at session start** (see AGENTS.md); **append** an entry the
moment something reusable is learned — dated, one topic per bullet cluster.
Durable product/architecture decisions live in `DECISIONS.md`, not here.

## 2026-12-19 — UI verification on this machine (Wayland, no wayland tooling)

- Compositor: Smithay-based Wayland (`WAYLAND_DISPLAY=wayland-1`), with an X
  WM on `:1`. Installed: `Xvfb`/`xvfb-run`, `ffmpeg` (x11grab), `python3-Xlib`,
  PIL. **Not** installed: `grim`, `wtype`, `ydotool`, `xdotool`, `scrot`,
  `wl-clipboard` — so no direct Wayland screenshot/input.
- Recipe to verify the UI without touching the real session (captures contain
  only the app window, by construction):
  1. `Xvfb :99 -screen 0 <W>x<H>x24 &` at the window's preferred size
     (oxicalc: 420x620) — no WM means no decorations, window fills the screen.
  2. `setsid env DISPLAY=:99 WAYLAND_DISPLAY= XDG_CONFIG_HOME=<tmpdir> \
     ./target/debug/oxicalc-app &` — isolated config; `setsid` so the shell's
     process-group cleanup on command end doesn't kill the app.
  3. Capture: `ffmpeg -f x11grab -video_size <W>x<H> -i :99 -frames:v 1 out.png`.
  4. Input: python-Xlib XTEST (`Xlib.ext.xtest.fake_input`); `set_input_focus`
     on the app window **and click inside the input field first** — without a
     WM nothing is focused automatically.
- XTEST gotchas: it applies **no modifiers** — US shifted symbols must be sent
  with Shift held (`+` = Shift+`XK_equal`, `(` = Shift+`XK_9`, `)` = Shift+
  `XK_0`, `*` = Shift+`XK_8`, `^` = Shift+`XK_6`, `!` = Shift+`XK_1`);
  `XK.string_to_keysym` covers alphanumerics only; `Xlib.XK` is a separate
  module from `Xlib.X`; `Display.get_input_focus()`'s reply has no `.id`.
- A white "X" logo glyph in the middle of a capture is Xvfb's default cursor
  (winit warps the pointer to window center) — not a missing glyph or bug.
- The app renders fine on Xvfb (software fallback, no GL needed).
- Keyboard driver script kept at `/tmp/opencode/xtype.py` (recreate from this
  entry if /tmp is wiped): tokens are strings, `RET`, `ESC`; shift-aware.

## 2026-12-19 — slint 1.19 headless UI testing

- `i-slint-backend-testing` is an internal crate with **no semver**: pin
  `=1.19.1`, exactly matching the slint version; dev-dependency only.
- `init_no_event_loop()` must run once per process (guard with `std::sync::
  Once`; a second platform init panics).
- Generated components expose `invoke_<callback>(…)` plus `get_*`/`set_*` —
  synchronous, no event loop needed. Ideal for pinning handler/state contracts
  headlessly (worked example: `oxicalc-app/src/ui_tests.rs`).
- fluent-style `Button` has `i-focus-scope := FocusScope { width: 0 }`
  ("Do not react on clicks") in slint 1.19.1 widgets — keypad clicks do
  **not** steal input focus (settles the old journal-003 suspicion).
## 2026-12-19 — XTEST mouse-click latency on Xvfb + slint

- XTEST `ButtonPress`/`ButtonRelease` aimed at the app window can be
  processed by slint ~1 s *after* subsequently sent key events (observed
  twice; keyboard-only paths are always prompt). When driving the keypad:
  click, settle ~1 s, screenshot-verify the input line BEFORE typing the
  rest of the expression.
- Confirmed live: keypad button clicks fire `insert-token` and do NOT steal
  input focus (caret stays in the input field).

## 2026-12-19 — Claude Code AGENTS.md fallback: how the split is guaranteed

- Claude Code >= v2.1.277 reads `AGENTS.md` **only when** no `CLAUDE.md`,
  `.claude/CLAUDE.md` or `CLAUDE.local.md` exists in the working directory
  or any parent directory. A repo-root `CLAUDE.md` therefore mechanically
  guarantees `AGENTS.md` stays OpenCode-only under the default
  **Project instructions** setting (`claude-md-or-agents-md`).
- To read both files anyway: `/config` -> Project instructions ->
  `claude-md-and-agents-md`. To never fall back: `claude-md`.
- A personal `~/.claude/CLAUDE.md` does NOT block the fallback; it loads
  alongside `AGENTS.md`. The blocker must be repo-or-above.
