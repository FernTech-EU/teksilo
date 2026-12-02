<!-- SPDX-License-Identifier: MPL-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 FernTech -->

# TextInputField

`TextInputField` — editable single-line text surface primitive.

## Public types

| Kind | Name |
| ---: | :--- |
| `enum` | [`InputPurpose`](#inputpurpose) — The semantic purpose of a text field, surfaced to assistive technology as a specialised AccessKit role (WCAG 1.3.5 Identify Input Purpose / EN 301 549) |
| `enum` | [`EchoMode`](#echomode) — How a secure (`TextInputField::secure`) field echoes typed characters |
| `enum` | [`AtRevealPolicy`](#atrevealpolicy) — How a *revealed* secure field reports to assistive technology |
| `struct` | [`TextInputField`](#textinputfield) — Editable single-line text surface primitive |
| `struct` | [`TextFieldHandle`](#textfieldhandle) — A live handle on a `TextInputField` — its text-editing commands, for a caller outside the widget |
| `enum` | [`ValidationOutcome`](#validationoutcome) — What a validator returns for a given commit attempt |
| `enum` | [`ValidationFeedback`](#validationfeedback) — What composites render |

## Public functions

### `TextInputField`

| Returns | Function |
| ---: | :--- |
| | **Constructors** |
| `Self` | [`new(text: Signal<String>)`](#textinputfield-new) |
| | **Builder methods** |
| `Self` | [`placeholder(text: impl Into<String>)`](#textinputfield-placeholder) |
| `Self` | [`enabled(enabled: impl Into<Prop<bool>>)`](#textinputfield-enabled) |
| `Self` | [`read_only(read_only: bool)`](#textinputfield-read_only) |
| `Self` | [`max_length(max_length: usize)`](#textinputfield-max_length) |
| `Self` | [`on_submit_fn(f: impl Fn(&mut EventContext) + 'static)`](#textinputfield-on_submit_fn) |
| `Self` | [`on_access_set_value(f: impl Fn(&str, &mut EventContext) -> bool + 'static)`](#textinputfield-on_access_set_value) |
| `Self` | [`on_text_inserted(f: impl Fn(EditSource, usize) + 'static)`](#textinputfield-on_text_inserted) |
| `Self` | [`writing_tools(allowed: impl Into<Prop<bool>>)`](#textinputfield-writing_tools) |
| `Self` | [`on_blur_fn(f: impl Fn(&mut EventContext) + 'static)`](#textinputfield-on_blur_fn) |
| `Self` | [`on_commit_fn(f: impl Fn(&mut EventContext) + 'static)`](#textinputfield-on_commit_fn) |
| `Self` | [`char_filter(f: impl Fn(char) -> bool + 'static)`](#textinputfield-char_filter) |
| `Self` | [`suffix(text: impl Into<Prop<String>>)`](#textinputfield-suffix) |
| `Self` | [`text_height(height: f32)`](#textinputfield-text_height) |
| `Self` | [`text_style(style: impl Into<TextStyleProp>)`](#textinputfield-text_style) |
| `Self` | [`text_alignment(alignment: HAlignment)`](#textinputfield-text_alignment) |
| `Self` | [`base_direction(direction: impl Into<Prop<crate::text_base_direction::TextBaseDirection>>)`](#textinputfield-base_direction) |
| `Self` | [`text_color(color: impl Into<ColorProp>)`](#textinputfield-text_color) |
| `Self` | [`interaction_signal(signal: Signal<InteractionState>)`](#textinputfield-interaction_signal) |
| `Self` | [`input_mask(mask: impl AsRef<str>)`](#textinputfield-input_mask) |
| `Self` | [`mask_placeholder(c: char)`](#textinputfield-mask_placeholder) |
| `Self` | [`validator(f: impl Fn(&str) -> ValidationOutcome + 'static)`](#textinputfield-validator) |
| `Self` | [`secure(echo_mode: EchoMode)`](#textinputfield-secure) |
| `Self` | [`input_purpose(purpose: InputPurpose)`](#textinputfield-input_purpose) |
| `Self` | [`active_descendant(active: Signal<Option<WidgetId>>)`](#textinputfield-active_descendant) |
| `Self` | [`controls(listbox: Signal<Option<WidgetId>>)`](#textinputfield-controls) |
| `Self` | [`echo_char(c: char)`](#textinputfield-echo_char) |
| `Self` | [`revealed(revealed: Signal<bool>)`](#textinputfield-revealed) |
| `Self` | [`at_reveal_policy(policy: AtRevealPolicy)`](#textinputfield-at_reveal_policy) |
| `Self` | [`allow_copy(allow: bool)`](#textinputfield-allow_copy) |
| `Self` | [`share_handle(handle: &TextFieldHandle)`](#textinputfield-share_handle) |
| | **Methods** |
| `Signal<ValidationFeedback>` | [`validation_feedback_signal()`](#textinputfield-validation_feedback_signal) |
| `Signal<String>` | [`text()`](#textinputfield-text) |
| `TextFieldHandle` | [`handle()`](#textinputfield-handle) |
| `Signal<InteractionState>` | [`interaction()`](#textinputfield-interaction) |
| `Signal<usize>` | [`caret_position()`](#textinputfield-caret_position) |
| `std::rc::Rc<dyn Fn(usize)>` | [`caret_setter()`](#textinputfield-caret_setter) |

### `TextFieldHandle`

| Returns | Function |
| ---: | :--- |
| | **Constructors** |
| `Self` | [`detached()`](#textfieldhandle-detached) |
| | **Methods** |
| `Signal<bool>` | [`focused_signal()`](#textfieldhandle-focused_signal) |
| `bool` | [`is_live()`](#textfieldhandle-is_live) |
| `String` | [`text()`](#textfieldhandle-text) |
| `bool` | [`has_selection()`](#textfieldhandle-has_selection) |
| `bool` | [`allows_copy()`](#textfieldhandle-allows_copy) |
| `bool` | [`is_read_only()`](#textfieldhandle-is_read_only) |
|  | [`select_all()`](#textfieldhandle-select_all) |
|  | [`copy(ctx: &EventContext)`](#textfieldhandle-copy) |
|  | [`cut(ctx: &EventContext)`](#textfieldhandle-cut) |
|  | [`paste(ctx: &EventContext)`](#textfieldhandle-paste) |
|  | [`undo()`](#textfieldhandle-undo) |
|  | [`redo()`](#textfieldhandle-redo) |
| `Signal<bool>` | [`can_undo()`](#textfieldhandle-can_undo) |
| `Signal<bool>` | [`can_redo()`](#textfieldhandle-can_redo) |

### `ValidationFeedback`

| Returns | Function |
| ---: | :--- |
| | **Methods** |
| `bool` | [`is_invalid()`](#validationfeedback-is_invalid) |
| `bool` | [`is_corrected()`](#validationfeedback-is_corrected) |
| `Option<String>` | [`message()`](#validationfeedback-message) |

## Detailed description

This is the raw editing primitive that powers the styled
`TextInput` composite and any
other widget that needs inline editable text — `SpinBox` being
the primary second consumer.

Unlike `TextInput`, `TextInputField` paints no frame, no
placeholder overlay, no validation border, and hosts no trailing
slots: it is the focusable text area only. Compose it yourself
with `RectWidget`, `Padding`, icons, clear buttons, etc. to
build a styled control. Focus indication is the composite's
responsibility — the Int UI convention is to thicken the
enclosing frame's border to `focus_ring_width` and recolor it
to the accent focus-ring color.

Features:
- Bound `Signal<String>` for two-way text binding.
- Full keyboard editing (arrow keys, Home/End, Backspace/Delete,
  Ctrl+X/C/V, Ctrl+A, Ctrl+Z/Y), IME commit, and pointer caret
  positioning and drag-select.
- Optional per-character input filter
  (`TextInputField::char_filter`), max-length cap
  (`TextInputField::max_length`), and read-only mode
  (`TextInputField::read_only`).
- Commit hooks: Enter fires
  `on_submit_fn` and focus loss
  fires `on_blur_fn`, only on a real
  focus loss. `on_commit_fn` runs once per
  edit, on whichever of a no-focus command and a blur comes first. The `validator` runs on focus
  loss and also when a click on a control that takes no focus (a toolbar
  button) is about to run its command, so the command sees the value
  committed.
- Non-editable trailing
  `suffix`, rendered flush-right inside
  the field's bounds (Qt's `QSpinBox::suffix`). Caret cannot
  enter it; clicks past the text end clamp to the last
  character.
- Appearance: `text_style` shapes the
  text in a `TextStyleRole` or a `TextStyle` (size, family, weight) and
  sizes the field to one line of it;
  `text_alignment` places a text
  narrower than the field at its start, centre or end;
  `text_color` colours the text and the
  caret, from a colour, a role or a signal.
- Direction: `base_direction` is the
  direction the text reads in, by default its own (its first strongly
  directional character, else the declared `content_language`, else the
  window's). An unaligned text starts at the start edge of that
  direction, and the arrows move the caret the way they point.
- Right-click context menu (Cut / Copy / Paste / Select All).
- AccessKit `Role::TextInput` with value, selection, and
  character/word boundary metadata.

### Example

```ignore
let text = ctx.signal(String::new());
ctx.add(
    TextInputField::new(text.clone())
        .placeholder("Enter a name…")
        .char_filter(|c| !c.is_ascii_digit())
        .on_submit_fn(|ctx| ctx.send_intent(MyIntent::Save)),
);
```


## API reference

📖 [Full rustdoc API for this module](https://docs.rs/teksilo-widgets/latest/teksilo_widgets/primitives/text_input_field/index.html)

<a id="inputpurpose"></a>

## `pub enum InputPurpose`

**Import:** `use teksilo::widgets::InputPurpose;`

The semantic purpose of a text field, surfaced to assistive technology as
a specialised AccessKit role (WCAG 1.3.5 Identify Input Purpose / EN 301 549).

This is the in-framework-achievable part of SC 1.3.5: a screen reader
announces "email, edit text" instead of a generic "edit text". The FULL
HTML `autocomplete`-token vocabulary (`given-name`, `postal-code`,
`cc-number`, …) that drives OS/browser autofill has **no representation in
AccessKit 0.24** and therefore cannot be exposed from Teksilo — see
`docs/a11y/a11y_issues.md`. Password entry is configured via
`TextInputField::secure`, not here.

```rust
pub enum InputPurpose { /* variants */ }
```

### Variants

- **`Normal`** — Ordinary free text (`Role::TextInput`).
- **`Email`** — Email address (`Role::EmailInput`).
- **`Phone`** — Telephone number (`Role::PhoneNumberInput`).
- **`Url`** — URL (`Role::UrlInput`).
- **`Number`** — Numeric entry — e.g. a quantity or code (`Role::NumberInput`).
- **`Search`** — Search query (`Role::SearchInput`).

<a id="echomode"></a>

## `pub enum EchoMode`

**Import:** `use teksilo::widgets::EchoMode;`

How a secure (`TextInputField::secure`) field echoes typed
characters. Mirrors Qt's `QLineEdit::EchoMode`.

```rust
pub enum EchoMode { /* variants */ }
```

### Variants

- **`Masked`** — Replace every character with the echo glyph (default `'•'`). The plaintext stays in the bound `Signal<String>` but never reaches the text engine while masked.
- **`NoEcho`** — Show nothing at all — not even the length. The caret stays at the start. Qt's `NoEcho`.
- **`RevealWhileTyping`** — Show plaintext while the field is focused (being edited) and re-mask on blur. Qt's `PasswordEchoOnEdit`.

<a id="atrevealpolicy"></a>

## `pub enum AtRevealPolicy`

**Import:** `use teksilo::widgets::AtRevealPolicy;`

How a *revealed* secure field reports to assistive technology.

```rust
pub enum AtRevealPolicy { /* variants */ }
```

### Variants

- **`SwapRole`** — When revealed, expose the field as a normal `Role::TextInput` carrying the plaintext value — matching what is visibly on screen and the web `type=password ↔ type=text` swap. When masked, it reverts to `Role::PasswordInput`. (Default.)
- **`AlwaysProtected`** — Always report `Role::PasswordInput` and never expose plaintext to assistive tech, even while visually revealed. Higher confidentiality at the cost of consistency with the screen.

<a id="textinputfield"></a>

## `pub struct TextInputField`

**Import:** `use teksilo::widgets::TextInputField;`

Editable single-line text surface primitive.

See the `module docs` for the full feature list and a
compositional example.

```rust
pub struct TextInputField { /* fields */ }
```

### Methods

<a id="textinputfield-new"></a>

#### `pub fn new(text: Signal<String>) -> Self`

Construct a new field bound to `text`.

<a id="textinputfield-placeholder"></a>

#### `pub fn placeholder(mut self, text: impl Into<String>) -> Self`

Declarative placeholder string. The field itself paints
nothing for placeholder — that visual is the composite
parent's responsibility (`TextInput` overlays a
`TextWidget`). The string is still stored here and published
via AccessKit's `placeholder` property so screen readers
announce it.

<a id="textinputfield-enabled"></a>

#### `pub fn enabled(mut self, enabled: impl Into<Prop<bool>>) -> Self`

Set the enabled state, statically or reactively. Disabled blocks
input and AccessKit interaction. Forwarded to the arena at build
time.

<a id="textinputfield-read_only"></a>

#### `pub fn read_only(mut self, read_only: bool) -> Self`

Mark the field read-only. Caret and selection still work;
inserts, deletes, paste, undo/redo, and cut are all no-ops.

<a id="textinputfield-max_length"></a>

#### `pub fn max_length(mut self, max_length: usize) -> Self`

Hard cap on document length in `char`s (grapheme count is
approximated — each `char` counts as one unit, matching
`String::chars().count()`). Characters typed in the current frame
and not inserted yet count too.

<a id="textinputfield-on_submit_fn"></a>

#### `pub fn on_submit_fn(mut self, f: impl Fn(&mut EventContext) + 'static) -> Self`

Closure fired on `Enter`. Unlike `on_blur_fn`, this does
not move focus — the field stays focused and the caret
stays where it was.

The bound `Signal<String>` holds every character typed before the
`Enter` when it runs, those typed in the same frame included.

<a id="textinputfield-on_access_set_value"></a>

#### `pub fn on_access_set_value( mut self, f: impl Fn(&str, &mut EventContext) -> bool + 'static, ) -> Self`

Handle an assistive technology's whole-value write, given the string it
set.

Leave it unset for a field whose bound `Signal<String>` **is** the
value: the write has already landed and there is nothing to derive.

Install one for a field whose text is a *projection* of a typed value,
as `SpinBox` and the date and time editors are. There the string is
only a display of the real value, so without this an
`Action::SetValue` resolved against the inner text node changes what is
shown, leaves the typed value stale until the next blur, and never
fires the host's change callback — an assistive technology or an
automation client sees a success and the wrong value. The composite's
own node handles `SetValue` properly; this closes the same door on the
text node beneath it.

The string is handed over rather than read back from the bound signal
because the document→signal sync is deferred to the next frame tick, so
a host reading the signal here would parse the text from *before* this
edit and revert.

<a id="textinputfield-on_text_inserted"></a>

#### `pub fn on_text_inserted(mut self, f: impl Fn(EditSource, usize) + 'static) -> Self`

Install a callback fired **where text lands** in the field, with the
`EditSource` it came through and how many characters it was.

Counts only, never content, so it is as safe on a password field as on
any other. The count is of what actually landed: after the single-line
strip, the `char_filter` and the
`max_length` truncation, so characters a filter
refused were never written and are not reported.

Fires for text arriving through:

- the keyboard (`EditSource::Keyboard`), once per batched run of
  typed characters;
- the platform's text input system: an IME composition's settled
  result, the emoji viewer and AutoFill (`EditSource::Ime`),
  dictation (`EditSource::Dictation`) and Writing Tools
  (`EditSource::WritingTools`), never for an intermediate
  composition state;
- a paste (`EditSource::Clipboard`);
- an assistive technology, through AccessKit's `SetValue` and
  `ReplaceSelectedText` (`EditSource::Accessibility`).

It does **not** fire when the application writes the bound
`Signal<String>`, nor for undo or redo: none of those is text arriving.

The field is free while the callback runs: it is called once the field
has finished with the event, frame or handle call that inserted the
text, so it may read the field through its `TextFieldHandle`
(`text` holds the new text; the bound signal
catches up at the frame) and write the bound signal, which reports
nothing. Text it inserts through the handle (a paste) is reported to it
again after it returns, never from inside it.

Replaces any prior callback on this field.

<a id="textinputfield-writing_tools"></a>

#### `pub fn writing_tools(mut self, allowed: impl Into<Prop<bool>>) -> Self`

Whether the system's Writing Tools may act on this field: on macOS,
whether they may read its text and replace it with what they produce.
Other platforms have no such feature, and there this changes nothing.

Defaults to `true`. Pass `false`, or a `Signal<bool>` the application
flips, for a field whose text must stay what the user wrote. A
`secure` field never lets them in, whatever this says.

Text Writing Tools do write arrives as `EditSource::WritingTools` in
`on_text_inserted`.

<a id="textinputfield-on_blur_fn"></a>

#### `pub fn on_blur_fn(mut self, f: impl Fn(&mut EventContext) + 'static) -> Self`

Closure fired once per focus-loss, after selection/scroll
have been reset and the `validator` has run.

Only a real focus loss fires it. A click on a control built with
`focus_on_click(false)` (a toolbar button, a menu bar title) blurs
nothing: the field commits for it (its validator runs, and a
composite such as `SpinBox` parses its text) while keeping focus,
and this closure waits for focus to leave. Nor does the field's own
context menu fire it when it takes focus: the menu holds focus only on
loan
(`EventContext::focus_lost_to_own_menu`).

<a id="textinputfield-on_commit_fn"></a>

#### `pub fn on_commit_fn(mut self, f: impl Fn(&mut EventContext) + 'static) -> Self`

Editing is finished, commit: run once per edit, after the
`validator` and before the app's
`on_blur_fn`. Use it for what must happen when the
user is done with the text, such as saving it or parsing it into a
value.

It runs at the first of two moments. While the field keeps focus, it
runs before the command of a click on a control that takes no focus
(`focus_on_click(false)`: a toolbar button, a menu bar title), so that
command sees the value (AppKit's `commitEditing`). On a real blur it
runs unless such a click already ran it and nothing was typed since.
The field's own context menu taking focus is no blur: focus comes back
when it closes, and a move from the menu to anywhere else passes
through the field first, which commits then.
`on_blur_fn` means focus left and waits for a real blur; a composite
such as `SpinBox` commits its parse through this same hook.

<a id="textinputfield-char_filter"></a>

#### `pub fn char_filter(mut self, f: impl Fn(char) -> bool + 'static) -> Self`

Per-character input-filter predicate. Applied uniformly to
keyboard input, IME commits, and clipboard paste so a filtered
field cannot receive disallowed characters through any path.
Composes with `max_length` and the built-in control/newline
strip (filter runs after the strip). Whole-string validity
(e.g. "at most one decimal point") is a commit-time concern
for the `validator`.

<a id="textinputfield-suffix"></a>

#### `pub fn suffix(mut self, text: impl Into<Prop<String>>) -> Self`

Static non-editable trailing string rendered flush-right
inside the field's bounds (Qt's `QSpinBox::suffix`). The
caret cannot enter the suffix; clicks past the text end
position the caret at the last editable character.

Accepts a static `String`/`&str` or a reactive `Signal<String>` /
`Prop<String>`; when bound, the field re-measures the suffix glyphs
and relayouts the editable text viewport each time the signal fires.
Typical use: a `SpinBox` with `special_value_text` binds an empty
string to the suffix whenever the value equals `min`, and the
configured unit string otherwise.

<a id="textinputfield-text_height"></a>

#### `pub fn text_height(mut self, height: f32) -> Self`

Override the intrinsic text-area height. The field is a
pure leaf with no theme lookup of its own; by default it
reports `DEFAULT_TEXT_HEIGHT`. A wrapping composite like
`TextInput` passes the `TEXT_FIELD_HEIGHT` recipe constant
(in `crate::styles::recipe_text_input_style`) minus
border + padding here so the visuals line up with the
rest of the form.

Wins over the line height a `text_style` would
derive: a composite that passes both asked for this height.

<a id="textinputfield-text_style"></a>

#### `pub fn text_style(mut self, style: impl Into<TextStyleProp>) -> Self`

The style the text is shaped in: its size, family and weight.

Accepts a `TextStyleRole`, resolved
against the theme's typography and re-resolved when the theme changes,
or a fixed `TextStyle`. The global text scale multiplies the size
either way, as it does for every text in the tree.

The style also sets the field's height: unless
`text_height` overrides it, the text area is one
line of `size × line_height` tall, and the shaped line is centred in it.
An 11 px style makes a short field, a 20 px one a tall field.

The family resolves through the app's font registry like any other
text: a family that is not registered falls back to the default face,
with a warning on the console. The weight is honoured when the family
has that weight (a variable face covers every weight). The style's
`letter_spacing` is not applied to the editable text, and its
`line_height` sizes the field without spacing the glyphs.

Unset, the field shapes in the text engine's default font at its
default size, exactly as before this setting existed.

<a id="textinputfield-text_alignment"></a>

#### `pub fn text_alignment(mut self, alignment: HAlignment) -> Self`

Where the text sits when it is narrower than the field.

`HAlignment::Leading` puts it at the start of the field — the left
edge in a left-to-right layout, the right edge in a right-to-left one —
`HAlignment::Center` in the middle and `HAlignment::Trailing` at
the end. Text wider than the field scrolls horizontally to follow the
caret, as an unaligned field does. The caret, a click, the selection,
the IME candidate window, the touch handles and the character extents a
screen reader is given all follow the placement.

Leading and trailing are those of the text's own direction (see
`base_direction`), not the window's: in a
right-to-left window, a Latin text aligned to its leading edge sits on
the left.

Unset, the text starts at the start edge of its own direction: the
left for a left-to-right text, the right for a right-to-left one.

<a id="textinputfield-base_direction"></a>

#### `pub fn base_direction( mut self, direction: impl Into<Prop<crate::text_base_direction::TextBaseDirection>>, ) -> Self`

The direction the text reads in, which decides where it starts, where
an empty field puts its caret and which way a screen reader is told it
runs. Accepts a `TextBaseDirection` or a
signal of one.

`Auto`, the default, follows the
text: its first strongly directional character, else the language
declared with
`content_language`
on or above the field, else the window's direction. So an Arabic text
reads right to left in a left-to-right window, and an empty field
declared Arabic opens with its caret on the right. See
`text_base_direction`.

The direction is given to the editing engine and nothing is written to
the text: undo, the clipboard and the value are unaffected.

<a id="textinputfield-text_color"></a>

#### `pub fn text_color(mut self, color: impl Into<ColorProp>) -> Self`

The colour of the text and of the caret.

Accepts a `Color`, a theme role, a
`Signal<Color>` or a `Signal<TextRole>`, resolved against the theme
every time the field paints, so a role follows the theme and a signal
repaints the field when it changes. A disabled field paints the theme's
disabled text colour whatever is set here, unless the colour is wrapped
in `ColorProp::undimmed`.

A different colour at rest and while editing is a signal of the
field's focus, which `handle` exposes before the field
is built:

```ignore
let field = TextInputField::new(text);
let focused = field.handle().focused_signal();
let field = field.text_color(focused.map(|f| {
    if *f { TextRole::Primary } else { TextRole::Secondary }
}));
```

Unset, the text is the theme's primary text colour.

<a id="textinputfield-interaction_signal"></a>

#### `pub fn interaction_signal(mut self, signal: Signal<InteractionState>) -> Self`

Bind an externally-owned `InteractionState` signal. The
field writes `Focused` on focus gain and `Idle` on loss;
other states (`Hovered`, `Pressed`, `Disabled`) are the
composite's responsibility. When unset, the field owns a
private signal that observers can still read via
`interaction`, but composites
that drive a focus ring or border color usually want to
push their own.

<a id="textinputfield-input_mask"></a>

#### `pub fn input_mask(mut self, mask: impl AsRef<str>) -> Self`

Set an input mask (Qt grammar). Constrains accepted characters
per position, auto-derives the empty-state template
(`__/__/____` for `99/99/9999`), and routes typed chars
through the mask's class filter.

Composes with `char_filter`: a char must
pass *both* the mask's per-position class AND the user's
`char_filter` to be accepted.

On parse error (only the trailing-backslash case in practice),
the mask is silently dropped — the field falls back to its
no-mask behaviour rather than panicking.

<a id="textinputfield-mask_placeholder"></a>

#### `pub fn mask_placeholder(mut self, c: char) -> Self`

Override the visible character used for unfilled editable mask
positions. Default: the `TEXT_FIELD_MASK_PLACEHOLDER_CHAR`
recipe constant (in `crate::styles::recipe_text_input_style`,
`_`).

<a id="textinputfield-validator"></a>

#### `pub fn validator(mut self, f: impl Fn(&str) -> ValidationOutcome + 'static) -> Self`

Install a validator. The closure runs on every commit (Enter,
Tab-out, focus loss) and returns a `ValidationOutcome` that
drives `validation_feedback_signal`.

**Does not run per-keystroke** — that's `char_filter`'s
job. Mixing per-keystroke text rewriting with validation
produces caret-jump bugs and is explicitly out of scope.

<a id="textinputfield-secure"></a>

#### `pub fn secure(mut self, echo_mode: EchoMode) -> Self`

Turn this into a secure (password) field with the given
`EchoMode`. Masking happens at the text-engine layer (one echo
glyph per source `char`), so the plaintext never reaches the
shaper or glyph atlas while masked, and caret / selection /
hit-test stay correct. Also defaults `allow_copy` to `false` and
declares the focused node an `ImePurpose::Password` surface: on
Windows and X11 the OS input method is off while it has focus, as in a
native password field; on Wayland and macOS the input method is told
the purpose, and a preedit is masked on screen and hidden from AT.
Pair with `revealed` for a reveal toggle.

<a id="textinputfield-input_purpose"></a>

#### `pub fn input_purpose(mut self, purpose: InputPurpose) -> Self`

Declare the field's semantic `InputPurpose` (WCAG 1.3.5), which
selects a specialised AccessKit role (`EmailInput`, `PhoneNumberInput`,
…) so screen readers announce the field's kind. Ignored while `secure`
(the password role wins). Does not change IME behaviour — winit's
`ImePurpose` has no email/number/url variants — nor drive OS autofill,
which AccessKit cannot express (see `docs/a11y/a11y_issues.md`).

<a id="textinputfield-active_descendant"></a>

#### `pub fn active_descendant(mut self, active: Signal<Option<WidgetId>>) -> Self`

Publish `active_descendant` pointing at the row a *separate* list is
currently highlighting — the ARIA combobox pattern.

Keyboard focus stays in this field while arrow keys move a highlight
through a listbox elsewhere in the tree (a command palette, a
type-ahead picker, a suggestion popup). Assistive technology follows
the focused node's active descendant, so the announcement has to be
published **here**, on the node that actually holds focus — not on the
composite ancestor that owns the list. Without it the arrow keys move a
highlight that is announced to nobody.

Bound at `AccessibilityOnly`, so moving the highlight re-walks the AT
tree without a rebuild or a repaint. Pair with `controls`.

<a id="textinputfield-controls"></a>

#### `pub fn controls(mut self, listbox: Signal<Option<WidgetId>>) -> Self`

Publish a `controls` relation to the listbox this field drives, so an
AT client can navigate from the input to the list it is filtering.
The companion of `active_descendant`.

<a id="textinputfield-echo_char"></a>

#### `pub fn echo_char(mut self, c: char) -> Self`

Override the masking glyph (default `'•'`, U+2022). Any
uniform-width character works; the engine emits exactly one per
source `char`.

<a id="textinputfield-revealed"></a>

#### `pub fn revealed(mut self, revealed: Signal<bool>) -> Self`

Bind the reveal toggle. When the signal is `true` the field
shows plaintext regardless of `EchoMode`; when `false` it
masks. Shared with the eye `IconButton::visibility_toggle`.


<a id="textinputfield-at_reveal_policy"></a>

#### `pub fn at_reveal_policy(mut self, policy: AtRevealPolicy) -> Self`

How a *revealed* secure field reports to assistive tech. Default
`AtRevealPolicy::SwapRole`.

<a id="textinputfield-allow_copy"></a>

#### `pub fn allow_copy(mut self, allow: bool) -> Self`

Permit (or forbid) copy / cut. Plain fields default `true`;
`secure` flips the default to `false`. Even when
`false`, copy is allowed while the field is revealed.

<a id="textinputfield-validation_feedback_signal"></a>

#### `pub fn validation_feedback_signal(&self) -> Signal<ValidationFeedback>`

Reactive handle on the published `ValidationFeedback` state.
Composites bind to this to render the inline feedback strip
below the field. Always present; reads `Pristine` until the
first commit (or forever if no validator is installed).

<a id="textinputfield-text"></a>

#### `pub fn text(&self) -> Signal<String>`

The `Signal<String>` this field is bound to.

<a id="textinputfield-share_handle"></a>

#### `pub fn share_handle(mut self, handle: &TextFieldHandle) -> Self`

Adopt an existing handle instead of minting one.

For a composing widget — `TextInput` wraps this field — that must hand
out a handle of its own **before** it builds the field it will delegate
to. Sharing the slot and the focus signal makes the wrapper's handle and
the field's the same handle, rather than two that agree by accident.

<a id="textinputfield-handle"></a>

#### `pub fn handle(&self) -> TextFieldHandle`

A live handle on this field, valid before and after `build`.

The counterpart of `RichTextEditor::handle`, and the reason it exists:
an application that routes Undo, Cut, Copy, Paste and Select All to
"whichever text surface holds the caret" has to be able to *drive* every
such surface, not only the rich editors. Without this, a menu built for
those commands can only grey them out over a rename field or a search
box while the field's own key handling still works — a menu that lies
about what the keyboard can do.

Like `caret_setter`, the handle reaches its state through the slot the
widget late-populates, so it may be taken while the tree is being
described and used once it is live.

<a id="textinputfield-interaction"></a>

#### `pub fn interaction(&self) -> Signal<InteractionState>`

The interaction signal this field writes on focus changes.
Call before inserting the field into the tree.

<a id="textinputfield-caret_position"></a>

#### `pub fn caret_position(&self) -> Signal<usize>`

Reactive caret position in the field's text (in `usize` char
offsets). Updates after every keyboard or pointer action that
moves the cursor. Used by composing widgets that need to know
where the caret is — e.g. `DateEdit` reads this to figure out
which date segment Up/Down should step.

<a id="textinputfield-caret_setter"></a>

#### `pub fn caret_setter(&self) -> std::rc::Rc<dyn Fn(usize)>`

Returns a callable that programmatically sets the caret
position (in char offsets) on the field. Capture this on the
builder BEFORE `ctx.add(...)` consumes the field; call it
after a programmatic text rewrite to restore the caret to the
right column instead of leaving it at the document end (the
default behaviour of `cursor.insert_text`).

The returned closure becomes a no-op until `build()` runs;
after build it walks the field's inner state and moves the
document cursor to `position`, clamped to the document
length. Used by `DateEdit` / `TimeEdit` segment-stepping to
keep the caret within its current segment after Up/Down.

<a id="textfieldhandle"></a>

## `pub struct TextFieldHandle`

**Import:** `use teksilo::widgets::TextFieldHandle;`

A live handle on a `TextInputField` — its text-editing commands, for a
caller outside the widget.

Every method is a no-op before the field is built (and after it is
destroyed), which is the honest answer rather than a panic: a menu row bound
to a field that is no longer on screen should do nothing, not crash.

```rust
pub struct TextFieldHandle { /* fields */ }
```

### Methods

<a id="textfieldhandle-detached"></a>

#### `pub fn detached() -> Self`

A handle not yet attached to any field — for a composing widget that
hands one out before building the field it will delegate to. Every
method answers "nothing" until `TextInputField::share_handle` binds it.

<a id="textfieldhandle-focused_signal"></a>

#### `pub fn focused_signal(&self) -> Signal<bool>`

`true` while this field holds the keyboard focus. Observable, so a
router can follow the caret without polling.

<a id="textfieldhandle-is_live"></a>

#### `pub fn is_live(&self) -> bool`

Is the widget built and still alive?

<a id="textfieldhandle-text"></a>

#### `pub fn text(&self) -> String`

The field's current text, the characters typed in this frame
included.

<a id="textfieldhandle-has_selection"></a>

#### `pub fn has_selection(&self) -> bool`

Is any text selected right now?

<a id="textfieldhandle-allows_copy"></a>

#### `pub fn allows_copy(&self) -> bool`

May this field's content be copied at all? A password field says no —
see `TextInputField::allow_copy`.

<a id="textfieldhandle-is_read_only"></a>

#### `pub fn is_read_only(&self) -> bool`

Is the field refusing edits? Cut and Paste are meaningless when it is.

<a id="textfieldhandle-select_all"></a>

#### `pub fn select_all(&self)`

Select the whole field.

<a id="textfieldhandle-copy"></a>

#### `pub fn copy(&self, ctx: &EventContext)`

Copy the selection to the clipboard.

<a id="textfieldhandle-cut"></a>

#### `pub fn cut(&self, ctx: &EventContext)`

Cut the selection to the clipboard.

<a id="textfieldhandle-paste"></a>

#### `pub fn paste(&self, ctx: &EventContext)`

Paste over the selection.

<a id="textfieldhandle-undo"></a>

#### `pub fn undo(&self)`

Undo this field's own last edit.

<a id="textfieldhandle-redo"></a>

#### `pub fn redo(&self)`

Redo this field's own last undone edit.

<a id="textfieldhandle-can_undo"></a>

#### `pub fn can_undo(&self) -> Signal<bool>`

Is there anything to undo? Debounced like the editor's twin.

<a id="textfieldhandle-can_redo"></a>

#### `pub fn can_redo(&self) -> Signal<bool>`

Is there anything to redo?

<a id="validationoutcome"></a>

## `pub enum ValidationOutcome`

**Import:** none — `ValidationOutcome` is public in a private module of `teksilo-widgets` and nothing re-exports it.

What a validator returns for a given commit attempt.

```rust
pub enum ValidationOutcome { /* variants */ }
```

### Variants

- **`Valid`** — Input is valid as typed. The field commits unchanged and the feedback signal flips to `ValidationFeedback::Valid`.
- **`Corrected`** `{ corrected: String, message: LocalizedString }` — Input was accepted after normalization. The field replaces its text with `corrected`, the bound `Signal<String>` observes the new value, and the feedback signal carries `message` for composites to surface as a polite announcement.  Use for clamping, completion, and reformat. Examples: `"12/50/2026"` → `Corrected { corrected: "12/31/2026", … }` for "day clamped to month length"; `"2026"` → `Corrected { corrected: "2026-01-01", … }` for "year-only completed to start of year".
- **`Invalid`** `{ message: LocalizedString }` — Input is rejected. The field reverts its text to the pre-edit value and the feedback signal carries `message` for composites to surface as an assertive error.

<a id="validationfeedback"></a>

## `pub enum ValidationFeedback`

**Import:** none — `ValidationFeedback` is public in a private module of `teksilo-widgets` and nothing re-exports it.

What composites render. Distinct from `ValidationOutcome`: the
outcome is the validator's return value (no time concept); the
feedback adds a `since` instant so the visual layer can decay an
auto-correction announcement after a window without re-running the
validator.

```rust
pub enum ValidationFeedback { /* variants */ }
```

### Variants

- **`Pristine`** — No commit has happened yet, or the user is editing again after a previous outcome (typing always clears prior feedback).
- **`Valid`** — Last commit returned `ValidationOutcome::Valid`. Composites typically render this identically to `Pristine` — the distinction matters for tests and for callers that want to signal "yes, it's confirmed valid" with a checkmark.
- **`Corrected`** `{ message: LocalizedString, since: Instant }` — Last commit returned `ValidationOutcome::Corrected`. `since` is the wall-clock instant the correction was applied; composites use it to decay the visual after `corrected_pulse_duration_ms` from the theme.
- **`Invalid`** `{ message: LocalizedString }` — Last commit returned `ValidationOutcome::Invalid`. Persists until the user edits again or an external `Pristine` reset.

### Methods

<a id="validationfeedback-is_invalid"></a>

#### `pub fn is_invalid(&self) -> bool`

Convenience: is this state currently signalling an error?

<a id="validationfeedback-is_corrected"></a>

#### `pub fn is_corrected(&self) -> bool`

Convenience: was the last commit auto-corrected?

<a id="validationfeedback-message"></a>

#### `pub fn message(&self) -> Option<String>`

Human-readable message, if any.
