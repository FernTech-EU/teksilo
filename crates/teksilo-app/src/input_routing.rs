// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The winit event loop's input arms, as functions.
//!
//! Everything here takes a [`PointerBackend`], a [`WidgetTree`] and a
//! [`WindowOps`] and nothing else — no `TeksiloAppHandler`, no
//! `WindowManager`, no winit window. That is deliberate: the routing is the
//! part of the loop with the most behaviour and the least platform, so it is
//! the part that can be driven from a test with a hand-written
//! `winit::event::WindowEvent` and a bare tree. `app.rs` keeps only the
//! taking-the-window-aside and the redraw bookkeeping.
//!
//! # What routes where
//!
//! One event in, zero or more [`InputSample`]s out, each to the tree door that
//! matches its shape:
//!
//! | winit event | sample | door |
//! | --- | --- | --- |
//! | `CursorMoved`, `MouseInput` | pointer | [`WidgetTree::dispatch_pointer_with_ops`] |
//! | `Touch` | pointer | same |
//! | `MouseWheel` | scroll | [`WidgetTree::dispatch_scroll_with_ops`] |
//! | `PinchGesture`, `RotationGesture`, `PanGesture` (the movement of a Wayland pinch), `DoubleTapGesture` | gesture | [`WidgetTree::dispatch_os_gesture`] |
//! | none: a touchpad pinch on Wayland, posted ([`teksilo_platform::touchpad_pinch`]) | gesture | same |
//! | `CursorLeft` | none — no sample exists | [`WidgetTree::pointer_left_window`] |
//!
//! A row can also produce *nothing*: the translator suppresses X11's phantom
//! cursor motion and any promoted click an OS sends for a tap that already
//! arrived as touch, and the touch kill switch empties the `Touch` row
//! entirely.
//!
//! `CursorEntered` is deliberately absent, and so is `TouchpadPressure`. The
//! enter carries no position, and a position only ever arrives with a
//! `CursorMoved` — which re-arms hover through the ordinary path, leaving an
//! arm for the enter with nothing to do. `TouchpadPressure` is macOS Force Touch, whose `stage` has
//! no counterpart in Teksilo's pointer vocabulary and no consumer anywhere in
//! the framework; translating it and dropping the result would be a stub
//! wearing an arm's clothes, so it stays unhandled until something wants it.
//!
//! # The clock
//!
//! Every call reads [`WidgetTree::input_now`], never `Instant::now()`. That is
//! what keeps the automation bridge's simulated time axis in charge of touch:
//! freeze the clock and a long press stops advancing, exactly as it does for a
//! mouse.

use teksilo_canvas::SizeProposal;
use teksilo_core::WidgetTree;
use teksilo_core::gesture::GestureEvent;
use teksilo_core::pointer::CancelReason;
use teksilo_core::window::{MenubarAction, WindowOps};
use teksilo_platform::pointer_backend::{BackendEvent, InputSample, PointerBackend};
use winit::event::WindowEvent;

/// Whether this event is one of the pointer/gesture arms
/// [`route_input_event`] owns.
///
/// Keyboard, IME and every lifecycle event answer `false`: they have arms of
/// their own in `app.rs` and no business going through a pointer backend.
pub(crate) fn is_pointer_input_event(event: &WindowEvent) -> bool {
    matches!(
        event,
        WindowEvent::CursorMoved { .. }
            | WindowEvent::CursorLeft { .. }
            | WindowEvent::MouseInput { .. }
            | WindowEvent::MouseWheel { .. }
            | WindowEvent::Touch(_)
            | WindowEvent::PinchGesture { .. }
            | WindowEvent::RotationGesture { .. }
            | WindowEvent::PanGesture { .. }
            | WindowEvent::DoubleTapGesture { .. }
    )
}

/// Whether this event is a *user input* of any kind.
///
/// The set a window blocked by a modal child must swallow. Everything outside
/// it — resize, move, scale change, theme change, focus, occlusion, redraw —
/// is the OS telling the window about itself, and a blocked window still has
/// to hear that: it still has a surface to resize, a caret to stop blinking
/// when it loses focus, and a frame to paint.
pub(crate) fn is_user_input_event(event: &WindowEvent) -> bool {
    is_pointer_input_event(event)
        || matches!(
            event,
            WindowEvent::CursorEntered { .. }
                | WindowEvent::KeyboardInput { .. }
                | WindowEvent::ModifiersChanged(_)
                | WindowEvent::Ime(_)
                | WindowEvent::TouchpadPressure { .. }
        )
}

/// Whether `event` is the user acting on the application: a mouse button, a
/// contact landing or lifting, a key the user pressed or released in this
/// window (not one winit made up as the window gained focus), a committed
/// IME text. What a handler asks for in the turn of such an event is the
/// user's request, so a window it brings forward may take the focus from
/// another application.
pub(crate) fn is_user_activation(event: &WindowEvent) -> bool {
    match event {
        WindowEvent::MouseInput { .. } => true,
        WindowEvent::Touch(touch) => matches!(
            touch.phase,
            winit::event::TouchPhase::Started | winit::event::TouchPhase::Ended
        ),
        WindowEvent::KeyboardInput { is_synthetic, .. } => !is_synthetic,
        WindowEvent::Ime(winit::event::Ime::Commit(_)) => true,
        _ => false,
    }
}

/// Whether a blocked window should raise its modal child for this event.
///
/// Only for an event that means *the user tried to interact*: a press, a
/// contact landing, a key. A mere `CursorMoved` over the blocked parent must
/// not raise anything — the parent sees one of those per motion sample, and
/// raising on each is a window-manager request and a child repaint per pixel
/// of travel.
pub(crate) fn bounces_to_modal(event: &WindowEvent) -> bool {
    match event {
        WindowEvent::MouseInput { state, .. } => *state == winit::event::ElementState::Pressed,
        WindowEvent::Touch(touch) => touch.phase == winit::event::TouchPhase::Started,
        // A synthetic press (winit makes one up for each key held as the
        // window gains focus) raises it too, as the focus itself does.
        WindowEvent::KeyboardInput { event, .. } => event.state.is_pressed(),
        _ => false,
    }
}

/// The widget event a `KeyboardInput` becomes, or `None` when it must reach
/// no widget.
///
/// Taken apart from winit's `KeyEvent`, which only winit can build, so a test
/// can drive it.
///
/// A key without a Teksilo [`Key`](teksilo_core::event::Key) becomes nothing,
/// and so does a **synthetic press**. winit makes one up for every key still
/// held when a window gains focus, on Windows and X11 (`is_synthetic`). It is
/// a report of the keyboard's state, not a key the user pressed in this
/// window: the press itself went to whatever window had focus at the time.
/// Dispatched as a `KeyDown`, it acted twice. Enter on a native modal's button
/// answered the modal on its press and closed its window, the parent took
/// focus back with Enter still down, and the made-up press activated whatever
/// the parent had focused, a list opening its row, for one. A synthetic
/// *release*, made up for every held key when a window loses focus, is still
/// delivered: it ends a press the window did see, so nothing stays pressed.
///
/// `taken` is what the platform's input method made of a press
/// ([`key_taken_by_input_method`](teksilo_platform::text_input_hook::key_taken_by_input_method),
/// asked while the press is handled). A swallowed press becomes a `KeyDown`
/// with no text: the key still counts, for shortcuts and navigation, but the
/// input method inserts on its own (the accent popup). A press the input
/// method answered with a commit of its own becomes nothing: the commit is
/// the press, as the key that ends a composition is, which winit does not
/// report either. Without this, 2-Set Korean's Space typed its space twice,
/// and a key passed on unhandled could reach an ancestor that acts on it. A
/// press the input method typed as other characters (Kotoeri's full-width
/// space for Space) becomes a `KeyDown` carrying those characters as its
/// text, in place of the key's own `text`.
///
/// A press with Control or Super held carries no text. Control without Alt and
/// Super are commands, never typing, but winit still resolves the key's
/// character for them (on macOS Ctrl+D has the text "d", the key without its
/// modifiers), and a text widget whose "command" test is ⌘ alone typed it.
/// Control with Alt is how Windows reports AltGr, whose characters are text.
///
/// The event's `key` is the key the chord names and its `text` what the press
/// typed. On macOS a press with Option (and neither Control nor Command) has
/// for its logical key the character Option composed ("å" for Option+A), so
/// the caller passes `macos_base_key`, the key without its modifiers, and the
/// event names that key (`Key::A`) while its text keeps "å": an `Alt+A`
/// shortcut then fires on macOS as it does on Windows and Linux. See
/// [`chord_key`] for when the base is taken. `None` off macOS.
pub(crate) fn key_widget_event(
    logical_key: &winit::keyboard::Key,
    text: Option<&str>,
    state: winit::event::ElementState,
    is_synthetic: bool,
    modifiers: teksilo_core::event::Modifiers,
    taken: Option<teksilo_platform::text_input_hook::TakenKey>,
    macos_base_key: Option<&winit::keyboard::Key>,
) -> Option<teksilo_core::event::WidgetEvent> {
    use teksilo_core::event::WidgetEvent;
    use teksilo_platform::text_input_hook::TakenKey;
    if is_synthetic && state.is_pressed() {
        return None;
    }
    let named = chord_key(logical_key, macos_base_key, modifiers);
    let key = teksilo_platform::event_translation::translate_key(named)?;
    Some(match state {
        winit::event::ElementState::Pressed => match taken {
            Some(TakenKey::Committed) => return None,
            Some(TakenKey::Swallowed) => WidgetEvent::KeyDown {
                key,
                modifiers,
                text: None,
            },
            Some(TakenKey::Substituted(typed)) => WidgetEvent::KeyDown {
                key,
                modifiers,
                text: Some(typed),
            },
            None => WidgetEvent::KeyDown {
                key,
                modifiers,
                text: text
                    .filter(|_| !is_command_chord(modifiers))
                    .map(str::to_string),
            },
        },
        winit::event::ElementState::Released => WidgetEvent::KeyUp { key, modifiers },
    })
}

/// The key and the text of a character a program typed as a keystroke on
/// Windows, `None` for any other press.
///
/// A text expander, an on-screen keyboard or a remote desktop types with
/// `SendInput` and `KEYEVENTF_UNICODE`: a press of `VK_PACKET`, which is no
/// key of the keyboard, so winit has no name for it and only its text says
/// what was typed. It is the press of the key that types that character: the
/// control characters a field expects as keys (Return, Tab, Backspace,
/// Escape) are those keys, as they are in a Win32 edit control, and the other
/// ones are nothing. `completed` is the character the window's own messages
/// gave ([`take_injected_character`](teksilo_platform::text_input_hook::take_injected_character)),
/// for the presses winit has no text for: an emoji, in two halves, and any
/// character while Ctrl is held.
///
/// The caller dispatches the press with no modifier, as Windows types it
/// whatever the user holds, and its release right after it, as the release
/// winit reports later names no key either.
pub(crate) fn injected_press(
    logical_key: &winit::keyboard::Key,
    text: Option<&str>,
    completed: Option<char>,
) -> Option<(winit::keyboard::Key, String)> {
    use winit::keyboard::{Key, NamedKey, NativeKey};
    const VK_PACKET: u16 = 0xE7;
    if *logical_key != Key::Unidentified(NativeKey::Windows(VK_PACKET)) {
        return None;
    }
    let typed = text.and_then(|text| text.chars().next()).or(completed)?;
    let key = match typed {
        '\r' | '\n' => return Some((Key::Named(NamedKey::Enter), "\r".to_string())),
        '\t' => Key::Named(NamedKey::Tab),
        '\u{8}' => Key::Named(NamedKey::Backspace),
        '\u{1b}' => Key::Named(NamedKey::Escape),
        ' ' => Key::Named(NamedKey::Space),
        control if control.is_control() => return None,
        _ => Key::Character(typed.to_string().into()),
    };
    Some((key, typed.to_string()))
}

