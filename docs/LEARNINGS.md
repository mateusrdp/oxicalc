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

## 2026-12-19 — extracting math reference data from the web (golden-test workflow)

How to get citable math values out of the main maths/reference websites and
turn them into implementation anchors. Method for every milestone that adds
math (v0.3 stats/finance/solver/poly onward); the v0.2 and v0.3 research docs
(`docs/superpowers/specs/*-ti84-research.md`) are the worked examples.

- **Tool reality on this machine:** the Firecrawl MCP tools are unavailable
  (anonymous keyless access error) — do not plan around them. Use native
  `websearch` (discovery), `webfetch` (page → markdown), `shell` `curl`
  (downloads, save under `/tmp/opencode`), and `read` (reads PDFs directly —
  the PDF-parsing route when a source is a guidebook/table PDF).
- **Source hierarchy** (strongest citation first):
  1. Published tables and textbooks — OpenStax (openstax.org, free, stable
     URLs), NIST Digital Library of Mathematics (dlmf.nist.gov), standard
     z/t/binomial/Poisson table reprints. Cite edition/page/table number.
  2. Vendor documentation — TI Education (education.ti.com) hosts the TI-84
     Plus / BA II Plus guidebook PDFs; fetch with `curl`, read with `read`.
     Cite guidebook edition + page. TI-Planet / TI forums only for
     reproducible-behavior reports, with a link and the reported inputs.
  3. Wolfram Alpha — math truth (roots, special-function values, exact
     forms). Its results page is JS-rendered, so `webfetch` often returns
     little; prefer **MathWorld** (mathworld.wolfram.com, static HTML) for
     definitions/formula citations, and cross-check numeric claims by
     computing locally (Rust test or `python3 -c`) and citing the method.
- **Extraction workflow:** `websearch` for candidates → pick the most
  authoritative → `webfetch` (or `curl` + `read` for PDFs) → record the exact
  URL, the citation string, and the access date in the research doc. Every
  published value gets its citation **in the research doc row**, not just in
  a sources list at the bottom.
- **Cross-check rule:** any numerically delicate value (exact binomial/
  Poisson fractions, TVM results, roots of polynomials) is confirmed against
  a second independent source OR a local computation before it is published.
  Two sources disagreeing → record both, choose one, justify in
  `docs/DECISIONS.md`.
- **Use in testing:** each cited value becomes a golden-test anchor following
  the `oxicalc-core/tests/golden.rs` convention — comparison policy per row
  (`Exact` for provably exact values, `Value` 1e-9 for transcendental/inexact
  results, plus `NaN`/`Err` rows), source cited in the test comment. Tests
  must be offline: goldens are static constants, never fetched at test time.
