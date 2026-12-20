# CLAUDE.md — instructions for Claude Code sessions

This file is for **Claude Code**. OpenCode sessions use `AGENTS.md` in this
repo (coding conventions, session protocol, UI principles). The two files are
deliberately audience-specific: do not merge them.

## The system this repo is developed on

- Debian Linux, **Wayland** session (Smithay-based compositor,
  `WAYLAND_DISPLAY=wayland-1`; an X WM is also present on `:1`).
- No Wayland screenshot/input tooling is installed (`grim`, `wtype`,
  `ydotool`, `xdotool` are absent). Installed and usable: `Xvfb`/`xvfb-run`,
  `ffmpeg` (x11grab), `python3-Xlib`, PIL.
- To verify the UI without touching the live session: run the app on a
  private `Xvfb` display sized to the window (420x620 for oxicalc), capture
  it with `ffmpeg -f x11grab`, and inject keys/mouse with python-Xlib XTEST.
  Click the input field first — there is no window manager, so nothing is
  focused automatically. XTEST applies no modifiers: send shifted symbols
  (`+ ( ) * ^ !`) with Shift held.
- `docs/LEARNINGS.md` is the dated register of stack/machine learnings:
  **read it at session start and append new reusable learnings**.

## Quality gates (same for every session)

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all
```

Green before every commit. Conventional-commit style subjects, small focused
commits, explicit `git add`.

## Pointers

- `ROADMAP.md` — current milestone scope; implement one milestone per
  session, then stop and hand back.
- `docs/journal/` — the latest entry is the previous session's handoff.
- `docs/DECISIONS.md` / `docs/DEPENDENCIES.md` — record every architectural
  decision and every new dependency (with justification) there.
- `oxicalc-core` stays free of UI and platform dependencies.