/// The key a chord names, for a press macOS composed with Option.
///
/// `macos_base_key` (the key without its modifiers, passed on macOS only)
/// stands in for `logical` when all of these hold:
///
/// - Alt is held, and neither Control nor Super: with either of those, winit
///   already reports the key Option did not compose, with Shift applied;
/// - `logical` is a character, not a dead key, a named key or an unidentified
///   one;
/// - the base is a character (not a dead key), and either an ASCII letter
///   (case-free: Shift stays in the modifiers, as on Linux, where Alt+Shift+A
///   arrives as `Key::A` with Shift) or Shift is not held. With Shift and any
///   other base (a digit, punctuation, a non-ASCII letter such as Cyrillic
///   "ф"), the base would name the unshifted key ("2" for Option+Shift+2)
///   where every other path names the shifted one ("@"), so the press keeps
///   its composed key.
///
/// Read from the same `modifiers` the event carries, so the key and the
/// modifiers of one event cannot disagree.
fn chord_key<'a>(
    logical: &'a winit::keyboard::Key,
    macos_base_key: Option<&'a winit::keyboard::Key>,
    modifiers: teksilo_core::event::Modifiers,
) -> &'a winit::keyboard::Key {
    use winit::keyboard::Key as WKey;
    let Some(base) = macos_base_key else {
        return logical;
    };
    if !modifiers.alt() || modifiers.ctrl() || modifiers.super_key() {
        return logical;
    }
    if !matches!(logical, WKey::Character(_)) {
        return logical;
    }
    let WKey::Character(base_text) = base else {
        return logical;
    };
    let Some(first) = base_text.chars().next() else {
        return logical;
    };
    if first.is_ascii_alphabetic() || !modifiers.shift() {
        base
    } else {
        logical
    }
}

/// Drive a window's tree with one phase of an external (OS) drag a platform
/// backend posted for it: inbound phases to the `*_external_drag` methods, and
/// the outbound start and end of a drag this window started to
/// `confirm_os_drag` and `handle_os_drag_ended_for`, by the drag's id.
pub(crate) fn apply_external_drag_event(
    tree: &mut teksilo_core::WidgetTree,
    event: teksilo_platform::external_dnd::ExternalDragEvent,
    ops: &mut dyn teksilo_core::WindowOps,
) {
    use teksilo_platform::external_dnd::ExternalDragEvent;
    match event {
        ExternalDragEvent::Entered { data, position } => {
            tree.begin_external_drag(position, data, ops);
        }
        ExternalDragEvent::Moved { position } => tree.update_external_drag(position, ops),
        ExternalDragEvent::Left => tree.cancel_external_drag(ops),
        ExternalDragEvent::Cancelled => tree.abort_external_drag(ops),
        ExternalDragEvent::Dropped { data, position } => {
            tree.end_external_drag(position, data, ops);
        }
        ExternalDragEvent::DragStarted { drag } => tree.confirm_os_drag(drag, ops),
        ExternalDragEvent::DragEnded { outcome, drag } => {
            tree.handle_os_drag_ended_for(drag, outcome, ops);
        }
    }
}

/// An opaque identity for a physical key, for the tree to pair a key's
/// release with its press (see `WindowState::note_key_identity_from_os`).
/// `None` for a key the platform could not identify: every such key would
/// share one identity and mispair, so the tree pairs it by its logical key.
pub(crate) fn physical_key_identity(key: &winit::keyboard::PhysicalKey) -> Option<u64> {
    use std::hash::{Hash, Hasher};
    if matches!(key, winit::keyboard::PhysicalKey::Unidentified(_)) {
        return None;
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut hasher);
    Some(hasher.finish())
}

/// Whether the held modifiers make a press a command rather than typing:
/// Super, or Control without Alt (with Alt it may be AltGr).
fn is_command_chord(modifiers: teksilo_core::event::Modifiers) -> bool {
    modifiers.super_key() || (modifiers.ctrl() && !modifiers.alt())
}

/// Whether a key press ends a pending bare-Alt tap. The menu-bar tap is Alt
/// pressed and released alone (the Windows and KDE convention), so every key
/// but Alt itself ends it: the modifier keys too (Alt+Shift switches the input
/// language, Ctrl+Alt+Shift+U is an input method's Unicode picker, whose `U`
/// the window never sees), and a key Teksilo has no [`Key`](teksilo_core::event::Key)
/// for (the Japanese IME's on/off key, `VK_KANJI`). Dispatch is a separate
/// question, see [`key_widget_event`].
pub(crate) fn key_cancels_alt_tap(logical_key: &winit::keyboard::Key) -> bool {
    use winit::keyboard::{Key, NamedKey};
    logical_key != &Key::Named(NamedKey::Alt)
}

/// Whether no modifier but Alt is held, as Alt goes down.
pub(crate) fn alt_pressed_alone(held: winit::keyboard::ModifiersState) -> bool {
    !(held.control_key() || held.shift_key() || held.super_key())
}

/// Route one pointer/gesture event into `tree`.
///
/// Returns `true` when the event was one of the arms this module owns —
/// which is exactly [`is_pointer_input_event`], and is what the caller uses to
/// decide whether the ordinary `match` still has to run.
pub(crate) fn route_input_event(
    backend: &mut dyn PointerBackend,
    tree: &mut WidgetTree,
    ops: &mut dyn WindowOps,
    event: &WindowEvent,
) -> bool {
    if !is_pointer_input_event(event) {
        return false;
    }
    if matches!(event, WindowEvent::CursorLeft { .. }) {
        // The backend has no sample for a boundary crossing — winit reports no
        // position with it — so this one goes to the tree directly.
        tree.pointer_left_window(ops);
        return true;
    }
    let samples = translate(backend, tree, event);
    route_samples(tree, ops, samples);
    true
}

/// Translate one winit event into samples without routing them, on the
/// tree's clock.
///
/// [`route_input_event`] routes what this answers at once; the loop calls it
/// alone for a `CursorMoved` it holds back
/// ([`crate::input_loop::MoveBuffer`]), so the translator's suppressors run
/// on the move as it arrives, against the contacts and the time of that
/// moment, and only the dispatch waits.
pub(crate) fn translate(
    backend: &mut dyn PointerBackend,
    tree: &WidgetTree,
    event: &WindowEvent,
) -> Vec<InputSample> {
    let now = tree.input_now();
    backend.translate(&BackendEvent::Winit(event), now)
}

/// Drain the pen shim: what it buffered, translated; empty without a pen
/// source. [`route_pen_samples`] routes it.
///
/// Separate from [`route_input_event`] because a digitizer packet is not a
/// winit event: the shim collects packets on its own (on its own thread under
/// Wayland, from the window's message stream on Windows) and this is the pump
/// that asks it what it has. Polling and routing are two steps so that the
/// loop can end a text store's composition before a pen press is routed.
pub(crate) fn poll_pen(
    backend: &mut teksilo_platform::TranslationState,
    tree: &WidgetTree,
) -> Vec<InputSample> {
    if !backend.has_pen_source() {
        return Vec::new();
    }
    backend.poll_pen(tree.input_now())
}

/// Route samples [`poll_pen`] produced.
pub(crate) fn route_pen_samples(
    tree: &mut WidgetTree,
    ops: &mut dyn WindowOps,
    samples: Vec<InputSample>,
) {
    route_samples(tree, ops, samples);
}

/// Whether `samples` hold a pen (or any pointer) going down.
pub(crate) fn has_press(samples: &[InputSample]) -> bool {
    samples.iter().any(|sample| {
        matches!(sample, InputSample::Pointer(p) if p.phase == teksilo_core::pointer::PointerPhase::Down)
    })
}

/// Revoke every live pointer, at both ends.
///
/// Two ends because there are two pieces of state: the tree's pointer table,
/// press arbitration and capture, and the backend's own contact map plus the
/// process-global identity allocator behind it. Cancelling one and not the
/// other leaves either a widget holding a press nothing will ever release, or
/// an OS contact id whose identity is never returned.
///
/// `reason` reaches the widget, so it is raised **first**: the cancel funnel is
/// first-writer-wins, and the backend's own revocations arrive as
/// [`CancelReason::Platform`], which would otherwise be what a deactivated
/// window told every one of its widgets.
pub(crate) fn cancel_all_input(
    backend: &mut dyn PointerBackend,
    tree: &mut WidgetTree,
    ops: &mut dyn WindowOps,
    reason: CancelReason,
) {
    tree.cancel_all_pointers(reason, ops);
    let now = tree.input_now();
    let mut samples = backend.cancel_all(now);
    // A touchpad pinch is no pointer, so the tree has revoked nothing of it and
    // this is where its widget learns why.
    for sample in &mut samples {
        if let InputSample::Gesture(GestureEvent::PinchCancelled { reason: told }) = sample {
            *told = reason;
        }
    }
    // The tree has already revoked each press, so these run through the funnel
    // as no-ops; what they still do is end the table entries, which is the
    // difference between a contact that lifted and one that is merely
    // forgotten.
    route_samples(tree, ops, samples);
}

/// Take a touchpad pinch under way from its widget, if there is one. Whether
/// there was.
pub(crate) fn cancel_touchpad_pinch(
    backend: &mut teksilo_platform::TranslationState,
    tree: &mut WidgetTree,
    ops: &mut dyn WindowOps,
    reason: CancelReason,
) -> bool {
    let sample = backend.cancel_touchpad_pinch(reason);
    let cancelled = sample.is_some();
    route_samples(tree, ops, sample.into_iter().collect());
    cancelled
}

/// Flip the window-active state, cancelling every live pointer on the way out.
///
/// The reason is a parameter because the two ways a window goes inactive are
/// not the same thing to a widget: losing focus means the user is somewhere
/// else, being occluded means the window is behind something. The funnel is
/// first-writer-wins, so the reason has to be raised *before*
/// [`WidgetTree::set_window_active_with_ops`], which raises
/// [`CancelReason::WindowDeactivated`] on its own — otherwise an occlusion
/// would tell every widget it lost focus.
///
/// The backend's own revocation comes last, and it is not redundant: the tree
/// knows about presses and captures, the backend knows about OS contact ids
/// and the process-global identity allocator behind them. Only draining both
/// leaves a window that regains focus starting from nothing.
pub(crate) fn set_window_active(
    backend: &mut dyn PointerBackend,
    tree: &mut WidgetTree,
    ops: &mut dyn WindowOps,
    active: bool,
    reason: CancelReason,
) {
    if !active {
        cancel_all_input(backend, tree, ops, reason);
    }
    tree.set_window_active_with_ops(active, ops);
}