- **Archaic-precision choices** (e.g. TI's fixed digit counts): record the
  behavior, recommend replicate-with-citation or documented deviation; the
  decision goes in `DECISIONS.md`, not in test comments alone.
- **Field notes — v0.3 Task 1 (2026-12-19), routes that actually worked:**
  - TI-84 Plus Guidebook (2010 ed.) PDF from TI Education: fetch with
    `curl`, extract with `pdftotext` (installed) or `read`; page attribution
    via form-feed pagemap — printed page = PDF page − 7 (verify the offset
    per edition, don't assume).
  - Published tables that fetched cleanly: Devore *Probability and Statistics
    for Engineering and the Sciences* 7th ed. appendix tables (z/t/
    binomial/Poisson); NIST/SEMATECH e-Handbook sections eda3671–eda3672;
    a university-hosted Poisson table (UH) when a textbook extraction was
    column-garbled. MathWorld for formula/definition citations.
  - Verification pattern that worked: recompute every published f64 anchor
    with one throwaway Python script (`/tmp/opencode/.../verify_*.py`), and
    cross-check closed forms against bisection where both exist; document
    any drift (e.g. 3e-11 PV round-trip) in the research doc so golden-test
    tolerances are chosen from evidence, not guessed.
  - Sources to DROP when unverifiable (and say so in the doc): image-only
    PDFs (tables not re-extractable), dead links, extractions whose columns
    can't be trusted. An unverifiable citation is worse than none.

## 2026-12-20 — Xvfb keyboard injection: the keycode gotcha (supersedes the "environmentally broken" session diagnosis)

- Keyboard injection under Xvfb **works** — the earlier in-session diagnosis
  "environmentally broken" was wrong. Real bug: XTEST `fake_input`'s `detail`
  field for key events takes a keyboard **keycode** (a byte), not a keysym.
  Passing a keysym (e.g. `0xFFE3` for Escape) fails with `struct.error: 'B'
  format requires 0 <= number <= 255`. Convert with
  `display.keysym_to_keycode(sym)` — note this python-xlib returns a **plain
  int**, not a list (unpacking `[code]` fails).
- Modifiers: send `Ctrl`/`Shift` as held keysyms (press keycode before the
  target key, release after); XTEST applies no modifiers of its own.
- Proven live end-to-end (Task 10 solver flow): Ctrl+E (modifier+letter),
  `^` via Shift+6, Up/Down arrows, Return, Escape — full overlay open/type/
  iterate/close cycle on the real app window.
- Config seeding for mode-specific captures: temp `XDG_CONFIG_HOME` with
  `oxicalc/config.toml` containing e.g. `mode = "stat"` — the app reads it
  at startup; oxicalc window is 420x620.
- Working driver kept at `/tmp/opencode/solver-verify-driver.py` (recreate
  from this entry if /tmp is wiped): XTEST with keycode translation,
  modifier holding, per-stage window captures.

## 2026-12-20 — subagent dispatch: bound the exploration or they die at the design boundary

- Two Task-10 implementer dispatches died silently (475K/784K input tokens,
  85–148 messages, zero code): unbounded "read everything and design it"
  prompts blow the local-35B context on exploration, and a subagent that
  completes WITHOUT a text response has done zero work.
- The working pattern (Task 10 attempt 3, Task 11): numbered pipeline;
  bounded read list with exact line ranges; pre-approved design (all open
  decisions pinned as carries/rulings before dispatch); anti-loop brake
  (">5 tool calls on a design decision → pick simplest, move on");
  controller keeps Xvfb verification + docs commits; subagent job =
  tests + impl + gates + feat commit only, report to a file, ≤15-line
  status back. Successful sessions: 23–52K input tokens.
- Always verify tree/gates directly around dispatches — never trust a
  silent completion. `~/.local/share/opencode/opencode.db` (`session_v2`/
  `session_part` tables) is the forensic source for dead sessions.
- Review dispatches are a different, healthy seat: full-diff review prompts
  have never died (Task 9 review 55K, Task 10 review similar).

## 2026-12-20 — Xvfb injection: symbol keysyms and input focus (matrix session)

- python-xlib's `XK.string_to_keysym` resolves **alphanumerics only**:
  `"+"/"-"/"("/space/"," return 0, and `keysym_to_keycode(0)` yields keycode
  0 — a silently dropped event. Symbols need their XK constant, holding
  Shift where the char sits on the shifted level (US: `+` = Shift+equal,
  `(` = Shift+9, `)` = Shift+0). Same trap for `Ctrl+1`: pass
  `XK.string_to_keysym("1")` (keycode 10), never the raw string `"1"`.
- Without a window manager nothing focuses the app's input field, and
  `capture-key-pressed` rejects plain chars unless it has focus: click
  inside the input rectangle first (matrix driver: x=210, y=580 on the
  420x620 window), or typed expressions arrive mangled.
- The matrix driver with all fixes lives at `/tmp/opencode/matrix-driver.py`
  (15 captures: modes, strips, overlays, computations).

## 2026-12-20 — gate pipelines: never let `| tail` eat the exit code

- `cargo test --all | tail -5; echo $?` reports **tail's** status. Use
  `set -o pipefail` or redirect to a file and check `$?` immediately;
  a green-looking pipe hid nothing but proved nothing either.

## 2026-12-20 — `pkill -f` self-match hazard

- `pkill -f <pattern>` matches the pkill command line itself when the
  pattern appears in it (or in the wrapping shell) — it can kill its own
  shell. Kill by explicit PID, or `pkill -x <exact-process-name>` /
  `pgrep -x` first. Bit me killing the Xvfb driver's parent shell.

## 2026-12-22 — Xvfb mouse injection: geometry detection, drag-vs-click, focus races

- **Element geometry → coordinate clicks.** Xvfb has no element ids, so
  the driver detects targets as colored pixel bands in the capture
  (e.g. SEL `#313244` rows) and clicks band centers. Bands of *similar
  height* collide: the menu's CLOSE button (h=25, w=55) matched a
  selected-row scan (h 25-36) and sent clicks to the wrong row. Every
  band matcher needs a discriminating filter — x-extent > 200 separates
  full-width rows from buttons; a `y1 ≤ 486` bound separates result
  cards (end y477) from the input field (y488+) and bright keypad
  labels. Headless counterpart that *does* have ids:
  `ElementHandle::find_by_element_id` + `mock_single_click` in
  `ui_tests` (repeated elements share one id and come back in model
  order).
- **Drag-vs-click is already disambiguated.** The spec's click-vs-drag
  risk did not materialize: a 14-step drag-pan over the history
  Flickable does not fire row `clicked` (no recall), and even a ~6px
  sub-threshold drag does not recall. Drag-pan assertions need an
  *overflowing* history (≥ ~12 entries at 44px pitch) or the view
  cannot move and the check silently proves nothing.
- **Focus races.** The first `set_input_focus` after launch can drop
  subsequent key events; the reliable arm pattern is focus → click
  inside the input field → focus again. `SetInputFocus` on a not-yet-
  mapped window raises `BadMatch` against a fresh Xvfb — wait for
  `IsViewable` first. Keypad/overlay clicks need **no** focus at all
  (slint buttons don't take it); only keyboard typing does. The input
  field's blinking cursor makes pixel-count "has text" checks flaky —
  use the horizontal text **extent** (> 6px = text present).
- **Fresh Xvfb per phase.** Cross-phase state (window, cursor, stale
  config) leaked between phases in one shared-Xvfb run; one fresh
  Xvfb + `hard_cleanup` (pkill app and `Xvfb :99`, remove
  `/tmp/.X11-unix/X99` + lock) per phase is the stable pattern.
  Capture `video_size` must equal the Xvfb screen size (420x880 for
  v0.4). Park the pointer on a neutral scrim spot before capturing —
  the white X is Xvfb's cursor.
- Working driver + phase scripts: `/tmp/opencode/v04-driver.py`
  (importlib-imported by `t8-verify.py` / `t11-verify.py`; recreate
  from this entry if /tmp is wiped).

## 2026-12-24 — Slint input handling

- A callback cannot be entered again while it is running: the inner call does
  nothing, silently. A handler that dispatches key events must not be the one
  those events lead to (`key-pressed` and `run` in `app.slint`).
- `Window::dispatch_event(KeyPressed { text })` accepts several characters at
  once, and a `TextInput` inserts them at the caret. This is the supported way
  to build an on-screen keyboard. The caret offset properties of `TextInput`
  are documented as internal.
- Initial focus comes from `forward-focus` on the **window**; on a nested
  `FocusScope` it only applies once that scope is focused.
- A `FocusScope` takes the focus when an empty part of it is clicked. Set
  `focus-on-click: false` when it only exists to capture keys.
- `TextInput` does not scroll; move its `x` in `cursor-position-changed`.
- Every `ElementHandle` lookup, by accessible label too, needs the compiler's
  debug info: `CompilerConfiguration::with_debug_info(true)` in `build.rs`.
- Without a window manager an Xvfb window keeps its preferred size and is cut
  off by a smaller display. Resize it (`win.configure`) before judging layout.

## 2026-12-24 — matrix mode (Slint layout, numerics, CI)

- `font-family: "monospace"` can render as a proportional face (seen headless
  on Linux although `fc-match monospace` finds DejaVu Sans Mono). Do not align
  columns with spaces: give each column its own `Text` in a `HorizontalLayout`.
- A `Flickable` holding wrapped text: put the `Text` in a `VerticalLayout` with
  the wanted width, and use the layout's `preferred-height` as `content-height`.
- Do not detect a singular matrix from LU pivots. Elimination leaves rounding
  noise above any pivot bound in some rank-deficient matrices (up to 3 % of
  random ones). `‖|B⁻¹|·|B|‖∞ ≥ 1/(n·ε)` separated every sampled case (D-049).
- CI runs only for PRs that target `develop` or `main`. A stacked PR gets no run
  unless it is opened against `develop` first and retargeted afterwards.

## 2026-12-24 — graph mode (drawing and testing with Slint)

- `Path` works in both the femtovg and the software renderer with default
  features. Its cost follows the number of points, so dropping points that lie
  on the line made it 2–5 times faster (figures in D-050). Set `viewbox-width`
  and `viewbox-height`, or the path is stretched to fill the element.
- `NaN` or `inf` in `Path.commands` drops the whole path and prints it to stderr.
- To redraw once per frame without a timer, let a property binding call a `pure
  callback` with a revision number as an argument. Slint evaluates it only when
  it draws, so any number of input events in between costs one call.
- A Slint `float` is `f32`. Keep plot coordinates in Rust and hand over fractions
  or a revision; an `f32` property would not notice a change deep in a zoom.
- A callback of a component must not be named like a value of an enum it uses:
  with `callback table(…)`, `accessible-role: table` no longer compiles.
- In a `HorizontalLayout`, an explicit `min-width` replaces the text's own
  minimum, and columns get squeezed until their text is cut.
- `cargo test` does not rebuild the application: run `cargo build` before looking
  at it on Xvfb.
- Mouse wheel on Xvfb: XTEST buttons 4 and 5.

## 2026-12-24 — packaging (binary, Slint, repositories, CI)

- `slint::set_xdg_app_id` must be called after the window is created and before it
  is shown. It sets the Wayland app ID and the X11 window class.
- Slint loads X11, Wayland, EGL and xkbcommon with `dlopen`. No packaging tool finds
  them. List them with `strings <binary> | grep -oE 'lib[^ ]+\.so[.0-9]*'`.
- `objdump -T <binary> | grep GLIBC` shows the oldest glibc a binary runs on. Weak
  symbols (`w`) do not count, but rpm turns them into requirements all the same:
  build on an old system instead of filtering them.
- `rpmbuild` strips binaries again. Define `__os_install_post` as empty to keep the
  file identical to the one in the other packages.
- An apt `.sources` file can hold the key itself under `Signed-By`: indent every
  line by one space and write an empty line as ` .`.
- `apt-ftparchive release` lists a `Release` file it finds in the directory, so do
  not redirect its output straight into it.
- `flatpak build-export` and `appstreamcli compose` reject an SVG icon unless
  `librsvg2-common` is installed ("Format not recognized").
- `flatpak build-import-bundle --gpg-sign` prints three GLib CRITICAL lines with
  flatpak 1.14. The commit is signed all the same.
- Fedora's dnf5 skips a repository whose signature is bad and still exits with 0
  (dnf4 fails). To test signatures, try to install from it.
- Run Xvfb outside the container and mount `/tmp/.X11-unix`. With Xvfb inside, its
  own dependencies hide what the package forgot to ask for.
- `Xvfb -displayfd` and `xev -root -event substructure` announce the server and the
  window, so a start test needs no `sleep`.
- GitHub can queue every job for minutes. Several short jobs then take longer than
  one job that does them in a row.

## 2026-12-24 — splitter, lists and re-entrancy in Slint

- An element that moves while it is dragged must measure the pointer in the window:
  `absolute-position.y + mouse-y`.
- `ListView` creates only the visible rows. `ensure-row-visible` scrolls to a row
  that does not exist yet, so call it by index and not by position.
- `parent` is not available in the root element of a component.
- A key event sent from inside a key handler skips `capture-key-pressed` and goes
  straight to the focused `TextInput`. Text meant for a panel has to be written to
  the form directly (`insert` in `app.rs`).
- Elements scrolled out of a `Flickable` are not found by accessible label.
- A shortcut cannot enter text by sending key events: Control is still held, and the
  `TextInput` ignores the event.

## 2026-12-24 — mobile (Slint on Android and iOS, emulators in CI)

- Slint opens the system's keyboard when a `TextInput` that is not `read-only` gets the
  focus or a tap. A `read-only` one still sends its text to Android when it is drawn
  (1.19.1), so Android's caret handle can appear, but no keyboard.
- A `GridLayout`'s `row` and `col` may depend on properties, although the documentation
  asks for constants. What depends on the window's size makes a binding loop with the
  window's minimum size: set it from a `changed` handler.
- An element with a `width` or `height` of its own is centred in its parent. An overlay
  that covers a part needs `x: 0; y: 0`.
- When a second finger lands, Slint releases the first under the second one's
  `touch-finger-id`; after a pinch it presses again with the finger that is left. Both
  look like taps.
- `i-slint-backend-testing` does not compile with its feature `internal` from crates.io.
  Fingers can be sent with `WindowEvent::internal(InternalEvent::Touch { … })`.
- Android's fonts lack ⌫, ▾ and ▴. ▲ ▼ ◀ ▶ are there.
- An `aapt2` + `zipalign` + `apksigner` script of 60 lines replaces Gradle for an app
  without Java. `apksigner` takes a plain key and certificate, without a keystore.
- `avdmanager` and `emulator` look for devices in different places: set
  `ANDROID_AVD_HOME`. Run `adb start-server` before the emulator, which starts one too.
- `am start -W` returns before the window takes taps, and the home screen can still come
  up over it after booting: `am wait-for-broadcast-idle`, then tap something harmless
  until the app reacts.
- `adb root` can fail with `closed` or `device offline` right after the emulator has
  booted. Repeat it until `adb shell id -u` prints 0.
- On user-debug emulator images `adb root` opens the app's private files, so a test can
  read a result instead of comparing pictures.
- XCUITest finds Slint's elements by `accessible-label` (`app.buttons["7"]`). There is no
  such tree on Android.
- GitHub's Macs are slow to start a simulator (2 to 5 minutes) and can be queued for
  long. Do not run two simulators at once there.
- Keep Xcode's results out of `target`: `rust-cache` restores them and `xcodebuild`
  refuses to overwrite.

## 2026-12-24 — exact arithmetic (engine, polynomials, measuring)

- The size of the value type multiplies in a recursive evaluator. Boxing the rare large
  case took a value from 72 to 40 bytes, which halved small operations as well as the
  stack of a debug build, where a line of 1024 characters had overflowed the 2 MB
  that Rust gives a thread by default.
- With only one integer `From` implementation, `2.into()` infers its type. A second one
  makes every literal ambiguous.
- Check own arithmetic against an established library with limbs of all ones, all zeros
  and a lone top bit; plain random numbers hardly ever reach the correction steps.
- In Zassenhaus' method, sums of square roots (Swinnerton-Dyer polynomials) are the worst
  case. Checking the constant term before multiplying out made them 20 times faster.
- `f64::powi(-n)` is 0 where `2^n` overflows. Scale by a power of two in two steps near
  the ends of the range.
- `adb shell input keycombination CTRL_LEFT F` and `input text` type into the app like an
  attached keyboard, which saves working out where the keys are.
- This machine's timings vary by a factor of two. Run the old and the new benchmark in
  turns and compare the best runs.

## 2026-12-24 — exact roots and matrices (engine, measuring)

- A sum of square roots of different square-free numbers is zero only if all its
  coefficients are. That makes equality structural, and every sign decidable by adding
  digits until the enclosure excludes zero.
- To tell whether a benchmark got slower or its code only moved, build both versions with
  `RUSTFLAGS="-C llvm-args=-align-all-functions=6 -C llvm-args=-align-all-nofallthru-blocks=5"`.
  3 ns of 47 on graphs vanished that way; the machine code was the same.
- In fraction-free Gauss–Jordan elimination the rows above a pivot keep non-zero entries in
  the columns without a pivot, left of the current one. They have to be scaled as well.
- `f64` reads whole numbers from TOML, so `[1, 2]` loads where `[1.0, 2.0]` was written.
- `CARGO_PROFILE_BENCH_STRIP=false` keeps the symbols for `nm` and `objdump`.
- UI tests need the debug profile: `build.rs` leaves the element names out of release builds.

## 2026-12-25 — pictures from the headless testing backend

- `i-slint-backend-testing` with the feature `renderer-software` and `renderer_name:
  Some("software")` in `TestingBackendOptions` gives a working `Window::take_snapshot`, without
  a display.
- Its window ignores the scale factor in `set_size`: pass the physical size, then dispatch
  `Resized` with the logical one.
- `slint::platform::set_platform` is per thread. A test that needs another platform than the
  others runs in a thread of its own.
- `Platform.open-url` returns false on Android in Slint 1.19.1; the crate `webbrowser` works there,
  because `android-activity` sets up `ndk-context`.

## 2026-12-25 — complex numbers (engine, comparing, measuring)

- `f64::min`, `max` and `powf(0)` swallow a NaN. A value that is NaN "for floats" has to be
  refused before it gets there.
- To compare with mpmath, evaluate each random expression at 300 bits and again at 53. Where
  the two differ as much as the calculator does, the expression is ill-conditioned, not the
  calculator wrong. That left a few dozen cases of 45 000 to look at by hand.
- mpmath gives a value for `atan(i)`, a singularity. Do not take it as a reference there.
- `valgrind --tool=callgrind` counts instructions exactly, where times vary by 5 %. It settles
  whether a small slowdown is real. Build with one codegen unit and `lto`, as for a release.
- The slowest inputs come from variables, not from what is typed: a line has room for about
  3000 bits, a variable for 20 000. Search with a few of each kind near the limits.
- `nalgebra::Complex` is `num_complex::Complex`: complex floats without a new dependency.

## 2026-12-25 — calculus (generic types, measuring, quadrature)

- A generic type that instantiates itself around itself (`Dual<D>` → `Dual<Dual<D>>`) does not
  compile. Let the outer one hand the work down to `D`, so that every path gets shorter.
- With `lto`, a benchmark that passes one closure and one constant gets both compiled into the
  function it measures. That made v0.11 look 25 % faster than any graph was. Hide them with
  `black_box`, the reference to the closure included.
- Cloud machines switch between two clock speeds about 20 % apart. Lines whose code did not change
  jump by the same amount. Count instructions with callgrind before believing a slowdown.
- `sub …,%rsp` in `objdump -d` shows the stack frame of a recursive function. A rare branch that
  builds a `Vec` cost every level 180 bytes; `#[inline(never)]` on it made all of them faster.
- Debug builds need three to four times the stack of release builds. Tests of deep recursion run in
  a thread with 4 MB, which stands for the 1 MB of an iOS main thread.
- mpmath's `quad` returns wrong values with small error estimates across kinks, jumps and poles. As a
  reference, compute twice with different subdivisions and believe it only where both agree.
- Adaptive quadrature can converge to a wrong value without noticing: jumps between the last point
  and the end of a part, and poles where neighbouring floats give the same x.
- In Slint, an element whose child has `width: 100%` gets no preferred size from it. The text was
  there for tests that read the property and invisible on the screen: look for it with
  `ElementHandle` and check its size.
- UI tests find elements behind an open panel as well. Search by role where a label is not unique.

## 2026-12-25 — 3D plots (pictures in Slint, rasterizing, measuring frames)

- To time whole frames, copy `i-slint-backend-winit`, make its frame throttle use
  `WinitBasedFrameThrottle`, and put the copy under `[patch.crates-io]` of a throwaway crate. On X11
  the original limits frames to 60 Hz with a timer. Ask for the next frame in the
  `RedrawRequested` event (feature `unstable-winit-030`).
- `SharedPixelBuffer::make_mut_bytes` copies if somebody else holds the buffer, and the window holds
  the last picture. Two buffers in turns avoid that, and the page faults of a new one.
- Properties read in a Rust callback behind a Slint binding are tracked like in Slint:
  `window().scale_factor()` and `global::<Theme>().invoke_…()` make the picture follow both.
- The lines on a surface need no drawing of their own. Interpolate the place on the surface per
  pixel and divide the distance to the next line by its gradient: smooth, and without fighting
  between line and surface in the depth buffer.
- Cutting triangles at the top of a plot makes the opening around a pole jagged, because the function
  is not straight between two corners. Look for the edge on the function.
- Check a renderer against rays through some of its pixels. It is slow but shares no code with it
  except the projection.
- Making the sampler of curves generic cost 10 instructions per value. `#[inline]`, and a `match`
  on the result instead of `==` and `.ok()`, took them back.
- A release build of the tests needs 3.5 GB and six minutes with debug information, two without.
- `click("5")` in UI tests can hit a number on the plot. Search among the buttons (`click_keys`).

## 2026-12-26 — finding points and ranges of curves, stacked pull requests

- Quantiles cannot tell a pole from a steep end or a narrow spike. Look closer next to the greatest
  sample instead: a pole goes on growing with every halving of the distance, the others stop.
- Around an extreme, a float function has the same value over 10⁻⁸ of its width. To choose between two
  candidates for the place, compare slopes.
- Test expectations of transcendental places come from mpmath, not from reading them off a plot.
- Pull requests that are stacked on another branch get no CI. Open them against `develop`, wait for the
  checks, then change the base. GitHub moves the next one to `develop` when a merged branch is deleted.

## 2026-12-26 — attached keyboards on Android

- With an input method, Slint gets text as `UpdateComposition` and `CommitComposition` for the focused
  `TextInput`. `capture-key-pressed` does not see them. `AndroidApp::set_window_flags` with
  `ALT_FOCUSABLE_IM`, called before `slint::android::init`, leaves only key events.
- A screenshot that nobody compares proves nothing: `android.sh` had shown this since v0.10. Check the
  result in a file of the app.
- A `Text` without `overflow: elide` has its whole text as minimum width and pushes what is next to it
  out of the window. Android's font is wider than the one in the UI tests, so test with a longer text.
