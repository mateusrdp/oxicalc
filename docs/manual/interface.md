# The interface

The view is written in [Slint](https://slint.dev), a language for user interfaces that is compiled into Rust when the app is built.

## Files

| File in `oxicalc-app/ui` | Content |
|---|---|
| `app.slint` | The window: header, display, input line, splitter, and the handling of keys |
| `keypad.slint` | `Tile`, the button used everywhere, and the keypad. Also the list of all commands |
| `panel.slint` | The one component that draws every panel |
| `constants.slint` | The searchable list |
| `graph.slint` | Plots in 2D and 3D, table and gestures |
| `theme.slint` | Colours for dark and light, and sizes for touch |
| `symbols.slint`, `scroll.slint` | Drawn symbols, the scroll bar |

## Keys and the input line

Every key press passes through one `FocusScope` before the input line. It sorts out shortcuts, **Enter**, **Esc** and the arrow keys, and sends the rest to the panel, the plot or the line.

Keypad keys that enter text are turned into key events. The input line then takes care of the caret, the selection and undo by itself.

**A trap to know about:** Slint does not enter a callback again while it is running. A key event sent from inside a key handler goes straight to the input line. Text for a panel is therefore written into the form directly (`insert` in `app.rs`).

## Panels

A tool is a type that implements `Panel`:

```rust
pub trait Panel {
    fn title(&self) -> &'static str;
    fn hint(&self) -> &'static str;
    fn action(&self) -> &'static str;
    fn form(&self) -> &Form;
    fn form_mut(&mut self) -> &mut Form;
    fn open(&mut self, model: &Model);
    fn choice_changed(&mut self, model: &mut Model);
    fn submit(&mut self, model: &mut Model) -> Result<Outcome, String>;
}
```

Most have defaults. `Form` handles rows, selection and editing, and `Panels` knows which one is open and what went wrong. A row is a text, a choice, or a link such as the one to this manual.

**Benefits.** Twenty tools share one component, one set of keys and one behaviour. **Limitation.** A tool has to be a list of rows. That is why a matrix is typed as one line per row and not into a grid.

### Adding a tool

1. Write a type in `panels/` with a `form` and a `submit`. Put its arithmetic into `math/`.
2. Add it to `PanelKind` and to the list in `Panels::default`.
3. Add a command in `keypad.slint`, a key in `keypad.rs`, and both to `App::run` and the shortcuts in `app.rs`.
4. Test it in `ui_tests.rs`, the way a user would work with it.

## The keypad

`keypad.rs` lists every keypad as rows of keys with relative widths. The view just places them. A key has a **label**, which is its name in words for screen readers, tooltips and tests, and a **symbol**, which is what it shows. `symbol` is the only table that connects the
two. Symbols that Android's fonts lack are drawn as paths.

## Drawing plots without waste

The view asks for the curves; they are not sent to it. The binding depends on a revision number and the size. However many drag events arrive, Slint evaluates it once for the next frame, and not at all if nothing changed. This needs no timer and no throttling.

Curves are drawn with Slint's `Path`. In measurements it was the fastest way on the default renderer in large windows, it is sharp on any screen, and it needs no other library.

Surfaces in 3D are a picture, drawn by the app itself in pixels of the screen and handed over as a Slint `Image`. It is asked for in the same way. The box behind it is a `Path`, and its numbers are `Text`. A picture has at most 1.62 million pixels; a larger plot enlarges it. Two pictures take turns, so that no frame has to allocate one.

`Gestures` handles mouse and fingers for both plots. In 3D one finger turns and two zoom.

## Touch

`Theme.touch` is on for Android and iOS. It raises controls to 44 pixels, reduces margins, and changes two behaviours:

- **The system's keyboard stays closed.** Android lets a window do without it. For iOS, the line is only editable while a key arrives, because Slint opens the keyboard when an editable line gets the focus. The price is that text cannot be pasted.
- **Sideways**, the keypad moves next to the display.

Safe areas around cameras and system bars are respected. The back gesture closes what is open.

## Themes and accessibility

Each group of keys has a colour, tinted so that its label keeps a contrast of at least 4.5:1 in both themes. Every control has a name and a role for screen readers. The tests find controls by these names, so a missing one is noticed. Android does not offer them to screen readers yet, because Slint has no such
support there.

## Links

The manual is opened with `webbrowser::open`, on every system by the same call. If that fails, the panel shows the address. The link leads to the default branch on GitHub, so it always shows the manual of the latest release.