/// Carry out a window-level menubar dispatcher's decision: F10, Alt+letter or
/// a bare Alt tap, already matched against the bar's triggers.
///
/// - `FocusTrigger` focuses the trigger and stops, the Win32 F10 behaviour
///   (menubar mode, no menu open).
/// - `OpenMenu` focuses the trigger and asks it to **expand**, the action its
///   own `on_access_action` answers with `MenuContext::open_at`.
/// - `Intercept` does nothing: the chord was swallowed so it would not reach a
///   focused text field as a character.
///
/// For a bar collapsed to its hamburger, either action carries a `reveal`
/// closure that floats the bar as an overlay. It runs first, followed by a
/// layout pass at `proposal` so the trigger has bounds to anchor its menu
/// under.
///
/// The menu is opened by its trigger's action, never by a press at the
/// trigger's centre. The floating bar unrolls out of the hamburger from zero
/// width, so straight after the reveal every trigger is laid out under a clip
/// with nothing visible: a press there landed outside the bar, dismissed it as
/// an outside click, and missed the clipped trigger. The bar rolled back after
/// a few pixels and no menu opened. An action needs no geometry and cannot
/// toggle an already-open menu shut.
///
/// A bar behind an in-tree modal does nothing at all, and the chord stays
/// swallowed, as one matching no menu is. The bar's keys reach it wherever
/// focus is, so nothing else stops them: focusing the trigger first moved the
/// keyboard behind the box, and a collapsed bar's reveal floats it *above* the
/// box, where its menu would be in front of the modal and free to act.
pub(crate) fn apply_menubar_action(
    tree: &mut WidgetTree,
    ops: &mut dyn WindowOps,
    action: MenubarAction,
    proposal: SizeProposal,
) {
    let (trigger_id, reveal, open) = match action {
        MenubarAction::Intercept => return,
        MenubarAction::FocusTrigger { trigger_id, reveal } => (trigger_id, reveal, false),
        MenubarAction::OpenMenu { trigger_id, reveal } => (trigger_id, reveal, true),
    };
    if tree.is_behind_modal(trigger_id) {
        return;
    }
    if let Some(reveal) = reveal {
        tree.run_with_event_context(ops, |ctx| reveal(ctx));
        tree.layout_with_ops(proposal, ops);
    }
    tree.focus_ops(trigger_id, ops);
    if open {
        tree.dispatch_access_action(
            teksilo_core::accessibility::widget_id_to_node_id(trigger_id),
            teksilo_core::accesskit::Action::Expand,
            None,
            ops,
        );
    }
}

/// Send each sample to the door its shape names.
pub(crate) fn route_samples(
    tree: &mut WidgetTree,
    ops: &mut dyn WindowOps,
    samples: Vec<InputSample>,
) {
    for sample in samples {
        match sample {
            InputSample::Pointer(p) => tree.dispatch_pointer_with_ops(p, ops),
            InputSample::Scroll(s) => tree.dispatch_scroll_with_ops(s, ops),
            InputSample::Gesture(g) => {
                let at = gesture_position(&g);
                tree.dispatch_os_gesture(g, at, ops);
            }
        }
    }
}

/// Where a pre-recognized OS gesture happened, when it says.
///
/// winit reports pinch and rotation without a position, so the translator
/// stamps its own record of the **cursor** onto them; a double tap carries the
/// same. Dropping the stamp and letting `dispatch_os_gesture` fall back is not
/// equivalent: the fallback resolves through the *hover owner*, and the hover
/// owner is not always the mouse. A hovering pen takes the role from a
/// stationary cursor (a contact never can — `PointerTable::claim_hover_owner`
/// refuses one), so with the pen over one pane and the cursor over another, the
/// fallback sends a trackpad pinch to the pen's pane. The stamp is the only
/// thing that keeps an OS gesture going to where the OS says it happened.
fn gesture_position(
    gesture: &teksilo_core::gesture::GestureEvent,
) -> Option<teksilo_canvas::Point> {
    use teksilo_core::gesture::GestureEvent;
    match gesture {
        GestureEvent::PinchStarted { center } => Some(*center),
        GestureEvent::PinchChanged { center, .. } => Some(*center),
        GestureEvent::DoubleTap(tap) => Some(tap.position),
        _ => None,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use winit::keyboard::{Key, ModifiersState, NamedKey};
    /// What the app does with one hold of Alt: the keys winit reports
    /// between its press and release (each cancels unless it is Alt), and
    /// the modifiers already held when Alt went down.
    fn alt_hold_is_a_tap(held_before: ModifiersState, keys_between: &[Key]) -> bool {
        use teksilo_core::window::WindowState;
        use teksilo_core::window::state::WindowStateInit;
        let state = WindowState::new(WindowStateInit {
            id: teksilo_core::window::TeksiloWindowId::new(1),
            string_id: None,
            placement: teksilo_core::window::WindowPlacement::Floating,
            title: String::new(),
            size: (800, 600),
            position: (0, 0),
            focused: true,
            resizable: true,
            always_on_top: false,
        });
        state.set_alt_from_os(true);
        state.note_alt_key_from_os(true, super::alt_pressed_alone(held_before));
        for k in keys_between {
            if super::key_cancels_alt_tap(k) {
                state.note_non_alt_keydown_during_alt();
            }
        }
        state.set_alt_from_os(false);
        state.note_alt_key_from_os(false, true)
    }

    #[test]
    fn only_alt_pressed_alone_is_a_tap() {
        let named = |n| Key::Named(n);
        let none = ModifiersState::empty();
        assert!(alt_hold_is_a_tap(none, &[]));
        // A repeat of Alt itself changes nothing.
        assert!(alt_hold_is_a_tap(none, &[named(NamedKey::Alt)]));
        // Alt+Shift, Alt+Ctrl, Ctrl+Alt+Shift with a swallowed key.
        assert!(!alt_hold_is_a_tap(none, &[named(NamedKey::Shift)]));
        assert!(!alt_hold_is_a_tap(none, &[named(NamedKey::Control)]));
        assert!(!alt_hold_is_a_tap(
            none,
            &[named(NamedKey::Control), named(NamedKey::Shift)]
        ));
        // Shift+Alt, Ctrl+Alt: the other modifier went down first.
        assert!(!alt_hold_is_a_tap(ModifiersState::SHIFT, &[]));
        assert!(!alt_hold_is_a_tap(ModifiersState::CONTROL, &[]));
        assert!(!alt_hold_is_a_tap(ModifiersState::SUPER, &[]));
        // Alt+`, and the Japanese IME's on/off key, which Teksilo does not
        // translate.
        assert!(!alt_hold_is_a_tap(none, &[Key::Character("`".into())]));
        let kanji = named(NamedKey::KanjiMode);
        assert!(teksilo_platform::event_translation::translate_key(&kanji).is_none());
        assert!(!alt_hold_is_a_tap(none, &[kanji]));
        assert!(!alt_hold_is_a_tap(
            none,
            &[Key::Unidentified(winit::keyboard::NativeKey::Unidentified)]
        ));
    }

    use std::cell::RefCell;
    use std::rc::Rc;

    use teksilo_canvas::Size;
    use teksilo_canvas::SizeProposal;
    use teksilo_core::pointer::{CancelReason, PointerPhase, ScrollPhase};
    use teksilo_core::widget::{LayoutContext, LayoutResponse, Widget};
    use teksilo_core::widget_builder::WidgetBuilder;
    use teksilo_core::window::NoopWindowOps;
    use teksilo_platform::event_translation::TranslationState;
    use teksilo_platform::window_system::WindowSystem;
    use teksilo_tokens::PointerKind;
    use winit::event::{DeviceId, ElementState, MouseScrollDelta, Touch, TouchPhase};

    use super::*;

    /// Everything a routed sample did to the widget, in order.
    #[derive(Debug, Default)]
    pub(crate) struct Log {
        pub(crate) phases: Vec<(PointerPhase, PointerKind)>,
        pub(crate) scrolls: Vec<ScrollPhase>,
        pub(crate) gestures: usize,
        pub(crate) enters: usize,
        pub(crate) leaves: usize,
        pub(crate) cancels: Vec<CancelReason>,
    }

    pub(crate) type Shared = Rc<RefCell<Log>>;

    /// A leaf that fills whatever it is given.
    #[derive(Debug)]
    struct Leaf;

    impl Widget for Leaf {
        fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
            Size::new(
                proposal.width.unwrap_or(200.0),
                proposal.height.unwrap_or(200.0),
            )
            .into()
        }
    }

    /// A 400 × 300 tree whose single widget records what reaches it.
    pub(crate) fn tree_with_log() -> (WidgetTree, Shared) {
        tree_with_log_capturing(false)
    }

    /// The same, with the widget taking the pointer capture on every press —
    /// the state a drag leaves behind, reached through the production path
    /// (`EventContext::capture_pointer`) rather than by poking the arena.
    fn tree_with_log_capturing(capture_on_down: bool) -> (WidgetTree, Shared) {
        let log: Shared = Rc::new(RefCell::new(Log::default()));
        let mut tree = WidgetTree::new();
        tree.add(logging_leaf(&log, capture_on_down));
        tree.layout(SizeProposal::exact(400.0, 300.0));
        (tree, log)
    }

    /// A leaf that fills its parent and records every sample that reaches it.
    ///
    /// Shared with `crate::app::winit_loop_tests`, which builds its window's
    /// root out of this so what a real winit callback delivers is judged by
    /// the same recorder the headless steps are.
    pub(crate) fn logging_leaf(log: &Shared, capture_on_down: bool) -> impl Widget + 'static {
        let (a, b, c, d, e, f) = (
            log.clone(),
            log.clone(),
            log.clone(),
            log.clone(),
            log.clone(),
            log.clone(),
        );
        Leaf.on_pointer_event(move |event, ctx| {
            use teksilo_core::event::WidgetEvent;
            let kind = ctx.pointer().kind;
            let phase = match event {
                WidgetEvent::PointerDown { .. } => Some(PointerPhase::Down),
                WidgetEvent::PointerUp { .. } => Some(PointerPhase::Up),
                WidgetEvent::PointerMove { .. } => Some(PointerPhase::Move),
                _ => None,
            };
            if let Some(phase) = phase {
                a.borrow_mut().phases.push((phase, kind));
                if capture_on_down && phase == PointerPhase::Down {
                    ctx.capture_pointer();
                }
            }
            teksilo_core::event::EventResponse::Ignored
        })
        .on_scroll(move |event, _ctx| {
            if let teksilo_core::event::WidgetEvent::Scroll { phase, .. } = event {
                b.borrow_mut().scrolls.push(*phase);
            }
            teksilo_core::event::EventResponse::Ignored
        })
        .on_pinch(move |_phase, _ctx| {
            c.borrow_mut().gestures += 1;
        })
        .on_double_tap(move |_tap, _ctx| {
            f.borrow_mut().gestures += 1;
        })
        .on_hover(move |entered, _ctx| {
            let mut log = d.borrow_mut();
            if entered {
                log.enters += 1;
            } else {
                log.leaves += 1;
            }
        })
        .on_pointer_cancel(move |_info, reason, _ctx| {
            e.borrow_mut().cancels.push(reason);
        })
    }

    pub(crate) fn backend() -> TranslationState {
        let mut state = TranslationState::new();
        state.set_window_system(WindowSystem::Unknown);
        state
    }

    pub(crate) fn touch(phase: TouchPhase, id: u64, x: f64, y: f64) -> WindowEvent {
        WindowEvent::Touch(Touch {
            device_id: DeviceId::dummy(),
            phase,
            location: winit::dpi::PhysicalPosition::new(x, y),
            force: None,
            id,
        })
    }

    pub(crate) fn cursor(x: f64, y: f64) -> WindowEvent {
        WindowEvent::CursorMoved {
            device_id: DeviceId::dummy(),
            position: winit::dpi::PhysicalPosition::new(x, y),
        }
    }

    pub(crate) fn click(state: ElementState) -> WindowEvent {
        WindowEvent::MouseInput {
            device_id: DeviceId::dummy(),
            state,
            button: winit::event::MouseButton::Left,
        }
    }

    /// What the user does to the application counts as asking; what the
    /// pointer merely passes over, a contact moving, or the window system's
    /// own reports do not.
    #[test]
    fn a_press_a_release_a_contact_and_a_commit_are_the_users_activation() {
        assert!(super::is_user_activation(&click(ElementState::Pressed)));
        assert!(super::is_user_activation(&click(ElementState::Released)));
        assert!(super::is_user_activation(&touch(
            TouchPhase::Started,
            1,
            0.0,
            0.0
        )));
        assert!(super::is_user_activation(&touch(
            TouchPhase::Ended,
            1,
            0.0,
            0.0
        )));
        assert!(super::is_user_activation(&WindowEvent::Ime(
            winit::event::Ime::Commit("é".into())
        )));
        assert!(!super::is_user_activation(&cursor(1.0, 1.0)));
        assert!(!super::is_user_activation(&touch(
            TouchPhase::Moved,
            1,
            0.0,
            0.0
        )));
        assert!(!super::is_user_activation(&WindowEvent::Focused(true)));
        assert!(!super::is_user_activation(&WindowEvent::Ime(
            winit::event::Ime::Preedit("e".into(), None)
        )));
    }

    fn wheel(delta: MouseScrollDelta, phase: TouchPhase) -> WindowEvent {
        WindowEvent::MouseWheel {
            device_id: DeviceId::dummy(),
            delta,
            phase,
        }
    }

    fn feed(
        backend: &mut TranslationState,
        tree: &mut WidgetTree,
        events: &[WindowEvent],
    ) -> Vec<bool> {
        let mut ops = NoopWindowOps;
        events
            .iter()
            .map(|event| route_input_event(backend, tree, &mut ops, event))
            .collect()
    }

    // -- the arms -------------------------------------------------------

    #[test]
    fn a_contact_reaches_the_tree_as_a_touch_pointer() {
        let (mut tree, log) = tree_with_log();
        let mut backend = backend();
        feed(
            &mut backend,
            &mut tree,
            &[
                touch(TouchPhase::Started, 7, 100.0, 100.0),
                touch(TouchPhase::Moved, 7, 108.0, 104.0),
                touch(TouchPhase::Ended, 7, 108.0, 104.0),
            ],
        );
        let phases = &log.borrow().phases;
        assert_eq!(
            phases,
            &[
                (PointerPhase::Down, PointerKind::Touch),
                (PointerPhase::Move, PointerKind::Touch),
                (PointerPhase::Up, PointerKind::Touch),
            ],
            "the whole contact reaches the widget, as touch and not as a mouse"
        );
    }

    #[test]
    fn a_contact_writes_no_hover() {
        // Not a detail: a finger has no hover, and a tree that let one write
        // hover would leave a widget lit up after the finger lifted.
        let (mut tree, log) = tree_with_log();
        let mut backend = backend();
        feed(
            &mut backend,
            &mut tree,
            &[
                touch(TouchPhase::Started, 1, 100.0, 100.0),
                touch(TouchPhase::Ended, 1, 100.0, 100.0),
            ],
        );
        assert_eq!(log.borrow().enters, 0);
        assert!(tree.hovered().is_none());
    }

    #[test]
    fn a_cursor_leave_clears_hover() {
        let (mut tree, log) = tree_with_log();
        let mut backend = backend();
        feed(&mut backend, &mut tree, &[cursor(100.0, 100.0)]);
        assert_eq!(log.borrow().enters, 1, "the move armed hover");
        assert!(tree.hovered().is_some());

        let handled = feed(
            &mut backend,
            &mut tree,
            &[WindowEvent::CursorLeft {
                device_id: DeviceId::dummy(),
            }],
        );
        assert_eq!(handled, vec![true], "the leave is an arm this module owns");
        assert_eq!(log.borrow().leaves, 1, "the widget was told");
        assert!(
            tree.hovered().is_none(),
            "and hover did not survive the pointer leaving the window"
        );
    }

    #[test]
    fn a_cursor_leave_does_not_disturb_a_captured_pointer() {
        // A drag whose pointer wanders off the window keeps its target — which
        // is what makes dragging past the edge, and the OS-drag escalation
        // built on it, work at all.
        let (mut tree, _log) = tree_with_log_capturing(true);
        let mut backend = backend();
        feed(
            &mut backend,
            &mut tree,
            &[cursor(100.0, 100.0), click(ElementState::Pressed)],
        );
        let hovered = tree.hovered();
        assert!(
            tree.pointer_captured_by().is_some(),
            "the press took the capture"
        );

        feed(
            &mut backend,
            &mut tree,
            &[WindowEvent::CursorLeft {
                device_id: DeviceId::dummy(),
            }],
        );
        assert_eq!(
            tree.hovered(),
            hovered,
            "the capture outranks the boundary crossing"
        );
    }

    #[test]
    fn an_os_pinch_reaches_the_widget() {
        let (mut tree, log) = tree_with_log();
        let mut backend = backend();
        feed(
            &mut backend,
            &mut tree,
            &[
                cursor(100.0, 100.0),
                WindowEvent::PinchGesture {
                    device_id: DeviceId::dummy(),
                    delta: 0.2,
                    phase: TouchPhase::Started,
                },
                WindowEvent::PinchGesture {
                    device_id: DeviceId::dummy(),
                    delta: 0.3,
                    phase: TouchPhase::Moved,
                },
                WindowEvent::PinchGesture {
                    device_id: DeviceId::dummy(),
                    delta: 0.0,
                    phase: TouchPhase::Ended,
                },
            ],
        );
        assert_eq!(
            log.borrow().gestures,
            3,
            "started, changed and ended all reach the tree's one pinch door"
        );
    }

    #[test]
    fn a_rotation_gesture_reaches_the_widget() {
        let (mut tree, log) = tree_with_log();
        let mut backend = backend();
        feed(
            &mut backend,
            &mut tree,
            &[
                cursor(100.0, 100.0),
                WindowEvent::RotationGesture {
                    device_id: DeviceId::dummy(),
                    delta: 4.0,
                    phase: TouchPhase::Started,
                },
            ],
        );
        assert_eq!(log.borrow().gestures, 1);
    }

    /// A trackpad twist reaches the widget in **radians**, converted at the
    /// platform seam.
    ///
    /// The whole chain a real twist takes: a winit `RotationGesture` whose delta
    /// is degrees, through `event_translation`'s `rotation_gesture`, through the
    /// tree's one pinch ingress, into an `on_pinch` handler — which is where the
    /// unit becomes visible, because `GestureEvent::PinchChanged`'s `rotation` is
    /// defined as radians and consumers feed it straight into a rotation.
    ///
    /// Before the conversion existed, this arrived as `15.0` and a consumer read
    /// it as 15 radians: ~57× the twist the user made.
    #[test]
    fn a_trackpad_twist_reaches_the_widget_in_radians() {
        let seen: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(Vec::new()));
        let recorder = seen.clone();
        let mut tree = WidgetTree::new();
        tree.add(Leaf.on_pinch(move |phase, _ctx| {
            if let teksilo_core::gesture::PinchPhase::Changed { rotation, .. } = phase {
                recorder.borrow_mut().push(rotation);
            }
        }));
        tree.layout(SizeProposal::exact(400.0, 300.0));

        let mut backend = backend();
        feed(
            &mut backend,
            &mut tree,
            &[
                cursor(100.0, 100.0),
                WindowEvent::RotationGesture {
                    device_id: DeviceId::dummy(),
                    delta: 15.0,
                    phase: TouchPhase::Moved,
                },
            ],
        );

        let rotations = seen.borrow();
        assert_eq!(rotations.len(), 1, "one twist, one Changed phase");
        let rotation = rotations[0];
        assert!(
            (rotation - 15.0f32.to_radians()).abs() < 1e-5,
            "a 15-degree twist reaches the handler as 0.2618 rad, got {rotation}"
        );
        assert!(
            (rotation - 15.0).abs() > 1e-3,
            "and not as winit's 15 degrees passed through into a radian field, \
             which would be ~57× the twist; got {rotation}"
        );
    }

    #[test]
    fn a_double_tap_gesture_reaches_the_widget() {
        let (mut tree, log) = tree_with_log();
        let mut backend = backend();
        feed(
            &mut backend,
            &mut tree,
            &[
                cursor(100.0, 100.0),
                WindowEvent::DoubleTapGesture {
                    device_id: DeviceId::dummy(),
                },
            ],
        );
        assert_eq!(log.borrow().gestures, 1);
    }

    // -- the mouse, unchanged -------------------------------------------

    #[test]
    fn a_mouse_click_is_a_mouse_pointer_down_and_up() {
        let (mut tree, log) = tree_with_log();
        let mut backend = backend();
        feed(
            &mut backend,
            &mut tree,
            &[
                cursor(100.0, 100.0),
                click(ElementState::Pressed),
                click(ElementState::Released),
            ],
        );
        assert_eq!(
            log.borrow().phases,
            vec![
                (PointerPhase::Move, PointerKind::Mouse),
                (PointerPhase::Down, PointerKind::Mouse),
                (PointerPhase::Up, PointerKind::Mouse),
            ]
        );
    }

    #[test]
    fn a_wheel_notch_is_still_one_discrete_scroll() {
        // The acceptance criterion for this package: a mouse behaves exactly as
        // it did before the arms moved onto the backend surface. A real wheel
        // sends `LineDelta` with `TouchPhase::Moved`, and the phase machine
        // answers `Discrete` — which is what the old positionless
        // `WidgetEvent::Scroll` meant.
        let (mut tree, log) = tree_with_log();
        let mut backend = backend();
        feed(
            &mut backend,
            &mut tree,
            &[
                cursor(100.0, 100.0),
                wheel(MouseScrollDelta::LineDelta(0.0, -1.0), TouchPhase::Moved),
                wheel(MouseScrollDelta::LineDelta(0.0, -1.0), TouchPhase::Moved),
            ],
        );
        assert_eq!(
            log.borrow().scrolls,
            vec![ScrollPhase::Discrete, ScrollPhase::Discrete]
        );
    }

    #[test]
    fn a_precision_trackpad_scroll_arrives_phased() {
        // The one deliberate behaviour change routing brings: a trackpad that
        // reports phases used to be flattened into a run of notches by the free
        // translator, which discarded `phase` outright. It now arrives as the
        // gesture it is, which is what a phase-aware scrollable was built for.
        let (mut tree, log) = tree_with_log();
        let mut backend = backend();
        let pixels =
            |y: f64| MouseScrollDelta::PixelDelta(winit::dpi::PhysicalPosition::new(0.0, y));
        feed(
            &mut backend,
            &mut tree,
            &[
                cursor(100.0, 100.0),
                wheel(pixels(6.0), TouchPhase::Started),
                wheel(pixels(12.0), TouchPhase::Moved),
                wheel(pixels(3.0), TouchPhase::Ended),
            ],
        );
        assert_eq!(
            log.borrow().scrolls,
            vec![ScrollPhase::Began, ScrollPhase::Changed, ScrollPhase::Ended]
        );
    }

    // -- cancels ---------------------------------------------------------

    #[test]
    fn deactivating_the_window_cancels_every_live_contact_with_its_reason() {
        // What is new here is the **backend** drain — the last assertion. The
        // widget-side revocation and the `WindowDeactivated` reason it carries
        // are P09's: `WidgetTree::set_window_active_with_ops` raises that reason
        // on its own, so this path would revoke the presses even if it passed
        // the backend nothing. What it would leave behind is the translator's
        // own contact map and, under it, entries in the process-global
        // `PointerId` allocator — a window that regains focus starting from two
        // ghosts. `an_occluded_window_says_occluded_not_deactivated` is where
        // the reason *parameter* earns its place; here it is only the default
        // spelled out.
        //
        // Capturing, because a cancel revokes a *press*: a contact whose widget
        // holds nothing has nothing to take away, and the funnel says so by
        // returning before it dispatches.
        let (mut tree, log) = tree_with_log_capturing(true);
        let mut backend = backend();
        feed(
            &mut backend,
            &mut tree,
            &[
                touch(TouchPhase::Started, 1, 90.0, 90.0),
                touch(TouchPhase::Started, 2, 140.0, 90.0),
            ],
        );
        assert_eq!(tree.live_pointers().count(), 2);

        let mut ops = NoopWindowOps;
        set_window_active(
            &mut backend,
            &mut tree,
            &mut ops,
            false,
            CancelReason::WindowDeactivated,
        );

        assert_eq!(
            log.borrow().cancels,
            vec![
                CancelReason::WindowDeactivated,
                CancelReason::WindowDeactivated
            ],
            "both contacts were revoked, and each widget was told why"
        );
        assert_eq!(
            tree.live_pointers().count(),
            0,
            "the tree's pointer table is empty afterwards"
        );
        // And the backend's own contact map with it — the half of this that is
        // not already P09's. A second `cancel_all` finds nothing to revoke only
        // if the first one emptied the map.
        let mut ops = NoopWindowOps;
        let leftover = PointerBackend::cancel_all(&mut backend, tree.input_now());
        assert!(
            leftover.is_empty(),
            "the backend kept no contact after the deactivation"
        );
        let _ = &mut ops;
    }

    #[test]
    fn an_occluded_window_says_occluded_not_deactivated() {
        // The reason reaches the widget, and the two ways a window goes
        // inactive are not the same thing to it.
        let (mut tree, log) = tree_with_log_capturing(true);
        let mut backend = backend();
        feed(
            &mut backend,
            &mut tree,
            &[touch(TouchPhase::Started, 1, 90.0, 90.0)],
        );
        let mut ops = NoopWindowOps;
        set_window_active(
            &mut backend,
            &mut tree,
            &mut ops,
            false,
            CancelReason::Occluded,
        );
        assert_eq!(log.borrow().cancels, vec![CancelReason::Occluded]);
    }

    #[test]
    fn reactivating_a_window_cancels_nothing() {
        let (mut tree, log) = tree_with_log_capturing(true);
        let mut backend = backend();
        let mut ops = NoopWindowOps;
        set_window_active(
            &mut backend,
            &mut tree,
            &mut ops,
            false,
            CancelReason::WindowDeactivated,
        );
        feed(
            &mut backend,
            &mut tree,
            &[touch(TouchPhase::Started, 1, 90.0, 90.0)],
        );
        let mut ops = NoopWindowOps;
        set_window_active(
            &mut backend,
            &mut tree,
            &mut ops,
            true,
            CancelReason::WindowDeactivated,
        );
        assert!(
            log.borrow().cancels.is_empty(),
            "a window coming back does not revoke the finger that is on it"
        );
    }

    // -- classification --------------------------------------------------

    #[test]
    fn the_pointer_family_is_exactly_the_arms_this_module_owns() {
        for event in [
            cursor(1.0, 1.0),
            click(ElementState::Pressed),
            wheel(MouseScrollDelta::LineDelta(0.0, 1.0), TouchPhase::Moved),
            touch(TouchPhase::Started, 0, 1.0, 1.0),
            WindowEvent::CursorLeft {
                device_id: DeviceId::dummy(),
            },
            WindowEvent::PinchGesture {
                device_id: DeviceId::dummy(),
                delta: 0.0,
                phase: TouchPhase::Moved,
            },
            WindowEvent::RotationGesture {
                device_id: DeviceId::dummy(),
                delta: 0.0,
                phase: TouchPhase::Moved,
            },
            WindowEvent::PanGesture {
                device_id: DeviceId::dummy(),
                delta: winit::dpi::PhysicalPosition::new(0.0, 0.0),
                phase: TouchPhase::Moved,
            },
            WindowEvent::DoubleTapGesture {
                device_id: DeviceId::dummy(),
            },
        ] {
            assert!(is_pointer_input_event(&event), "{event:?} is a pointer arm");
            assert!(is_user_input_event(&event), "{event:?} is user input");
        }
    }

    #[test]
    fn lifecycle_events_are_not_input_and_a_blocked_window_still_hears_them() {
        // The modal-guard fix, stated as a table. A window blocked by a modal
        // child renders no frame, resizes no surface and never learns it lost
        // focus if these are swallowed with the input.
        for event in [
            WindowEvent::RedrawRequested,
            WindowEvent::Resized(winit::dpi::PhysicalSize::new(800, 600)),
            WindowEvent::Moved(winit::dpi::PhysicalPosition::new(10, 10)),
            WindowEvent::Focused(false),
            WindowEvent::Occluded(true),
            WindowEvent::ThemeChanged(winit::window::Theme::Dark),
            WindowEvent::CloseRequested,
        ] {
            assert!(!is_user_input_event(&event), "{event:?} is not user input");
            assert!(
                !is_pointer_input_event(&event),
                "{event:?} is not a pointer arm"
            );
        }
    }

    #[test]
    fn touchpad_pressure_is_swallowed_by_a_modal_but_routed_by_nothing() {
        // macOS Force Touch. It is user input — a blocked parent must not act
        // on it — but Teksilo's pointer vocabulary has no `stage` and no
        // consumer for a trackpad force, so there is no arm to route it to.
        let event = WindowEvent::TouchpadPressure {
            device_id: DeviceId::dummy(),
            pressure: 0.8,
            stage: 1,
        };
        assert!(is_user_input_event(&event));
        assert!(!is_pointer_input_event(&event));
    }

    #[test]
    fn only_an_attempt_to_interact_raises_the_modal() {
        assert!(bounces_to_modal(&click(ElementState::Pressed)));
        assert!(bounces_to_modal(&touch(TouchPhase::Started, 0, 1.0, 1.0)));
        // A release is the tail of an interaction that was already bounced,
        // and a move is the pointer merely crossing the blocked window: raising
        // on either is a window-manager request per motion sample.
        assert!(!bounces_to_modal(&click(ElementState::Released)));
        assert!(!bounces_to_modal(&cursor(1.0, 1.0)));
        assert!(!bounces_to_modal(&touch(TouchPhase::Moved, 0, 1.0, 1.0)));
        assert!(!bounces_to_modal(&WindowEvent::RedrawRequested));
    }

    fn enter() -> winit::keyboard::Key {
        winit::keyboard::Key::Named(winit::keyboard::NamedKey::Enter)
    }

    /// winit resolves the character of Ctrl+D to "d" on macOS, where a text
    /// widget's "command" test is the Command key: the press must not carry
    /// the character, or the widget types it.
    #[test]
    fn a_control_or_super_chord_carries_no_text() {
        use teksilo_core::event::{Key, Modifiers, WidgetEvent};
        let d = winit::keyboard::Key::Character("d".into());
        let text_of = |modifiers| match key_widget_event(
            &d,
            Some("d"),
            ElementState::Pressed,
            false,
            modifiers,
            None,
            None,
        ) {
            Some(WidgetEvent::KeyDown {
                key: Key::D, text, ..
            }) => text,
            other => panic!("{other:?}"),
        };
        assert_eq!(text_of(Modifiers::NONE).as_deref(), Some("d"));
        assert_eq!(text_of(Modifiers::SHIFT).as_deref(), Some("d"));
        assert_eq!(text_of(Modifiers::CTRL), None);
        assert_eq!(text_of(Modifiers::CTRL | Modifiers::SHIFT), None);
        assert_eq!(text_of(Modifiers::SUPER), None);
        // AltGr is reported as Control+Alt on Windows, and types.
        assert_eq!(
            text_of(Modifiers::CTRL | Modifiers::ALT).as_deref(),
            Some("d")
        );
        // Alt alone is Option on macOS: accents and symbols.
        assert_eq!(text_of(Modifiers::ALT).as_deref(), Some("d"));
    }

    /// What a program types on Windows with `SendInput` and
    /// `KEYEVENTF_UNICODE` is the press of the key that types it.
    #[test]
    fn a_character_a_program_types_is_a_key_press() {
        use winit::keyboard::{Key, NamedKey, NativeKey};
        let packet = Key::Unidentified(NativeKey::Windows(0xE7));
        let typed = |text, completed| injected_press(&packet, text, completed);
        let character = |c: &str| Some((Key::Character(c.into()), c.to_string()));
        assert_eq!(typed(Some("2"), None), character("2"));
        assert_eq!(typed(Some("\u{e9}"), None), character("\u{e9}"));
        assert_eq!(typed(None, Some('\u{1F600}')), character("\u{1F600}"));
        assert_eq!(typed(None, None), None, "the first half of an emoji");
        for (text, key, sent) in [
            ("\r", NamedKey::Enter, "\r"),
            ("\n", NamedKey::Enter, "\r"),
            ("\t", NamedKey::Tab, "\t"),
            ("\u{8}", NamedKey::Backspace, "\u{8}"),
            ("\u{1b}", NamedKey::Escape, "\u{1b}"),
            (" ", NamedKey::Space, " "),
        ] {
            assert_eq!(
                typed(Some(text), None),
                Some((Key::Named(key), sent.to_string())),
                "{text:?}"
            );
        }
        assert_eq!(typed(Some("\u{1}"), None), None);
        // A key of the keyboard, named or not, is not one.
        assert_eq!(injected_press(&enter(), Some("\r"), None), None);
        let other = Key::Unidentified(NativeKey::Windows(0xE8));
        assert_eq!(injected_press(&other, Some("x"), None), None);
    }

    /// Typed into a field, as the keyboard arm of the event loop does it.
    #[test]
    fn a_character_a_program_types_reaches_the_focused_field() {
        use teksilo_core::event::Modifiers;
        use teksilo_widgets::TextInput;
        use winit::keyboard::{Key, NativeKey};
        let text = teksilo_core::Signal::new(String::new());
        let mut tree = WidgetTree::new();
        let field = tree.add(TextInput::new(text.clone()));
        tree.layout(SizeProposal::exact(300.0, 60.0));
        tree.focus(field);
        let packet = Key::Unidentified(NativeKey::Windows(0xE7));
        for (typed, completed) in [
            (Some("2"), None),
            (Some("\u{e9}"), None),
            (None, None),
            (None, Some('\u{1F600}')),
            // While Ctrl is held, winit has no text for it.
            (None, Some('n')),
            (Some("x"), None),
            (Some("\u{8}"), None),
        ] {
            let Some((key, typed)) = injected_press(&packet, typed, completed) else {
                continue;
            };
            for state in [ElementState::Pressed, ElementState::Released] {
                let event = key_widget_event(
                    &key,
                    Some(&typed),
                    state,
                    false,
                    Modifiers::NONE,
                    None,
                    None,
                );
                tree.dispatch_event(event.expect("a key"));
            }
        }
        tree.advance_time(std::time::Duration::from_millis(50));
        tree.layout(SizeProposal::exact(300.0, 60.0));
        assert_eq!(text.get(), "2\u{e9}\u{1F600}n");
    }

    #[test]
    fn a_key_the_user_pressed_reaches_the_widgets() {
        use teksilo_core::event::{Key, Modifiers, WidgetEvent};
        let down = key_widget_event(
            &enter(),
            Some("\r"),
            ElementState::Pressed,
            false,
            Modifiers::NONE,
            None,
            None,
        );
        assert!(
            matches!(
                &down,
                Some(WidgetEvent::KeyDown { key: Key::Enter, text: Some(text), .. }) if text == "\r"
            ),
            "{down:?}"
        );
        let up = key_widget_event(
            &enter(),
            None,
            ElementState::Released,
            false,
            Modifiers::NONE,
            None,
            None,
        );
        assert!(
            matches!(
                up,
                Some(WidgetEvent::KeyUp {
                    key: Key::Enter,
                    ..
                })
            ),
            "{up:?}"
        );
    }

    /// The press winit makes up for a key held as the window gains focus is
    /// not a key the user pressed here, and reaches nothing; the release it
    /// makes up as a window loses focus ends a press that window saw, and is
    /// delivered.
    #[test]
    fn a_synthetic_press_reaches_nothing_and_a_synthetic_release_is_delivered() {
        use teksilo_core::event::{Key, Modifiers, WidgetEvent};
        let down = key_widget_event(
            &enter(),
            Some("\r"),
            ElementState::Pressed,
            true,
            Modifiers::NONE,
            None,
            None,
        );
        assert!(down.is_none(), "{down:?}");
        let up = key_widget_event(
            &enter(),
            None,
            ElementState::Released,
            true,
            Modifiers::NONE,
            None,
            None,
        );
        assert!(
            matches!(
                up,
                Some(WidgetEvent::KeyUp {
                    key: Key::Enter,
                    ..
                })
            ),
            "{up:?}"
        );
    }

    /// Enter that answered a native modal on its press does not act a second
    /// time in the window behind it.
    ///
    /// What the window behind receives, in order, once the modal's window has
    /// closed with Enter still held: winit's made-up press as it takes focus
    /// back, then the user's real release. Its focused widget activates on
    /// Enter's press, as a list opening its row does, and must not.
    #[test]
    fn enter_that_closed_a_modal_does_not_activate_the_window_behind_it() {
        use teksilo_core::event::{EventResponse, Key, Modifiers, WidgetEvent};
        let activated = Rc::new(RefCell::new(0_u32));
        let count = activated.clone();
        let mut tree = WidgetTree::new();
        let list = tree.add(Leaf.focusable(true).on_key(move |event, _ctx| {
            if let WidgetEvent::KeyDown {
                key: Key::Enter, ..
            } = event
            {
                *count.borrow_mut() += 1;
                return EventResponse::Handled;
            }
            EventResponse::Ignored
        }));
        tree.layout(SizeProposal::exact(400.0, 300.0));
        tree.focus(list);

        for (state, is_synthetic) in [
            (ElementState::Pressed, true),
            (ElementState::Released, false),
        ] {
            if let Some(event) = key_widget_event(
                &enter(),
                Some("\r"),
                state,
                is_synthetic,
                Modifiers::NONE,
                None,
                None,
            ) {
                tree.dispatch_event(event);
            }
        }
        assert_eq!(*activated.borrow(), 0, "the list did not open a row");

        // And the same widget does open one for a press the user makes here,
        // or the zero above would prove nothing.
        for state in [ElementState::Pressed, ElementState::Released] {
            if let Some(event) = key_widget_event(
                &enter(),
                Some("\r"),
                state,
                false,
                Modifiers::NONE,
                None,
                None,
            ) {
                tree.dispatch_event(event);
            }
        }
        assert_eq!(*activated.borrow(), 1);
    }

    // --- The outbound drag's platform events -----------------------------

    /// A zero-content leaf that fills what it is given.
    #[derive(Debug)]
    struct Pad;
    impl Widget for Pad {
        fn layout_response(&self, p: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
            p.resolve(0.0, 0.0).into()
        }
    }

    /// A sink whose native starts are all pending, recording their ids and
    /// the cancels it is asked for.
    #[derive(Default)]
    struct PendingOps {
        ids: Vec<teksilo_core::OsDragId>,
        cancels: usize,
    }
    impl teksilo_core::WindowOps for PendingOps {
        fn open_window(&mut self, _c: teksilo_core::WindowConfig) -> teksilo_core::TeksiloWindowId {
            panic!("not used")
        }
        fn find_window(&self, _s: &str) -> Option<teksilo_core::TeksiloWindowId> {
            None
        }
        fn window_state(
            &self,
            _id: teksilo_core::TeksiloWindowId,
        ) -> Option<teksilo_core::WindowState> {
            None
        }
        fn windows(&self) -> Vec<teksilo_core::WindowState> {
            Vec::new()
        }
        fn focus_window(&mut self, _id: teksilo_core::TeksiloWindowId) {}
        fn close_window_by_id(&mut self, _id: teksilo_core::TeksiloWindowId) {}
        fn begin_os_drag(
            &mut self,
            _data: teksilo_core::OutboundDragData,
            _image: Option<teksilo_core::DragImageData>,
            _pointer: PointerKind,
        ) -> teksilo_core::OsDragStart {
            let id = teksilo_core::OsDragId::next();
            self.ids.push(id);
            teksilo_core::OsDragStart::Pending(id)
        }
        fn cancel_os_drag(&mut self) {
            self.cancels += 1;
        }
    }

    /// The platform's start and end of an outbound drag reach the tree by the
    /// drag's id: those of another drag change nothing.
    #[test]
    fn an_outbound_drags_platform_events_reach_the_tree_by_its_id() {
        use teksilo_core::drag_payload::{DragPayload, DropOutcome, OsHandoff};
        use teksilo_core::event::{Modifiers, PointerButton, WidgetEvent};
        use teksilo_platform::external_dnd::ExternalDragEvent;

        let ended: Rc<RefCell<Vec<DropOutcome>>> = Rc::new(RefCell::new(Vec::new()));
        let revoked = Rc::new(RefCell::new(0_u32));
        let slot: Rc<std::cell::Cell<Option<teksilo_core::widget_id::WidgetId>>> =
            Rc::new(std::cell::Cell::new(None));
        let (e, r, sl) = (ended.clone(), revoked.clone(), slot.clone());
        let mut tree = WidgetTree::new();
        let source = tree.add(
            Pad.on_pointer_event(move |event, ctx| {
                if matches!(event, WidgetEvent::PointerDown { .. })
                    && let Some(id) = sl.get()
                {
                    ctx.start_drag(
                        id,
                        DragPayload::typed(1_u8)
                            .with_mime("text/plain", b"x".to_vec())
                            .with_os_handoff(OsHandoff::Eager),
                    );
                }
                teksilo_core::event::EventResponse::Ignored
            })
            .on_drag_ended(move |o, _| e.borrow_mut().push(o))
            .on_pointer_cancel(move |_, _, _| *r.borrow_mut() += 1),
        );
        slot.set(Some(source));
        tree.layout(SizeProposal::exact(200.0, 100.0));

        let mut ops = PendingOps::default();
        let at = teksilo_canvas::Point::new(50.0, 50.0);
        tree.dispatch_event_with_ops(
            WidgetEvent::pointer_down(at, PointerButton::Primary, Modifiers::NONE),
            &mut ops,
        );
        tree.dispatch_event_with_ops(
            WidgetEvent::pointer_move(teksilo_canvas::Point::new(60.0, 50.0)),
            &mut ops,
        );
        assert_eq!(ops.ids.len(), 1, "the drag asked for its native start");
        let ours = ops.ids[0];
        let other = teksilo_core::OsDragId::next();

        // Another drag's events: nothing happens.
        apply_external_drag_event(
            &mut tree,
            ExternalDragEvent::DragStarted { drag: other },
            &mut ops,
        );
        apply_external_drag_event(
            &mut tree,
            ExternalDragEvent::DragEnded {
                outcome: DropOutcome::Cancelled,
                drag: Some(other),
            },
            &mut ops,
        );
        assert_eq!(*revoked.borrow(), 0, "not handed over");
        assert!(ended.borrow().is_empty(), "not ended");
        assert_eq!(ops.cancels, 0);

        // Ours: handed over, then ended once.
        apply_external_drag_event(
            &mut tree,
            ExternalDragEvent::DragStarted { drag: ours },
            &mut ops,
        );
        assert_eq!(*revoked.borrow(), 1, "the press is revoked at the handover");
        apply_external_drag_event(
            &mut tree,
            ExternalDragEvent::DragEnded {
                outcome: DropOutcome::OsCopy,
                drag: Some(ours),
            },
            &mut ops,
        );
        assert_eq!(*ended.borrow(), vec![DropOutcome::OsCopy]);
    }

    // --- Option chords on macOS -----------------------------------------

    fn ch(c: &str) -> winit::keyboard::Key {
        winit::keyboard::Key::Character(c.into())
    }

    /// The table of [`chord_key`]: which presses take the base key.
    #[test]
    fn an_option_chord_names_the_key_without_option() {
        use teksilo_core::event::Modifiers as M;
        let dead = winit::keyboard::Key::Dead(Some('´'));
        let arrow = winit::keyboard::Key::Named(winit::keyboard::NamedKey::ArrowLeft);
        let cases: [(winit::keyboard::Key, &str, M, bool); 13] = [
            (ch("å"), "a", M::ALT, true),
            (ch("Å"), "a", M::ALT | M::SHIFT, true),
            (ch("™"), "2", M::ALT, true),
            (ch("÷"), "/", M::ALT, true),
            // Shift with a digit: the base would be the unshifted key.
            (ch("€"), "2", M::ALT | M::SHIFT, false),
            // With Control or Command winit already ignores Option.
            (ch("a"), "a", M::ALT | M::CTRL, false),
            (ch("a"), "a", M::ALT | M::SUPER, false),
            (ch("a"), "a", M::NONE, false),
            (dead.clone(), "e", M::ALT, false),
            (arrow.clone(), "a", M::ALT, false),
            // A Russian layout: the base is the layout's own letter, as on
            // Linux. Without Shift it is taken; with Shift (a non-ASCII
            // letter) the composed key stays.
            (ch("ƒ"), "ф", M::ALT, true),
            (ch("Ƒ"), "ф", M::ALT | M::SHIFT, false),
            // Greek, the same.
            (ch("å"), "α", M::ALT, true),
        ];
        // A dead base (a layout whose plain key is itself a dead key) is not a
        // character: the composed key stays.
        let dead_base = winit::keyboard::Key::Dead(Some('^'));
        assert_eq!(chord_key(&ch("î"), Some(&dead_base), M::ALT), &ch("î"));
        for (logical, base, modifiers, takes_base) in cases {
            let base = ch(base);
            let named = chord_key(&logical, Some(&base), modifiers);
            if takes_base {
                assert_eq!(named, &base, "{logical:?} with {modifiers:?}");
            } else {
                assert_eq!(named, &logical, "{logical:?} with {modifiers:?}");
            }
            // Off macOS there is no base: always the logical key.
            assert_eq!(chord_key(&logical, None, modifiers), &logical);
        }
    }

    #[test]
    fn an_option_press_names_its_key_and_keeps_its_text() {
        use teksilo_core::event::{Key, Modifiers, WidgetEvent};
        use teksilo_platform::text_input_hook::TakenKey;
        let base = ch("a");
        let down = key_widget_event(
            &ch("å"),
            Some("å"),
            ElementState::Pressed,
            false,
            Modifiers::ALT,
            None,
            Some(&base),
        );
        assert!(
            matches!(
                &down,
                Some(WidgetEvent::KeyDown {
                key: Key::A,
                modifiers: Modifiers::ALT,
                text: Some(t),
            }) if t == "å"
            ),
            "{down:?}"
        );
        let up = key_widget_event(
            &ch("å"),
            None,
            ElementState::Released,
            false,
            Modifiers::ALT,
            None,
            Some(&base),
        );
        assert!(
            matches!(
                &up,
                Some(WidgetEvent::KeyUp {
                    key: Key::A,
                    modifiers: Modifiers::ALT,
                })
            ),
            "{up:?}"
        );
        let swallowed = key_widget_event(
            &ch("å"),
            Some("å"),
            ElementState::Pressed,
            false,
            Modifiers::ALT,
            Some(TakenKey::Swallowed),
            Some(&base),
        );
        assert!(
            matches!(
                &swallowed,
                Some(WidgetEvent::KeyDown {
                    key: Key::A,
                    modifiers: Modifiers::ALT,
                    text: None,
                })
            ),
            "{swallowed:?}"
        );
        // Off macOS (no base) the press is what it always was.
        let linux = key_widget_event(
            &ch("å"),
            Some("å"),
            ElementState::Pressed,
            false,
            Modifiers::ALT,
            None,
            None,
        );
        assert!(
            matches!(
                &linux,
                Some(WidgetEvent::KeyDown {
                key: Key::Character('å'),
                modifiers: Modifiers::ALT,
                text: Some(t),
            }) if t == "å"
            ),
            "{linux:?}"
        );
    }

    /// A zero-size root that registers global `Alt` shortcuts, each with an
    /// action counting its invocations.
    #[derive(Debug)]
    struct AltShortcuts {
        strokes: Vec<teksilo_core::shortcut::KeyStroke>,
        fired: Rc<RefCell<Vec<usize>>>,
    }

    impl Widget for AltShortcuts {
        fn build(
            &mut self,
            ctx: &mut teksilo_core::BuildContext,
        ) -> Vec<teksilo_core::widget_id::WidgetId> {
            const IDS: [&str; 2] = ["test.alt_first", "test.alt_second"];
            for (i, stroke) in self.strokes.iter().enumerate() {
                ctx.register_shortcut_global(
                    teksilo_core::shortcut::Shortcut::new(IDS[i])
                        .primary(*stroke)
                        .build(),
                );
                let fired = self.fired.clone();
                ctx.register_action_global(teksilo_core::Action::new(IDS[i]).on_invoke(
                    move |_, _| {
                        fired.borrow_mut().push(i);
                    },
                ));
            }
            Vec::new()
        }

        fn layout_response(&self, _p: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
            Size::ZERO.into()
        }
    }

    /// One Option press and its release, as the event loop builds them on
    /// macOS (logical key and text composed, `base` the key without
    /// modifiers).
    fn option_press(
        tree: &mut WidgetTree,
        composed: &str,
        base: &str,
        modifiers: teksilo_core::event::Modifiers,
    ) {
        let base = ch(base);
        for (state, text) in [
            (ElementState::Pressed, Some(composed)),
            (ElementState::Released, None),
        ] {
            if let Some(event) = key_widget_event(
                &ch(composed),
                text,
                state,
                false,
                modifiers,
                None,
                Some(&base),
            ) {
                tree.dispatch_event(event);
            }
        }
        settle_frames(tree);
    }

    /// The reported case: an `Alt+A` shortcut fires on Option+A with a text
    /// field focused, and the field types nothing; without the shortcut the
    /// field types the composed character.
    #[test]
    fn an_alt_letter_shortcut_fires_on_option_and_types_nothing() {
        use teksilo_core::event::{Key, Modifiers};
        use teksilo_core::shortcut::KeyStroke;
        let fired = Rc::new(RefCell::new(Vec::new()));
        let (mut tree, value) = focused_field("x");
        tree.add(AltShortcuts {
            strokes: vec![
                KeyStroke::alt(Key::A),
                KeyStroke::new(Key::A, Modifiers::ALT | Modifiers::SHIFT),
            ],
            fired: fired.clone(),
        });
        settle_frames(&mut tree);

        option_press(&mut tree, "å", "a", Modifiers::ALT);
        assert_eq!(*fired.borrow(), vec![0], "Alt+A fired once");
        assert_eq!(value.get(), "x", "and typed nothing");

        option_press(&mut tree, "Å", "a", Modifiers::ALT | Modifiers::SHIFT);
        assert_eq!(*fired.borrow(), vec![0, 1], "Alt+Shift+A fired");
        assert_eq!(value.get(), "x");

        // No shortcut on Option+O: the field types what Option composed.
        option_press(&mut tree, "ø", "o", Modifiers::ALT);
        assert_eq!(value.get(), "xø");
        assert_eq!(fired.borrow().len(), 2);
    }

    /// A focused text field holding `text`, its caret at the end, laid out
    /// and settled as a window's first frames would.
    fn focused_field(text: &str) -> (WidgetTree, teksilo_core::signal::Signal<String>) {
        let value = teksilo_core::signal::Signal::new(text.to_string());
        let mut tree = WidgetTree::new().with_theme(teksilo_core::presets::intui::light());
        let field = tree.add(teksilo_widgets::TextInputField::new(value.clone()));
        tree.layout(SizeProposal::exact(400.0, 100.0));
        let _ = tree.render();
        let field = tree.first_focusable_descendant(field).unwrap_or(field);
        tree.focus(field);
        settle_frames(&mut tree);
        tree.dispatch_event(teksilo_core::event::WidgetEvent::KeyDown {
            key: teksilo_core::event::Key::End,
            modifiers: teksilo_core::event::Modifiers::NONE,
            text: None,
        });
        settle_frames(&mut tree);
        (tree, value)
    }

    fn settle_frames(tree: &mut WidgetTree) {
        for _ in 0..2 {
            tree.request_frame();
            tree.tick_animations(std::time::Duration::from_millis(16));
            tree.layout(SizeProposal::exact(400.0, 100.0));
        }
        let _ = tree.render();
    }

    fn space() -> winit::keyboard::Key {
        winit::keyboard::Key::Named(winit::keyboard::NamedKey::Space)
    }

    /// One Space with 2-Set Korean and nothing composed, as the window gets
    /// it on macOS 27 (measured in round 5: `setMarkedText " "`,
    /// `insertText " "`, `setMarkedText ""` inside the key press, then
    /// winit's `KeyboardInput` with its " "), with `taken` as the platform
    /// answers for the press, through the same translation the event loop
    /// uses.
    fn korean_space(
        tree: &mut WidgetTree,
        taken: Option<teksilo_platform::text_input_hook::TakenKey>,
    ) {
        use teksilo_core::event::Modifiers;
        use winit::event::Ime;
        let ime = [
            Ime::Preedit(" ".to_string(), Some((1, 1))),
            // winit's commit: an empty preedit, then the text.
            Ime::Preedit(String::new(), None),
            Ime::Commit(" ".to_string()),
            // The input method's empty marked text.
            Ime::Preedit(String::new(), None),
        ];
        for ime in ime {
            if let Some(event) = teksilo_platform::event_translation::translate_ime(ime) {
                tree.dispatch_event(event);
            }
        }
        for (state, text) in [
            (ElementState::Pressed, Some(" ")),
            (ElementState::Released, None),
        ] {
            if let Some(event) = key_widget_event(
                &space(),
                text,
                state,
                false,
                Modifiers::NONE,
                taken.clone(),
                None,
            ) {
                tree.dispatch_event(event);
            }
        }
        settle_frames(tree);
    }

    /// One press of `key`, whose event carries `text`, for which the input
    /// method inserted its own string with nothing marked: winit sends no
    /// IME event for that (it commits only with marked text), only its
    /// `KeyboardInput` with the key's own `text`. `taken` is the platform's
    /// answer for the press.
    fn typed_by_input_method(
        tree: &mut WidgetTree,
        key: &winit::keyboard::Key,
        text: &str,
        taken: Option<teksilo_platform::text_input_hook::TakenKey>,
    ) {
        use teksilo_core::event::Modifiers;
        for (state, text, taken) in [
            (ElementState::Pressed, Some(text), taken),
            (ElementState::Released, None, None),
        ] {
            if let Some(event) =
                key_widget_event(key, text, state, false, Modifiers::NONE, taken, None)
            {
                tree.dispatch_event(event);
            }
        }
        settle_frames(tree);
    }

    /// Kotoeri (Hiragana) answers Space with nothing composed with a
    /// full-width space, Pinyin answers ";" with "；" (round 6, macOS 27: one
    /// `insertText:` with nothing marked). The field types the input
    /// method's character, as TextEdit does.
    #[test]
    fn a_character_the_input_method_substitutes_for_a_key_is_the_one_typed() {
        use teksilo_platform::text_input_hook::TakenKey;
        let semicolon = winit::keyboard::Key::Character(";".into());
        let (mut tree, value) = focused_field("x");
        typed_by_input_method(
            &mut tree,
            &space(),
            " ",
            Some(TakenKey::Substituted("\u{3000}".to_string())),
        );
        assert_eq!(value.get(), "x\u{3000}");
        typed_by_input_method(
            &mut tree,
            &semicolon,
            ";",
            Some(TakenKey::Substituted("；".to_string())),
        );
        assert_eq!(value.get(), "x\u{3000}；");
        // The key's own character, which the platform does not report as
        // substituted: typed as winit reports it, as before.
        typed_by_input_method(&mut tree, &semicolon, ";", None);
        assert_eq!(value.get(), "x\u{3000}；;");

        // The same presses reported as winit reports them, as before: the
        // key's own characters. Without this the assertions above would
        // prove nothing.
        let (mut tree, value) = focused_field("x");
        typed_by_input_method(&mut tree, &space(), " ", None);
        typed_by_input_method(&mut tree, &semicolon, ";", None);
        assert_eq!(value.get(), "x ;", "the round-6 half-width characters");
    }

    /// 2-Set Korean answers Space with nothing composed by committing a
    /// space of its own, inside the key press. That press reaches no widget:
    /// one space, as TextEdit types.
    #[test]
    fn korean_space_with_nothing_composed_types_one_space() {
        use teksilo_platform::text_input_hook::TakenKey;
        let (mut tree, value) = focused_field("한");
        korean_space(&mut tree, Some(TakenKey::Committed));
        assert_eq!(value.get(), "한 ");
        korean_space(&mut tree, Some(TakenKey::Committed));
        assert_eq!(value.get(), "한  ", "one more space per press");

        // The same events with the press reported as winit reports it, as
        // before: the key's " " is typed beside the commit. Without this the
        // assertions above would prove nothing.
        let (mut tree, value) = focused_field("한");
        korean_space(&mut tree, None);
        assert_eq!(value.get(), "한  ", "the round-5 double space");
    }

    /// A key the input method swallowed (the accent popup's repeat) is still a
    /// key, without its text; one it committed for is not a key at all.
    #[test]
    fn a_taken_press_keeps_its_key_or_reaches_nothing() {
        use teksilo_core::event::{Key, Modifiers, WidgetEvent};
        use teksilo_platform::text_input_hook::TakenKey;
        let letter = winit::keyboard::Key::Character("e".into());
        let swallowed = key_widget_event(
            &letter,
            Some("e"),
            ElementState::Pressed,
            false,
            Modifiers::NONE,
            Some(TakenKey::Swallowed),
            None,
        );
        assert!(
            matches!(
                swallowed,
                Some(WidgetEvent::KeyDown {
                    key: Key::E,
                    text: None,
                    ..
                })
            ),
            "{swallowed:?}"
        );
        let committed = key_widget_event(
            &space(),
            Some(" "),
            ElementState::Pressed,
            false,
            Modifiers::NONE,
            Some(TakenKey::Committed),
            None,
        );
        assert!(committed.is_none(), "{committed:?}");
        // Its release is the end of a press like any other: winit reports
        // it, and so does this.
        let release = key_widget_event(
            &space(),
            None,
            ElementState::Released,
            false,
            Modifiers::NONE,
            Some(TakenKey::Committed),
            None,
        );
        assert!(
            matches!(
                release,
                Some(WidgetEvent::KeyUp {
                    key: Key::Space,
                    ..
                })
            ),
            "{release:?}"
        );
    }

    /// A window-sized tree holding `menu_bar`, with the window state a bar
    /// needs to install its Alt+letter dispatcher. Returns the tree, the bar
    /// and the layout proposal the event loop would use for this window.
    fn tree_with(
        menu_bar: teksilo_widgets::MenuBar,
    ) -> (WidgetTree, teksilo_core::widget_id::WidgetId, SizeProposal) {
        use teksilo_core::window::state::WindowStateInit;
        use teksilo_core::window::{TeksiloWindowId, WindowPlacement, WindowState};

        let mut tree = WidgetTree::new()
            .with_theme(teksilo_core::presets::intui::light())
            .with_text_backend(Rc::new(
                RefCell::new(teksilo_canvas::MockTextBackend::new()),
            ));
        tree.set_window_state(WindowState::new(WindowStateInit {
            id: TeksiloWindowId::new(1),
            string_id: Some("test".to_string()),
            placement: WindowPlacement::Floating,
            title: "Test".to_string(),
            size: (800, 600),
            position: (0, 0),
            focused: true,
            resizable: true,
            always_on_top: false,
        }));
        let menu_bar = tree.add(menu_bar);
        let proposal = SizeProposal::exact(800.0, 600.0);
        tree.layout(proposal);
        tree.layout(proposal);
        (tree, menu_bar, proposal)
    }

    /// [`tree_with`] a menu bar holding `&File` and `&Edit`, each with one
    /// item, laid out in full or collapsed to its hamburger.
    pub(crate) fn tree_with_menu_bar(
        collapsed: bool,
    ) -> (WidgetTree, teksilo_core::widget_id::WidgetId, SizeProposal) {
        use teksilo_i18n::lit;
        use teksilo_widgets::{CollapsePolicy, MenuBar, MenuItem, MenuList};

        let menu_bar = MenuBar::new()
            .menu(lit!("&File"), || {
                Box::new(MenuList::new().item(MenuItem::new(lit!("New"))))
            })
            .menu(lit!("&Edit"), || {
                Box::new(MenuList::new().item(MenuItem::new(lit!("Cut"))))
            });
        tree_with(if collapsed {
            menu_bar.collapse_policy(CollapsePolicy::Always)
        } else {
            menu_bar
        })
    }

    /// What the window's menubar dispatcher answers to `key` with
    /// `modifiers`.
    pub(crate) fn menubar_answer(
        tree: &WidgetTree,
        key: teksilo_core::event::Key,
        modifiers: teksilo_core::event::Modifiers,
    ) -> MenubarAction {
        let dispatcher = tree
            .window_state()
            .and_then(|state| state.menubar_dispatcher())
            .expect("the menu bar installed its dispatcher");
        dispatcher
            .try_handle(&teksilo_core::window::MenubarKeyEvent { key, modifiers })
            .expect("the key is the menu bar's")
    }

    /// What the window's menubar dispatcher answers to Alt+`letter`.
    ///
    /// Not on macOS, where the dispatcher has no Alt+letter branch: there an
    /// Option+letter press is also typing (it composes a character), and the
    /// branch intercepts on a miss, which would swallow that typing.
    #[cfg(not(target_os = "macos"))]
    pub(crate) fn alt_letter(tree: &WidgetTree, letter: char) -> MenubarAction {
        use teksilo_core::event::{Key, Modifiers};
        menubar_answer(tree, Key::Character(letter), Modifiers::ALT)
    }

    #[cfg(not(target_os = "macos"))]
    pub(crate) fn opened_trigger(action: &MenubarAction) -> teksilo_core::widget_id::WidgetId {
        match action {
            MenubarAction::OpenMenu { trigger_id, .. } => *trigger_id,
            other => panic!("an Alt+letter naming a menu opens it, got {other:?}"),
        }
    }

    /// Whether focus is in an open menu, which is where opening one puts it,
    /// and that menu holds the item labelled `item`.
    ///
    /// Focus is the proof, not the trigger's `expanded` state: that state is
    /// the bar's own account of what is open, and the account is what went
    /// wrong once already (a menu closed by choosing an item in a submenu was
    /// still reported open).
    #[cfg(not(target_os = "macos"))]
    fn focus_is_in_menu_holding(tree: &WidgetTree, item: &str) -> bool {
        let Some(menu) = tree.focused() else {
            return false;
        };
        tree.accessibility_node(menu).role() == teksilo_core::accesskit::Role::Menu
            && tree
                .find_by_label(item)
                .is_some_and(|item| tree.is_descendant_of(item, menu))
    }

    /// Alt+E on a bar collapsed to its hamburger opens Edit, and the bar it
    /// unrolled for that stays up.
    ///
    /// The bar unrolls from zero width, so a menu opened by pressing on its
    /// trigger was opened by a press outside the bar: the press dismissed
    /// the bar, which rolled back after a few pixels, and the trigger under
    /// the clip never saw it.
    #[test]
    #[cfg(not(target_os = "macos"))]
    fn alt_letter_opens_its_menu_from_a_collapsed_menu_bar() {
        let (mut tree, menu_bar, proposal) = tree_with_menu_bar(true);
        let bar = tree.children(menu_bar)[0];
        assert!(
            !tree.is_active(bar),
            "precondition: only the hamburger shows"
        );

        let action = alt_letter(&tree, 'e');
        let edit = opened_trigger(&action);
        apply_menubar_action(&mut tree, &mut NoopWindowOps, action, proposal);
        tree.layout(proposal);

        assert!(tree.is_active(bar), "the bar is revealed");
        assert!(focus_is_in_menu_holding(&tree, "Cut"), "Alt+E opened Edit");
        assert!(tree.accessibility_node(edit).is_expanded());

        // Once the bar has finished unrolling, nothing has taken it down.
        tree.advance_time(std::time::Duration::from_secs(1));
        tree.layout(proposal);
        assert!(tree.is_active(bar), "the bar is still up");
        assert!(tree.bounds(bar).width > 0.0, "the bar unrolled");
        assert!(focus_is_in_menu_holding(&tree, "Cut"), "Edit is still open");
    }

    /// The same chord on a bar laid out in full, which never needed a reveal.
    #[test]
    #[cfg(not(target_os = "macos"))]
    fn alt_letter_opens_its_menu_from_an_inline_menu_bar() {
        let (mut tree, _menu_bar, proposal) = tree_with_menu_bar(false);
        let action = alt_letter(&tree, 'e');
        apply_menubar_action(&mut tree, &mut NoopWindowOps, action, proposal);
        tree.layout(proposal);

        assert!(focus_is_in_menu_holding(&tree, "Cut"), "Alt+E opened Edit");
    }

    /// Alt+F opens File again after an item chosen in its submenu closed it.
    ///
    /// Choosing File ▸ Open Recent ▸ document-1.txt closed every menu but left
    /// the bar's `open_index` on File. A menu opened by a press on its trigger
    /// toggled on that state, so the next Alt+F "closed" a File menu that was
    /// not open, and only a second one opened it (reader finding chrome-v02).
    /// Both halves are fixed: Alt+letter expands rather than toggles, and the
    /// state follows the menu's overlay (`menu_bar` tests pin that half).
    #[test]
    #[cfg(not(target_os = "macos"))]
    fn alt_letter_opens_its_menu_after_a_submenu_choice() {
        use teksilo_core::accessibility::widget_id_to_node_id;
        use teksilo_core::accesskit::Action;
        use teksilo_i18n::lit;
        use teksilo_widgets::{MenuBar, MenuItem, MenuList};

        let chosen = Rc::new(RefCell::new(0_u32));
        let count = chosen.clone();
        let (mut tree, _menu_bar, proposal) =
            tree_with(MenuBar::new().menu(lit!("&File"), move || {
                let count = count.clone();
                Box::new(
                    MenuList::new()
                        .item(MenuItem::new(lit!("Open")).on_activate_fn(|_| {}))
                        .item(MenuItem::submenu(lit!("Open Recent"), move || {
                            let count = count.clone();
                            Box::new(
                                MenuList::new().item(
                                    MenuItem::new(lit!("document-1.txt"))
                                        .on_activate_fn(move |_| *count.borrow_mut() += 1),
                                ),
                            )
                        })),
                )
            }));
        let settle = |tree: &mut WidgetTree| {
            tree.layout(proposal);
            tree.advance_time(std::time::Duration::from_secs(1));
            tree.layout(proposal);
        };
        let click = |tree: &mut WidgetTree, label: &str| {
            let item = tree.find_by_label(label).expect("the item is showing");
            assert!(tree.dispatch_access_action(
                widget_id_to_node_id(item),
                Action::Click,
                None,
                &mut NoopWindowOps,
            ));
        };

        let action = alt_letter(&tree, 'f');
        apply_menubar_action(&mut tree, &mut NoopWindowOps, action, proposal);
        settle(&mut tree);
        click(&mut tree, "Open Recent");
        settle(&mut tree);
        click(&mut tree, "document-1.txt");
        settle(&mut tree);
        assert_eq!(*chosen.borrow(), 1, "precondition: the submenu item ran");
        assert!(
            tree.active_overlays().is_empty(),
            "precondition: every menu closed"
        );

        let action = alt_letter(&tree, 'f');
        apply_menubar_action(&mut tree, &mut NoopWindowOps, action, proposal);
        settle(&mut tree);
        assert!(
            focus_is_in_menu_holding(&tree, "Open"),
            "the first Alt+F opens File"
        );
    }
}
