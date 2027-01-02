// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Driving [`TeksiloAppHandler`]'s own winit callbacks, from a real event loop.
//!
//! Every other test in this crate stops at the seam: [`crate::input_loop`]'s
//! bodies are free functions over a recorder, and what they do is pinned there.
//! What none of them can see is the *call* — `window_event` deciding to route a
//! `Touch` at all, `create_window` deciding to supply the safe area at all —
//! because both sit under a `&ActiveEventLoop`, and winit offers no way to
//! construct one outside a running loop.
//!
//! So this runs one. On Linux winit will build an event loop off the main
//! thread ([`EventLoopBuilderExtX11::with_any_thread`]), and
//! [`EventLoopExtRunOnDemand::run_app_on_demand`] pumps it until the handler
//! asks to exit — which means that inside a callback there *is* an
//! `&ActiveEventLoop`, and the real handler can be handed a hand-built
//! `WindowEvent` exactly as winit would hand it one. [`Script`] is the wrapper
//! that does the handing: it forwards every callback to the real handler and,
//! on the first `about_to_wait` (by which time `resumed` has created the
//! window), runs the assertions and exits. One claim, (am), needs the loop to
//! turn between its steps, to see what wakes it: it runs first, as a prelude
//! called on each `about_to_wait` until it is done.
//!
//! # Why it is `#[ignore]`d
//!
//! It needs a display server and a wgpu adapter, and `cargo test` in this
//! workspace is otherwise fully headless. CI runs it under Xvfb with openbox,
//! in the same job and from the same X server as `teksilo-platform`'s X11
//! protocol tests — see the `test-x11` job in `.github/workflows/ci.yml`.
//!
//! # What it decides, and what it cannot
//!
//! Forty-eight claims, and they do not all carry the same weight. Verified by
//! mutation — each of these reverts a production line and reddens this test:
//!
//! - **(a)** the pointer arm in `handle_window_event_inner` is reached at all;
//! - **(a2)** the window system reached the translator, so X11's phantom
//!   cursor motion during a contact is suppressed;
//! - **(a3)** a burst of `CursorMoved` reaches the widget as one move, held
//!   until `about_to_wait`, also with the `AxisMotion` X11 sends after each
//!   move, and a press releases the held move ahead of it;
//! - **(e)/(f)** the theme's `touch_enabled` reaches both an open window's
//!   translator (`WindowManager::set_theme`) and a window created afterwards
//!   (`input_loop::wire_translator`);
//! - **(as)** the builder's text contrast reaches a window's renderer as it
//!   is created (`WindowManager::create_window`), and a change to the signal
//!   reaches it at the end of the turn (`WindowManager::sync_text_contrast`);
//! - **(at)** with a settings bundle and no builder value, `GLYPH_RENDERING_KEY`
//!   decides the glyph rendering live, and `EffectiveGlyphRendering` reports it;
//! - **(au)** a lost GPU is let go of by every window before one opens another,
//!   and each window draws again, text, live picture and contrast included;
//! - **(b)** the modal-blocked guard both swallows input and still delivers
//!   `Resized`, and a click on the blocked window, or its taking the focus,
//!   brings back a minimised modal child, and a raise it is owed is paid
//!   while the application is active and dropped once it is not; the modal
//!   child is minimised and
//!   restored with the window it blocks (X11 leaves that to the window
//!   manager); the key modal child shows its owner's native menu;
//! - **(d)** a *wrong* soft-keyboard row is caught;
//! - **(g)** a window awaiting a redraw it requested does not make
//!   `update_control_flow` sleep until a deadline already due, so it cannot
//!   hold the loop awake;
//! - **(h)** a hidden window renders the one frame it owes on its way to
//!   hidden and then nothing; a due timer, through the loop's own
//!   `ResumeTimeReached` and `about_to_wait`, runs a non-visual tick that
//!   lays out; ticks run no more often than the hidden interval whatever asks
//!   for them, and a held one is not lost; and a window reported visible is
//!   shown and asks for a redraw even if it was also read as minimised;
//! - **(i)** a window whose redraw is withheld is ticked too, a tick ends in
//!   `post_event`, the cross-window paint pass does not re-arm a window that
//!   draws nothing, and its wake target is told it draws nothing on the next
//!   turn and told again once its redraw arrives;
//! - **(j)** a posted state wake asks a hidden window for a tick and never
//!   reaches the app's event handler;
//! - **(k)** no posted window wake reaches `on_app_event`, and a draw wake to a
//!   window that draws nothing is owed for later rather than ticked;
//! - **(l)** the window's waker is installed before its root is built;
//! - **(m)** on X11 a draw wake posts nothing and a burst of state wakes posts
//!   once;
//! - **(n)** `exiting` leaves every window's waker a no-op while the event
//!   loop still exists (checked on every run, in [`Script`]'s `exiting`), and
//!   a waker kept past the end of the loop wakes harmlessly (taking out all
//!   three disconnects reproduces winit's X11 panic);
//! - **(o)** a state wake to a window that draws runs a non-visual tick and
//!   asks winit for no redraw;
//! - **(p)** a screenshot through `capture_offscreen` shows a live picture's
//!   latest commit, counts as a capture rather than a frame drawn or
//!   displayed, and leaves the texture the next frame draws;
//! - **(q)** a window that moves reads its display's refresh rate again;
//! - **(r)** a window closing while its picture's producer commits at full
//!   speed detaches the attachment, so the commits wake nobody, and the loop
//!   polls the textures it held free without drawing a frame, waking within
//!   the poll interval while they wait; and it wakes to drop a texture kept
//!   for a view's next picture two seconds after the last one;
//! - **(av)** an answer of the GPU, which the loop gives outside any window
//!   event, brings the redraw of the window that shows the signal it wrote, and
//!   while it is on its way the loop wakes to look for it;
//! - **(aw)** what the application asked of the GPU is there, and again after the
//!   GPU was lost;
//! - **(ax)** an `.endless_drag()` holds the pointer: the widget hears the
//!   whole distance the mouse goes, further than the window, and the pointer is
//!   back where the button went down after the release, a loss of focus and the
//!   window's closing;
//! - **(ay)** a touchpad pinch a compositor's event stream posts reaches the
//!   window it names, and a close of that window in the middle of it tells the
//!   widget once, before the window goes;
//! - **(s)** a producer committing through the end of the loop does not panic;
//! - **(t)** with the `automation` feature, the bridge's `live_image_stats`
//!   carries the window's textures and wakes, and its screenshot records the
//!   commit it drew;
//! - **(u)** while nothing on screen can be seen (the session watch's state,
//!   applied as the loop applies it), every window is hidden and a window
//!   opened meanwhile is born hidden; the loop rereads the session no sooner
//!   than its interval, a reading that finds it present shows every window
//!   with the redraw a reveal owes, and the watch's event never reaches
//!   `on_app_event`;
//! - **(v)** the window opened or focused last is the most recent one, the
//!   role passes back to the window used before it when it closes, and a
//!   window reporting the focus takes the claim every window is born with
//!   from the others;
//! - **(w)** a window created with `skip_taskbar(true)` carries
//!   `_NET_WM_STATE_SKIP_TASKBAR`, and one created without it does not;
//! - **(af)** of two windows opened with one id, `find_window` names the
//!   newer, the other once the newer closes, and still the newer when the
//!   older closes first;
//! - **(ag)** a dialog is transient for its parent on X11, also when opened
//!   from the parent's own handler, with the parent out of the map, and is a
//!   dialog (`_NET_WM_WINDOW_TYPE_DIALOG`) and modal (`_NET_WM_STATE_MODAL`)
//!   to the window manager;
//! - **(am)** on X11 a dialog, and a dialog of that dialog, follow their
//!   owner's minimise and restore done through the window manager, woken by
//!   the window-state watch alone, and a dialog counts as minimised only
//!   once the window manager says it is (the prelude:
//!   [`owners_followed_through_the_window_manager`]);
//! - **(al)** a close request on a window its dialog blocks closes nothing
//!   and raises the dialog, refused as it is asked and, when the dialog's own
//!   close was queued then vetoed, as it comes up; a forced close of it
//!   closes the dialog first, and a window the OS
//!   destroyed (`Destroyed`) leaves the manager and unblocks its owner;
//! - **(x)** with no window open, the loop goes on under
//!   `QuitPolicy::Explicit`;
//! - **(z)** a mount action in the application tree runs with the window
//!   operations and opens a window;
//! - **(ab)** with no window open, `on_external_with_ctx` runs in the
//!   application tree and can open a window, and runs in that window once it
//!   is open;
//! - **(ac)** a modal request from the application tree gets a window of its
//!   own with none open, closed by its dismissal, is presented in the window
//!   open otherwise (the one used last of those not minimised, else the one
//!   used last), restored and raised with the request's activation token
//!   when the user asked, asking for attention otherwise, and left alone
//!   when focused, but not in one about to close, and is refused when it
//!   presents an existing widget; one a rebuild in an `about_to_wait` tick
//!   asks for is presented by `about_to_wait`;
//! - **(an)** a new modal window is raised only for the user's input or over
//!   a focused owner; the application tree's dialog in a native window of its
//!   own (forced on X11 through `native_modal_override`) opens unraised over
//!   a visible window with attention asked, is owed over a minimised one
//!   (no window, attention asked once), is presented and raised on the first
//!   focus, and is answered Cancel by a quit while still owed;
//! - **(ao)** a window's own dialog in a native window of its own, asked with
//!   no input while that window is minimised, is owed too (no window,
//!   attention asked once), is presented and raised on the first turn that
//!   window takes the focus and not when another does, owing the raise a
//!   window not yet shown cannot take, and is answered Cancel when its
//!   window closes or a quit comes while still owed; asked for the user's
//!   input, or as a quit's question while the window owes another, it is
//!   presented at once and its window restored;
//! - **(aq)** a native dialog that grows past its requested size has its
//!   frame centred on its owner's on the size it grows to;
//! - **(ar)** a window's own dialog, native or in its tree, asked with no
//!   input while that window is visible without the focus, opens unraised
//!   with attention asked once, and is raised with no attention asked over
//!   the focused window, over a window whose own dialog has the focus (as
//!   is a window opened with `modal_to` it), or for the user's input;
//! - **(ad)** an intent a window's actions leave reaches the application
//!   tree, and one the application tree's handler sends reaches the window,
//!   in `post_event` and in `about_to_wait`; a shortcut's crosses when the
//!   application tree takes it; a window closing that turn is passed over,
//!   and a close guard's intent outlives its window; one a native dialog
//!   window leaves goes to the window it blocks first, also as the dialog
//!   closes, and up the owners it had when a dialog in between closed with
//!   it, while one that stays in a modal (a menu bar row's) goes to the
//!   application tree only;
//! - **(ae)** a payload wrapped with an activation token reaches the handler
//!   unwrapped, `on_app_event` too, and the token is taken by the window it
//!   opens or raises, or dropped at the end of the turn; an intent the
//!   handler leaves to the application tree carries the token, so the window
//!   that tree's action opens takes it;
//! - **(ah)** the menu the application tree declares reaches the native
//!   application menu; its Quit runs the action that takes its intent, and
//!   starts a quit when nothing takes it or it has none; a row's action runs
//!   in the application tree and its intent goes from the focused window,
//!   else to the application tree;
//! - **(ak)** a native menu row whose only effect is its intent greys out
//!   while nothing on its route takes it, refreshed by `about_to_wait`;
//! - **(aj)** a window opened under an application menu holds the shortcut
//!   a row names, from its creation also when an action of the application
//!   tree opens it, and loses it once the menu stops naming it; a row whose
//!   closure is the application tree's runs there in `post_event`, then its
//!   intent goes from the window;
//! - **(aa)** the application tree is ticked by `about_to_wait` and by the
//!   wake its waker posts, which the loop takes so the next one posts;
//! - **(y)** a `MessageBox` up when its window closes answers Cancel, as
//!   dismissed programmatically: in the window's tree for a forced close,
//!   in a native modal window over it for a quit;
//!   a guard that answers its own close by asking for a quit and
//!   refusing is asked again by that quit and its window closes; a window a
//!   guard closes by id during the quit is not asked; a quit asks the
//!   application's guard first, in the application
//!   tree, and is abandoned by its veto with no window asked, waits on its
//!   deferred answer and goes on to the windows or stops with it; a quit
//!   is abandoned at once by a window guard that vetoes, a dialog
//!   open in its window notwithstanding; it closes a window with no guard,
//!   waits on one whose guard deferred and presented a `MessageBox` while
//!   the box is queued and while it is up, is abandoned when Escape cancels
//!   the box and when a guard drops its decision unanswered; a window whose
//!   own close is deferred is asked nothing more, by a second close or by a
//!   quit, which adopts the answer, restoring the window if it was
//!   minimised; Enter picks Discard, which proceeds, and the quit completes
//!   and ends the loop even under `Explicit`; the replies a quit was asked
//!   with hear it cancelled or completed; `quit_now`, run for Windows'
//!   `SessionEndNow` through `user_event`, closes every window
//!   before it returns, asking each guard and the application's once with
//!   its source and overruling a refusal or a deferral, and answering a
//!   box Cancel; `ctx.cancel_quit()` from a guard abandons a guarded quit
//!   but not an overruling one, nor, from a dialog's Cancel arm run as its
//!   window closes, a forced one; once a quit has completed, a second
//!   `quit_now` and a guarded request ask nobody, the latter's reply
//!   hearing it completed; the settings are on disk when `quit_now`
//!   returns and when `exiting` does;
//! - **(ap)** `exiting` drops the application's state, so every service's
//!   `Drop` runs before the process may end (checked in [`Script`]'s
//!   `exiting`).
//!
//! winit builds one event loop per process, so every claim above lives in
//! the one test that builds it. The two signal tests,
//! [`a_termination_signal_quits_through_the_guards`] and
//! [`a_hangup_ignored_before_the_application_started_stays_ignored`], run
//! their application in a child process instead, which also keeps the
//! signals' registration out of this one: `SIGTERM` sent to a running
//! application asks its guard once with `QuitSource::Signal`, overrules its
//! refusal, writes the settings, and the process exits normally; a
//! `SIGHUP` the child inherited as ignored, as under `nohup`, asks nothing
//! and ends nothing.
//!
//! Two are weaker than they look, and the reason is not fixable from here.
//! **(c)**, the safe area, and the missing-override half of **(d)** compare a
//! value against the platform function that produced it — and on Linux that
//! function answers exactly what an untouched tree and the trait default
//! answer: the safe area is zero everywhere but a macOS camera-housing window,
//! and `soft_keyboard_support()` is [`SoftKeyboardSupport::None`] on every
//! desktop but Windows. Deleting `create_window`'s first safe-area read, or
//! deleting `WindowOpsImpl::soft_keyboard_support` outright, leaves this test
//! green; both mutations were run and both did.
//!
//! And this module is Linux-only — it reaches for winit's X11 extension traits,
//! which the Windows and macOS backends do not have — so "a host where those
//! two values differ would catch it" is an argument, not a run. Nothing here
//! decides the two on the platforms where they are not constants. Each site
//! says so where it stands.
//!
//! **(q)** holds only on a display that reports its refresh rate; one that
//! reports none leaves the interval as it was, which is also what a missing
//! read leaves. And the read at window creation is unwitnessed: it differs
//! from the 60 Hz default only on a display that is not 60 Hz.
//!
//! Still unwitnessed by anything, here or elsewhere, and named so a reviewer
//! knows to read them rather than trust them: the accessibility waker's
//! installation in `create_window` and the handlers calling it ((j) posts the
//! wake itself; only a live assistive technology calls a handler), the pen
//! pump's per-turn call
//! (X11 has no pen path, so no shim is ever installed on this host), the
//! on-screen-keyboard poll and its apply (`Explicit` is a Windows-only row),
//! and the close-path contact release (the identity allocator it protects has
//! no observable side to assert on once the window is gone).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use teksilo_core::window::SoftKeyboardSupport;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, StartCause, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::platform::run_on_demand::EventLoopExtRunOnDemand;
use winit::platform::x11::EventLoopBuilderExtX11;
use winit::raw_window_handle::HasWindowHandle;
use winit::window::WindowId;

use teksilo_canvas::live_image::{
    LiveImageDraw, LiveImageSource, LiveImageStats, LiveImageWriter, LivePixelFormat,
};
use teksilo_canvas::wake::{RedrawWaker, WakeKind};
use teksilo_canvas::{Canvas, ImageGeometry, Rect, Size, SizeProposal};
use teksilo_core::binding::BindingLevel;
use teksilo_core::build_context::BuildContext;
use teksilo_core::widget::{LayoutContext, LayoutResponse, PaintContext, Widget, WidgetPlacement};
use teksilo_core::{LiveImageAttachment, LiveImageSignals, WidgetId};

use teksilo_render::gpu_reclaim::POLL_INTERVAL;

/// A feature every Vulkan driver of Mesa has and Teksilo does not ask for.
const ASKED: wgpu::Features = wgpu::Features::POLYGON_MODE_LINE;

use super::{
    AppEvent, SessionChanged, TeksiloAppBuilder, TeksiloAppHandler, WindowWake, WmStateChanged,
};
use crate::input_routing::tests::{Shared, click, cursor, logging_leaf, touch};
use crate::redraw_gate::{TICK_INTERVAL, WITHHELD_AFTER};
use crate::window_config::WindowConfig;
use crate::window_manager::SESSION_RECHECK_INTERVAL;

/// Forwards every winit callback to the real handler, then runs `step` once
/// (on the first `about_to_wait`, which is the first moment a window exists
/// and an `&ActiveEventLoop` is in hand) and exits. A `prelude`, when there is
/// one, runs first, on every `about_to_wait` until it answers `true`: a claim
/// that needs the loop itself to turn (to be woken by something) between its
/// steps.
struct Script<'a, F> {
    app: &'a mut TeksiloAppHandler,
    prelude: Option<Prelude<'a>>,
    step: Option<F>,
    /// What reached the loop while the prelude ran, oldest first: see
    /// [`LoopSeen`].
    seen: Rc<RefCell<Vec<LoopSeen>>>,
    /// `exiting` ran, and claim (n)'s check in it with it.
    exited: bool,
}

/// Set when [`AppStateProbe`], in the main test's app state, is dropped.
static APP_STATE_DROPPED: AtomicBool = AtomicBool::new(false);

/// A service in the application's state whose `Drop` stands for an
/// analytics adapter's shutdown flush: claim (ap).
struct AppStateProbe;

impl Drop for AppStateProbe {
    fn drop(&mut self) {
        APP_STATE_DROPPED.store(true, Ordering::Release);
    }
}

/// A claim run before the main step, on each `about_to_wait`, until it
/// answers `true`.
type Prelude<'a> = Box<dyn FnMut(&mut TeksiloAppHandler, &ActiveEventLoop) -> bool + 'a>;

/// What woke the loop, as the prelude's claims read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LoopSeen {
    /// The X11 window-state watch's private payload.
    WmStateChanged,
    /// Any other user event.
    OtherUserEvent,
    /// A window event other than a redraw.
    WindowEvent,
}

impl<F> ApplicationHandler<AppEvent> for Script<'_, F>
where
    F: FnOnce(&mut TeksiloAppHandler, &ActiveEventLoop),
{
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.app.resumed(event_loop);
    }

    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        self.app.new_events(event_loop, cause);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: AppEvent) {
        if self.prelude.is_some() {
            self.seen.borrow_mut().push(match &event {
                AppEvent::External(payload) if payload.is::<WmStateChanged>() => {
                    LoopSeen::WmStateChanged
                }
                _ => LoopSeen::OtherUserEvent,
            });
        }
        self.app.user_event(event_loop, event);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if self.prelude.is_some() && !matches!(event, WindowEvent::RedrawRequested) {
            self.seen.borrow_mut().push(LoopSeen::WindowEvent);
        }
        self.app.window_event(event_loop, id, event);
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        self.app.exiting(event_loop);
        // Claim (ap): `exiting` drops the application's state, so a
        // service's `Drop` (an analytics adapter's shutdown flush) runs even
        // where nothing follows it (macOS ends the process once AppKit has
        // been told to terminate). Taking the shutdown out of `exiting`
        // leaves the probe alive until the handler drops, after the loop.
        assert!(
            APP_STATE_DROPPED.load(Ordering::Acquire),
            "`exiting` dropped the application's state"
        );
        // Claim (n), its first half: `exiting` alone leaves every window's
        // waker a no-op, while the event loop still exists, before the
        // driver's backstop and the window's `Drop` run.
        for managed in self.app.wm.iter() {
            let before = managed.platform_window.live_wake_stats().wakes;
            let waker = managed.platform_window.redraw_waker();
            waker.wake(WakeKind::Draw);
            waker.wake(WakeKind::Layout);
            assert_eq!(
                managed.platform_window.live_wake_stats().wakes,
                before,
                "a wake made after `exiting` reached its window"
            );
        }
        self.exited = true;
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.app.about_to_wait(event_loop);
        if let Some(prelude) = &mut self.prelude {
            if !prelude(self.app, event_loop) {
                return;
            }
            self.prelude = None;
        }
        if let Some(step) = self.step.take() {
            step(self.app, event_loop);
            event_loop.exit();
        }
    }
}

/// Build the app `builder` describes, pump one real event loop, and run `step`
/// against the live handler with a live `&ActiveEventLoop`, after `prelude`
/// (see [`Script`]). `prelude` is handed what reached the loop while it ran,
/// and the time after which a watchdog wakes the loop once, so that a
/// prelude waiting on a wake that never comes fails rather than hangs.
fn drive<'a>(
    builder: TeksiloAppBuilder,
    prelude: impl FnOnce(Rc<RefCell<Vec<LoopSeen>>>, Instant) -> Prelude<'a>,
    step: impl FnOnce(&mut TeksiloAppHandler, &ActiveEventLoop),
) {
    builder.run_with(
        || {
            EventLoop::<AppEvent>::with_user_event()
                // X11 rather than "whatever the session offers": it is the one
                // backend Xvfb provides, so the CI job and a developer's
                // Wayland session exercise the same path.
                .with_x11()
                // The whole reason this is reachable at all — the Rust test
                // harness does not run a test on the process's main thread.
                .with_any_thread(true)
                .build()
                .expect("winit could not build an X11 event loop (is DISPLAY set?)")
        },
        |mut event_loop, app| {
            let seen: Rc<RefCell<Vec<LoopSeen>>> = Rc::default();
            let deadline = Instant::now() + PRELUDE_TIMEOUT;
            let done = Arc::new(AtomicBool::new(false));
            let watchdog = {
                let proxy = event_loop.create_proxy();
                let done = done.clone();
                std::thread::spawn(move || {
                    while Instant::now() < deadline {
                        if done.load(Ordering::Acquire) {
                            return;
                        }
                        std::thread::sleep(Duration::from_millis(20));
                    }
                    if !done.load(Ordering::Acquire) {
                        let _ = proxy.send_event(AppEvent::External(Box::new(PreludeWatchdog)));
                    }
                })
            };
            let mut script = Script {
                app,
                prelude: Some(prelude(seen.clone(), deadline)),
                step: Some(step),
                seen,
                exited: false,
            };
            event_loop
                .run_app_on_demand(&mut script)
                .expect("winit event loop exited with error");
            done.store(true, Ordering::Release);
            let _ = watchdog.join();
            assert!(script.exited, "winit never called `exiting`");
        },
    );
}

/// How long a prelude may wait for the loop to be woken before the watchdog
/// wakes it to fail.
const PRELUDE_TIMEOUT: Duration = Duration::from_secs(10);

/// What the watchdog posts once [`PRELUDE_TIMEOUT`] has passed.
#[derive(Debug)]
struct PreludeWatchdog;

/// The X11 window behind `id`.
fn xid(app: &TeksiloAppHandler, id: crate::TeksiloWindowId) -> u32 {
    let winit_id = app.wm.winit_id_for_teksilo(id).expect("the window is open");
    let handle = app.wm.windows_map()[&winit_id]
        .platform_window
        .window()
        .window_handle()
        .expect("an X11 window handle")
        .as_raw();
    match handle {
        winit::raw_window_handle::RawWindowHandle::Xlib(handle) => handle.window as u32,
        winit::raw_window_handle::RawWindowHandle::Xcb(handle) => handle.window.get(),
        other => panic!("the loop runs on X11, got {other:?}"),
    }
}

/// The part of an X11 window manager claim (am) needs, for an X server
/// running none (the private one a developer runs this under): it maps and
/// configures what asks, and answers an iconify request (ICCCM
/// `WM_CHANGE_STATE`, what winit's `set_minimized(true)` sends) by adding
/// `_NET_WM_STATE_HIDDEN` to the window's state, and an activation
/// (`_NET_ACTIVE_WINDOW`, what `set_minimized(false)` sends) by taking it
/// away, as a window manager does. Nothing else: no focus, no unmap, so the
/// window-state change is the one thing the application could hear.
/// Released when dropped.
struct MiniWm {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl MiniWm {
    /// Take the window manager's part on `$DISPLAY`; `None` when a window
    /// manager runs already (openbox in CI), which then answers instead.
    fn start() -> Option<Self> {
        use x11rb::connection::Connection as _;
        use x11rb::protocol::Event;
        use x11rb::protocol::xproto::{
            AtomEnum, ChangeWindowAttributesAux, ConfigureWindowAux, ConnectionExt as _, EventMask,
            PropMode,
        };
        use x11rb::wrapper::ConnectionExt as _;

        let (conn, screen) = x11rb::connect(None).expect("connect to $DISPLAY");
        let root = conn.setup().roots[screen].root;
        conn.change_window_attributes(
            root,
            &ChangeWindowAttributesAux::new()
                .event_mask(EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY),
        )
        .expect("send ChangeWindowAttributes")
        .check()
        .ok()?;
        let atom = |name: &[u8]| {
            conn.intern_atom(false, name)
                .expect("send InternAtom")
                .reply()
                .expect("intern an atom")
                .atom
        };
        let change_state = atom(b"WM_CHANGE_STATE");
        let active = atom(b"_NET_ACTIVE_WINDOW");
        let state = atom(b"_NET_WM_STATE");
        let hidden = atom(b"_NET_WM_STATE_HIDDEN");
        let stop = Arc::new(AtomicBool::new(false));
        let thread = {
            let stop = stop.clone();
            std::thread::spawn(move || {
                let set_hidden = |window, on: bool| {
                    let mut atoms: Vec<u32> = conn
                        .get_property(false, window, state, AtomEnum::ATOM, 0, 1024)
                        .ok()
                        .and_then(|cookie| cookie.reply().ok())
                        .and_then(|reply| reply.value32().map(Iterator::collect))
                        .unwrap_or_default();
                    atoms.retain(|atom| *atom != hidden);
                    if on {
                        atoms.push(hidden);
                    }
                    let _ = conn.change_property32(
                        PropMode::REPLACE,
                        window,
                        state,
                        AtomEnum::ATOM,
                        &atoms,
                    );
                };
                while !stop.load(Ordering::Acquire) {
                    while let Ok(Some(event)) = conn.poll_for_event() {
                        match event {
                            Event::MapRequest(request) => {
                                let _ = conn.map_window(request.window);
                            }
                            Event::ConfigureRequest(request) => {
                                let _ = conn.configure_window(
                                    request.window,
                                    &ConfigureWindowAux::from_configure_request(&request),
                                );
                            }
                            Event::ClientMessage(message) if message.type_ == change_state => {
                                if message.data.as_data32()[0] == 3 {
                                    set_hidden(message.window, true);
                                }
                            }
                            Event::ClientMessage(message) if message.type_ == active => {
                                set_hidden(message.window, false);
                            }
                            _ => {}
                        }
                    }
                    let _ = conn.flush();
                    std::thread::sleep(Duration::from_millis(2));
                }
            })
        };
        Some(Self {
            stop,
            thread: Some(thread),
        })
    }
}

impl Drop for MiniWm {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Ask the window manager, as a pager or a taskbar does, to minimise
/// (`iconify`) or activate `window`: an ICCCM `WM_CHANGE_STATE` to
/// `IconicState`, or an EWMH `_NET_ACTIVE_WINDOW` from a pager.
fn ask_window_manager(window: u32, iconify: bool) {
    use x11rb::protocol::xproto::{ConnectionExt as _, EventMask};
    let conn = teksilo_platform::x11::X11Connection::open().expect("connect to $DISPLAY");
    let name: &[u8] = if iconify {
        b"WM_CHANGE_STATE"
    } else {
        b"_NET_ACTIVE_WINDOW"
    };
    let type_ = conn
        .conn()
        .intern_atom(false, name)
        .expect("send InternAtom")
        .reply()
        .expect("intern an atom")
        .atom;
    let data = if iconify {
        [3, 0, 0, 0, 0]
    } else {
        [2, 0, 0, 0, 0]
    };
    conn.send_client_message(
        conn.root(),
        window,
        type_,
        data,
        EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
    )
    .expect("send the request to the window manager");
    conn.flush().expect("flush");
}

/// Claim (am), the prelude: on X11, where winit reports no minimise, a dialog
/// follows its owner because Teksilo's own X connection hears the owner's
/// `_NET_WM_STATE` change and wakes the loop, with no other event and no
/// polling. A window P with a dialog D1, itself with a dialog D2, is
/// iconified through the window manager: D1 is asked to follow, counts as
/// minimised once the window manager says it is, and D2 follows D1 the same
/// way; P activated, both come back. With no window manager on the display
/// the test plays its part ([`MiniWm`]), and then the first thing to reach
/// the loop after the iconify is the watch's wake. Deleting the watch's
/// post, or `reread_wm_states`, leaves the dialogs up until the watchdog
/// fails the claim; marking a dialog minimised as it is asked marks it before
/// the window manager did (with no window manager, never).
fn owners_followed_through_the_window_manager(
    seen: Rc<RefCell<Vec<LoopSeen>>>,
    deadline: Instant,
) -> Prelude<'static> {
    let mut phase = 0;
    let mut chain: Option<[crate::TeksiloWindowId; 3]> = None;
    let mut wm: Option<MiniWm> = None;
    // The windows' own first events (their map, their size) settle before
    // the iconify, so that what reaches the loop after it is its answer.
    let mut settled_at = Instant::now();
    Box::new(move |app, event_loop| {
        let minimised = |app: &mut TeksiloAppHandler, id| {
            app.wm.get_by_teksilo_mut(id).expect("open").minimized
        };
        let report = |app: &mut TeksiloAppHandler, chain: [crate::TeksiloWindowId; 3]| {
            format!(
                "minimised: P {} D1 {} D2 {}; window-state rereads {}; seen {:?}",
                minimised(app, chain[0]),
                minimised(app, chain[1]),
                minimised(app, chain[2]),
                app.wm.wm_state_rereads,
                seen.borrow()
            )
        };
        match phase {
            0 => {
                let open = |app: &mut TeksiloAppHandler, title: &str, owner| {
                    let config = WindowConfig::new()
                        .title(title)
                        .size(160, 100)
                        .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false)));
                    let config = match owner {
                        Some(owner) => config.modal_to(owner),
                        None => config,
                    };
                    app.wm.create_window(config, event_loop)
                };
                let p = open(app, "teksilo loop test: followed owner", None);
                let d1 = open(app, "teksilo loop test: following dialog", Some(p));
                let d2 = open(app, "teksilo loop test: dialog of the dialog", Some(d1));
                chain = Some([p, d1, d2]);
                wm = MiniWm::start();
                settled_at = Instant::now() + Duration::from_millis(300);
                event_loop.set_control_flow(ControlFlow::WaitUntil(settled_at));
                phase = 1;
                false
            }
            1 => {
                if Instant::now() < settled_at {
                    event_loop.set_control_flow(ControlFlow::WaitUntil(settled_at));
                    return false;
                }
                app.wm.wm_state_rereads = 0;
                seen.borrow_mut().clear();
                ask_window_manager(xid(app, chain.expect("opened")[0]), true);
                phase = 2;
                false
            }
            2 => {
                let chain = chain.expect("opened");
                if chain.iter().all(|id| minimised(app, *id)) {
                    if wm.is_some() {
                        assert_eq!(
                            seen.borrow().first(),
                            Some(&LoopSeen::WmStateChanged),
                            "the iconify reached the loop through the window-state watch"
                        );
                        // What Windows reports of a minimise, a move to
                        // (-32000, -32000) and a resize to zero, leaves the
                        // geometry the window has when shown, which is what
                        // its saved state keeps. Taking either made a window
                        // minimised at quit come back 320 x 240 in the middle
                        // of the screen.
                        let owner = chain[0];
                        let state = app
                            .wm
                            .get_by_teksilo_mut(owner)
                            .expect("open")
                            .state
                            .clone();
                        let (size, position) = (state.size().get(), state.position().get());
                        let winit_id = app.wm.winit_id_for_teksilo(owner).expect("open");
                        app.window_event(
                            event_loop,
                            winit_id,
                            WindowEvent::Moved(winit::dpi::PhysicalPosition::new(-32000, -32000)),
                        );
                        app.window_event(
                            event_loop,
                            winit_id,
                            WindowEvent::Resized(winit::dpi::PhysicalSize::new(0, 0)),
                        );
                        assert_eq!(
                            (state.size().get(), state.position().get()),
                            (size, position),
                            "a minimised window keeps its shown geometry"
                        );
                        assert!(state.placement().get().is_minimized());
                    }
                    ask_window_manager(xid(app, chain[0]), false);
                    phase = 3;
                    return false;
                }
                assert!(
                    Instant::now() < deadline,
                    "the dialogs did not follow their owner's minimise: {}",
                    report(app, chain)
                );
                false
            }
            _ => {
                let chain = chain.expect("opened");
                if chain.iter().all(|id| !minimised(app, *id)) {
                    assert!(app.wm.wm_state_rereads > 0);
                    app.wm.close_window(chain[0]);
                    assert!(
                        chain
                            .iter()
                            .all(|id| app.wm.winit_id_for_teksilo(*id).is_none()),
                        "closing the owner closed its dialogs"
                    );
                    wm = None;
                    return true;
                }
                assert!(
                    Instant::now() < deadline,
                    "the dialogs did not follow their owner's restore: {}",
                    report(app, chain)
                );
                false
            }
        }
    })
}

/// Wait until the window system reports each of `windows` minimised, or
/// each of them not, as the window manager has it: a request to minimise
/// or restore a window goes to the window manager, which answers in its own
/// process, so the X server can still report the old state for a while
/// after the request has been sent. Fails the test after
/// [`PRELUDE_TIMEOUT`].
fn wait_for_window_manager(
    app: &mut TeksiloAppHandler,
    windows: &[crate::TeksiloWindowId],
    minimised: bool,
) {
    let deadline = Instant::now() + PRELUDE_TIMEOUT;
    loop {
        let states: Vec<Option<bool>> = windows
            .iter()
            .map(|id| {
                app.wm
                    .get_by_teksilo_mut(*id)
                    .expect("the window is open")
                    .platform_window
                    .window()
                    .is_minimized()
            })
            .collect();
        if states.iter().all(|state| *state == Some(minimised)) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the window manager did not {} {windows:?}: the window system reports {states:?}",
            if minimised { "minimise" } else { "restore" }
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The one managed window's winit id, when there is exactly one.
fn only_window(app: &TeksiloAppHandler) -> WindowId {
    let ids: Vec<WindowId> = app.wm.windows_map().keys().copied().collect();
    assert_eq!(
        ids.len(),
        1,
        "expected exactly one window, got {}",
        ids.len()
    );
    ids[0]
}

/// Everything the claims need in one loop session: a 400 × 300 window whose
/// root is the same recording leaf the headless steps use. The root builder
/// also records the redraw waker its tree already holds, as a thin pointer.
/// Claim (as)'s text contrast: anything but the default.
const STRONGER_TEXT: teksilo_render::TextContrast = teksilo_render::TextContrast {
    gamma: 1.0,
    contrast: 0.5,
};

fn app_with_recorder(log: &Shared, waker_at_build: &Rc<Cell<usize>>) -> TeksiloAppBuilder {
    let log = log.clone();
    let waker_at_build = waker_at_build.clone();
    // The backend is kept in app-state too, so a claim can read what the
    // menu bar shows.
    let backend = teksilo_platform::native_menu::MemoryNativeMenuBackend::new();
    TeksiloAppBuilder::new()
        .theme(teksilo_core::presets::intui::light())
        .app_state(teksilo_platform::native_menu::NativeMenuHandle::new(
            backend.clone(),
        ))
        .app_state(backend)
        .initial_window(
            WindowConfig::new()
                .title("teksilo winit-loop test")
                .size(400, 300)
                .root(move |tree, _state| {
                    waker_at_build.set(
                        tree.redraw_waker()
                            .map_or(0, |waker| Arc::as_ptr(waker) as *const () as usize),
                    );
                    tree.add(logging_leaf(&log, false))
                }),
        )
}

/// Shows a live source at its frame size, attached in `build()` as any
/// live picture is: the size bound at `Relayout`, one quad per paint over
/// the widget's bounds.
#[derive(Debug)]
struct LivePicture {
    source: LiveImageSource,
    signals: LiveImageSignals,
    attachment: RefCell<Option<LiveImageAttachment>>,
}

impl LivePicture {
    fn new(source: &LiveImageSource) -> Self {
        Self {
            source: source.clone(),
            signals: LiveImageSignals::new(source),
            attachment: RefCell::new(None),
        }
    }
}

impl Widget for LivePicture {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let attachment = ctx.attach_live_image(&self.source, &self.signals);
        let id = ctx.self_id();
        self.signals
            .frame_size
            .bind_to(id, ctx.binding_registry(), BindingLevel::Relayout);
        *self.attachment.borrow_mut() = Some(attachment);
        vec![]
    }

    fn layout_response(&self, _proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
        let (w, h) = self.signals.frame_size.get().unwrap_or((0, 0));
        Size::new(w as f32, h as f32).into()
    }

    fn place_children(
        &self,
        bounds: Rect,
        _proposal: SizeProposal,
        _children: &mut [WidgetPlacement],
        _ctx: &LayoutContext,
    ) {
        if let (Some(attachment), Some(size)) = (
            self.attachment.borrow().as_ref(),
            self.signals.frame_size.get(),
        ) {
            let local = Rect::new(0.0, 0.0, bounds.width, bounds.height);
            attachment.set_geometry(ImageGeometry::new(size, Default::default(), local, local));
        }
    }

    fn paint(&self, bounds: Rect, canvas: &mut Canvas, _ctx: &PaintContext) {
        if let Some(attachment) = self.attachment.borrow().as_ref() {
            canvas.draw_live_image(attachment.consumer(), &LiveImageDraw::new(bounds, bounds));
        }
    }

    fn accessibility(&self, builder: &mut teksilo_core::AccessNodeBuilder) {
        builder.set_role(teksilo_core::accesskit::Role::Image);
        builder.set_name("live picture".to_string());
    }
}

/// A `w × h` frame of one opaque colour.
fn solid(w: u32, h: u32, rgba: [u8; 4]) -> Vec<u8> {
    rgba.repeat((w * h) as usize)
}

/// A source with one solid frame committed, and its writer.
fn solid_source(w: u32, h: u32, rgba: [u8; 4]) -> (LiveImageSource, LiveImageWriter) {
    let source = LiveImageSource::new(LivePixelFormat::Rgba8);
    let writer = source.writer();
    writer
        .write_frame(w, h, &solid(w, h, rgba), (w * 4) as usize)
        .expect("a solid frame");
    (source, writer)
}

/// Open a window whose root shows `source`, read as shown whatever the X
/// server says (a rootless Xwayland with no window manager reports its
/// windows fully obscured), and draw its first frame.
fn live_window(
    app: &mut TeksiloAppHandler,
    event_loop: &ActiveEventLoop,
    title: &str,
    source: &LiveImageSource,
) -> WindowId {
    let source = source.clone();
    let teksilo_id = app.wm.create_window(
        WindowConfig::new()
            .title(title)
            .size(200, 150)
            .root(move |tree, _state| tree.add(LivePicture::new(&source))),
        event_loop,
    );
    let window = app
        .wm
        .winit_id_for_teksilo(teksilo_id)
        .expect("the window was just created");
    let managed = app.wm.get_by_winit_mut(window).expect("the live window");
    managed.occluded = false;
    managed.minimized = false;
    managed.sync_hidden();
    managed.redraw.delivered();
    app.window_event(event_loop, window, WindowEvent::RedrawRequested);
    window
}

/// What the live window's one picture did.
fn picture_stats(app: &TeksiloAppHandler, window: WindowId) -> LiveImageStats {
    let managed = &app.wm.windows_map()[&window];
    managed
        .tree
        .live_image_stats(managed.tree.roots()[0])
        .expect("the root shows a live picture")
}

/// One op through the automation bridge's own route into `window`, answered
/// on the spot: the route runs it on this, the main, thread.
#[cfg(all(feature = "automation", debug_assertions))]
fn bridge_call(
    app: &mut TeksiloAppHandler,
    event_loop: &ActiveEventLoop,
    window: WindowId,
    op: teksilo_automation::dto::AutomationOp,
) -> teksilo_automation::dto::AutomationReply {
    let (reply_tx, reply_rx) = std::sync::mpsc::sync_channel(1);
    let payload = crate::automation_bridge::AutomationPayload {
        window_id: Some(app.wm.windows_map()[&window].teksilo_id.raw()),
        request_id: 0,
        op,
        settle: Default::default(),
        reply_tx,
    };
    assert!(
        app.try_route_automation_payload(Box::new(payload), event_loop)
            .is_ok(),
        "the route takes the bridge's payload"
    );
    reply_rx.try_recv().expect("answered on the spot")
}

/// Claim (t): the bridge's `live_image_stats` carries the window's renderer
/// and wake counters on top of the tree's, and its screenshot records the
/// commit it drew.
#[cfg(all(feature = "automation", debug_assertions))]
fn bridge_live_image_claims(
    app: &mut TeksiloAppHandler,
    event_loop: &ActiveEventLoop,
    window: WindowId,
    writer: &LiveImageWriter,
) {
    use teksilo_automation::dto::{AutomationOp, AutomationReply, LiveImageStatsReply};

    let root = app.wm.windows_map()[&window].tree.roots()[0];
    let node = teksilo_core::accessibility::widget_id_to_node_id(root).0;
    let AutomationReply::Ok { data } = bridge_call(
        app,
        event_loop,
        window,
        AutomationOp::LiveImageStats { node },
    ) else {
        panic!("the picture's stats");
    };
    let stats: LiveImageStatsReply = serde_json::from_value(data).expect("a stats reply");
    let platform = &app.wm.windows_map()[&window].platform_window;
    let textures = stats.textures.expect("the window's textures");
    assert_eq!(textures, platform.live_texture_stats().into());
    assert_eq!(textures.textures, 1);
    let wakes = stats.wakes.expect("the window's wakes");
    let own = platform.live_wake_stats();
    assert_eq!(
        (wakes.wakes, wakes.wakes_dropped_hidden, wakes.window_hidden),
        (own.wakes, own.dropped_hidden, own.hidden)
    );

    let generation = writer
        .write_frame(16, 12, &solid(16, 12, [0, 255, 0, 255]), 16 * 4)
        .expect("a green frame");
    let AutomationReply::Ok { data } = bridge_call(
        app,
        event_loop,
        window,
        AutomationOp::Screenshot { node: Some(node) },
    ) else {
        panic!("a screenshot of the picture");
    };
    let meta: teksilo_automation::dto::ScreenshotMeta =
        serde_json::from_value(data).expect("a screenshot's metadata");
    assert_eq!(meta.live_images.len(), 1, "{meta:?}");
    let shot = &meta.live_images[0];
    assert_eq!(
        (shot.node, shot.generation, shot.deferred),
        (node, generation, false)
    );
    assert!(
        shot.rect[2] > 0
            && shot.rect[3] > 0
            && shot.rect[0] + shot.rect[2] <= meta.width
            && shot.rect[1] + shot.rect[3] <= meta.height,
        "the picture, inside the image: {meta:?}"
    );
}

/// Commit frames to `writer` as fast as it takes them, until `stop`.
fn flood(writer: LiveImageWriter, stop: Arc<AtomicBool>) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut shade = 0u8;
        while !stop.load(Ordering::Acquire) {
            shade = shade.wrapping_add(1);
            writer
                .write_frame(32, 24, &solid(32, 24, [shade, 0, 0, 255]), 32 * 4)
                .expect("a frame");
        }
    })
}

#[test]
#[ignore = "needs a display server and a wgpu adapter; CI runs it under Xvfb \
            (see the test-x11 job in .github/workflows/ci.yml)"]
fn the_real_callbacks_route_input_and_supply_the_platform_facts() {
    let log: Shared = Rc::new(RefCell::new(Default::default()));
    let recorder = log.clone();

    let app_events_seen = Rc::new(Cell::new(0_usize));
    let waker_at_build = Rc::new(Cell::new(0_usize));
    let saved_waker: Rc<RefCell<Option<Arc<dyn RedrawWaker>>>> = Rc::default();
    let saved = saved_waker.clone();
    // Claim (s): a producer still committing when the loop ends.
    let exit_flood: Rc<
        RefCell<
            Option<(
                LiveImageSource,
                Arc<AtomicBool>,
                std::thread::JoinHandle<()>,
            )>,
        >,
    > = Rc::default();
    let exit_flood_in = exit_flood.clone();
    let counter = app_events_seen.clone();
    // Claim (as): a text contrast other than the default, bound to a signal.
    let contrast = teksilo_core::signal::Signal::new(STRONGER_TEXT);
    let contrast_in = contrast.clone();
    // Claim (y)'s settings: an hour's debounce, so only a flush writes them.
    let settings_dir = tempfile::tempdir().expect("a scratch directory");
    let settings_path =
        teksilo_settings::AppPaths::for_testing(settings_dir.path()).config_file("settings");
    // Claim (aw): heard by the first device and by the one after a loss.
    teksilo_render::GpuRequest::new().features(ASKED).ask();
    let builder = app_with_recorder(&log, &waker_at_build)
        .app_state(AppStateProbe)
        .app_paths(teksilo_settings::AppPaths::for_testing(settings_dir.path()))
        .settings(
            teksilo_settings::SettingsBundle::new()
                .with_store_name("settings")
                .with_debounce(Duration::from_secs(3600)),
        )
        .settings_watch(false)
        .text_contrast(contrast_in);
    let builder = builder.on_app_event(move |event| {
        if matches!(event, AppEvent::External(_)) {
            counter.set(counter.get() + 1);
        }
    });
    let prelude = owners_followed_through_the_window_manager;
    drive(builder, prelude, move |app, event_loop| {
        let window = only_window(app);

        // -- (a3) a burst of moves is one dispatch
        //
        // An X11 window holds its moves: the burst reaches nothing until the
        // turn's `about_to_wait`, and then reaches the widget once. Leaving
        // the release out of `about_to_wait` leaves the log empty; dispatching
        // each move as it comes gives three. A press then releases the moves
        // held before it, ahead of it, which leaving the release out of
        // `window_event` turns into a press with no move before it. First of
        // the pointer claims: a press within half a second of a contact's
        // lift is X11's promoted click, which (a) and (a2) would leave behind.
        recorder.borrow_mut().phases.clear();
        let mouse_phases = |recorder: &Shared| -> Vec<teksilo_core::pointer::PointerPhase> {
            recorder
                .borrow()
                .phases
                .iter()
                .filter(|(_, kind)| *kind == teksilo_tokens::PointerKind::Mouse)
                .map(|(phase, _)| *phase)
                .collect()
        };
        for x in [140.0, 150.0, 160.0] {
            app.window_event(event_loop, window, cursor(x, 100.0));
        }
        assert!(
            mouse_phases(&recorder).is_empty(),
            "the burst is held while the turn delivers it: {:?}",
            recorder.borrow().phases
        );
        ApplicationHandler::about_to_wait(app, event_loop);
        assert_eq!(
            mouse_phases(&recorder),
            vec![teksilo_core::pointer::PointerPhase::Move],
            "`about_to_wait` releases the burst as one move"
        );
        recorder.borrow_mut().phases.clear();
        // The same burst as winit's X11 backend delivers it: each move
        // followed by an `AxisMotion` for x and for y. Leaving the drop out
        // of `window_event` releases every move on its first axis: three
        // dispatches.
        for x in [140.0, 150.0, 160.0] {
            app.window_event(event_loop, window, cursor(x, 100.0));
            for (axis, value) in [(0, x), (1, 100.0)] {
                app.window_event(
                    event_loop,
                    window,
                    WindowEvent::AxisMotion {
                        device_id: winit::event::DeviceId::dummy(),
                        axis,
                        value,
                    },
                );
            }
        }
        ApplicationHandler::about_to_wait(app, event_loop);
        assert_eq!(
            mouse_phases(&recorder),
            vec![teksilo_core::pointer::PointerPhase::Move],
            "the axes winit sends after each X11 move do not break the burst"
        );
        recorder.borrow_mut().phases.clear();
        app.window_event(event_loop, window, cursor(170.0, 100.0));
        app.window_event(event_loop, window, cursor(180.0, 100.0));
        app.window_event(event_loop, window, click(ElementState::Pressed));
        app.window_event(event_loop, window, click(ElementState::Released));
        assert_eq!(
            mouse_phases(&recorder),
            vec![
                teksilo_core::pointer::PointerPhase::Move,
                teksilo_core::pointer::PointerPhase::Down,
                teksilo_core::pointer::PointerPhase::Up,
            ],
            "a press releases the held moves ahead of it"
        );
        recorder.borrow_mut().phases.clear();

        // -- (ax) a drag the edge of the window does not stop
        //
        // The pointer stays in a window 200 points wide and the widget hears
        // of a distance several times that. Leaving `read_held_pointer` out
        // of `window_event` hands the widget the jumps back to the middle;
        // leaving `with_mouse_press` out of the input's sink holds nothing;
        // leaving `settle_pointer_hold` out leaves the last move unsent.
        {
            use teksilo_core::WidgetBuilder as _;
            let travelled = Rc::new(Cell::new(0.0_f32));
            let cancelled = Rc::new(Cell::new(0_u32));
            let (log, cancels) = (travelled.clone(), cancelled.clone());
            let id = app.wm.create_window(
                WindowConfig::new()
                    .title("teksilo loop test: endless drag")
                    .size(200, 150)
                    .root(move |tree, _state| {
                        tree.add(
                            teksilo_widgets_base::primitives::RectWidget::new()
                                .on_drag(move |phase, _ctx| {
                                    if let teksilo_core::gesture::DragPhase::Moved {
                                        delta, ..
                                    } = phase
                                    {
                                        log.set(log.get() + delta.x);
                                    }
                                })
                                .on_pointer_cancel(move |_, _, _| {
                                    cancels.set(cancels.get() + 1);
                                })
                                .endless_drag(),
                        )
                    }),
                event_loop,
            );
            let drag = app.wm.teksilo_to_winit_map()[&id];
            app.window_event(event_loop, drag, WindowEvent::RedrawRequested);
            let pointer = |app: &TeksiloAppHandler| {
                app.wm.windows_map()[&drag]
                    .translation_state
                    .cursor_position()
            };
            let start = |app: &mut TeksiloAppHandler| {
                travelled.set(0.0);
                app.window_event(event_loop, drag, cursor(90.0, 70.0));
                app.window_event(event_loop, drag, click(ElementState::Pressed));
                app.window_event(event_loop, drag, cursor(120.0, 75.0));
                assert!(
                    app.wm.held_pointer().is_none(),
                    "the move is still held back"
                );
                ApplicationHandler::about_to_wait(app, event_loop);
                assert!(
                    app.wm.held_pointer().is_some(),
                    "the drag holds the pointer"
                );
            };
            let back = teksilo_canvas::Point::new(90.0, 70.0);

            start(app);
            let before = travelled.get();
            for _ in 0..20 {
                // The user's move, then the jump it causes.
                app.window_event(event_loop, drag, cursor(160.0, 75.0));
                app.window_event(event_loop, drag, cursor(100.0, 75.0));
            }
            // What the window system says of a pointer it moves by itself.
            app.window_event(
                event_loop,
                drag,
                WindowEvent::CursorLeft {
                    device_id: winit::event::DeviceId::dummy(),
                },
            );
            ApplicationHandler::about_to_wait(app, event_loop);
            // 40 from where the drag began, then 60 from the middle each time.
            assert_eq!(travelled.get() - before, 40.0 + 19.0 * 60.0);
            app.window_event(event_loop, drag, click(ElementState::Released));
            assert!(app.wm.held_pointer().is_none());
            assert_eq!(pointer(app), Some(back), "where the button went down");
            assert_eq!(cancelled.get(), 0);

            start(app);
            app.window_event(event_loop, drag, WindowEvent::Focused(false));
            assert!(
                app.wm.held_pointer().is_none(),
                "another window took the focus"
            );
            assert_eq!(pointer(app), Some(back));
            assert_eq!(cancelled.get(), 1);
            app.window_event(event_loop, drag, click(ElementState::Released));

            app.window_event(event_loop, drag, WindowEvent::Focused(true));
            start(app);
            app.wm.close_window(id);
            assert!(app.wm.held_pointer().is_none(), "the window is gone");
            ApplicationHandler::about_to_wait(app, event_loop);
        }
        recorder.borrow_mut().phases.clear();

        // -- (ay) a touchpad pinch, as the Wayland hub posts it
        //
        // Leaving `try_route_touchpad_pinch_payload` out of the `External`
        // chain leaves the list empty; leaving the cancel out of
        // `answer_dialogs_in` leaves the pinch with no end.
        {
            use teksilo_core::gesture::PinchPhase;
            use teksilo_core::pointer::CancelReason;
            use teksilo_core::widget_builder::WidgetBuilder;
            use teksilo_platform::touchpad_pinch::{TouchpadPinch, TouchpadPinchPayload};

            let phases: Rc<RefCell<Vec<PinchPhase>>> = Rc::default();
            let told = phases.clone();
            let id = app.wm.create_window(
                WindowConfig::new()
                    .title("teksilo loop test: pinched")
                    .size(160, 100)
                    .root(move |tree, _state| {
                        tree.add(
                            logging_leaf(&Default::default(), false)
                                .on_pinch(move |phase, _ctx| told.borrow_mut().push(phase)),
                        )
                    }),
                event_loop,
            );
            app.about_to_wait(event_loop);
            let mut post = |event| {
                app.user_event(
                    event_loop,
                    AppEvent::External(Box::new(TouchpadPinchPayload {
                        window_id_owner: id,
                        event,
                    })),
                );
            };
            // No `CursorMoved` has come: the pinch says where it is.
            post(TouchpadPinch::Begin {
                at: teksilo_canvas::Point::new(50.0, 50.0),
            });
            post(TouchpadPinch::Update {
                dx: 1.0,
                dy: 0.0,
                scale: 1.5,
                rotation: 0.0,
            });
            app.wm.close_window_answering(id, event_loop);
            // What was posted before the window went, and comes after.
            app.user_event(
                event_loop,
                AppEvent::External(Box::new(TouchpadPinchPayload {
                    window_id_owner: id,
                    event: TouchpadPinch::End { cancelled: false },
                })),
            );
            let phases = phases.borrow();
            assert!(
                matches!(
                    phases[..],
                    [
                        PinchPhase::Started { .. },
                        PinchPhase::Changed { scale: 1.5, .. },
                        PinchPhase::Cancelled {
                            reason: CancelReason::WidgetDestroyed,
                            ..
                        }
                    ]
                ),
                "{phases:?}"
            );
        }

        // -- (a) a contact handed to the real `window_event` reaches the tree
        //
        // Not `input_loop::dispatch_input` — `TeksiloAppHandler::window_event`,
        // the method winit itself calls, with the event winit itself would
        // build. Deleting the `is_pointer_input_event` arm in
        // `handle_window_event_inner` leaves nothing in the log.
        // Cleared first, not only afterwards: the physical mouse pointer may
        // already be over the new window, and a real `CursorMoved` delivered
        // between window creation and this callback would otherwise be counted
        // as one of ours.
        recorder.borrow_mut().phases.clear();
        for phase in [TouchPhase::Started, TouchPhase::Moved, TouchPhase::Ended] {
            app.window_event(event_loop, window, touch(phase, 7, 120.0, 90.0));
        }
        {
            let seen = recorder.borrow();
            assert_eq!(
                seen.phases.len(),
                3,
                "down / move / up should have reached the widget through the \
             real callback: {:?}",
                seen.phases
            );
            assert!(
                seen.phases
                    .iter()
                    .all(|(_, kind)| *kind == teksilo_tokens::PointerKind::Touch),
                "and as touch, not as a synthesised mouse: {:?}",
                seen.phases
            );
        }
        recorder.borrow_mut().phases.clear();

        // -- (a2) the window system reached the translator
        //
        // X11 warps its virtual core pointer onto a live contact and reports
        // the motion through the same device a mouse uses, so a `CursorMoved`
        // arriving while a finger is down is a ghost and is dropped — but only
        // if the translator was told which window system it is on, which is
        // knowable solely from a live display handle. Leaving
        // `wire_translator`'s window-system supply out of window creation
        // leaves every window on `WindowSystem::Unknown`, and this move gets
        // through as a mouse.
        app.window_event(
            event_loop,
            window,
            touch(TouchPhase::Started, 8, 130.0, 95.0),
        );
        app.window_event(event_loop, window, cursor(131.0, 96.0));
        app.window_event(event_loop, window, touch(TouchPhase::Ended, 8, 130.0, 95.0));
        {
            let seen = recorder.borrow();
            assert!(
                !seen
                    .phases
                    .iter()
                    .any(|(_, kind)| *kind == teksilo_tokens::PointerKind::Mouse),
                "a cursor move while a contact is live is X11's ghost and must \
             not reach the widget as a mouse: {:?}",
                seen.phases
            );
        }
        recorder.borrow_mut().phases.clear();

        // -- (c) window creation supplied the safe area
        //
        // Compared against the same platform function `create_window` reads,
        // mapped the same way. NOTE (stated in full in the module doc): on this
        // host that function answers zero, which is also what an untouched tree
        // answers — so this catches a wrong mapping, not an absent call, and
        // since this module is Linux-only it never catches the absent call.
        {
            let managed = &app.wm.windows_map()[&window];
            let expected = teksilo_platform::window_safe_area(managed.platform_window.window())
                .to_insets(managed.tree.layout_direction());
            assert_eq!(
                managed.tree.safe_area(),
                expected,
                "the tree should carry the window's own safe area"
            );
        }

        // -- (d) a widget is told this host's soft-keyboard row
        //
        // Through a real `WindowOpsImpl` built from the live window manager and
        // the live event loop — the sink a widget actually gets. Same caveat as
        // (c): `host_soft_keyboard_support()` is `None` on this host, which is
        // also the trait's default, so this catches a wrong row rather than a
        // deleted override — and since this module is Linux-only, no run of it
        // ever catches the deleted override.
        {
            let expected = crate::input_loop::host_soft_keyboard_support();
            assert_eq!(
                expected,
                SoftKeyboardSupport::None,
                "sanity: this host's row, so the caveat above is the right one"
            );
            let mut managed = app.wm.take_managed(window).expect("window");
            let id = managed.teksilo_id;
            let arc = Some(managed.platform_window.window_arc());
            let mut seen = None;
            {
                let mut ops =
                    crate::window_manager::WindowOpsImpl::new(&mut app.wm, event_loop, id, arc);
                managed.tree.run_with_event_context(&mut ops, |ctx| {
                    seen = Some(ctx.soft_keyboard_support())
                });
            }
            app.wm.reinsert_managed(window, managed);
            assert_eq!(seen, Some(expected));
        }

        // -- (e) / (f) the theme's touch kill switch reaches a translator
        //
        // Three windows, because two of them are controls. A window created
        // inside this callback has never been laid out, so a contact aimed at
        // it would miss whatever the theme said — which would make the claim
        // below vacuous. `RedrawRequested` is what lays it out, and the first
        // of the three proves the arrangement can deliver a contact at all
        // before the second and third are asked to refuse one.

        /// Open a window, lay it out, aim three contacts at it, and answer
        /// what reached its widget.
        fn probe_new_window(
            app: &mut TeksiloAppHandler,
            event_loop: &ActiveEventLoop,
            title: &str,
            id: u64,
        ) -> usize {
            let log: Shared = Rc::new(RefCell::new(Default::default()));
            let seen = log.clone();
            let teksilo_id = app.wm.create_window(
                WindowConfig::new()
                    .title(title)
                    .size(300, 200)
                    .root(move |tree, _state| tree.add(logging_leaf(&log, false))),
                event_loop,
            );
            let winit_id = app
                .wm
                .winit_id_for_teksilo(teksilo_id)
                .expect("the window was just created");
            app.window_event(event_loop, winit_id, WindowEvent::RedrawRequested);
            seen.borrow_mut().phases.clear();
            for phase in [TouchPhase::Started, TouchPhase::Moved, TouchPhase::Ended] {
                app.window_event(event_loop, winit_id, touch(phase, id, 80.0, 60.0));
            }
            seen.borrow().phases.len()
        }

        // Control: with the stock theme a fresh window does deliver contacts,
        // so a later count of zero means the switch and not the arrangement.
        assert_eq!(
            probe_new_window(app, event_loop, "teksilo loop test: control", 20),
            3,
            "a freshly created, laid-out window must deliver a contact — \
         without this the two assertions below prove nothing"
        );

        // (e) The translator holds the input tokens, not the theme, so a theme
        // swap has to re-install them on every open window or `touch_enabled`
        // is a field nothing reads.
        {
            let mut off = teksilo_core::presets::intui::light();
            off.input.touch_enabled = false;
            app.wm.set_theme(off);
        }
        recorder.borrow_mut().phases.clear();
        for phase in [TouchPhase::Started, TouchPhase::Moved, TouchPhase::Ended] {
            app.window_event(event_loop, window, touch(phase, 21, 120.0, 90.0));
        }
        assert!(
            recorder.borrow().phases.is_empty(),
            "`touch_enabled = false` must reach the already-open window's \
         translator: {:?}",
            recorder.borrow().phases
        );

        // (f) And a window created afterwards is born with it. This is
        // `wire_translator`'s token arm: a translator that was never handed the
        // theme's tokens runs on `InputTokens::default()`, where touch is on.
        assert_eq!(
            probe_new_window(app, event_loop, "teksilo loop test: touch off", 22),
            0,
            "a window created under a touch-off theme must be born with the \
         switch already thrown"
        );

        // -- (as) the app's text contrast reaches every window's renderer
        //
        // The window was created with the value the builder was given, and a
        // handler's change to the signal reaches the open windows at the end
        // of the turn, which draws them again: no tree changed, so nothing
        // else would.
        let text_contrast_of = |app: &TeksiloAppHandler| {
            app.wm.windows_map()[&window]
                .platform_window
                .renderer()
                .expect("a GPU")
                .text_contrast()
        };
        assert_eq!(
            text_contrast_of(app),
            STRONGER_TEXT,
            "a window is created with the app's text contrast"
        );
        contrast.set(teksilo_render::TextContrast::OFF);
        app.about_to_wait(event_loop);
        assert_eq!(
            text_contrast_of(app),
            teksilo_render::TextContrast::OFF,
            "a change to the signal reaches the open window in one turn"
        );
        contrast.set(STRONGER_TEXT);
        app.about_to_wait(event_loop);

        // -- (at) with settings and no builder value, the persisted key
        // decides the glyph rendering, followed live, and the rendering in
        // effect is published in app state
        let template = app.wm.app_context_template().expect("the template");
        let store = template
            .app_state::<teksilo_settings::SettingsStore>()
            .expect("the test installs a settings bundle");
        let effective = template
            .app_state::<crate::EffectiveGlyphRendering>()
            .expect("run registers it")
            .clone();
        let key = store.signal_for(&crate::GLYPH_RENDERING_KEY);
        let before = key.get();
        key.set(crate::GlyphRenderingPreference::Crisp);
        app.about_to_wait(event_loop);
        assert_eq!(
            effective.get(),
            teksilo_text::GlyphRendering::Crisp,
            "the stored choice reaches the typesetter in one turn"
        );
        key.set(crate::GlyphRenderingPreference::Natural);
        app.about_to_wait(event_loop);
        assert_eq!(effective.get(), teksilo_text::GlyphRendering::Natural);
        key.set(before);
        app.about_to_wait(event_loop);

        // -- (g) a window awaiting its redraw does not hold the loop awake
        //
        // A deadline already due, as a tween or tooltip dwell has when its
        // window stops getting frames, on a window that has asked for a redraw
        // winit has not delivered yet (on Wayland, a frame callback still to
        // come). Counting that deadline as is would put the loop to sleep
        // until a moment already past, which wakes it at once, forever.
        // Taking the outstanding-request hold out of `RedrawGate::deadline`
        // reddens the first half. The window's last frame is let age first,
        // so the hold that rate-limits ticks is not what holds the deadline.
        {
            std::thread::sleep(TICK_INTERVAL);
            let past = Instant::now() - Duration::from_millis(50);
            {
                let managed = app.wm.get_by_winit_mut(window).expect("the window");
                // Shown, whatever the X server said: a hidden window's
                // deadlines are held to the hidden tick interval, which is
                // claim (h), and would mask this one. A rootless Xwayland with
                // no window manager reports its windows fully obscured.
                managed.occluded = false;
                managed.minimized = false;
                managed.sync_hidden();
                managed.redraw.delivered();
                managed.tree.request_wake_at(past);
                managed.request_redraw();
            }
            app.update_control_flow(event_loop);
            if let ControlFlow::WaitUntil(t) = event_loop.control_flow() {
                assert!(
                    t > past,
                    "a window awaiting its redraw must not put the loop to sleep until \
                 a deadline that has already passed"
                );
            }
            // Once the redraw arrives the deadline counts again, so the half
            // above is not passing because the deadline was never there.
            app.wm
                .get_by_winit_mut(window)
                .expect("the window")
                .redraw
                .delivered();
            app.update_control_flow(event_loop);
            match event_loop.control_flow() {
                ControlFlow::WaitUntil(t) => assert!(t <= past, "the due wake drives the loop"),
                other => panic!("expected a WaitUntil for the due wake, got {other:?}"),
            }
        }

        // -- (h) a hidden window keeps its state current and draws nothing
        //
        // Occlusion is injected as winit would deliver it on X11; a window
        // manager would be needed to iconify for real, and Xvfb with openbox
        // has one but a developer's private Xwayland does not. The timer path
        // is driven as the loop drives it: a `ResumeTimeReached` wake, then
        // `about_to_wait`.
        {
            app.window_event(event_loop, window, WindowEvent::Occluded(true));
            let managed = app.wm.get_by_winit_mut(window).expect("the window");
            assert!(managed.redraw.is_hidden(), "an occluded window is hidden");

            // The first redraw is the frame owed on the way to hidden: it
            // renders. Every later one runs the non-visual frame only, so a
            // paint mark survives it.
            app.window_event(event_loop, window, WindowEvent::RedrawRequested);
            let managed = app.wm.get_by_winit_mut(window).expect("the window");
            let root = managed.tree.roots()[0];
            managed.tree.mark_needs_paint(root);
            let last_frame = Instant::now();
            app.window_event(event_loop, window, WindowEvent::RedrawRequested);
            assert!(
                app.wm.windows_map()[&window].tree.needs_paint(),
                "a hidden window must not render past its transition frame"
            );

            // A due timer, and nothing asking for a frame by hand. The window
            // wakes the loop at the hidden interval after its last frame, no
            // sooner and no later. (Its own deadline, not the loop's: the
            // windows (e) and (f) opened are still there, waiting for redraws
            // this callback never lets winit deliver.)
            let past = Instant::now() - Duration::from_millis(50);
            let managed = app.wm.get_by_winit_mut(window).expect("the window");
            managed.tree.request_wake_at(past);
            let wake = managed
                .wake_deadline(Instant::now())
                .expect("a hidden window's due timer must wake the loop");
            assert!(
                wake >= last_frame + TICK_INTERVAL,
                "a hidden window is ticked no faster than its interval"
            );
            assert!(
                wake <= Instant::now() + TICK_INTERVAL,
                "and its hold runs from its last frame, not from each computation"
            );

            // At that wake the timer is found due and becomes a tick, which
            // lays out (consuming the wake) and does not render. Testing the
            // due timer against the held deadline instead of the tree's own
            // finds the window never due, and reddens this.
            std::thread::sleep(wake.saturating_duration_since(Instant::now()));
            app.new_events(
                event_loop,
                StartCause::ResumeTimeReached {
                    start: Instant::now(),
                    requested_resume: wake,
                },
            );
            app.about_to_wait(event_loop);
            let managed = app.wm.get_by_winit_mut(window).expect("the window");
            assert!(
                managed.tree.next_timer_deadline().is_none_or(|t| t > past),
                "the hidden window's due timer ran a tick, whose layout consumed it"
            );
            assert!(managed.tree.needs_paint(), "the tick drew nothing");

            // A request right after that tick, as any event can make, is held
            // to the interval: the tick it asks for does not run yet, and the
            // loop wakes for it when the interval is up.
            let ticked_at = Instant::now();
            let past = ticked_at - Duration::from_millis(10);
            managed.tree.request_wake_at(past);
            managed.request_redraw();
            app.about_to_wait(event_loop);
            let managed = app.wm.get_by_winit_mut(window).expect("the window");
            assert!(
                managed
                    .tree
                    .next_timer_deadline()
                    .is_some_and(|t| t <= past),
                "a hidden window ticks at most once per interval, whatever asks"
            );
            let held = managed
                .wake_deadline(Instant::now())
                .expect("a held tick must not be lost");
            assert!(
                held > ticked_at && held <= Instant::now() + TICK_INTERVAL,
                "the held tick wakes the loop when the interval is up"
            );

            // Shown again, the window asks for a redraw, even if a probe had
            // also read it as minimised: a restore without focus sends no
            // `Focused(true)` or `Resized` to clear that.
            app.wm
                .get_by_winit_mut(window)
                .expect("the window")
                .minimized = true;
            app.window_event(event_loop, window, WindowEvent::Occluded(false));
            let managed = app.wm.get_by_winit_mut(window).expect("the window");
            assert!(
                !managed.redraw.is_hidden(),
                "a window reported visible is shown"
            );
            assert!(
                managed.redraw.awaits_redraw(),
                "the reveal asks winit for a redraw"
            );
            app.window_event(event_loop, window, WindowEvent::RedrawRequested);
        }

        // -- (i) a window whose redraw is withheld keeps its state current
        //
        // What a Wayland compositor does to a window it does not show: the
        // redraw requested stays undelivered. winit on X11 never withholds
        // one, so the stamp is made directly, as if the request had been made
        // long enough ago, and winit is not asked.
        {
            std::thread::sleep(TICK_INTERVAL);
            let past = Instant::now() - Duration::from_millis(10);
            let managed = app.wm.get_by_winit_mut(window).expect("the window");
            assert!(!managed.redraw.is_hidden());
            // Whatever the reveal frame asked for is let go first, so the
            // stamp below is the request's first.
            managed.redraw.delivered();
            managed
                .redraw
                .request_with(Instant::now() - WITHHELD_AFTER, || {});
            managed.tree.request_wake_at(past);
            let root = managed.tree.roots()[0];
            managed.tree.mark_needs_paint(root);
            // A window command waits for `post_event`, which `about_to_wait`
            // does not run on its own: only a tick that ran does.
            managed
                .state
                .title()
                .set("teksilo winit-loop test (ticked)".to_owned());
            app.about_to_wait(event_loop);
            let managed = app.wm.get_by_winit_mut(window).expect("the window");
            assert!(
                managed.tree.next_timer_deadline().is_none_or(|t| t > past),
                "a withheld window still runs a tick, whose layout consumed the wake"
            );
            // The tick ended in `post_event`, whose cross-window pass skips a
            // window that draws nothing: asking it again for its paint would
            // re-arm its tick after every one.
            assert!(
                !managed
                    .redraw
                    .take_tick(Instant::now() + Duration::from_secs(1)),
                "a window that draws nothing is not asked again for its paint"
            );
            assert!(
                managed.redraw.awaits_redraw(),
                "the tick is not the withheld redraw"
            );
            assert!(
                managed.platform_window.is_hidden(),
                "the wake target knows the window draws nothing, so its draw \
             wakes are owed rather than lost in a request winit holds"
            );
            assert!(
                managed.state.drain_os_commands().is_empty(),
                "a tick ends in `post_event`, which applies what the window queued"
            );
            // Its redraw arrives at last and draws.
            app.window_event(event_loop, window, WindowEvent::RedrawRequested);
            assert!(!app.wm.windows_map()[&window].tree.needs_paint());
            assert!(
                !app.wm.windows_map()[&window].platform_window.is_hidden(),
                "drawing again, it takes draw wakes again"
            );
        }

        // -- (j) an accessibility handler's wake reaches a window that draws
        // nothing, and is the framework's alone
        //
        // Posted as the handlers post it. On a hidden window it asks for a
        // tick through the gate; no app event handler sees it.
        {
            app.window_event(event_loop, window, WindowEvent::Occluded(true));
            app.window_event(event_loop, window, WindowEvent::RedrawRequested);
            let seen_before = app_events_seen.get();
            app.user_event(
                event_loop,
                AppEvent::External(Box::new(WindowWake {
                    window,
                    kind: WakeKind::Layout,
                })),
            );
            assert_eq!(
                app_events_seen.get(),
                seen_before,
                "the accessibility wake is not an app event"
            );
            let managed = app.wm.get_by_winit_mut(window).expect("the window");
            assert!(
                managed.redraw.take_tick(Instant::now() + TICK_INTERVAL),
                "it asked the hidden window for a tick"
            );
            app.window_event(event_loop, window, WindowEvent::Occluded(false));
            app.window_event(event_loop, window, WindowEvent::RedrawRequested);
        }

        // -- (k) a posted window wake is the framework's alone, and a draw wake
        // to a window that draws nothing is owed, not ticked
        //
        // Taking the interception below the app's handler, or answering a draw
        // wake with a gated request instead of deferring it, reddens this.
        {
            let seen_before = app_events_seen.get();
            for kind in [WakeKind::Draw, WakeKind::Layout] {
                app.user_event(
                    event_loop,
                    AppEvent::External(Box::new(WindowWake { window, kind })),
                );
            }
            assert_eq!(
                app_events_seen.get(),
                seen_before,
                "a window wake never reaches on_app_event"
            );
            assert!(
                app.wm.windows_map()[&window].redraw.awaits_redraw(),
                "a shown window answers with a redraw request"
            );

            app.window_event(event_loop, window, WindowEvent::Occluded(true));
            app.window_event(event_loop, window, WindowEvent::RedrawRequested);
            let far = Instant::now() + Duration::from_secs(60);
            let managed = app.wm.get_by_winit_mut(window).expect("the window");
            let _ = managed.redraw.take_tick(far);
            let dropped = managed.platform_window.live_wake_stats().dropped_hidden;
            app.user_event(
                event_loop,
                AppEvent::External(Box::new(WindowWake {
                    window,
                    kind: WakeKind::Draw,
                })),
            );
            let managed = app.wm.get_by_winit_mut(window).expect("the window");
            assert_eq!(
                managed.platform_window.live_wake_stats().dropped_hidden,
                dropped + 1,
                "a draw wake to a window that draws nothing is owed for later"
            );
            assert!(
                !managed.redraw.take_tick(far),
                "and asks for no tick: it changes nothing the window keeps current"
            );
            app.window_event(event_loop, window, WindowEvent::Occluded(false));
            app.window_event(event_loop, window, WindowEvent::RedrawRequested);
        }

        // -- (u) nothing on screen can be seen: every window hides, a window
        // opened meanwhile is born hidden, and each shows again with a redraw
        //
        // What the macOS session watch hears (the displays asleep, the screen
        // locked, the session switched out) is applied as the loop applies
        // it; the watch exists on macOS alone, so here it always reads as
        // present. Taking `session_away` out of `hidden`, or not handing a new
        // window the manager's state, reddens this.
        {
            let start = Instant::now();
            app.wm.set_session_away(true, start);
            assert!(
                app.wm.windows_map()[&window].redraw.is_hidden(),
                "away, a shown window is hidden"
            );
            let away_id = app.wm.create_window(
                WindowConfig::new()
                    .title("teksilo loop test: away")
                    .size(200, 100),
                event_loop,
            );
            let away = app
                .wm
                .winit_id_for_teksilo(away_id)
                .expect("the window was just created");
            assert!(
                app.wm.windows_map()[&away].hidden(),
                "a window opened while away is born hidden"
            );
            // Its first frame is the one owed on the way to hidden, as for a
            // window created minimised; then it draws nothing.
            app.window_event(event_loop, away, WindowEvent::RedrawRequested);
            assert!(app.wm.windows_map()[&away].redraw.is_hidden());

            // While away the loop rereads the session, no sooner than the
            // interval, and a reading that finds it present ends it.
            assert_eq!(
                app.wm.session_deadline(),
                Some(start + SESSION_RECHECK_INTERVAL)
            );
            app.wm.recheck_session(start + SESSION_RECHECK_INTERVAL / 2);
            assert!(
                app.wm.windows_map()[&window].redraw.is_hidden(),
                "no reading before the interval"
            );
            app.wm.recheck_session(start + SESSION_RECHECK_INTERVAL);
            assert_eq!(app.wm.session_deadline(), None);
            for id in [window, away] {
                let managed = &app.wm.windows_map()[&id];
                assert!(
                    !managed.redraw.is_hidden(),
                    "present again, every window is shown"
                );
                assert!(
                    managed.redraw.awaits_redraw(),
                    "and asks for the redraw a reveal owes"
                );
                app.window_event(event_loop, id, WindowEvent::RedrawRequested);
            }

            // The watch's event is the framework's alone, and is answered by
            // reading the watch.
            app.wm.set_session_away(true, Instant::now());
            let seen_before = app_events_seen.get();
            app.user_event(event_loop, AppEvent::External(Box::new(SessionChanged)));
            assert_eq!(
                app_events_seen.get(),
                seen_before,
                "a session change never reaches on_app_event"
            );
            assert!(
                !app.wm.windows_map()[&window].redraw.is_hidden(),
                "it reads the watch, which here says present"
            );
            app.window_event(event_loop, window, WindowEvent::RedrawRequested);
            app.wm.close_window(away_id);
        }

        // -- (l) the window's waker is installed before its root is built
        //
        // So a source a widget attaches in `build()` already wakes the window.
        // Installing it after the root builder reddens this.
        {
            let managed = &app.wm.windows_map()[&window];
            let installed = managed.platform_window.redraw_waker();
            assert_eq!(
                waker_at_build.get(),
                Arc::as_ptr(&installed) as *const () as usize,
                "the root builder saw the window's own waker"
            );
            *saved.borrow_mut() = Some(installed);
        }

        // -- (m) the routes, as the X11 backend gets them: a draw wake asks
        // winit directly and posts nothing; a burst of state wakes posts once
        //
        // Taking the state route out leaves nothing posted.
        {
            let managed = &app.wm.windows_map()[&window];
            let waker = managed.platform_window.redraw_waker();
            assert!(!waker.is_hidden());
            let before = managed.platform_window.live_wake_stats().wakes;
            let _ = managed.platform_window.take_posted_wake(WakeKind::Layout);
            std::thread::spawn(move || {
                for _ in 0..100 {
                    waker.wake(WakeKind::Draw);
                    waker.wake(WakeKind::Layout);
                }
            })
            .join()
            .expect("waking a window from another thread");
            assert_eq!(
                managed.platform_window.live_wake_stats().wakes,
                before + 200
            );
            assert!(
                !managed.platform_window.take_posted_wake(WakeKind::Draw),
                "no draw wake is posted on X11"
            );
            assert!(
                managed.platform_window.take_posted_wake(WakeKind::Layout),
                "the state wakes posted"
            );
            assert!(
                !managed.platform_window.take_posted_wake(WakeKind::Layout),
                "once for the burst"
            );
        }

        // -- (o) a state wake to a window that draws asks for a tick, not a
        // redraw
        //
        // What it carries may change nothing on screen (a terminal printing in
        // a background tab); a redraw would draw and present the same frame.
        // The tick still lays out. Answering with a redraw request reddens the
        // first assertion.
        {
            std::thread::sleep(TICK_INTERVAL);
            let past = Instant::now() - Duration::from_millis(10);
            let managed = app.wm.get_by_winit_mut(window).expect("the window");
            managed.redraw.delivered();
            managed.tree.request_wake_at(past);
            app.user_event(
                event_loop,
                AppEvent::External(Box::new(WindowWake {
                    window,
                    kind: WakeKind::Layout,
                })),
            );
            let managed = &app.wm.windows_map()[&window];
            assert!(
                !managed.redraw.awaits_redraw(),
                "a state wake asks winit for no redraw"
            );
            app.about_to_wait(event_loop);
            let managed = &app.wm.windows_map()[&window];
            assert!(
                managed.tree.next_timer_deadline().is_none_or(|t| t > past),
                "the state tick laid out, which consumed the due wake"
            );
            assert!(!managed.redraw.awaits_redraw(), "and drew nothing");
        }

        // -- (p) a screenshot shows a live picture's latest commit, and is not
        // one of the window's frames
        //
        // Through `capture_offscreen`, the path the automation bridge takes.
        // Rendering it with `render` rather than `render_capture` counts the
        // capture as a frame drawn and a frame displayed, which reddens this.
        {
            let (source, writer) = solid_source(16, 12, [255, 0, 0, 255]);
            let picture = live_window(app, event_loop, "teksilo loop test: live", &source);
            let first = picture_stats(app, picture);
            assert_eq!(
                (first.attachment.frames_drawn, first.attachment.uploads),
                (1, 1),
                "the window's first frame drew and uploaded the picture"
            );
            assert_eq!(source.displayed_generation(), 1);

            writer
                .write_frame(16, 12, &solid(16, 12, [0, 0, 255, 255]), 16 * 4)
                .expect("a blue frame");
            let managed = app.wm.get_by_winit_mut(picture).expect("the live window");
            let root = managed.tree.roots()[0];
            let scale = managed.tree.device_scale_factor();
            let b = managed.tree.bounds(root);
            let crop = Rect::new(b.x * scale, b.y * scale, b.width * scale, b.height * scale);
            let frame = managed.tree.render();
            let shot = managed
                .platform_window
                .capture_offscreen(&frame, [0.0; 4], Some(crop))
                .expect("the window's device reads back");
            assert_eq!(
                (shot.region.x, shot.region.y, shot.width, shot.height),
                (
                    crop.x.floor() as u32,
                    crop.y.floor() as u32,
                    (crop.x + crop.width).ceil() as u32 - crop.x.floor() as u32,
                    (crop.y + crop.height).ceil() as u32 - crop.y.floor() as u32
                ),
                "the capture is the widget's box, in surface pixels"
            );
            assert_eq!(shot.rgba.len(), (shot.width * shot.height * 4) as usize);
            let centre = ((shot.height / 2 * shot.width + shot.width / 2) * 4) as usize;
            assert_eq!(
                &shot.rgba[centre..centre + 4],
                &[0, 0, 255, 255],
                "the screenshot shows the commit no frame has drawn yet"
            );
            let captured = picture_stats(app, picture);
            assert_eq!(captured.attachment.captures, 1);
            assert_eq!(
                captured.attachment.frames_drawn, 1,
                "a capture is not a frame drawn"
            );
            assert_eq!(captured.attachment.uploads, 2);
            assert_eq!(
                source.displayed_generation(),
                1,
                "nor a frame displayed: the producer's commit 2 is not on screen"
            );

            // The window's next frame draws the texture the capture filled.
            app.window_event(event_loop, picture, WindowEvent::RedrawRequested);
            let shown = picture_stats(app, picture);
            assert_eq!(shown.attachment.frames_drawn, 2);
            assert_eq!(shown.attachment.uploads, 2, "nothing left to upload");
            assert_eq!(source.displayed_generation(), 2);
            assert_eq!(
                app.wm.windows_map()[&picture]
                    .platform_window
                    .live_texture_stats()
                    .textures,
                1
            );

            // -- (q) the window follows its display's refresh rate
            //
            // A move may change displays: it reads the rate again. Taking the
            // read out of the `Moved` arm reddens this, on a display that
            // reports a rate.
            let managed = app.wm.get_by_winit_mut(picture).expect("the live window");
            managed
                .platform_window
                .renderer_mut()
                .expect("a GPU")
                .set_live_refresh_interval(Duration::from_secs(1));
            app.window_event(
                event_loop,
                picture,
                WindowEvent::Moved(winit::dpi::PhysicalPosition::new(0, 0)),
            );
            let managed = &app.wm.windows_map()[&picture];
            let rate = managed
                .platform_window
                .window()
                .current_monitor()
                .and_then(|monitor| monitor.refresh_rate_millihertz());
            let renderer = managed.platform_window.renderer().expect("a GPU");
            let interval = renderer.live_refresh_interval();
            match rate {
                Some(millihertz) => assert_eq!(
                    interval,
                    Duration::from_nanos(
                        1_000_000_000_000 / u64::from(millihertz.clamp(20_000, 1_000_000))
                    ),
                    "one refresh of the display the window is on"
                ),
                None => assert_eq!(
                    interval,
                    Duration::from_secs(1),
                    "a display that reports no rate keeps the last one"
                ),
            }

            // -- (t) the automation bridge's live-image stats and screenshot
            //
            // Through the bridge's own route. Taking the window's half out of
            // the stats, or the record out of the screenshot, reddens this.
            #[cfg(all(feature = "automation", debug_assertions))]
            bridge_live_image_claims(app, event_loop, picture, &writer);

            let teksilo_id = app.wm.windows_map()[&picture].teksilo_id;
            app.wm.close_window(teksilo_id);
            drop(writer);
        }

        // -- (au) the GPU is lost under every window
        //
        // The first window to draw makes them all let go of it, a hidden one
        // too, before it opens another; each window then gets its text, its
        // live picture and its text contrast back at its own next frame.
        // Leaving the hidden window out of `recover_gpu`, or its reset of the
        // atlas version or of the contrast, reddens this.
        {
            let (source, writer) = solid_source(16, 12, [255, 0, 0, 255]);
            let picture = live_window(app, event_loop, "teksilo loop test: lost", &source);
            let hidden = live_window(app, event_loop, "teksilo loop test: lost, hidden", &source);
            let managed = app.wm.get_by_winit_mut(hidden).expect("the hidden window");
            managed.occluded = true;
            managed.sync_hidden();
            // The frame it owes on its way to hidden.
            app.window_event(event_loop, hidden, WindowEvent::RedrawRequested);
            let text = {
                let id = app.wm.create_window(
                    WindowConfig::new()
                        .title("teksilo loop test: lost, text")
                        .size(200, 150)
                        .root(|tree, _state| {
                            tree.add(teksilo_widgets::primitives::TextWidget::new(
                                teksilo_i18n::lit!("Glyphs"),
                            ))
                        }),
                    event_loop,
                );
                app.wm.winit_id_for_teksilo(id).expect("just created")
            };
            let draw = |app: &mut TeksiloAppHandler, id: WindowId| {
                let managed = app.wm.get_by_winit_mut(id).expect("an open window");
                managed.occluded = false;
                managed.minimized = false;
                managed.sync_hidden();
                managed.redraw.delivered();
                app.window_event(event_loop, id, WindowEvent::RedrawRequested);
            };
            let shot = |app: &mut TeksiloAppHandler, id: WindowId| {
                let managed = app.wm.get_by_winit_mut(id).expect("an open window");
                let frame = managed.tree.render();
                managed
                    .platform_window
                    .capture_offscreen(&frame, [0.0; 4], None)
                    .expect("the window's device reads back")
                    .rgba
            };
            let has_gpu = |app: &TeksiloAppHandler, id: WindowId| {
                app.wm.windows_map()[&id].platform_window.has_gpu()
            };
            let asked = |app: &TeksiloAppHandler, id: WindowId| {
                let renderer = app.wm.windows_map()[&id].platform_window.renderer();
                renderer.is_some_and(|r| r.device().features().contains(ASKED))
            };
            assert!(asked(app, picture), "(aw) the GPU has what was asked for");
            draw(app, text);
            let written = shot(app, text);
            assert!(
                written.chunks(4).any(|p| p != &written[..4]),
                "sanity: the text shows"
            );
            let contrast_before = text_contrast_of(app);

            app.wm.windows_map()[&picture]
                .platform_window
                .lose_gpu_for_testing();
            let deadline = Instant::now() + Duration::from_secs(5);
            while has_gpu(app, picture) {
                assert!(Instant::now() < deadline, "the loss is never reported");
                std::thread::sleep(Duration::from_millis(1));
            }
            for id in [window, hidden, text] {
                assert!(!has_gpu(app, id), "one device for every window");
            }
            let drawn = picture_stats(app, picture).attachment.frames_drawn;
            draw(app, picture);
            assert!(has_gpu(app, picture), "the window opened another");
            assert!(asked(app, picture), "(aw) and so has the next one");
            assert_eq!(
                picture_stats(app, picture).attachment.frames_drawn,
                drawn + 1,
                "and drew in the same frame"
            );
            let centre = (75 * 200 + 100) * 4;
            assert_eq!(shot(app, picture)[centre..centre + 4], [255, 0, 0, 255]);
            for id in [window, hidden, text] {
                assert!(
                    app.wm.windows_map()[&id]
                        .platform_window
                        .renderer()
                        .is_none(),
                    "nothing of the lost device is left"
                );
            }

            draw(app, text);
            assert!(has_gpu(app, text));
            assert!(shot(app, text) == written, "its text is back");
            draw(app, window);
            assert_eq!(text_contrast_of(app), contrast_before);
            draw(app, hidden);
            assert!(has_gpu(app, hidden), "and the hidden one, once shown");

            // Lost again at once: a frame asks for nothing yet, a window can
            // be created meanwhile, and both draw when the wait is over.
            app.wm.windows_map()[&picture]
                .platform_window
                .lose_gpu_for_testing();
            while has_gpu(app, picture) {
                std::thread::sleep(Duration::from_millis(1));
            }
            let lost_at = Instant::now();
            let managed = app.wm.get_by_winit_mut(picture).expect("the live window");
            managed.tree.invalidate_all_paints();
            draw(app, picture);
            assert!(!has_gpu(app, picture), "a second loss waits");
            assert!(
                !app.wm.windows_map()[&picture].tree.needs_redraw(),
                "and asks for no frame meanwhile, or the loop would spin"
            );
            let late = live_window(app, event_loop, "teksilo loop test: late", &source);
            assert!(!has_gpu(app, late));
            app.wm
                .get_by_winit_mut(picture)
                .expect("the live window")
                .platform_window
                .resize(winit::dpi::PhysicalSize::new(120, 90));
            while !has_gpu(app, picture) {
                assert!(lost_at.elapsed() < Duration::from_secs(30), "never opened");
                std::thread::sleep(Duration::from_millis(100));
                draw(app, picture);
            }
            assert!(lost_at.elapsed() >= Duration::from_secs(4));
            assert_eq!(
                shot(app, picture).len(),
                120 * 90 * 4,
                "at the size it was given without a surface"
            );
            for id in [window, hidden, text, late] {
                draw(app, id);
                assert!(has_gpu(app, id));
            }
            for id in [picture, hidden, text, late] {
                let id = app.wm.windows_map()[&id].teksilo_id;
                app.wm.close_window(id);
            }
            // The windows of the claims around this one were asked to draw too.
            let others: Vec<_> = app.wm.windows_map().keys().copied().collect();
            for id in others {
                app.window_event(event_loop, id, WindowEvent::RedrawRequested);
            }
            drop(writer);
        }

        // -- (r) a window closing while its picture's producer commits at
        // full speed, and the textures it held freed without a frame
        //
        // The tree goes with the window, so its attachment detaches and the
        // producer's commits wake nobody. Its renderer goes too and flags the
        // device; the loop polls it until the GPU has freed the textures, and
        // draws nothing for it. Taking the GPU's turn out of `about_to_wait`
        // leaves the device flagged forever; taking the reclaim term out of
        // the control flow lets the loop sleep with it flagged.
        {
            let (source, writer) = solid_source(32, 24, [0, 255, 0, 255]);
            let closing = live_window(app, event_loop, "teksilo loop test: closing", &source);
            assert_eq!(picture_stats(app, closing).attachment.frames_drawn, 1);
            let stop = Arc::new(AtomicBool::new(false));
            let producer = flood(writer, stop.clone());
            let started = source.generation();
            while source.generation() < started + 50 {
                std::thread::yield_now();
            }
            // Every reclaim already recorded is polled empty first, so the
            // count below is this close's.
            while teksilo_render::poll_gpu_reclaim() {
                std::thread::sleep(Duration::from_millis(1));
            }
            let teksilo_id = app.wm.windows_map()[&closing].teksilo_id;
            app.wm.close_window(teksilo_id);
            let stats = source.stats();
            assert_eq!(
                (stats.attachments, stats.observed_attachments),
                (0, 0),
                "the closed window's attachment detached"
            );
            let wakes = stats.wakes;
            let after_close = source.generation();
            while source.generation() < after_close + 100 {
                std::thread::yield_now();
            }
            assert_eq!(
                source.stats().wakes,
                wakes,
                "commits after the close wake nobody"
            );
            assert_eq!(
                teksilo_render::gpu_reclaim::pending_reclaims(),
                1,
                "the closed window's renderer flagged its device"
            );

            // The reclaim term, alone: with the poll reporting textures
            // still on the GPU, the loop wakes within the poll interval, and
            // without it, nothing else would wake it that soon.
            app.next_gpu_turn = |_| None;
            let before = Instant::now();
            app.update_control_flow(event_loop);
            if let ControlFlow::WaitUntil(t) = event_loop.control_flow() {
                assert!(
                    t > before + POLL_INTERVAL,
                    "sanity: nothing else wakes the loop within the poll interval"
                );
            }
            app.next_gpu_turn = |now| Some(now + POLL_INTERVAL);
            app.update_control_flow(event_loop);
            let after = Instant::now();
            match event_loop.control_flow() {
                ControlFlow::WaitUntil(t) => assert!(
                    t <= after + POLL_INTERVAL,
                    "textures waiting to be freed wake the loop to poll for them"
                ),
                other => panic!("expected a WaitUntil for the reclaim poll, got {other:?}"),
            }
            app.next_gpu_turn = teksilo_render::gpu_reclaim::next_gpu_turn;

            // The real poll, through the loop's own turn and no frame.
            let deadline = Instant::now() + Duration::from_secs(5);
            while teksilo_render::gpu_reclaim::pending_reclaims() != 0 {
                assert!(
                    Instant::now() < deadline,
                    "the loop never polled the closed window's textures free"
                );
                app.about_to_wait(event_loop);
                std::thread::sleep(Duration::from_millis(1));
            }
            stop.store(true, Ordering::Release);
            producer.join().expect("the producer outlived its window");

            // A texture kept for a view's next picture: the loop is back in
            // time to drop it, and not before.
            use teksilo_render::gpu_scratch::{KEPT_FOR, Scratch, ScratchKey, kept_scratches};
            let managed = app.wm.iter().next().expect("a window is open");
            let renderer = managed.platform_window.renderer().expect("it has a GPU");
            let key = ScratchKey {
                size: (8, 8),
                format: wgpu::TextureFormat::Depth32Float,
                samples: 4,
            };
            let scratch = Scratch::take(renderer.device_health(), renderer.device(), key);
            let kept_at = Instant::now();
            scratch.keep(None);
            while kept_scratches() != 0 {
                app.about_to_wait(event_loop);
                if kept_scratches() == 0 {
                    break;
                }
                match event_loop.control_flow() {
                    ControlFlow::WaitUntil(t) => {
                        assert!(
                            t <= kept_at + KEPT_FOR + POLL_INTERVAL,
                            "the loop sleeps past the moment the texture is due"
                        );
                        std::thread::sleep(t.saturating_duration_since(Instant::now()));
                    }
                    other => panic!("expected a WaitUntil for the kept texture, got {other:?}"),
                }
            }
            let kept = kept_at.elapsed();
            assert!(kept >= KEPT_FOR, "dropped after {kept:?}");
        }

        // -- (av) an answer of the GPU shows by itself
        //
        // `GpuFrame::read_back` and an exported picture answer from the GPU
        // turn of `about_to_wait`, where the application writes signals with
        // no window event around: nothing else brings a `post_event`, whose
        // sweep finds the windows that show them. Ignoring what `gpu_turn`
        // says leaves the redraw unasked. Leaving what waits out of
        // `next_gpu_turn` lets the loop sleep on it.
        {
            let read = teksilo_core::signal::Signal::new(0_u32);
            let shown = read.clone();
            let id = app.wm.create_window(
                WindowConfig::new()
                    .title("teksilo loop test: an answer")
                    .size(200, 120)
                    .root(move |tree, _state| {
                        tree.add(
                            teksilo_widgets::TextWidget::new(teksilo_i18n::lit!(""))
                                .text(shown.map(|read| read.to_string())),
                        )
                    }),
                event_loop,
            );
            let window = app.wm.winit_id_for_teksilo(id).expect("open");
            app.window_event(event_loop, window, WindowEvent::RedrawRequested);
            app.about_to_wait(event_loop);
            let managed = app.wm.get_by_winit_mut(window).expect("open");
            managed.redraw.delivered();
            app.about_to_wait(event_loop);
            assert!(
                !app.wm.windows_map()[&window].redraw.awaits_redraw(),
                "sanity: the window is at rest"
            );
            let renderer = app.wm.windows_map()[&window].platform_window.renderer();
            let renderer = renderer.expect("it has a GPU");
            let bytes = renderer.device().create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: 4,
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            renderer
                .queue()
                .write_buffer(&bytes, 0, &7_u32.to_ne_bytes());
            renderer.queue().submit([]);
            use teksilo_render::gpu_answers::{Kind, answer};
            let health = renderer.device_health();
            answer(health, renderer.device(), bytes, Kind::Bytes, {
                let read = read.clone();
                move |bytes| {
                    let bytes = bytes.expect("the GPU is there").try_into();
                    read.set(u32::from_ne_bytes(bytes.expect("four bytes")));
                }
            });
            app.update_control_flow(event_loop);
            let soon = Instant::now() + POLL_INTERVAL;
            assert!(
                matches!(event_loop.control_flow(), ControlFlow::WaitUntil(t) if t <= soon),
                "the loop looks for the answer: {:?}",
                event_loop.control_flow()
            );
            let deadline = Instant::now() + Duration::from_secs(5);
            while read.get() == 0 {
                assert!(Instant::now() < deadline, "the loop never gave the answer");
                app.about_to_wait(event_loop);
                std::thread::sleep(Duration::from_millis(1));
            }
            assert_eq!(read.get(), 7);
            assert!(
                app.wm.windows_map()[&window].redraw.awaits_redraw(),
                "and the window that shows what it wrote draws"
            );
            app.wm.close_window(id);
        }

        // -- (s) the loop ending while a producer commits: see after the loop
        {
            let (source, writer) = solid_source(32, 24, [255, 255, 0, 255]);
            let staying = live_window(app, event_loop, "teksilo loop test: exiting", &source);
            assert_eq!(picture_stats(app, staying).attachment.frames_drawn, 1);
            let stop = Arc::new(AtomicBool::new(false));
            let producer = flood(writer, stop.clone());
            *exit_flood_in.borrow_mut() = Some((source, stop, producer));
        }

        // -- (v) the window used last is the most recent, and one window at
        //    most keeps the focus flag
        //
        // Every window is born claiming focus, so this one and `window` both
        // claim it until the OS reports a focus. The window map is a
        // `HashMap`, so "the focused one" used to be whichever its hash order
        // put first. Deleting `note_window_focused` from `apply_os_focus`
        // leaves the window opened last as the most recent after the first
        // `Focused(true)`; deleting the `other_focus_claims` loop leaves both
        // windows claiming focus.
        let first = app.wm.windows_map()[&window].teksilo_id;
        let second = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: recency")
                .size(200, 120)
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        let second_winit = app
            .wm
            .winit_id_for_teksilo(second)
            .expect("the window was just created");
        assert_eq!(
            app.wm.most_recent_window(),
            Some(second),
            "the window opened last is the most recent"
        );
        assert!(
            app.wm.windows_map()[&second_winit].focused,
            "a window is born claiming focus"
        );
        app.window_event(event_loop, window, WindowEvent::Focused(true));
        assert_eq!(
            app.wm.most_recent_window(),
            Some(first),
            "a window the OS reports focused becomes the most recent"
        );
        let claims = |app: &TeksiloAppHandler| {
            [window, second_winit].map(|id| {
                let managed = &app.wm.windows_map()[&id];
                (managed.focused, managed.state.focused().get())
            })
        };
        assert_eq!(
            claims(app),
            [(true, true), (false, false)],
            "the window born claiming focus loses the claim, its `WindowState` \
         with it, once another window reports the focus"
        );
        app.window_event(event_loop, second_winit, WindowEvent::Focused(true));
        assert_eq!(app.wm.most_recent_window(), Some(second));
        assert_eq!(claims(app), [(false, false), (true, true)]);
        app.wm.close_window(second);
        assert_eq!(
            app.wm.most_recent_window(),
            Some(first),
            "closing the most recent window hands the role to the one used \
         before it"
        );

        // -- (w) `skip_taskbar` reaches the X server before the window maps
        //
        // The property is written before the first map; a window manager
        // keeps it (openbox in CI), and with none (a bare X server) nobody
        // touches it. Deleting the `skip_taskbar_before_show` call leaves the
        // first window without the state.
        {
            fn taskbar_state(app: &TeksiloAppHandler, id: crate::TeksiloWindowId) -> Vec<u32> {
                teksilo_platform::x11::ewmh::net_wm_state(xid(app, id)).expect("read _NET_WM_STATE")
            }

            let skip_atom = teksilo_platform::x11::X11Connection::open()
                .expect("connect to $DISPLAY")
                .atoms()
                .net_wm_state_skip_taskbar;
            let palette = app.wm.create_window(
                WindowConfig::new()
                    .title("teksilo loop test: skip taskbar")
                    .size(160, 100)
                    .skip_taskbar(true)
                    .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
                event_loop,
            );
            let listed = app.wm.create_window(
                WindowConfig::new()
                    .title("teksilo loop test: in the taskbar")
                    .size(160, 100)
                    .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
                event_loop,
            );
            assert!(
                taskbar_state(app, palette).contains(&skip_atom),
                "a window created with `skip_taskbar(true)` carries \
             _NET_WM_STATE_SKIP_TASKBAR"
            );
            assert!(
                !taskbar_state(app, listed).contains(&skip_atom),
                "a window created without it does not"
            );
            app.wm.close_window(palette);
            app.wm.close_window(listed);
        }

        // -- (af) two windows opened with one id
        //
        // Nothing refuses the second. Closing either used to drop the id,
        // leaving `find_window` blind to the window still open.
        {
            let twin = |app: &mut TeksiloAppHandler, title: &str| {
                app.wm.create_window(
                    WindowConfig::new()
                        .id("loop-twin")
                        .title(title)
                        .size(200, 120)
                        .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
                    event_loop,
                )
            };
            let older = twin(app, "teksilo loop test: twin 1");
            let newer = twin(app, "teksilo loop test: twin 2");
            assert_eq!(app.wm.find_window("loop-twin"), Some(newer), "the newer");
            app.wm.close_window(older);
            assert_eq!(
                app.wm.find_window("loop-twin"),
                Some(newer),
                "the older closing leaves the id with the newer"
            );
            app.wm.close_window(newer);
            assert_eq!(app.wm.find_window("loop-twin"), None);

            let older = twin(app, "teksilo loop test: twin 1");
            let newer = twin(app, "teksilo loop test: twin 2");
            app.wm.close_window(newer);
            assert_eq!(
                app.wm.find_window("loop-twin"),
                Some(older),
                "the newer closing hands the id to the window that still has it"
            );
            app.wm.close_window(older);
        }

        // -- (ag) a dialog is transient for its parent
        //
        // winit has no call for it on X11 (its `with_parent_window` creates
        // the dialog inside the parent), so `create_window` writes
        // `WM_TRANSIENT_FOR` itself. And from the parent's own handler: that
        // runs with its window out of the map, as `dispatch_in_window` takes
        // it out, and looking the parent up in the map alone left the dialog
        // unowned (its own taskbar entry on Windows) and not centred.
        {
            let parent = app.wm.create_window(
                WindowConfig::new()
                    .title("teksilo loop test: dialog parent")
                    .size(300, 200)
                    .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
                event_loop,
            );
            let parent_winit = app.wm.winit_id_for_teksilo(parent).expect("open");
            let current = app.wm.take_managed(parent_winit).expect("open");
            let dialog = {
                let mut ops = crate::window_manager::WindowOpsImpl::new(
                    &mut app.wm,
                    event_loop,
                    parent,
                    Some(current.platform_window.window_arc()),
                );
                teksilo_core::WindowOps::open_window(
                    &mut ops,
                    WindowConfig::new()
                        .title("teksilo loop test: dialog")
                        .size(120, 80)
                        .modal_to(parent)
                        .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
                )
            };
            app.wm.reinsert_managed(parent_winit, current);
            assert_eq!(
                teksilo_platform::x11::ewmh::transient_for(xid(app, dialog))
                    .expect("read WM_TRANSIENT_FOR"),
                Some(xid(app, parent)),
                "a dialog opened from its parent's handler is transient for the parent"
            );
            let from_outside = app.wm.create_window(
                WindowConfig::new()
                    .title("teksilo loop test: dialog from outside")
                    .size(120, 80)
                    .modal_to(parent)
                    .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
                event_loop,
            );
            assert_eq!(
                teksilo_platform::x11::ewmh::transient_for(xid(app, from_outside))
                    .expect("read WM_TRANSIENT_FOR"),
                Some(xid(app, parent)),
                "a dialog opened with its parent in the map is transient for it"
            );
            // A dialog window, which a window manager draws with no minimise
            // button of its own; its parent is not one.
            assert!(
                teksilo_platform::x11::ewmh::is_dialog_type(xid(app, from_outside))
                    .expect("read _NET_WM_WINDOW_TYPE"),
                "a modal window is a dialog to the window manager"
            );
            assert!(
                !teksilo_platform::x11::ewmh::is_dialog_type(xid(app, parent))
                    .expect("read _NET_WM_WINDOW_TYPE"),
                "an ordinary window is not a dialog"
            );
            // And a modal one (`_NET_WM_STATE_MODAL`, written before the
            // first map as GTK writes it), which a window manager keeps above
            // its parent. Leaving out `create_window`'s
            // `mark_modal_before_show` leaves the state out.
            let modal_atom = teksilo_platform::x11::X11Connection::open()
                .expect("connect to $DISPLAY")
                .atoms()
                .net_wm_state_modal;
            let state = |id| {
                teksilo_platform::x11::ewmh::net_wm_state(xid(app, id)).expect("read _NET_WM_STATE")
            };
            assert!(
                state(from_outside).contains(&modal_atom),
                "a modal window is modal to the window manager"
            );
            assert!(
                state(dialog).contains(&modal_atom),
                "also one opened from its parent's handler"
            );
            assert!(
                !state(parent).contains(&modal_atom),
                "an ordinary window is not modal"
            );
            app.wm.close_window(from_outside);
            app.wm.close_window(dialog);
            app.wm.close_window(parent);
        }

        // -- (al) closing a dialog's owner
        //
        // The owner's close button, while its dialog is up, raises the
        // dialog and closes nothing, as a window with a sheet on macOS or a
        // disabled owner on Windows does. A forced close of the owner closes
        // its dialog first: left open, the dialog kept the loop's window
        // count above zero with nothing to block, and its `modal_parents`
        // entry named a dead window. And a dialog the OS destroyed
        // (`Destroyed`; Windows destroys owned windows with their owner)
        // leaves the manager.
        {
            let open = |app: &mut TeksiloAppHandler, title: &str, owner| {
                let config = WindowConfig::new()
                    .title(title)
                    .size(160, 100)
                    .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false)));
                let config = match owner {
                    Some(owner) => config.modal_to(owner),
                    None => config,
                };
                app.wm.create_window(config, event_loop)
            };
            use crate::window_manager::activation_log::{self, Activation};
            let before = app.wm.window_count();
            let owner = open(app, "teksilo loop test: owner", None);
            let dialog = open(app, "teksilo loop test: owned dialog", Some(owner));
            let owner_winit = app.wm.winit_id_for_teksilo(owner).expect("open");
            let dialog_winit = app.wm.winit_id_for_teksilo(dialog).expect("open");
            // Refused as it is asked: nothing is queued, and the dialog is
            // raised. Deleting `request_close`'s refusal queues the close.
            // (Through the window's `CloseRequested` the refusal in
            // `process_pending`, run by the same event's `post_event`, would
            // still keep the window, so the request is made directly.)
            activation_log::take();
            app.wm.request_close(owner);
            assert!(
                !app.wm.is_closing(owner),
                "a close request on a window its dialog blocks is refused, not queued"
            );
            assert_eq!(
                activation_log::take(),
                [(dialog_winit, Activation::Raised)],
                "the refused close raises the dialog"
            );
            app.window_event(event_loop, owner_winit, WindowEvent::CloseRequested);
            app.wm.process_pending(event_loop);
            assert_eq!(
                app.wm.window_count(),
                before + 2,
                "a close request on a window its dialog blocks closes nothing"
            );
            assert_eq!(
                activation_log::take(),
                [(dialog_winit, Activation::Raised)],
                "and raises the dialog"
            );
            // Asked while the dialog's own close is queued, the owner's close
            // goes through `request_close`; the dialog's guard then vetoes,
            // and the owner's close is refused when it comes up. Deleting the
            // refusal in `process_pending` closes the owner, its dialog
            // with it.
            let vetoing = app.wm.create_window(
                WindowConfig::new()
                    .title("teksilo loop test: vetoing dialog")
                    .size(160, 100)
                    .modal_to(owner)
                    .on_close_requested(|_ctx| teksilo_core::CloseResponse::Veto)
                    .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
                event_loop,
            );
            let vetoing_winit = app.wm.winit_id_for_teksilo(vetoing).expect("open");
            app.wm.close_window(dialog);
            app.wm.request_close(vetoing);
            app.wm.request_close(owner);
            assert!(
                app.wm.is_closing(owner),
                "let through: its dialog is closing"
            );
            activation_log::take();
            app.wm.process_pending(event_loop);
            assert_eq!(
                app.wm.window_count(),
                before + 2,
                "the dialog vetoed its close, and the owner's is refused"
            );
            assert_eq!(
                activation_log::take(),
                [(vetoing_winit, Activation::Raised)],
                "the refused close raises the dialog"
            );
            app.wm.queue_close(owner);
            app.wm.process_pending(event_loop);
            assert_eq!(
                app.wm.window_count(),
                before,
                "closing the owner closes its dialog too"
            );
            assert!(app.wm.winit_id_for_teksilo(vetoing).is_none());

            let owner = open(app, "teksilo loop test: owner 2", None);
            let dialog = open(app, "teksilo loop test: destroyed dialog", Some(owner));
            let dialog_winit = app.wm.winit_id_for_teksilo(dialog).expect("open");
            app.window_event(event_loop, dialog_winit, WindowEvent::Destroyed);
            assert!(
                app.wm.winit_id_for_teksilo(dialog).is_none(),
                "a window the OS destroyed leaves the manager"
            );
            assert!(!app.wm.is_blocked(owner), "and no longer blocks its owner");
            app.wm.close_window(owner);
            assert_eq!(app.wm.window_count(), before);
        }

        // -- (b) a window blocked by a modal child
        //
        // Open a real modal over it, then hand the *parent* three events and
        // watch which of them survive the guard in `handle_window_event_inner`.
        let parent_id = app.wm.windows_map()[&window].teksilo_id;
        let modal_child = app.wm.create_window(
            WindowConfig::new()
                .title("modal")
                .size(200, 120)
                .modal_to(parent_id)
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        assert!(
            app.wm.is_blocked(parent_id),
            "the modal child should have blocked its parent"
        );

        // On macOS the dialog, key and with no menu of its own, shows its
        // owner's menu, not the application menu. Leaving out the window
        // manager's `set_window_owner` shows the application menu.
        {
            use teksilo_platform::native_menu::{
                MemoryNativeMenuBackend, NativeMenuHandle, NativeMenuSnapshot,
            };
            struct NoPoster;
            impl teksilo_core::AppEventPoster for NoPoster {
                fn post_subscription_event(
                    &self,
                    _: teksilo_core::SubscriptionId,
                    _: Box<dyn std::any::Any + Send>,
                ) {
                }
                fn post_external(&self, _: Box<dyn std::any::Any + Send>) {}
            }
            let template = app.wm.app_context_template().expect("a template");
            let handle = template
                .app_state::<NativeMenuHandle>()
                .cloned()
                .expect("the test app's native menu");
            let backend = template
                .app_state::<MemoryNativeMenuBackend>()
                .cloned()
                .expect("the test app's recording backend");
            handle.set_app_menu(
                NativeMenuSnapshot { roots: Vec::new() },
                Default::default(),
                Arc::new(NoPoster),
                true,
            );
            handle.set_window_menu(
                parent_id,
                NativeMenuSnapshot { roots: Vec::new() },
                Default::default(),
                Arc::new(NoPoster),
            );
            let dialog = app
                .wm
                .winit_id_for_teksilo(modal_child)
                .expect("the dialog is open");
            app.window_event(event_loop, dialog, WindowEvent::Focused(true));
            assert_eq!(
                backend.active_window(),
                Some(parent_id),
                "the key dialog shows its owner's menu"
            );
            handle.clear_window(parent_id);
        }

        // Input is swallowed: neither a motion sample nor a press reaches the
        // blocked parent's tree.
        recorder.borrow_mut().phases.clear();
        app.window_event(event_loop, window, cursor(150.0, 150.0));
        app.window_event(event_loop, window, click(ElementState::Pressed));
        app.window_event(event_loop, window, click(ElementState::Released));
        assert!(
            recorder.borrow().phases.is_empty(),
            "a blocked window must not deliver input to its widgets: {:?}",
            recorder.borrow().phases
        );

        // A click on the blocked window raises its modal child, and brings
        // it back first if it was minimised (a window manager may offer to):
        // winit's raise leaves a minimised window where it is. Raising
        // without restoring in `refocus_modal_child` leaves it minimised.
        app.wm
            .get_by_teksilo_mut(modal_child)
            .expect("the modal child")
            .minimized = true;
        app.window_event(event_loop, window, click(ElementState::Pressed));
        app.window_event(event_loop, window, click(ElementState::Released));
        assert!(
            !app.wm
                .get_by_teksilo_mut(modal_child)
                .expect("the modal child")
                .minimized,
            "a click on the blocked window brings back its minimised dialog"
        );
        // So does the blocked window taking the focus with no press reaching
        // it: a click on its title bar, Alt+Tab, its taskbar button, at the
        // end of the turn (on macOS a raise made inside the focus event left
        // the blocked window key). Deleting the `Focused` arm's
        // `note_focus_gained`, or the `refocus_after_turn` in
        // `about_to_wait`, leaves it minimised.
        app.wm
            .get_by_teksilo_mut(modal_child)
            .expect("the modal child")
            .minimized = true;
        app.window_event(event_loop, window, WindowEvent::Focused(true));
        assert!(
            app.wm
                .get_by_teksilo_mut(modal_child)
                .expect("the modal child")
                .minimized,
            "not inside the focus event"
        );
        app.about_to_wait(event_loop);
        assert!(
            !app.wm
                .get_by_teksilo_mut(modal_child)
                .expect("the modal child")
                .minimized,
            "the blocked window taking the focus brings back its minimised dialog"
        );

        // A raise the dialog could not take, hidden with the window it
        // blocks (macOS restores a child window after its parent's
        // animation), is owed: paid on the first sign it is shown again
        // while the application is active, dropped once no window of the
        // application has the focus (the user went elsewhere), and not paid
        // either when that sign comes while none has. Deleting the drop
        // from `about_to_wait` pays the third; deleting the check in
        // `note_dialog_sign` pays the second.
        {
            use crate::window_manager::DialogSign;
            use crate::window_manager::activation_log::{self, Activation};
            let dialog_winit = app.wm.winit_id_for_teksilo(modal_child).expect("open");
            let dialog_window = app.wm.windows_map()[&dialog_winit]
                .platform_window
                .window_arc();
            let was_focused: Vec<(WindowId, bool)> = app
                .wm
                .windows_map()
                .iter()
                .map(|(id, managed)| (*id, managed.focused))
                .collect();
            let set_app_active = |app: &mut TeksiloAppHandler, active: bool| {
                for (id, _) in &was_focused {
                    if let Some(managed) = app.wm.get_by_winit_mut(*id) {
                        managed.focused = active && *id == window;
                    }
                }
            };
            let owe = |app: &mut TeksiloAppHandler| {
                dialog_window.set_visible(false);
                app.wm.refocus_modal_child(parent_id);
                dialog_window.set_visible(true);
                activation_log::take();
            };
            set_app_active(app, true);
            owe(app);
            app.wm.note_dialog_sign(modal_child, DialogSign::Shown);
            assert_eq!(
                activation_log::take(),
                [(dialog_winit, Activation::Raised)],
                "an owed raise is paid while the application is active"
            );
            owe(app);
            set_app_active(app, false);
            app.wm.note_dialog_sign(modal_child, DialogSign::Shown);
            assert_eq!(
                activation_log::take(),
                [],
                "not with no window of the application focused"
            );
            set_app_active(app, true);
            owe(app);
            set_app_active(app, false);
            app.about_to_wait(event_loop);
            set_app_active(app, true);
            app.wm.note_dialog_sign(modal_child, DialogSign::Shown);
            assert_eq!(
                activation_log::take(),
                [],
                "dropped once the application was no longer active"
            );
            for (id, focused) in was_focused {
                if let Some(managed) = app.wm.get_by_winit_mut(id) {
                    managed.focused = focused;
                }
            }
        }

        // The dialog follows its owner, from what the manager knows of the
        // owner (the window-state watch keeps it, see the prelude's claim):
        // asked to minimise with it, but not counted minimised, so still
        // drawn, until its own state says the window manager did (the
        // watch's wake is not handled inside this step); restored and raised
        // with it. Deleting `about_to_wait`'s `follow_owners` raises nothing;
        // marking the dialog minimised as it is asked fails the first
        // assertion.
        //
        // The requests are real, so where a window manager runs (openbox in
        // CI) it answers them, in its own process and in its own time, and
        // openbox iconifies a transient from the top of its chain: the
        // owner goes with the dialog. Leaving the block before it has
        // answered both let the restore land after the `Resized` below,
        // which then read the owner as minimised and kept its size (CI, the
        // v0.28.1 and v0.29.0 tag runs). So the block waits for each answer;
        // with no window manager there is none to wait for.
        {
            use crate::window_manager::activation_log::{self, Activation};
            let dialog_winit = app.wm.winit_id_for_teksilo(modal_child).expect("open");
            let set_owner_minimised = |app: &mut TeksiloAppHandler, minimised: bool| {
                app.wm
                    .get_by_winit_mut(window)
                    .expect("the owner")
                    .minimized = minimised;
            };
            let dialog_minimised = |app: &mut TeksiloAppHandler| {
                app.wm
                    .get_by_teksilo_mut(modal_child)
                    .expect("the modal child")
                    .minimized
            };
            set_owner_minimised(app, true);
            app.about_to_wait(event_loop);
            assert!(
                !dialog_minimised(app),
                "a dialog asked to minimise with its owner counts as minimised only once \
             the window manager says it is"
            );
            let wm_runs = teksilo_platform::x11::ewmh::capabilities().ewmh_wm_present;
            if wm_runs {
                wait_for_window_manager(app, &[modal_child], true);
            }
            activation_log::take();
            set_owner_minimised(app, false);
            app.about_to_wait(event_loop);
            assert!(!dialog_minimised(app));
            if wm_runs {
                let owner = app.wm.teksilo_id_for_winit(window).expect("the owner");
                wait_for_window_manager(app, &[modal_child, owner], false);
            }
            assert_eq!(
                activation_log::take(),
                [(dialog_winit, Activation::Raised)],
                "a dialog comes back, in front, with the window it blocks"
            );
        }

        // Non-input still arrives: a `Resized` the blocked window never saw
        // would leave its surface and its `WindowState` at the old size.
        let before = app.wm.windows_map()[&window].state.size().get();
        let scale = app.wm.windows_map()[&window].platform_window.scale_factor();
        let grown = winit::dpi::PhysicalSize::new(
            ((before.0 + 40) as f64 * scale).round() as u32,
            ((before.1 + 30) as f64 * scale).round() as u32,
        );
        app.window_event(event_loop, window, WindowEvent::Resized(grown));
        let after = app.wm.windows_map()[&window].state.size().get();
        assert_eq!(
            after,
            (before.0 + 40, before.1 + 30),
            "a blocked window still has to hear the OS resize it — reverting \
         `BlockedDisposition::Deliver` to a swallow leaves it at {before:?}"
        );

        // -- (x) / (y) the quit policy, and the application-level quit
        //
        // Both need windows to come and go, and none of the windows open now
        // may go: (n) checks the wakers of the windows still open when
        // `exiting` runs, and (s) wants its producer's window alive then. So
        // they are taken out of the manager for the duration, which is what
        // a window dispatching an event is anyway, and put back at the end.
        let aside: Vec<_> = app.wm.windows_map().keys().copied().collect();
        let aside: Vec<_> = aside
            .into_iter()
            .map(|id| (id, app.wm.take_managed(id).expect("the window is open")))
            .collect();
        assert!(app.wm.is_empty());
        // Everything below turns the loop with no window open, which ends it
        // under the default policy before (x) and (y) are reached.
        app.quit_policy = crate::QuitPolicy::Explicit;

        // (z) The application tree's mount actions run with the window
        // operations: one opens a window, through the windowless sink, as an
        // application root opens the first window of an application started
        // with none. Dropping the application tree from
        // `process_pending_mount_actions` leaves no window.
        #[derive(Debug)]
        struct OpensAWindow;
        impl teksilo_core::widget::Widget for OpensAWindow {
            fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
                ctx.run_after_mount(|ctx| {
                    assert!(
                        ctx.window().is_none(),
                        "the application tree is no window's"
                    );
                    ctx.open_window(
                        WindowConfig::new()
                            .id("from-the-app-tree")
                            .title("teksilo loop test: from the app tree")
                            .size(160, 100)
                            .root(|tree, _state| {
                                tree.add(logging_leaf(&Default::default(), false))
                            }),
                    );
                });
                Vec::new()
            }
            fn layout_response(
                &self,
                proposal: SizeProposal,
                _ctx: &LayoutContext,
            ) -> LayoutResponse {
                proposal.resolve(0.0, 0.0).into()
            }
        }
        app.wm.install_app_tree(|tree| tree.add(OpensAWindow));
        app.process_pending_mount_actions(event_loop);
        let opened = app
            .wm
            .find_window("from-the-app-tree")
            .expect("the application tree's mount action opened a window");
        app.wm.close_window(opened);

        // (aa) The application tree is ticked: by `about_to_wait`, and by
        // the private wake its waker posts for content off the UI thread,
        // which the loop takes so the next one posts. Dropping the tick from
        // `about_to_wait` leaves the first rebuild undone; dropping the
        // wake's handling leaves the wake untaken, and every later one lost.
        #[derive(Debug)]
        struct Rebuilt(teksilo_core::signal::Signal<u32>, Rc<Cell<u32>>);
        impl teksilo_core::widget::Widget for Rebuilt {
            fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
                self.0
                    .bind_to(ctx.self_id(), ctx.binding_registry(), BindingLevel::Rebuild);
                self.1.set(self.1.get() + 1);
                Vec::new()
            }
            fn layout_response(
                &self,
                proposal: SizeProposal,
                _ctx: &LayoutContext,
            ) -> LayoutResponse {
                proposal.resolve(0.0, 0.0).into()
            }
        }
        let generation = teksilo_core::signal::Signal::new(0_u32);
        let builds = Rc::new(Cell::new(0_u32));
        {
            let (generation, builds) = (generation.clone(), builds.clone());
            app.wm
                .install_app_tree(move |tree| tree.add(Rebuilt(generation, builds)));
        }
        let built = builds.get();
        generation.set(1);
        app.about_to_wait(event_loop);
        assert_eq!(
            builds.get(),
            built + 1,
            "about_to_wait ticked the application tree"
        );

        let waker = app
            .wm
            .app_tree()
            .and_then(|tree| tree.redraw_waker().cloned())
            .expect("the application tree has a waker");
        waker.wake(WakeKind::Layout);
        generation.set(2);
        app.user_event(
            event_loop,
            AppEvent::External(Box::new(crate::app::AppTreeWake)),
        );
        assert_eq!(
            builds.get(),
            built + 2,
            "the wake ticked the application tree"
        );
        assert!(
            !app.wm.take_app_tree_wake(),
            "and the loop took it, so the tree's next wake posts again"
        );

        // (ab) An unclaimed external payload reaches `on_external_with_ctx`
        // in the application tree while no window is open, where the handler
        // opens one; with that window open, the next one runs in it. Making
        // `route_external_with_ctx` skip when no window is open leaves no
        // window.
        struct OpenFromOutside;
        let contexts: Rc<RefCell<Vec<Option<crate::TeksiloWindowId>>>> = Rc::default();
        app.external_ctx_handler = Some(Box::new({
            let contexts = contexts.clone();
            move |payload, ctx| {
                if !payload.is::<OpenFromOutside>() {
                    return false;
                }
                contexts
                    .borrow_mut()
                    .push(ctx.window().map(|state| state.id()));
                if ctx.find_window("from-outside").is_none() {
                    ctx.open_window(
                        WindowConfig::new()
                            .id("from-outside")
                            .title("teksilo loop test: from outside")
                            .size(160, 100)
                            .root(|tree, _state| {
                                tree.add(logging_leaf(&Default::default(), false))
                            }),
                    );
                }
                true
            }
        }));
        app.route_external_with_ctx(&OpenFromOutside, event_loop);
        let outside = app
            .wm
            .find_window("from-outside")
            .expect("the handler, run in the application tree, opened a window");
        app.route_external_with_ctx(&OpenFromOutside, event_loop);
        assert_eq!(
            *contexts.borrow(),
            [None, Some(outside)],
            "first in no window, then in the window it opened"
        );
        // (ae) A payload wrapped with an activation token: the handler sees
        // the payload, and the token waits for the first raise or open. Here
        // `open_window` takes it; with the window open, `focus_window` takes
        // the next one; one nothing takes is gone after `post_event`.
        // Removing the slot from `create_window` leaves the first token
        // waiting.
        app.wm.close_window(outside);
        let wrapped = |token: &str| crate::WithActivationToken::new(token, OpenFromOutside);
        app.external_ctx_handler = Some(Box::new(|payload, ctx| {
            assert!(
                payload.is::<OpenFromOutside>(),
                "the handler sees what is wrapped"
            );
            match ctx.find_window("from-outside") {
                Some(id) => ctx.focus_window(id),
                None => {
                    ctx.open_window(
                        WindowConfig::new()
                            .id("from-outside")
                            .title("teksilo loop test: from outside")
                            .size(160, 100)
                            .root(|tree, _state| {
                                tree.add(logging_leaf(&Default::default(), false))
                            }),
                    );
                }
            }
            true
        }));
        app.route_external_with_ctx(&wrapped("for-the-open"), event_loop);
        assert_eq!(
            app.wm.take_dispatch_activation_token(),
            None,
            "opening the window took the token"
        );
        app.route_external_with_ctx(&wrapped("for-the-raise"), event_loop);
        assert_eq!(
            app.wm.take_dispatch_activation_token(),
            None,
            "raising the open window took the token"
        );
        // A minimised window is brought back by `focus_window`, not raised
        // where it is: winit's raise leaves it minimised (and on macOS does
        // not activate the application). Dropping the restore from
        // `focus_window` leaves it minimised.
        let from_outside = app.wm.find_window("from-outside").expect("open");
        app.wm
            .get_by_teksilo_mut(from_outside)
            .expect("open")
            .minimized = true;
        app.route_external_with_ctx(&OpenFromOutside, event_loop);
        assert!(
            !app.wm.knows_minimised(from_outside),
            "focus_window restored the minimised window"
        );
        // A resize the window system applied at once reaches the surface and
        // the window's state without the `Resized` that reports it, which
        // macOS holds back while a quit waits on its reply to AppKit.
        // Without it the surface keeps its old size until that event.
        {
            let managed = app.wm.get_by_teksilo_mut(from_outside).expect("open");
            let (w, h) = managed.platform_window.surface_size();
            let grown = winit::dpi::PhysicalSize::new(w + 24, h + 16);
            managed.took_own_resize(grown);
            assert_eq!(
                managed.platform_window.surface_size(),
                (w + 24, h + 16),
                "the surface follows the resize at once"
            );
            let sf = managed.platform_window.scale_factor();
            assert_eq!(
                managed.state.size().get(),
                (
                    ((w + 24) as f64 / sf).round() as u32,
                    ((h + 16) as f64 / sf).round() as u32
                ),
                "and so does the window's state"
            );
        }
        app.external_ctx_handler = Some(Box::new(|_, _| true));
        app.route_external_with_ctx(&wrapped("for-nothing"), event_loop);
        assert_eq!(
            app.wm.take_dispatch_activation_token(),
            None,
            "once its handler returned, no window the framework opens can take it"
        );
        app.post_event(event_loop);
        assert_eq!(
            app.wm.take_dispatch_activation_token(),
            None,
            "an unused token does not outlive its turn"
        );
        app.external_ctx_handler = None;
        let outside = app.wm.find_window("from-outside").expect("opened above");
        app.wm.close_window(outside);

        // (ae) continued: the token crosses with an intent. The handler,
        // running in a window, sends an intent only the application tree
        // takes, whose action opens a window: that window takes the token,
        // after the handler returned. And `on_app_event` sees the payload
        // the token wraps. Not carrying the token on the intent leaves
        // `used_activation_tokens` empty.
        #[derive(Debug)]
        struct OpensFromApp;
        impl teksilo_core::widget::Widget for OpensFromApp {
            fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
                ctx.register_action_global(
                    teksilo_core::Action::new("app.open_from_token").on_invoke(|_, ctx| {
                        ctx.open_window(
                            WindowConfig::new()
                                .id("from-app")
                                .title("teksilo loop test: from the application tree")
                                .size(160, 100)
                                .root(|tree, _state| {
                                    tree.add(logging_leaf(&Default::default(), false))
                                }),
                        );
                    }),
                );
                Vec::new()
            }
            fn layout_response(
                &self,
                proposal: SizeProposal,
                _ctx: &LayoutContext,
            ) -> LayoutResponse {
                proposal.resolve(0.0, 0.0).into()
            }
        }
        app.wm.install_app_tree(|tree| tree.add(OpensFromApp));
        let host = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: token host")
                .size(160, 100)
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        app.external_ctx_handler = Some(Box::new(|payload, ctx| {
            assert!(payload.is::<OpenFromOutside>());
            assert!(ctx.window().is_some(), "runs in the open window");
            ctx.send_intent(teksilo_core::Intent::new("app.open_from_token"));
            true
        }));
        let heard: Rc<Cell<bool>> = Rc::default();
        app.app_event_handler = Some(Box::new({
            let heard = heard.clone();
            move |event| {
                if let AppEvent::External(payload) = event
                    && payload.is::<OpenFromOutside>()
                {
                    heard.set(true);
                }
            }
        }));
        app.wm.used_activation_tokens.clear();
        app.user_event(
            event_loop,
            AppEvent::External(Box::new(wrapped("for-the-application"))),
        );
        assert!(heard.get(), "on_app_event saw the wrapped payload");
        let from_app = app
            .wm
            .find_window("from-app")
            .expect("the application tree's action opened a window");
        assert_eq!(
            app.wm.used_activation_tokens,
            ["for-the-application"],
            "and that window took the token"
        );
        app.app_event_handler = None;
        app.external_ctx_handler = None;
        app.wm.close_window(from_app);
        app.wm.close_window(host);

        // (ah) The native application menu, the one macOS shows while no
        // window is open (and whenever the key window has no menu of its
        // own). What the application tree declares reaches it, with an App
        // menu whose Quit is routed even when none was declared. Its Quit
        // runs the action that takes its intent, and asks the application to
        // quit when nothing takes the intent or it has none, so ⌘Q never
        // goes dead. A row's action runs in the application tree and its
        // intent goes from the focused window's focus. Taking the sync out of
        // `post_event` leaves the declared row out of the native menu;
        // taking `quit_instead` out leaves no quit; routing the intent to the
        // application tree regardless of focus sends it past the window.
        {
            use teksilo_platform::native_menu::{
                MenuActionFn, NativeAppMenuEventPayload, NativeMenuActivation, NativeMenuHandle,
                NativeMenuNode, NativeMenuSnapshot, StandardMenuRole, StandardRoutedItem,
            };
            use teksilo_widgets::menu::{ApplicationMenuExt, MenuEntry, MenuModel};
            type Heard = Rc<std::cell::RefCell<Vec<&'static str>>>;
            struct NoPoster;
            impl teksilo_core::AppEventPoster for NoPoster {
                fn post_subscription_event(
                    &self,
                    _: teksilo_core::SubscriptionId,
                    _: Box<dyn std::any::Any + Send>,
                ) {
                }
                fn post_external(&self, _: Box<dyn std::any::Any + Send>) {}
            }
            /// Takes `test.app_quit` and `test.app_row`, and declares a
            /// menu holding `row`, with no App menu.
            struct AppRoot(Heard, MenuEntry);
            impl std::fmt::Debug for AppRoot {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    f.write_str("AppRoot")
                }
            }
            impl teksilo_core::widget::Widget for AppRoot {
                fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
                    for name in ["test.app_quit", "test.app_row"] {
                        let heard = self.0.clone();
                        ctx.register_action_global(teksilo_core::Action::new(name).on_invoke(
                            move |intent, _| {
                                heard.borrow_mut().push(if intent.name == "test.app_quit" {
                                    "quit action"
                                } else {
                                    "row in the application tree"
                                })
                            },
                        ));
                    }
                    let row = self.1.clone();
                    ctx.set_application_menu(
                        MenuModel::new().menu(teksilo_i18n::lit!("File"), |m| m.item(row)),
                    );
                    Vec::new()
                }
                fn layout_response(
                    &self,
                    proposal: SizeProposal,
                    _ctx: &LayoutContext,
                ) -> LayoutResponse {
                    proposal.resolve(0.0, 0.0).into()
                }
            }
            /// A window's root taking `test.app_row` and `test.window_quit`.
            #[derive(Debug)]
            struct Takes(Heard);
            impl teksilo_core::widget::Widget for Takes {
                fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
                    let heard = self.0.clone();
                    ctx.register_action(
                        teksilo_core::Action::new("test.app_row")
                            .on_invoke(move |_, _| heard.borrow_mut().push("row in the window")),
                    );
                    let heard = self.0.clone();
                    ctx.register_action(
                        teksilo_core::Action::new("test.window_quit")
                            .on_invoke(move |_, _| heard.borrow_mut().push("quit in the window")),
                    );
                    Vec::new()
                }
                fn layout_response(
                    &self,
                    proposal: SizeProposal,
                    _ctx: &LayoutContext,
                ) -> LayoutResponse {
                    proposal.resolve(10.0, 10.0).into()
                }
            }
            assert!(app.wm.is_empty(), "no window is open");
            let handle = app
                .wm
                .app_context_template()
                .and_then(|t| t.app_state::<NativeMenuHandle>().cloned())
                .expect("the test app has a native menu handle");
            let heard = Heard::default();
            let row = MenuEntry::new(teksilo_i18n::lit!("Row")).intent("test.app_row");
            let row_id = row.id();
            {
                let heard = heard.clone();
                app.wm
                    .install_app_tree(move |tree| tree.add(AppRoot(heard, row)));
            }
            app.post_event(event_loop);
            assert!(
                handle.app_activation(row_id).is_some(),
                "the declared row is in the native application menu"
            );

            // Quit, as the application menu would hold it: routed to an
            // intent the application tree takes, to one nobody takes, and to
            // none.
            let set_quit = |intent: Option<&'static str>| {
                let quit = teksilo_core::MenuItemId::next();
                handle.set_app_menu(
                    NativeMenuSnapshot {
                        roots: vec![NativeMenuNode::Standard {
                            role: StandardMenuRole::App,
                            labels: Default::default(),
                            quit_item: Some(StandardRoutedItem {
                                id: quit,
                                key_equiv: None,
                            }),
                            settings_item: None,
                        }],
                    },
                    [(
                        quit,
                        NativeMenuActivation {
                            intent,
                            action: None,
                            quits: true,
                        },
                    )]
                    .into_iter()
                    .collect(),
                    Arc::new(NoPoster),
                    true,
                );
                quit
            };
            let choose = |app: &mut TeksiloAppHandler, item| {
                app.user_event(
                    event_loop,
                    AppEvent::External(Box::new(NativeAppMenuEventPayload { item_id: item })),
                );
            };
            let quit = set_quit(Some("test.app_quit"));
            choose(app, quit);
            assert_eq!(*heard.borrow(), ["quit action"]);
            assert!(!app.wm.quit_in_progress(), "and the action owns the quit");
            // Routed directly rather than through `user_event`, so the quit is
            // not carried out (with no window it would end the loop) and can
            // be withdrawn.
            for intent in [Some("test.nobody_quits"), None] {
                let quit = set_quit(intent);
                let left = app.try_route_native_menu_payload(
                    Box::new(NativeAppMenuEventPayload { item_id: quit }),
                    event_loop,
                );
                assert!(left.is_ok(), "the payload is the native menu's");
                assert!(
                    app.wm.quit_in_progress(),
                    "Quit routed to {intent:?} asked the application to quit"
                );
                app.wm.cancel_quit();
            }
            assert_eq!(*heard.borrow(), ["quit action"], "nothing else ran");

            // A row: its action in the application tree, its intent from the
            // focused window, else in the application tree.
            heard.borrow_mut().clear();
            let item = teksilo_core::MenuItemId::next();
            let action: MenuActionFn = {
                let heard = heard.clone();
                Rc::new(move |ctx| {
                    heard.borrow_mut().push(if ctx.window().is_none() {
                        "action in the application tree"
                    } else {
                        "action in a window"
                    })
                })
            };
            handle.set_app_menu(
                NativeMenuSnapshot { roots: Vec::new() },
                [(
                    item,
                    NativeMenuActivation {
                        intent: Some("test.app_row"),
                        action: Some(action),
                        quits: false,
                    },
                )]
                .into_iter()
                .collect(),
                Arc::new(NoPoster),
                true,
            );
            choose(app, item);
            assert_eq!(
                *heard.borrow(),
                [
                    "action in the application tree",
                    "row in the application tree"
                ],
                "with no window focused"
            );
            heard.borrow_mut().clear();
            let window = {
                let heard = heard.clone();
                app.wm.create_window(
                    WindowConfig::new()
                        .title("teksilo loop test: key window")
                        .size(160, 100)
                        .root(move |tree, _state| tree.add(Takes(heard))),
                    event_loop,
                )
            };
            let window_winit = app.wm.winit_id_for_teksilo(window).expect("open");
            app.window_event(event_loop, window_winit, WindowEvent::Focused(true));
            assert_eq!(app.wm.focused_window(), Some(window), "precondition");
            choose(app, item);
            assert_eq!(
                *heard.borrow(),
                ["action in the application tree", "row in the window"],
                "with a window focused"
            );

            // A dialog presented in the key window keeps the bar's input, as
            // it keeps a key: the row's intent stops at the dialog, so the
            // window behind it does not take it and the application tree
            // does. Quit routed to an intent only that window takes asks the
            // application to quit instead. Letting the row's intent walk on
            // to the page runs "row in the window" and the window's quit.
            {
                use teksilo_core::overlay::{DismissBehavior, OverlayPlacement, OverlayRequest};
                use teksilo_core::widget_builder::WidgetBuilder;
                let tree = &mut app.wm.get_by_teksilo_mut(window).expect("open").tree;
                let anchor = tree.roots()[0];
                let field = tree.add(teksilo_widgets::primitives::Spacer::new().focusable(true));
                tree.show_overlay(OverlayRequest::new(
                    field,
                    anchor,
                    OverlayPlacement::Centered,
                    DismissBehavior::Manual,
                ));
                tree.layout(SizeProposal::exact(160.0, 100.0));
                tree.focus(field);
            }
            heard.borrow_mut().clear();
            choose(app, item);
            assert_eq!(
                *heard.borrow(),
                [
                    "action in the application tree",
                    "row in the application tree"
                ],
                "with a dialog open in the focused window"
            );
            let quit = set_quit(Some("test.window_quit"));
            let left = app.try_route_native_menu_payload(
                Box::new(NativeAppMenuEventPayload { item_id: quit }),
                event_loop,
            );
            assert!(left.is_ok());
            assert!(
                app.wm.quit_in_progress(),
                "Quit asked the application to quit over the dialog"
            );
            app.wm.cancel_quit();
            assert_eq!(
                *heard.borrow(),
                [
                    "action in the application tree",
                    "row in the application tree"
                ],
                "and nothing ran in the window"
            );
            app.wm.close_window(window);

            // (ak) Rows whose only effect is their intent grey out, each
            // turn, while nothing on their route takes it: here the
            // application tree, no window being open. Taking the refresh out
            // of `about_to_wait` leaves the row nobody takes enabled.
            let (taken, untaken) = (
                teksilo_core::MenuItemId::next(),
                teksilo_core::MenuItemId::next(),
            );
            let row = |id, title: &str| NativeMenuNode::Item {
                id,
                title: title.into(),
                key_equiv: None,
                enabled: true,
                visible: true,
                check: Default::default(),
            };
            let intent_only = |intent| NativeMenuActivation {
                intent: Some(intent),
                action: None,
                quits: false,
            };
            handle.set_app_menu(
                NativeMenuSnapshot {
                    roots: vec![NativeMenuNode::Submenu {
                        title: "File".into(),
                        children: vec![row(taken, "Taken"), row(untaken, "Untaken")],
                    }],
                },
                [
                    (taken, intent_only("test.app_row")),
                    (untaken, intent_only("test.nobody")),
                ]
                .into_iter()
                .collect(),
                Arc::new(NoPoster),
                true,
            );
            app.about_to_wait(event_loop);
            assert_eq!(handle.gated_enabled(taken), Some(true));
            assert_eq!(handle.gated_enabled(untaken), Some(false));
        }

        // (ai) A native menu item chosen while a window other than the one
        // whose menu it is has the OS focus (a secondary window with no menu
        // of its own, which macOS leaves the previous bar up for): its
        // `on_activate` runs in the menu's window, its intent in the focused
        // one. `try_route_native_menu_payload` choosing the menu's window
        // for the intent sends it to the owner's action instead.
        {
            use teksilo_platform::native_menu::{
                MenuActionFn, NativeMenuActivation, NativeMenuEventPayload, NativeMenuHandle,
                NativeMenuSnapshot,
            };
            type Heard = Rc<std::cell::RefCell<Vec<&'static str>>>;
            struct NoPoster;
            impl teksilo_core::AppEventPoster for NoPoster {
                fn post_subscription_event(
                    &self,
                    _: teksilo_core::SubscriptionId,
                    _: Box<dyn std::any::Any + Send>,
                ) {
                }
                fn post_external(&self, _: Box<dyn std::any::Any + Send>) {}
            }
            /// A window's root answering `test.native` with its name.
            #[derive(Debug)]
            struct Answers(&'static str, Heard);
            impl teksilo_core::widget::Widget for Answers {
                fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
                    let (name, heard) = (self.0, self.1.clone());
                    ctx.register_action(
                        teksilo_core::Action::new("test.native")
                            .on_invoke(move |_, _| heard.borrow_mut().push(name)),
                    );
                    Vec::new()
                }
                fn layout_response(
                    &self,
                    proposal: SizeProposal,
                    _ctx: &LayoutContext,
                ) -> LayoutResponse {
                    proposal.resolve(10.0, 10.0).into()
                }
            }
            let heard = Heard::default();
            let open = |app: &mut TeksiloAppHandler, name: &'static str| {
                let heard = heard.clone();
                app.wm.create_window(
                    WindowConfig::new()
                        .title(format!("teksilo loop test: {name}"))
                        .size(320, 240)
                        .root(move |tree, _state| tree.add(Answers(name, heard.clone()))),
                    event_loop,
                )
            };
            let owner = open(app, "owner");
            let focused = open(app, "focused");
            let winit = |app: &TeksiloAppHandler, id| app.wm.winit_id_for_teksilo(id).unwrap();
            let (owner_winit, focused_winit) = (winit(app, owner), winit(app, focused));
            app.window_event(event_loop, owner_winit, WindowEvent::Focused(false));
            app.window_event(event_loop, focused_winit, WindowEvent::Focused(true));
            assert_eq!(app.wm.focused_window(), Some(focused), "precondition");

            let handle = app
                .wm
                .app_context_template()
                .and_then(|t| t.app_state::<NativeMenuHandle>().cloned())
                .expect("the test app has a native menu handle");
            let item = teksilo_core::MenuItemId::next();
            let action: MenuActionFn = {
                let heard = heard.clone();
                Rc::new(move |ctx| {
                    let here = ctx.window().map(|w| w.id());
                    heard.borrow_mut().push(if here == Some(owner) {
                        "action in owner"
                    } else {
                        "action elsewhere"
                    });
                })
            };
            handle.set_window_menu(
                owner,
                NativeMenuSnapshot { roots: Vec::new() },
                [(
                    item,
                    NativeMenuActivation {
                        intent: Some("test.native"),
                        action: Some(action),
                        quits: false,
                    },
                )]
                .into_iter()
                .collect(),
                Arc::new(NoPoster),
            );
            app.user_event(
                event_loop,
                AppEvent::External(Box::new(NativeMenuEventPayload {
                    window_id_owner: owner,
                    item_id: item,
                })),
            );
            assert_eq!(
                *heard.borrow(),
                ["action in owner", "focused"],
                "the action in the menu's window, the intent in the focused one"
            );
            handle.clear_window(owner);
            app.wm.close_window(owner);
            app.wm.close_window(focused);
        }

        // (aj) The application menu reaches a window opened under it: the
        // window holds the shortcut a row names, which the application tree
        // registered, and drops it once the menu no longer names it; a row
        // chosen in the window whose closure is the application tree's runs
        // there in `post_event`, then sends its intent from the window.
        // Taking the copy out of `create_window` leaves the window without
        // the shortcut; taking the drain out of `post_event` leaves the row
        // unrun.
        {
            use teksilo_widgets::menu::{
                ApplicationMenuActivation, ApplicationMenuExt, MenuEntry, MenuModel,
            };
            type Heard = Rc<std::cell::RefCell<Vec<&'static str>>>;
            #[derive(Debug)]
            struct Declares;
            impl teksilo_core::widget::Widget for Declares {
                fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
                    ctx.register_shortcut_global(
                        teksilo_core::shortcut::Shortcut::new("test.aj")
                            .primary(teksilo_core::shortcut::KeyStroke::ctrl(
                                teksilo_core::Key::J,
                            ))
                            .build(),
                    );
                    ctx.set_application_menu(MenuModel::new().menu(
                        teksilo_i18n::lit!("File"),
                        |m| {
                            m.item(
                                MenuEntry::new(teksilo_i18n::lit!("Jump"))
                                    .intent("test.aj")
                                    .shortcut("test.aj"),
                            )
                        },
                    ));
                    Vec::new()
                }
                fn layout_response(
                    &self,
                    proposal: SizeProposal,
                    _ctx: &LayoutContext,
                ) -> LayoutResponse {
                    proposal.resolve(0.0, 0.0).into()
                }
            }
            #[derive(Debug)]
            struct TakesRow(Heard);
            impl teksilo_core::widget::Widget for TakesRow {
                fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
                    let heard = self.0.clone();
                    ctx.register_action(
                        teksilo_core::Action::new("test.aj_row")
                            .on_invoke(move |_, _| heard.borrow_mut().push("the window")),
                    );
                    Vec::new()
                }
                fn layout_response(
                    &self,
                    proposal: SizeProposal,
                    _ctx: &LayoutContext,
                ) -> LayoutResponse {
                    proposal.resolve(10.0, 10.0).into()
                }
            }
            app.wm.install_app_tree(|tree| tree.add(Declares));
            let heard = Heard::default();
            let window = {
                let heard = heard.clone();
                app.wm.create_window(
                    WindowConfig::new()
                        .title("teksilo loop test: application menu")
                        .size(200, 120)
                        .root(move |tree, _state| tree.add(TakesRow(heard))),
                    event_loop,
                )
            };
            let holds = |app: &TeksiloAppHandler| {
                app.wm
                    .iter()
                    .find(|managed| managed.teksilo_id == window)
                    .expect("open")
                    .tree
                    .shortcut_registry()
                    .get_default("test.aj")
                    .is_some()
            };
            assert!(holds(app), "the window holds the row's shortcut");

            let holder = app
                .wm
                .application_menu()
                .expect("every application has the holder");
            holder.queue(ApplicationMenuActivation {
                window: Some(window),
                intent: Some("test.aj_row"),
                action: Some(Rc::new({
                    let heard = heard.clone();
                    move |ctx| {
                        heard.borrow_mut().push(if ctx.window().is_none() {
                            "the application tree"
                        } else {
                            "a window"
                        })
                    }
                })),
            });
            app.post_event(event_loop);
            assert_eq!(
                *heard.borrow(),
                ["the application tree", "the window"],
                "the closure where its state lives, the intent from the window"
            );

            // A window an action of the application tree opens is created
            // while the tree is taken out: it holds the shortcut from its
            // creation, so its native bar, installed as its root builds,
            // shows the chord. Copying only from the tree in
            // `sync_window_shortcuts` gives it the shortcut at the end of
            // the turn only.
            let mut opened = None;
            app.run_in_app_tree(event_loop, |tree, ops| {
                tree.run_with_event_context(ops, |ctx| {
                    opened = Some(
                        ctx.open_window(
                            WindowConfig::new()
                                .title("teksilo loop test: opened by the application")
                                .size(200, 120),
                        ),
                    );
                });
            });
            let opened = opened.expect("opened");
            assert!(
                app.wm
                    .iter()
                    .find(|managed| managed.teksilo_id == opened)
                    .expect("open")
                    .tree
                    .shortcut_registry()
                    .get_default("test.aj")
                    .is_some(),
                "a window the application tree opens holds the row's shortcut at once"
            );
            app.wm.close_window(opened);

            app.run_in_app_tree(event_loop, |tree, ops| {
                tree.run_with_event_context(ops, |ctx| {
                    ctx.set_application_menu(MenuModel::new());
                });
            });
            app.post_event(event_loop);
            assert!(!holds(app), "a menu that no longer names it takes it back");
            app.wm.close_window(window);
        }

        // (ac) A modal request from the application tree has no window of
        // its own to appear in. With none open it gets a plain window, which
        // its dismissal (Escape) closes; with one open, it is presented in
        // that window (in its tree, on X11). One presenting an existing
        // widget of the application tree is refused. Dropping the
        // application tree's drain from `post_event` leaves the first
        // request unshown.
        let ask = |app: &mut TeksiloAppHandler| {
            app.run_in_app_tree(event_loop, |tree, ops| {
                tree.run_with_event_context(ops, |ctx| {
                    ctx.present_message_box(
                        teksilo_widgets::MessageBox::information(teksilo_i18n::lit!(
                            "From the application"
                        ))
                        .buttons(teksilo_widgets::MessageBoxButtons::Ok),
                    );
                });
            });
            app.post_event(event_loop);
        };
        assert!(app.wm.is_empty());
        ask(app);
        let host: Vec<_> = app.wm.windows_map().keys().copied().collect();
        assert_eq!(host.len(), 1, "a window of its own, none being open");
        let host = host[0];
        app.window_event(event_loop, host, WindowEvent::RedrawRequested);
        app.dispatch_in_window(
            host,
            teksilo_core::event::WidgetEvent::KeyDown {
                key: teksilo_core::event::Key::Escape,
                modifiers: teksilo_core::event::Modifiers::empty(),
                text: None,
            },
            event_loop,
        );
        app.post_event(event_loop);
        assert!(app.wm.is_empty(), "its dismissal closed its window");

        let working = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: working")
                .size(480, 320)
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        ask(app);
        assert_eq!(app.wm.window_count(), 1, "no window of its own this time");
        let working_winit = app.wm.winit_id_for_teksilo(working).expect("open");
        assert!(
            app.wm.windows_map()[&working_winit]
                .tree
                .has_modal_overlay(),
            "presented in the window open"
        );
        let overlays = |app: &TeksiloAppHandler| {
            app.wm.windows_map()[&working_winit]
                .tree
                .overlay_manager()
                .len()
        };
        let before = overlays(app);
        app.run_in_app_tree(event_loop, |tree, ops| {
            let existing = tree.add(logging_leaf(&Default::default(), false));
            tree.run_with_event_context(ops, |ctx| {
                ctx.present_modal(teksilo_core::modal::ModalRequest::in_tree(existing));
            });
        });
        app.post_event(event_loop);
        assert_eq!(app.wm.window_count(), 1, "an existing widget is refused");
        assert_eq!(
            overlays(app),
            before,
            "and nothing was presented in the open window either"
        );

        // A window the user can see: of `working` and a window used since
        // but minimised, `working`. With every window minimised, the one
        // used last. Picking the most recent window whatever its state
        // presents in the minimised one.
        //
        // Brought to the user as the request came: asked by the user (here
        // with an activation token, as a launcher's arrives), the window is
        // restored and raised with the token; asked with no input (a timer,
        // another thread), it asks for attention and stays minimised, so it
        // takes the focus from no other application; already focused, it is
        // left alone. Leaving out the restore leaves it minimised; raising
        // whatever the source raises the unasked one; dropping the focus
        // test raises the focused one.
        {
            use crate::window_manager::activation_log::{self, Activation};
            let other = app.wm.create_window(
                WindowConfig::new()
                    .title("teksilo loop test: used last")
                    .size(320, 200)
                    .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
                event_loop,
            );
            let other_winit = app.wm.winit_id_for_teksilo(other).expect("open");
            let minimise = |app: &mut TeksiloAppHandler, id, minimised: bool| {
                let window = app.wm.get_by_teksilo_mut(id).expect("open");
                window.minimized = minimised;
                window.minimized_probed_at = Some(Instant::now());
            };
            let focus = |app: &mut TeksiloAppHandler, id, focused: bool| {
                app.wm.get_by_teksilo_mut(id).expect("open").focused = focused;
            };
            let shows_a_dialog = |app: &mut TeksiloAppHandler, id| {
                app.wm
                    .get_by_teksilo_mut(id)
                    .expect("open")
                    .tree
                    .has_modal_overlay()
            };
            focus(app, working, false);
            focus(app, other, false);
            minimise(app, other, true);
            let before = overlays(app);
            activation_log::take();
            ask(app);
            assert!(
                overlays(app) > before,
                "presented in the window not minimised"
            );
            assert!(!shows_a_dialog(app, other));
            assert_eq!(
                activation_log::take(),
                [(working_winit, Activation::Attention)],
                "asked with no input: attention, no raise"
            );
            minimise(app, working, true);
            ask(app);
            assert!(shows_a_dialog(app, other), "in the window used last");
            assert!(
                app.wm.get_by_teksilo_mut(other).expect("open").minimized,
                "asked with no input: left minimised"
            );
            assert_eq!(
                activation_log::take(),
                [(other_winit, Activation::Attention)],
                "and it asks for attention"
            );
            app.wm.set_dispatch_activation_token("user".into());
            app.wm.used_activation_tokens.clear();
            ask(app);
            assert!(
                !app.wm.get_by_teksilo_mut(other).expect("open").minimized,
                "asked by the user: restored to show it"
            );
            assert_eq!(
                activation_log::take(),
                [(other_winit, Activation::Raised)],
                "and raised"
            );
            assert_eq!(
                app.wm.used_activation_tokens,
                ["user"],
                "with the token the request came with"
            );
            // Asked in the turn of the user's click (the click's handler
            // asking, as the application tree's action a button's intent
            // reaches does): the click's `post_event` presents it, raised.
            // Leaving out `handle_window_event_inner`'s
            // `note_user_activation` asks for attention instead.
            minimise(app, other, true);
            app.run_in_app_tree(event_loop, |tree, ops| {
                tree.run_with_event_context(ops, |ctx| {
                    ctx.present_message_box(
                        teksilo_widgets::MessageBox::information(teksilo_i18n::lit!(
                            "From a click"
                        ))
                        .buttons(teksilo_widgets::MessageBoxButtons::Ok),
                    );
                });
            });
            app.window_event(event_loop, working_winit, click(ElementState::Released));
            assert_eq!(
                activation_log::take(),
                [(other_winit, Activation::Raised)],
                "asked in the turn of a click: raised"
            );
            assert!(!app.wm.get_by_teksilo_mut(other).expect("open").minimized);
            focus(app, other, true);
            app.wm.set_dispatch_activation_token("user".into());
            ask(app);
            assert_eq!(
                activation_log::take(),
                [],
                "the focused window is left alone"
            );
            app.wm.close_window(other);
            minimise(app, working, false);
        }

        // A window about to close is no place for it: with the only window
        // closing in the same turn, it gets a window of its own.
        app.wm.queue_close(working);
        ask(app);
        assert!(
            app.wm.winit_id_for_teksilo(working).is_none(),
            "the closing window closed"
        );
        let hosts: Vec<_> = app.wm.teksilo_ids().collect();
        assert_eq!(hosts.len(), 1, "the dialog got a window of its own");
        app.wm.close_window(hosts[0]);

        // A dialog asked for by a mount action that a rebuild in an
        // `about_to_wait` tick queued, with no window open: no window event
        // follows, so `about_to_wait` itself drains it.
        #[derive(Debug)]
        struct AsksOnRebuild(teksilo_core::signal::Signal<u32>);
        impl teksilo_core::widget::Widget for AsksOnRebuild {
            fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
                self.0
                    .bind_to(ctx.self_id(), ctx.binding_registry(), BindingLevel::Rebuild);
                if self.0.get() > 0 {
                    ctx.run_after_mount(|ctx| {
                        ctx.present_message_box(
                            teksilo_widgets::MessageBox::information(teksilo_i18n::lit!("Rebuilt"))
                                .buttons(teksilo_widgets::MessageBoxButtons::Ok),
                        );
                    });
                }
                Vec::new()
            }
            fn layout_response(
                &self,
                proposal: SizeProposal,
                _ctx: &LayoutContext,
            ) -> LayoutResponse {
                proposal.resolve(0.0, 0.0).into()
            }
        }
        let asks_now = teksilo_core::signal::Signal::new(0_u32);
        {
            let asks_now = asks_now.clone();
            app.wm
                .install_app_tree(move |tree| tree.add(AsksOnRebuild(asks_now)));
        }
        app.about_to_wait(event_loop);
        assert!(app.wm.is_empty(), "nothing asked yet");
        asks_now.set(1);
        app.about_to_wait(event_loop);
        let hosts: Vec<_> = app.wm.teksilo_ids().collect();
        assert_eq!(hosts.len(), 1, "about_to_wait presented the dialog");
        app.wm.close_window(hosts[0]);

        // (an) A dialog takes no focus it was not given. A new modal window
        // is raised only when the user asked for it or its owner has the
        // focus (the raise is macOS's `activateIgnoringOtherApps` and
        // Windows' `SetForegroundWindow`, which take the focus from the
        // application the user is in). Deleting the condition on
        // `create_window`'s raise logs a raise for the first window.
        {
            use crate::window_manager::activation_log::{self, Activation};
            let owner = app.wm.create_window(
                WindowConfig::new()
                    .title("teksilo loop test: owner in the background")
                    .size(320, 200)
                    .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
                event_loop,
            );
            let owner_winit = app.wm.winit_id_for_teksilo(owner).expect("open");
            let focus = |app: &mut TeksiloAppHandler, focused: bool| {
                app.wm.get_by_teksilo_mut(owner).expect("open").focused = focused;
            };
            let raised = |log: &[(WindowId, Activation)]| {
                log.iter().any(|(_, what)| *what == Activation::Raised)
            };
            let dialog = |app: &mut TeksiloAppHandler| {
                app.wm.create_window(
                    WindowConfig::new()
                        .title("teksilo loop test: background dialog")
                        .size(160, 100)
                        .modal_to(owner)
                        .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
                    event_loop,
                )
            };
            let shown_inactive = |log: &[(WindowId, Activation)]| {
                log.iter()
                    .any(|(_, what)| *what == Activation::ShownInactive)
            };
            focus(app, false);
            activation_log::take();
            let quiet = dialog(app);
            let quiet_winit = app.wm.winit_id_for_teksilo(quiet).expect("open");
            assert_eq!(
                activation_log::take(),
                [(quiet_winit, Activation::ShownInactive)],
                "no input, owner not focused: shown without taking the focus, not raised"
            );
            app.wm.close_window(quiet);
            focus(app, true);
            let in_front = dialog(app);
            let log = activation_log::take();
            assert!(raised(&log), "the owner focused: raised");
            assert!(!shown_inactive(&log), "and shown active");
            app.wm.close_window(in_front);
            focus(app, false);
            app.wm.note_user_activation();
            let asked = dialog(app);
            app.wm.clear_user_activation();
            let log = activation_log::take();
            assert!(raised(&log), "asked by the user: raised");
            assert!(!shown_inactive(&log), "and shown active");
            app.wm.close_window(asked);

            // The application tree's dialog in a native window of its own
            // (macOS and Windows; forced here on X11), asked with no input.
            // Over a window the user can see, it is opened, not raised, and
            // the application asks for attention. Over a minimised one it is
            // owed: no window opens, attention is asked once, and the dialog
            // is presented, raised, over the window that takes the focus
            // first. A quit answers a dialog still owed through its Cancel
            // arm. Presenting it whatever the owner's state opens a window
            // over the minimised owner (the ghost window AppKit draws);
            // leaving out the `Focused` arm's note never presents it.
            crate::app::native_modal_override::set(Some(true));
            let answers: Rc<RefCell<Vec<teksilo_widgets::StandardButton>>> = Rc::default();
            let ask = |app: &mut TeksiloAppHandler, label: &'static str| {
                let answers = answers.clone();
                app.run_in_app_tree(event_loop, |tree, ops| {
                    tree.run_with_event_context(ops, |ctx| {
                        ctx.present_message_box(
                            teksilo_widgets::MessageBox::question(teksilo_i18n::lit!(label))
                                .buttons(teksilo_widgets::MessageBoxButtons::OkCancel)
                                .on_result(move |result, _ctx| {
                                    answers.borrow_mut().push(result.button);
                                }),
                        );
                    });
                });
                app.post_event(event_loop);
            };
            let dialogs_of = |app: &TeksiloAppHandler| -> Vec<crate::TeksiloWindowId> {
                // The second is a dialog of the first, over which the
                // application's next dialog goes.
                app.wm.teksilo_ids().filter(|id| *id != owner).collect()
            };
            activation_log::take();
            ask(app, "Over a window in the background");
            let opened = dialogs_of(app);
            assert_eq!(opened.len(), 1, "opened over the visible owner");
            let opened_winit = app.wm.winit_id_for_teksilo(opened[0]).expect("open");
            assert_eq!(
                activation_log::take(),
                [
                    (owner_winit, Activation::Attention),
                    (opened_winit, Activation::ShownInactive)
                ],
                "attention, no raise, and the dialog takes no focus"
            );
            app.wm.close_window(opened[0]);

            {
                let window = app.wm.get_by_teksilo_mut(owner).expect("open");
                window.minimized = true;
                window.minimized_probed_at = Some(Instant::now());
            }
            ask(app, "Owed, first");
            assert!(
                dialogs_of(app).is_empty(),
                "no window over a minimised owner"
            );
            assert_eq!(
                activation_log::take(),
                [(owner_winit, Activation::Attention)],
                "the application asks for attention"
            );
            ask(app, "Owed, second");
            assert!(dialogs_of(app).is_empty(), "still owed");
            assert_eq!(activation_log::take(), [], "attention asked once");
            app.about_to_wait(event_loop);
            assert!(
                dialogs_of(app).is_empty(),
                "owed while nothing has the focus"
            );

            {
                let window = app.wm.get_by_teksilo_mut(owner).expect("open");
                window.minimized = false;
            }
            app.window_event(event_loop, owner_winit, WindowEvent::Focused(true));
            let presented = dialogs_of(app);
            assert_eq!(
                presented.len(),
                2,
                "both owed dialogs presented on the focus"
            );
            let log = activation_log::take();
            // The user came to the window that asked: its attention ends
            // (X11's urgency hint stays set until it is cleared), once.
            assert_eq!(
                log.iter()
                    .filter(|entry| **entry == (owner_winit, Activation::AttentionCleared))
                    .count(),
                1,
                "the attention asked is cleared as the window takes the focus: {log:?}"
            );
            for id in &presented {
                let winit = app.wm.winit_id_for_teksilo(*id).expect("open");
                assert!(
                    log.contains(&(winit, Activation::Raised)),
                    "each one raised: {log:?}"
                );
            }
            assert!(answers.borrow().is_empty(), "nothing answered yet");
            app.wm.close_window(presented[0]);
            app.wm.close_window(presented[1]);

            {
                let window = app.wm.get_by_teksilo_mut(owner).expect("open");
                window.focused = false;
                window.minimized = true;
                window.minimized_probed_at = Some(Instant::now());
            }
            ask(app, "Owed when the quit comes");
            assert!(dialogs_of(app).is_empty(), "owed");
            app.wm.quit_forced();
            app.process_pending(event_loop);
            assert!(app.wm.quit_completed());
            assert_eq!(
                *answers.borrow(),
                [teksilo_widgets::StandardButton::Cancel],
                "the quit answered the owed dialog Cancel"
            );
            assert!(app.wm.is_empty(), "and opened no window for it");
            app.wm.forget_completed_quit();
            crate::app::native_modal_override::set(None);
            activation_log::take();
        }

        // (ao) A window's own dialog in a native window of its own, asked
        // with no input while that window is minimised, is owed as the
        // application tree's is: no window opens, the window asks for
        // attention once, another window taking the focus presents nothing,
        // and the dialog is presented, raised, on the first turn its window
        // takes the focus. One still owed when its window closes, or when a
        // quit comes, is answered Cancel. Opening it whatever its owner's
        // state opens a window over the minimised owner; leaving out the
        // `Focused` arm's note never presents it; leaving out the answer as
        // the window closes leaves it unanswered.
        {
            use crate::window_manager::activation_log::{self, Activation};
            crate::app::native_modal_override::set(Some(true));
            let answers: Rc<RefCell<Vec<teksilo_widgets::StandardButton>>> = Rc::default();
            let open = |app: &mut TeksiloAppHandler, title: &'static str| {
                let id = app.wm.create_window(
                    WindowConfig::new()
                        .title(title)
                        .size(320, 200)
                        .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
                    event_loop,
                );
                (id, app.wm.winit_id_for_teksilo(id).expect("open"))
            };
            let minimise = |app: &mut TeksiloAppHandler, id: crate::TeksiloWindowId| {
                let window = app.wm.get_by_teksilo_mut(id).expect("open");
                window.focused = false;
                window.minimized = true;
                window.minimized_probed_at = Some(Instant::now());
            };
            let ask = |app: &mut TeksiloAppHandler, winit: WindowId, label: &'static str| {
                let answers = answers.clone();
                app.run_in_window(winit, event_loop, move |tree, ops| {
                    tree.run_with_event_context(ops, move |ctx| {
                        ctx.present_message_box(
                            teksilo_widgets::MessageBox::question(teksilo_i18n::lit!(label))
                                .buttons(teksilo_widgets::MessageBoxButtons::OkCancel)
                                .on_result(move |result, _ctx| {
                                    answers.borrow_mut().push(result.button);
                                }),
                        );
                    });
                });
                app.post_event(event_loop);
            };
            let dialogs_of = |app: &TeksiloAppHandler, owner| -> Vec<crate::TeksiloWindowId> {
                app.wm
                    .teksilo_ids()
                    .filter(|id| app.wm.modal_parent_of(*id) == Some(owner))
                    .collect()
            };

            let (owner, owner_winit) = open(app, "teksilo loop test: owner in the Dock");
            minimise(app, owner);
            activation_log::take();
            ask(app, owner_winit, "Owed by the window, first");
            assert!(
                dialogs_of(app, owner).is_empty(),
                "no window over its minimised owner"
            );
            assert_eq!(
                activation_log::take(),
                [(owner_winit, Activation::Attention)],
                "the window asks for attention"
            );
            ask(app, owner_winit, "Owed by the window, second");
            assert!(dialogs_of(app, owner).is_empty(), "still owed");
            assert_eq!(activation_log::take(), [], "attention asked once");
            app.about_to_wait(event_loop);
            assert!(
                dialogs_of(app, owner).is_empty(),
                "owed while it has no focus"
            );

            let (other, other_winit) = open(app, "teksilo loop test: another window");
            app.window_event(event_loop, other_winit, WindowEvent::Focused(true));
            assert!(
                dialogs_of(app, owner).is_empty(),
                "another window taking the focus presents nothing"
            );
            app.wm.get_by_teksilo_mut(other).expect("open").focused = false;
            activation_log::take();

            app.wm.get_by_teksilo_mut(owner).expect("open").minimized = false;
            app.window_event(event_loop, owner_winit, WindowEvent::Focused(true));
            let presented = dialogs_of(app, owner);
            assert_eq!(
                presented.len(),
                2,
                "both presented as the window takes the focus"
            );
            let log = activation_log::take();
            for id in &presented {
                let winit = app.wm.winit_id_for_teksilo(*id).expect("open");
                assert!(
                    log.contains(&(winit, Activation::Raised)),
                    "each one raised: {log:?}"
                );
            }
            assert!(answers.borrow().is_empty(), "nothing answered yet");
            // Each is raised through the path that owes a raise the window
            // system did not take: on X11 a window just mapped reports
            // itself not visible until its map arrives, as a macOS child
            // window does while its parent comes back from the Dock.
            for id in &presented {
                assert!(
                    app.wm.owes_raise(*id),
                    "a raise a hidden dialog could not take is owed"
                );
            }
            app.wm.close_window(presented[0]);
            app.wm.close_window(presented[1]);

            // Asked in answer to the user's input while its window is
            // minimised, it is not owed: the window is restored and the
            // dialog presented over it, raised, as the application tree's
            // is. Leaving out the restore leaves the window in the Dock
            // with the dialog drawn on its own.
            minimise(app, owner);
            activation_log::take();
            app.wm.note_user_activation();
            ask(app, owner_winit, "Asked by the user over the Dock");
            app.wm.clear_user_activation();
            let presented = dialogs_of(app, owner);
            assert_eq!(presented.len(), 1, "presented at once, not owed");
            assert!(
                !app.wm.get_by_teksilo_mut(owner).expect("open").minimized,
                "its window restored to show it"
            );
            let dialog_winit = app.wm.winit_id_for_teksilo(presented[0]).expect("open");
            assert!(
                activation_log::take().contains(&(dialog_winit, Activation::Raised)),
                "and the dialog raised"
            );
            app.wm.close_window(presented[0]);

            // A quit's own question goes first: a guard's box asked while
            // its window, minimised, owes a timer's dialog is presented at
            // once, its window restored, not queued behind the owed one.
            {
                let (guarded, guarded_winit) = {
                    let id = app.wm.create_window(
                        WindowConfig::new()
                            .title("teksilo loop test: asks before quitting")
                            .size(320, 200)
                            .on_close_requested(|ctx| {
                                ctx.present_message_box(
                                    teksilo_widgets::MessageBox::question(teksilo_i18n::lit!(
                                        "Save before quitting?"
                                    ))
                                    .buttons(teksilo_widgets::MessageBoxButtons::OkCancel),
                                );
                                teksilo_core::CloseResponse::Defer(
                                    teksilo_core::CloseDecision::new(),
                                )
                            })
                            .root(|tree, _state| {
                                tree.add(logging_leaf(&Default::default(), false))
                            }),
                        event_loop,
                    );
                    (id, app.wm.winit_id_for_teksilo(id).expect("open"))
                };
                minimise(app, guarded);
                ask(app, guarded_winit, "A timer's, owed");
                assert!(dialogs_of(app, guarded).is_empty(), "owed");
                app.wm.quit();
                app.process_pending(event_loop);
                assert!(app.wm.quit_awaits_answer(), "the guard deferred");
                app.post_event(event_loop);
                assert_eq!(
                    dialogs_of(app, guarded).len(),
                    1,
                    "the quit's question presented at once"
                );
                assert!(
                    !app.wm.get_by_teksilo_mut(guarded).expect("open").minimized,
                    "its window restored to show it"
                );
                app.wm.cancel_quit();
                for dialog in dialogs_of(app, guarded) {
                    app.wm.close_window(dialog);
                }
                app.wm.close_window(guarded);
                app.process_pending(event_loop);
                answers.borrow_mut().clear();
            }

            minimise(app, owner);
            ask(app, owner_winit, "Owed when its window closes");
            assert!(dialogs_of(app, owner).is_empty(), "owed");
            app.wm.queue_close(owner);
            app.process_pending(event_loop);
            assert!(app.wm.winit_id_for_teksilo(owner).is_none(), "closed");
            assert_eq!(
                *answers.borrow(),
                [teksilo_widgets::StandardButton::Cancel],
                "its window closing answered the owed dialog Cancel"
            );

            minimise(app, other);
            ask(app, other_winit, "Owed when the quit comes");
            assert!(dialogs_of(app, other).is_empty(), "owed");
            app.wm.quit_forced();
            app.process_pending(event_loop);
            assert!(app.wm.quit_completed());
            assert_eq!(
                *answers.borrow(),
                [
                    teksilo_widgets::StandardButton::Cancel,
                    teksilo_widgets::StandardButton::Cancel
                ],
                "the quit answered the owed dialog Cancel"
            );
            assert!(app.wm.is_empty(), "and opened no window for it");
            app.wm.forget_completed_quit();
            crate::app::native_modal_override::set(None);
            activation_log::take();
        }

        // (aq) A native dialog that grows past the size it asked for (a
        // `MessageBox`'s panel padding its column) is centred over its owner
        // on the size it grows to, not on the requested one, which left it
        // half its growth to the right. Leaving out the move in the
        // size-to-content step leaves it where the requested size put it.
        {
            crate::app::native_modal_override::set(Some(true));
            let owner = app.wm.create_window(
                WindowConfig::new()
                    .title("teksilo loop test: owner of a growing dialog")
                    .position(100, 100)
                    .size(700, 500)
                    .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
                event_loop,
            );
            let owner_winit = app.wm.winit_id_for_teksilo(owner).expect("open");
            app.wm.get_by_teksilo_mut(owner).expect("open").focused = true;
            app.run_in_window(owner_winit, event_loop, |tree, ops| {
                tree.run_with_event_context(ops, |ctx| {
                    ctx.present_message_box(
                        teksilo_widgets::MessageBox::question(teksilo_i18n::lit!(
                            "Save the changes before closing?"
                        ))
                        .buttons(teksilo_widgets::MessageBoxButtons::OkCancel),
                    );
                });
            });
            app.post_event(event_loop);
            let dialog = app
                .wm
                .teksilo_ids()
                .find(|id| app.wm.modal_parent_of(*id) == Some(owner))
                .expect("the dialog opened");
            let dialog_winit = app.wm.winit_id_for_teksilo(dialog).expect("open");
            let (requested, centre) = {
                let managed = app.wm.get_by_teksilo_mut(dialog).expect("open");
                (
                    managed.autosize_width_floor.expect("a requested width"),
                    managed.autosize_centre.expect("centred over its owner"),
                )
            };
            // The centre is the owner's, which was opened at (100, 100) and
            // 700 x 500: a frame caught mid-move by the window manager read
            // as about 2^32 tall put it near y = 2^31 (see
            // `window_manager::believable_frame`).
            assert!(
                (300.0..=600.0).contains(&centre.0) && (250.0..=500.0).contains(&centre.1),
                "the dialog is centred on its owner, not on {centre:?}"
            );
            app.window_event(event_loop, dialog_winit, WindowEvent::RedrawRequested);
            // The frame, not the content, is centred over the owner's frame:
            // the corner asked for is the frame's (on macOS too, see
            // `create_window`), so a corner computed from the content's size
            // puts the dialog half its title bar low. Its frame's insets are
            // the ones the window manager gives it, `_NET_FRAME_EXTENTS`,
            // read once it has framed the dialog (with none running, there
            // is no frame). Not winit's outer size: until its event loop
            // handles the window manager's `ConfigureNotify`, winit keeps a
            // frame it measured while the window manager was still framing,
            // moving or resizing the window, and that frame can be any size
            // (CI and here: 202 px tall for a 27 px one, and about 2^32 for
            // the owner, which put the centre near y = 2^31). The product
            // read the same value, so the two agreed or not with the window
            // manager's timing (see `window_system::frame_extents`).
            // `centred_on`'s own tests hold the arithmetic.
            let dialog_xid = xid(app, dialog);
            let wm_runs = teksilo_platform::x11::ewmh::capabilities().ewmh_wm_present;
            let extents = if wm_runs {
                let deadline = Instant::now() + PRELUDE_TIMEOUT;
                loop {
                    if let Some(extents) = teksilo_platform::x11::ewmh::frame_extents(dialog_xid)
                        .expect("read _NET_FRAME_EXTENTS")
                    {
                        break extents;
                    }
                    assert!(
                        Instant::now() < deadline,
                        "the window manager did not frame the dialog"
                    );
                    std::thread::sleep(Duration::from_millis(5));
                }
            } else {
                [0; 4]
            };
            let managed = app.wm.get_by_teksilo_mut(dialog).expect("open");
            let size = managed.state.size().get();
            assert!(
                size.0 > requested,
                "the dialog grew wider than requested: {size:?} for {requested}"
            );
            let sf = managed.platform_window.window().scale_factor();
            let insets = (
                (extents[0] + extents[1]) as f64 / sf,
                (extents[2] + extents[3]) as f64 / sf,
            );
            let corner = managed.state.position().get();
            let frame_centre = (
                corner.0 as f64 + (size.0 as f64 + insets.0) / 2.0,
                corner.1 as f64 + (size.1 as f64 + insets.1) / 2.0,
            );
            assert!(
                (frame_centre.0 - centre.0).abs() <= 1.0
                    && (frame_centre.1 - centre.1).abs() <= 1.0,
                "its frame centred on its owner's on the size it grew to: {frame_centre:?} \
                 for {centre:?}, insets {insets:?}"
            );

            app.wm.close_window(dialog);
            app.wm.close_window(owner);
            crate::app::native_modal_override::set(None);
        }

        // (ar) A window's own dialog, asked with no input while that window
        // is visible without the focus (the application in the background,
        // or another of its windows focused), opens where it is, not raised,
        // and the window asks for attention once, as the application tree's
        // dialog does: in a native window of its own and in the window's own
        // tree alike. Asked over the focused window, over a window whose own
        // dialog has the focus, or in answer to the user's input, it is
        // raised (a native one, and a window opened with `modal_to` it) and
        // nothing asks for attention. Leaving out the attention request of
        // the quiet arms reddens the first cases; asking it whatever the
        // presentation, or counting only the window's own focus, reddens the
        // others.
        {
            use crate::window_manager::activation_log::{self, Activation};
            let open = |app: &mut TeksiloAppHandler, title: &'static str| {
                let id = app.wm.create_window(
                    WindowConfig::new()
                        .title(title)
                        .size(320, 200)
                        .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
                    event_loop,
                );
                (id, app.wm.winit_id_for_teksilo(id).expect("open"))
            };
            let (owner, owner_winit) = open(app, "teksilo loop test: owner without the focus");
            let (other, _) = open(app, "teksilo loop test: the focused window");
            let set_focus = |app: &mut TeksiloAppHandler, owner_focused: bool, other_focused| {
                app.wm.get_by_teksilo_mut(owner).expect("open").focused = owner_focused;
                app.wm.get_by_teksilo_mut(other).expect("open").focused = other_focused;
            };
            let dialogs_of_owner = |app: &TeksiloAppHandler| -> Vec<crate::TeksiloWindowId> {
                app.wm
                    .teksilo_ids()
                    .filter(|id| app.wm.modal_parent_of(*id) == Some(owner))
                    .collect()
            };
            // Ask for a dialog from the owner's tree, as the user's input
            // (`for_user`) or not, and return the dialog window it opened,
            // if it opened one.
            let ask = |app: &mut TeksiloAppHandler, for_user: bool| {
                let before = dialogs_of_owner(app);
                app.run_in_window(owner_winit, event_loop, |tree, ops| {
                    tree.run_with_event_context(ops, |ctx| {
                        ctx.present_message_box(
                            teksilo_widgets::MessageBox::question(teksilo_i18n::lit!(
                                "Asked by the window"
                            ))
                            .buttons(teksilo_widgets::MessageBoxButtons::OkCancel),
                        );
                    });
                });
                if for_user {
                    app.wm.note_user_activation();
                }
                app.post_event(event_loop);
                let opened: Vec<_> = dialogs_of_owner(app)
                    .into_iter()
                    .filter(|id| !before.contains(id))
                    .collect();
                assert!(opened.len() <= 1, "one dialog at most: {opened:?}");
                opened
                    .first()
                    .map(|&dialog| (dialog, app.wm.winit_id_for_teksilo(dialog).expect("open")))
            };
            // The dialogs the owner's own tree shows, which a dismissal
            // takes down again.
            let in_tree = |app: &mut TeksiloAppHandler| {
                app.wm
                    .get_by_teksilo_mut(owner)
                    .expect("open")
                    .tree
                    .active_overlays()
                    .len()
            };
            let dismiss_in_tree = |app: &mut TeksiloAppHandler| {
                app.run_in_window(owner_winit, event_loop, |tree, ops| {
                    tree.run_with_event_context(ops, |ctx| ctx.dismiss_all_overlays());
                });
                app.post_event(event_loop);
                assert_eq!(in_tree(app), 0, "dismissed");
            };

            for native in [true, false] {
                crate::app::native_modal_override::set(Some(native));
                let how = if native { "native" } else { "in its tree" };
                for (other_focused, case) in [
                    (false, "the application in the background"),
                    (true, "another of its windows focused"),
                ] {
                    set_focus(app, false, other_focused);
                    activation_log::take();
                    let dialog = ask(app, false);
                    // A native one opens without taking the keyboard from
                    // the window the user is in, of this application or
                    // another.
                    let mut expected = vec![(owner_winit, Activation::Attention)];
                    if let Some((_, dialog_winit)) = dialog {
                        expected.push((dialog_winit, Activation::ShownInactive));
                    }
                    assert_eq!(
                        activation_log::take(),
                        expected,
                        "{how}, {case}: attention asked once, no raise, no focus taken"
                    );
                    assert_eq!(dialog.is_some(), native, "{how}, {case}");
                    if native {
                        app.wm.close_window(dialog.expect("a dialog window").0);
                    } else {
                        assert!(dialog.is_none(), "{how}, {case}: no dialog window");
                        assert_ne!(in_tree(app), 0, "{how}, {case}: shown in its tree");
                        dismiss_in_tree(app);
                    }
                }

                for (owner_focused, for_user, case) in [
                    (true, false, "over the focused window"),
                    (false, true, "asked by the user"),
                ] {
                    set_focus(app, owner_focused, false);
                    activation_log::take();
                    let dialog = ask(app, for_user);
                    app.wm.clear_user_activation();
                    let log = activation_log::take();
                    assert!(
                        !log.iter().any(|(_, what)| *what == Activation::Attention),
                        "{how}, {case}: no attention asked: {log:?}"
                    );
                    if native {
                        let (dialog, dialog_winit) = dialog.expect("a dialog window");
                        assert!(
                            log.contains(&(dialog_winit, Activation::Raised)),
                            "{how}, {case}: raised: {log:?}"
                        );
                        app.wm.close_window(dialog);
                    } else {
                        assert!(dialog.is_none(), "{how}, {case}: no dialog window");
                        assert_ne!(in_tree(app), 0, "{how}, {case}: shown in its tree");
                        dismiss_in_tree(app);
                    }
                }
            }

            // The owner's own native dialog has the focus, so the user is
            // with the owner: a timer's second dialog from it opens raised,
            // in either presentation without attention.
            crate::app::native_modal_override::set(Some(true));
            set_focus(app, true, false);
            let (first, _) = ask(app, false).expect("a dialog window");
            set_focus(app, false, false);
            app.wm.get_by_teksilo_mut(first).expect("open").focused = true;
            for native in [true, false] {
                crate::app::native_modal_override::set(Some(native));
                let how = if native { "native" } else { "in its tree" };
                activation_log::take();
                let dialog = ask(app, false);
                let log = activation_log::take();
                assert!(
                    !log.iter().any(|(_, what)| *what == Activation::Attention),
                    "{how}, its dialog focused: no attention asked: {log:?}"
                );
                if native {
                    let (dialog, dialog_winit) = dialog.expect("a dialog window");
                    assert!(
                        log.contains(&(dialog_winit, Activation::Raised)),
                        "{how}, its dialog focused: raised: {log:?}"
                    );
                    app.wm.close_window(dialog);
                } else {
                    assert!(dialog.is_none(), "{how}: no dialog window");
                    dismiss_in_tree(app);
                }
            }
            // So does a window opened with `modal_to` the owner.
            activation_log::take();
            let opened = app.wm.create_window(
                WindowConfig::new()
                    .title("teksilo loop test: modal_to, its dialog focused")
                    .size(160, 100)
                    .modal_to(owner)
                    .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
                event_loop,
            );
            let opened_winit = app.wm.winit_id_for_teksilo(opened).expect("open");
            assert!(
                activation_log::take().contains(&(opened_winit, Activation::Raised)),
                "modal_to, its dialog focused: raised"
            );
            app.wm.close_window(opened);
            app.wm.close_window(first);

            app.wm.close_window(other);
            app.wm.close_window(owner);
            crate::app::native_modal_override::set(None);
            activation_log::take();
        }

        // (ad) Intents cross between a window and the application tree in
        // `post_event`: one the window's actions leave reaches the
        // application tree, and one the application tree's handler sends
        // that only the window takes reaches the window. A shortcut's
        // crosses because the application tree takes it, which the window
        // reads from the scope the application tree published. Removing the
        // forwarding from `post_event` leaves the application tree's action
        // unrun; not sharing the scope with the window keeps the shortcut's
        // intent in it.
        #[derive(Debug)]
        struct Takes {
            label: &'static str,
            takes: &'static str,
            then: Option<&'static str>,
            log: Rc<RefCell<Vec<String>>>,
        }
        impl teksilo_core::widget::Widget for Takes {
            fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
                let (label, then, log) = (self.label, self.then, self.log.clone());
                ctx.register_action_global(teksilo_core::Action::new(self.takes).on_invoke(
                    move |intent, ctx| {
                        log.borrow_mut().push(format!("{label}:{}", intent.name));
                        if let Some(then) = then {
                            ctx.send_intent(teksilo_core::Intent::new(then));
                        }
                    },
                ));
                Vec::new()
            }
            fn layout_response(
                &self,
                proposal: SizeProposal,
                _ctx: &LayoutContext,
            ) -> LayoutResponse {
                proposal.resolve(0.0, 0.0).into()
            }
        }
        let crossed: Rc<RefCell<Vec<String>>> = Rc::default();
        {
            let log = crossed.clone();
            app.wm.install_app_tree(move |tree| {
                tree.add(Takes {
                    label: "app",
                    takes: "app.from_window",
                    then: Some("doc.from_app"),
                    log,
                })
            });
        }
        let document = {
            let log = crossed.clone();
            app.wm.create_window(
                WindowConfig::new()
                    .title("teksilo loop test: document")
                    .size(200, 120)
                    .root(move |tree, _state| {
                        tree.add(Takes {
                            label: "window",
                            takes: "doc.from_app",
                            then: None,
                            log,
                        })
                    }),
                event_loop,
            )
        };
        let document_winit = app.wm.winit_id_for_teksilo(document).expect("open");
        app.run_in_window(document_winit, event_loop, |tree, ops| {
            tree.run_with_event_context(ops, |ctx| {
                ctx.send_intent(teksilo_core::Intent::new("app.from_window"));
                ctx.send_intent(
                    teksilo_core::Intent::new("app.from_window")
                        .with_source(teksilo_core::telemetry::IntentSource::Shortcut),
                );
            });
        });
        app.post_event(event_loop);
        assert_eq!(
            *crossed.borrow(),
            [
                "app:app.from_window",
                "app:app.from_window",
                "window:doc.from_app",
                "window:doc.from_app"
            ],
            "across and back, once each, the shortcut's intent too"
        );

        // Input dispatched outside a window event (a pen tap, a timed
        // gesture) is followed by `about_to_wait`: it forwards too.
        crossed.borrow_mut().clear();
        app.run_in_window(document_winit, event_loop, |tree, ops| {
            tree.run_with_event_context(ops, |ctx| {
                ctx.send_intent(teksilo_core::Intent::new("app.from_window"));
            });
        });
        app.about_to_wait(event_loop);
        assert_eq!(
            *crossed.borrow(),
            ["app:app.from_window", "window:doc.from_app"],
            "about_to_wait forwarded both ways"
        );

        // The application tree's intent goes to a window not closing this
        // turn: `document` closes itself as it sends, so `other` gets it.
        crossed.borrow_mut().clear();
        let other = {
            let log = crossed.clone();
            app.wm.create_window(
                WindowConfig::new()
                    .title("teksilo loop test: other")
                    .size(200, 120)
                    .root(move |tree, _state| {
                        tree.add(Takes {
                            label: "other",
                            takes: "doc.from_app",
                            then: None,
                            log,
                        })
                    }),
                event_loop,
            )
        };
        app.window_event(event_loop, document_winit, WindowEvent::Focused(true));
        app.run_in_window(document_winit, event_loop, |tree, ops| {
            tree.run_with_event_context(ops, |ctx| {
                ctx.close_window_forced();
                ctx.send_intent(teksilo_core::Intent::new("app.from_window"));
            });
        });
        app.post_event(event_loop);
        assert!(
            app.wm.winit_id_for_teksilo(document).is_none(),
            "document closed"
        );
        assert_eq!(
            *crossed.borrow(),
            ["app:app.from_window", "other:doc.from_app"],
            "the closing window was passed over"
        );

        // A close guard's intent, sent as its window goes, still reaches
        // the application tree.
        crossed.borrow_mut().clear();
        let leaving = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: leaving")
                .size(200, 120)
                .on_close_requested(|ctx| {
                    ctx.send_intent(teksilo_core::Intent::new("app.from_window"));
                    teksilo_core::CloseResponse::Close
                })
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        app.wm.request_close(leaving);
        app.post_event(event_loop);
        assert!(app.wm.winit_id_for_teksilo(leaving).is_none());
        assert_eq!(
            crossed.borrow().first().map(String::as_str),
            Some("app:app.from_window"),
            "the closed window's intent was not lost"
        );

        // An intent a native dialog window leaves goes on to the window it
        // blocks, then to the application tree, as one sent in an in-tree
        // dialog walks on to the page: sent while it is open, as it closes,
        // and from its close guard as it goes. Offering a window's leftovers
        // to the application tree alone leaves `owner`'s action unrun.
        crossed.borrow_mut().clear();
        let owner = {
            let log = crossed.clone();
            app.wm.create_window(
                WindowConfig::new()
                    .title("teksilo loop test: dialog owner")
                    .size(200, 120)
                    .root(move |tree, _state| {
                        tree.add(Takes {
                            label: "owner",
                            takes: "doc.from_dialog",
                            then: None,
                            log,
                        })
                    }),
                event_loop,
            )
        };
        let dialog = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: native dialog")
                .size(120, 80)
                .modal_to(owner)
                .on_close_requested(|ctx| {
                    ctx.send_intent(teksilo_core::Intent::new("doc.from_dialog"));
                    teksilo_core::CloseResponse::Close
                })
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        let dialog_winit = app.wm.winit_id_for_teksilo(dialog).expect("open");
        app.run_in_window(dialog_winit, event_loop, |tree, ops| {
            tree.run_with_event_context(ops, |ctx| {
                ctx.send_intent(teksilo_core::Intent::new("doc.from_dialog"));
                ctx.send_intent(teksilo_core::Intent::new("app.from_window"));
            });
        });
        app.post_event(event_loop);
        assert_eq!(
            *crossed.borrow(),
            ["owner:doc.from_dialog", "app:app.from_window"],
            "to the window it blocks, else to the application tree"
        );
        // An intent that stays in a modal (a native menu row's, a key's) is
        // input to the dialog: what the dialog leaves of it goes to the
        // application tree only, never to the windows the dialog blocks, as
        // an in-window dialog keeps it from the page. Offering it to the
        // owners runs `owner`'s action.
        crossed.borrow_mut().clear();
        app.run_in_window(dialog_winit, event_loop, |tree, ops| {
            tree.run_with_event_context(ops, |ctx| {
                ctx.send_intent(teksilo_core::Intent::new("doc.from_dialog").kept_in_modal());
                ctx.send_intent(teksilo_core::Intent::new("app.from_window").kept_in_modal());
            });
        });
        app.post_event(event_loop);
        assert_eq!(
            *crossed.borrow(),
            ["app:app.from_window"],
            "a row's intent skips the window the dialog blocks"
        );
        crossed.borrow_mut().clear();
        app.run_in_window(dialog_winit, event_loop, |tree, ops| {
            tree.run_with_event_context(ops, |ctx| {
                ctx.send_intent(teksilo_core::Intent::new("doc.from_dialog"));
                ctx.close_window_forced();
            });
        });
        app.post_event(event_loop);
        assert_eq!(
            *crossed.borrow(),
            ["owner:doc.from_dialog"],
            "sent as it closes"
        );
        let dialog = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: native dialog 2")
                .size(120, 80)
                .modal_to(owner)
                .on_close_requested(|ctx| {
                    ctx.send_intent(teksilo_core::Intent::new("doc.from_dialog"));
                    teksilo_core::CloseResponse::Close
                })
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        crossed.borrow_mut().clear();
        app.wm.request_close(dialog);
        app.post_event(event_loop);
        assert!(app.wm.winit_id_for_teksilo(dialog).is_none());
        assert_eq!(
            *crossed.borrow(),
            ["owner:doc.from_dialog"],
            "sent by its close guard as it goes"
        );
        // Up a chain of dialogs, the owners are the ones the dialog had: a
        // dialog's dialog whose middle owner is closed with it still offers
        // its leftover to the window at the top. Climbing from the recorded
        // owner as the windows are now (the middle one gone) skips it.
        let middle = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: middle dialog")
                .size(120, 80)
                .modal_to(owner)
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        let innermost = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: innermost dialog")
                .size(100, 60)
                .modal_to(middle)
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        let innermost_winit = app.wm.winit_id_for_teksilo(innermost).expect("open");
        crossed.borrow_mut().clear();
        app.run_in_window(innermost_winit, event_loop, |tree, ops| {
            tree.run_with_event_context(ops, |ctx| {
                ctx.send_intent(teksilo_core::Intent::new("doc.from_dialog"));
            });
        });
        app.wm.queue_close(middle);
        app.wm.process_pending(event_loop);
        assert!(app.wm.winit_id_for_teksilo(innermost).is_none());
        app.post_event(event_loop);
        assert_eq!(
            *crossed.borrow(),
            ["owner:doc.from_dialog"],
            "past the closed middle dialog, to the window at the top"
        );
        app.wm.close_window(owner);
        app.wm.close_window(other);

        // (x) Under `Explicit` the loop turns with no window open and goes
        // on. Making `maybe_exit` ignore the policy ends it here.
        app.about_to_wait(event_loop);
        assert!(
            !event_loop.exiting(),
            "under QuitPolicy::Explicit the loop outlives its last window"
        );

        // (y) A quit asks every window, and each guard answers as it does a
        // close: `Veto` is a final no, `Defer` hands over a `CloseDecision`
        // the guard's dialog answers later. The boxes are answered with keys,
        // the way a user answers them: Escape for Cancel, Enter for the
        // default button, Discard. Removing `advance_quit` from
        // `process_pending` leaves `plain` open after the first step.
        use teksilo_widgets::{EventContextMessageBoxExt, MessageBox, MessageBoxButtons};
        let open = |app: &TeksiloAppHandler, id| app.wm.winit_id_for_teksilo(id).is_some();
        let has_box = |app: &TeksiloAppHandler, id| {
            let winit = app.wm.winit_id_for_teksilo(id).expect("open");
            app.wm.windows_map()[&winit].tree.has_modal_overlay()
        };
        let key = |key| teksilo_core::event::WidgetEvent::KeyDown {
            key,
            modifiers: teksilo_core::event::Modifiers::empty(),
            text: None,
        };

        // A veto is final, whatever dialog is up: a window that refuses while
        // an unrelated box is open in it abandons the quit at once, where the
        // quit used to wait for the box to close.
        let vetoing = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: vetoing")
                .size(200, 120)
                .on_close_requested(|_ctx| teksilo_core::CloseResponse::Veto)
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        let vetoing_winit = app.wm.winit_id_for_teksilo(vetoing).expect("open");
        app.run_in_window(vetoing_winit, event_loop, |tree, ops| {
            tree.run_with_event_context(ops, |ctx| {
                ctx.present_message_box(MessageBox::information(teksilo_i18n::lit!("Unrelated")));
            });
        });
        app.post_event(event_loop);
        app.window_event(event_loop, vetoing_winit, WindowEvent::RedrawRequested);
        assert!(has_box(app, vetoing), "an unrelated box is up");
        app.wm.quit();
        app.process_pending(event_loop);
        assert!(open(app, vetoing));
        assert!(
            !app.wm.quit_in_progress(),
            "a veto abandons the quit at once, the box in its window notwithstanding"
        );

        // A guard that answers its window's own close by asking the
        // application to quit, and refuses this close, is asked again by
        // that quit, now knowing it, and agrees: its window closes, and the
        // quit goes on to `vetoing`, which refuses. Taking the first refusal
        // as the quit's own, as the quit did before `Defer`, left the window
        // open.
        let self_quitting = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: self-quitting")
                .size(200, 120)
                .on_close_requested(|ctx| {
                    if ctx.quit_in_progress() {
                        teksilo_core::CloseResponse::Close
                    } else {
                        ctx.quit();
                        teksilo_core::CloseResponse::Veto
                    }
                })
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        app.wm.request_close(self_quitting);
        app.process_pending(event_loop);
        assert!(
            !open(app, self_quitting),
            "the quit its guard asked for closed it"
        );
        assert!(open(app, vetoing));
        assert!(!app.wm.quit_in_progress(), "`vetoing` refused");

        // A guard that closes another window by id while the quit asks it:
        // that window is closing, and the quit does not ask it too.
        let closed_by_id_asks = Rc::new(Cell::new(0_usize));
        let closed_by_id = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: closed by id")
                .size(200, 120)
                .on_close_requested({
                    let asks = closed_by_id_asks.clone();
                    move |_ctx| {
                        asks.set(asks.get() + 1);
                        teksilo_core::CloseResponse::Close
                    }
                })
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        let closer = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: closer")
                .size(200, 120)
                .on_close_requested(move |ctx| {
                    ctx.close_window_by_id(closed_by_id);
                    teksilo_core::CloseResponse::Close
                })
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        app.wm.quit();
        app.process_pending(event_loop);
        assert!(!open(app, closer));
        assert!(!open(app, closed_by_id), "closed by the other guard");
        assert_eq!(
            closed_by_id_asks.get(),
            0,
            "a window already closing is not asked"
        );
        assert!(!app.wm.quit_in_progress(), "`vetoing` refused");
        app.wm.queue_close(vetoing);
        app.process_pending(event_loop);

        // A dialog still up when its window closes is answered through its
        // own Cancel path, as if dismissed: its `on_result` reports the
        // escape button, dismissed programmatically. In the window's tree
        // (the Linux presentation) for a forced close of the window, and as
        // a native modal window over it, opened here by hand (X11 presents
        // none by itself), for a quit, which closes the dialog window first.
        // Closing the window outright left both boxes unanswered.
        type Answers = Rc<RefCell<Vec<(teksilo_widgets::StandardButton, MessageBoxDismissal)>>>;
        use teksilo_widgets::MessageBoxDismissal;
        let answers: Answers = Default::default();
        let present_box = |app: &mut TeksiloAppHandler, winit, answers: &Answers| {
            let answers = answers.clone();
            app.run_in_window(winit, event_loop, move |tree, ops| {
                tree.run_with_event_context(ops, move |ctx| {
                    ctx.present_message_box(
                        MessageBox::question(teksilo_i18n::lit!("Answer me"))
                            .buttons(MessageBoxButtons::OkCancel)
                            .on_result(move |result, _ctx| {
                                answers.borrow_mut().push((result.button, result.dismissal));
                            }),
                    );
                });
            });
        };
        let owner = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: owner")
                .size(300, 200)
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        let owner_winit = app.wm.winit_id_for_teksilo(owner).expect("open");
        present_box(app, owner_winit, &answers);
        app.post_event(event_loop);
        app.window_event(event_loop, owner_winit, WindowEvent::RedrawRequested);
        assert!(has_box(app, owner));
        app.wm.queue_close(owner);
        app.process_pending(event_loop);
        assert!(!open(app, owner));
        assert_eq!(
            *answers.borrow(),
            [(
                teksilo_widgets::StandardButton::Cancel,
                MessageBoxDismissal::Programmatic
            )],
            "the box in the window's tree answered Cancel as the window closed"
        );
        let holder = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: holder")
                .size(200, 120)
                .on_close_requested(|_ctx| teksilo_core::CloseResponse::Veto)
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        let host = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: host")
                .size(300, 200)
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        let host_winit = app.wm.winit_id_for_teksilo(host).expect("open");
        present_box(app, host_winit, &answers);
        for (_, requests) in app.wm.drain_pending_modal_requests() {
            for queued in requests {
                app.open_modal_window(Some(host), queued.request, event_loop);
            }
        }
        let native_box = app.wm.frontmost_modal_of(host);
        assert_ne!(native_box, host, "the box is a native modal window");
        app.wm.quit();
        app.process_pending(event_loop);
        assert!(!open(app, native_box) && !open(app, host));
        assert_eq!(
            answers.borrow().len(),
            2,
            "the native box answered as the quit closed it"
        );
        assert_eq!(
            answers.borrow()[1],
            (
                teksilo_widgets::StandardButton::Cancel,
                MessageBoxDismissal::Programmatic
            )
        );
        assert!(open(app, holder));
        assert!(!app.wm.quit_in_progress(), "`holder` refused");
        app.wm.queue_close(holder);
        app.process_pending(event_loop);

        // `guarded` defers and asks with a box; `plain` has no guard.
        let asks = Rc::new(Cell::new(0_usize));
        let guarded = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: guarded")
                .size(480, 320)
                .on_close_requested({
                    let asks = asks.clone();
                    move |ctx| {
                        asks.set(asks.get() + 1);
                        let question = if ctx.quit_in_progress() {
                            teksilo_i18n::lit!("Quit?")
                        } else {
                            teksilo_i18n::lit!("Close?")
                        };
                        let decision = teksilo_core::CloseDecision::new();
                        let answer = decision.clone();
                        ctx.present_message_box(
                            MessageBox::question(question)
                                .buttons(MessageBoxButtons::SaveDiscardCancel)
                                .default_button(teksilo_widgets::StandardButton::Discard)
                                .escape_button(teksilo_widgets::StandardButton::Cancel)
                                .on_result(move |result, _ctx| match result.button {
                                    teksilo_widgets::StandardButton::Discard
                                    | teksilo_widgets::StandardButton::Save => answer.proceed(),
                                    _ => answer.cancel(),
                                }),
                        );
                        teksilo_core::CloseResponse::Defer(decision)
                    }
                })
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        let plain = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: plain")
                .size(200, 120)
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        let guarded_winit = app.wm.winit_id_for_teksilo(guarded).expect("open");

        // Asked as the platform's quit sources ask (a Dock Quit, a logout),
        // with a reply that hears how the quit ends: the OS is answered
        // through it.
        let outcomes: Rc<RefCell<Vec<crate::quit::QuitOutcome>>> = Default::default();
        let reply = |outcomes: &Rc<RefCell<Vec<crate::quit::QuitOutcome>>>| {
            let outcomes = outcomes.clone();
            Box::new(move |outcome| outcomes.borrow_mut().push(outcome)) as crate::quit::QuitReply
        };
        app.wm.request_quit_from(
            crate::quit::QuitSource::UserQuit,
            crate::quit::QuitMode::Guarded,
            Some(reply(&outcomes)),
        );
        app.process_pending(event_loop);
        assert!(
            !open(app, plain),
            "the window used last, with no guard, closed"
        );
        assert!(
            open(app, guarded),
            "the window whose guard deferred is open"
        );
        assert!(app.wm.quit_in_progress(), "the quit waits on its answer");
        assert!(!has_box(app, guarded), "its box is still queued");

        // The turn that presents the box: the quit goes on waiting.
        app.post_event(event_loop);
        app.window_event(event_loop, guarded_winit, WindowEvent::RedrawRequested);
        assert!(has_box(app, guarded), "the box is up");
        assert!(app.wm.quit_in_progress(), "unanswered, the quit waits");
        assert_eq!(asks.get(), 1, "and asks nothing again");

        // Escape: Cancel. The answer abandons the quit; the window stays.
        app.dispatch_in_window(
            guarded_winit,
            key(teksilo_core::event::Key::Escape),
            event_loop,
        );
        app.post_event(event_loop);
        assert!(!has_box(app, guarded));
        assert!(open(app, guarded));
        assert!(
            !app.wm.quit_in_progress(),
            "a cancelled decision abandons the quit"
        );
        assert_eq!(
            *outcomes.borrow(),
            [crate::quit::QuitOutcome::Cancelled],
            "and its reply hears it"
        );

        // A guard that defers and drops its decision unanswered has
        // cancelled: the quit stops there (and a debug build says so).
        let dropper = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: dropper")
                .size(200, 120)
                .on_close_requested(|_ctx| {
                    teksilo_core::CloseResponse::Defer(teksilo_core::CloseDecision::new())
                })
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        app.wm.quit();
        app.process_pending(event_loop);
        app.process_pending(event_loop);
        assert!(open(app, dropper));
        assert!(
            !app.wm.quit_in_progress(),
            "a decision dropped unanswered abandons the quit"
        );
        assert_eq!(asks.get(), 1, "the quit stopped before `guarded`");
        app.wm.queue_close(dropper);
        app.process_pending(event_loop);

        // The application is asked before any window, through the guard
        // `TeksiloAppBuilder::on_quit_requested` installs. A veto abandons
        // the quit with every window open and unasked.
        let app_asks = Rc::new(Cell::new(0_usize));
        app.wm.set_app_quit_guard(Some(Rc::new({
            let app_asks = app_asks.clone();
            move |ctx: &mut teksilo_core::widget::EventContext| {
                app_asks.set(app_asks.get() + 1);
                assert!(ctx.window().is_none(), "it runs in the application tree");
                teksilo_core::CloseResponse::Veto
            }
        })));
        app.wm.quit();
        app.process_pending(event_loop);
        assert_eq!(app_asks.get(), 1);
        assert_eq!(asks.get(), 1, "no window was asked");
        assert!(!app.wm.quit_in_progress(), "the application refused");
        // A deferred answer holds the quit, windows unasked, until it comes:
        // proceed, and the quit goes on to the windows; cancel, and it is
        // abandoned.
        let app_decision: Rc<RefCell<Option<teksilo_core::CloseDecision>>> = Default::default();
        app.wm.set_app_quit_guard(Some(Rc::new({
            let app_asks = app_asks.clone();
            let app_decision = app_decision.clone();
            move |_ctx: &mut teksilo_core::widget::EventContext| {
                app_asks.set(app_asks.get() + 1);
                let decision = teksilo_core::CloseDecision::new();
                *app_decision.borrow_mut() = Some(decision.clone());
                teksilo_core::CloseResponse::Defer(decision)
            }
        })));
        app.wm.quit();
        app.process_pending(event_loop);
        assert_eq!(app_asks.get(), 2);
        assert!(
            app.wm.quit_in_progress(),
            "the quit waits on the application"
        );
        app.process_pending(event_loop);
        assert_eq!(asks.get(), 1, "no window is asked meanwhile");
        app_decision
            .borrow_mut()
            .take()
            .expect("deferred")
            .proceed();
        app.about_to_wait(event_loop);
        assert_eq!(asks.get(), 2, "agreed, the quit asks the windows");
        app.post_event(event_loop);
        app.window_event(event_loop, guarded_winit, WindowEvent::RedrawRequested);
        assert!(has_box(app, guarded));
        app.dispatch_in_window(
            guarded_winit,
            key(teksilo_core::event::Key::Escape),
            event_loop,
        );
        app.post_event(event_loop);
        assert!(
            !app.wm.quit_in_progress(),
            "the window's Cancel abandons it"
        );
        app.wm.quit();
        app.process_pending(event_loop);
        assert_eq!(app_asks.get(), 3, "a new quit asks the application again");
        app_decision.borrow_mut().take().expect("deferred").cancel();
        app.about_to_wait(event_loop);
        assert!(!app.wm.quit_in_progress(), "the application cancelled");
        assert_eq!(asks.get(), 2, "and no window was asked");
        app.wm.set_app_quit_guard(None);

        // The user closes `guarded`: its guard defers and asks. While that
        // box is up, another close asks nothing, and a quit adopts the
        // answer instead of asking a second question. The window is
        // minimised meanwhile, and the quit stopping at it brings it back;
        // taking the restore out of `await_quit_at` leaves it minimised.
        app.wm.request_close(guarded);
        app.process_pending(event_loop);
        assert_eq!(asks.get(), 3, "its own close asks its guard");
        app.post_event(event_loop);
        app.window_event(event_loop, guarded_winit, WindowEvent::RedrawRequested);
        assert!(has_box(app, guarded));
        app.wm.request_close(guarded);
        app.process_pending(event_loop);
        assert_eq!(asks.get(), 3, "a second close waits for the first answer");
        app.wm.get_by_teksilo_mut(guarded).expect("open").minimized = true;
        app.wm.request_quit_from(
            crate::quit::QuitSource::SessionEnd,
            crate::quit::QuitMode::Guarded,
            Some(reply(&outcomes)),
        );
        // A second request while it is under way adds its reply.
        app.wm.quit();
        app.wm.request_quit_from(
            crate::quit::QuitSource::Application,
            crate::quit::QuitMode::Guarded,
            Some(reply(&outcomes)),
        );
        app.process_pending(event_loop);
        assert_eq!(asks.get(), 3, "the quit adopts the answer pending");
        assert!(app.wm.quit_in_progress());
        assert!(
            !app.wm.get_by_teksilo_mut(guarded).expect("open").minimized,
            "the quit restores the minimised window it waits on"
        );
        // Enter: Discard proceeds, which closes the window and lets the quit
        // complete.
        app.dispatch_in_window(
            guarded_winit,
            key(teksilo_core::event::Key::Enter),
            event_loop,
        );
        // Input dispatched outside a window event (a pen tap, a timed
        // gesture) is followed by `about_to_wait`, not by `post_event`.
        app.about_to_wait(event_loop);
        assert!(!open(app, guarded), "Discard closed the guarded window");
        assert!(
            app.wm.quit_completed(),
            "with the awaited window closed and nothing else open, the quit completes"
        );
        assert_eq!(
            *outcomes.borrow(),
            [
                crate::quit::QuitOutcome::Cancelled,
                crate::quit::QuitOutcome::Completed,
                crate::quit::QuitOutcome::Completed
            ],
            "every reply of the quit hears it complete"
        );
        // The quit is over; the next claims ask for new ones, as a newly
        // started application would.
        app.wm.forget_completed_quit();

        // `can_close(false)` with an `on_close_blocked` that proceeds: the
        // window's part in a quit is answered by the callback, and the quit
        // completes. Without `on_close_blocked` the same window refuses and
        // the quit stops there.
        let blocked_asks = Rc::new(Cell::new(0_usize));
        let blocked = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: can_close blocked")
                .size(200, 120)
                .can_close(false)
                .on_close_blocked({
                    let asks = blocked_asks.clone();
                    move |_ctx, decision| {
                        asks.set(asks.get() + 1);
                        decision.proceed();
                    }
                })
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        app.wm.quit();
        app.process_pending(event_loop);
        app.about_to_wait(event_loop);
        assert_eq!(blocked_asks.get(), 1, "the quit asked on_close_blocked");
        assert!(!open(app, blocked), "its proceed let the window close");
        assert!(app.wm.quit_completed(), "and the quit completed");
        app.wm.forget_completed_quit();
        let stubborn = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: can_close, no callback")
                .size(200, 120)
                .can_close(false)
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        app.wm.quit();
        app.process_pending(event_loop);
        app.about_to_wait(event_loop);
        assert!(
            open(app, stubborn),
            "a blocked close with no callback stays"
        );
        assert!(!app.wm.quit_in_progress(), "and the quit stopped there");
        app.wm.close_window(stubborn);

        // A guard reads where the quit came from: the source that asked
        // while a quit is under way, nothing when no quit is.
        let seen_sources: Rc<RefCell<Vec<Option<teksilo_core::QuitSource>>>> = Default::default();
        let sourced = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: reads the quit source")
                .size(200, 120)
                .on_close_requested({
                    let seen = seen_sources.clone();
                    move |ctx| {
                        seen.borrow_mut().push(ctx.quit_source());
                        teksilo_core::CloseResponse::Veto
                    }
                })
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        app.wm.request_close(sourced);
        app.process_pending(event_loop);
        app.wm.request_quit_from(
            crate::quit::QuitSource::UserQuit,
            crate::quit::QuitMode::Guarded,
            None,
        );
        app.process_pending(event_loop);
        app.wm.quit();
        app.process_pending(event_loop);
        assert_eq!(
            *seen_sources.borrow(),
            [
                None,
                Some(teksilo_core::QuitSource::UserQuit),
                Some(teksilo_core::QuitSource::Application)
            ],
            "None for a close with no quit under way, then the source of each quit"
        );

        // AppKit's `applicationShouldTerminate:` (macOS) posts a
        // `TerminateRequest`: a guarded quit, `UserQuit` for a Dock Quit or
        // an AppleScript `quit`, `SessionEnd` for a logout, whose outcome
        // is AppKit's answer. Routed through `user_event` as the hook posts
        // it, so the routing is decided on this host too.
        let terminate_replies: Arc<std::sync::Mutex<Vec<bool>>> = Default::default();
        let terminate = |session_end: bool| {
            let replies = terminate_replies.clone();
            AppEvent::External(Box::new(teksilo_platform::os_quit::TerminateRequest::new(
                session_end,
                move |terminate| replies.lock().expect("not poisoned").push(terminate),
            )))
        };
        app.user_event(event_loop, terminate(false));
        app.user_event(event_loop, terminate(true));
        assert_eq!(
            seen_sources.borrow()[3..],
            [
                Some(teksilo_core::QuitSource::UserQuit),
                Some(teksilo_core::QuitSource::SessionEnd)
            ],
            "the guard read a Dock Quit, then a logout"
        );
        assert_eq!(
            *terminate_replies.lock().expect("not poisoned"),
            [false, false],
            "refused, AppKit is told the application goes on, each time"
        );
        assert!(!app.wm.quit_in_progress());
        app.wm.close_window(sourced);

        // A terminate request the windows agree to completes, and AppKit
        // is told the application ends once the settings are on disk.
        let agreeing = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: agrees to quit")
                .size(200, 120)
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        let written_early = app.settings.as_ref().expect("opened").store.signal_for(
            &teksilo_settings::SettingsKey::<String>::new("test.terminate", String::new),
        );
        written_early.set("before AppKit ends the process".to_string());
        app.user_event(event_loop, terminate(false));
        assert!(!open(app, agreeing));
        assert!(app.wm.quit_completed());
        assert_eq!(
            *terminate_replies.lock().expect("not poisoned"),
            [false, false, true],
            "AppKit is told the application ends"
        );
        assert!(
            std::fs::read_to_string(&settings_path)
                .unwrap_or_default()
                .contains("before AppKit ends the process"),
            "with the settings already on disk"
        );
        app.wm.forget_completed_quit();

        // `ctx.cancel_quit()` abandons a guarded quit only. A guard that
        // calls it and lets its window close stops a quit asked by the
        // application, leaving the other window open; an overruling quit (a
        // termination signal) and a forced one close every window all the
        // same, whether the call comes from a guard or from a dialog's
        // Cancel arm run as its window closes. Ending any quit there left
        // the second window open.
        let cancelling = |app: &mut TeksiloAppHandler, title: &'static str| {
            app.wm.create_window(
                WindowConfig::new()
                    .title(title)
                    .size(200, 120)
                    .on_close_requested(|ctx| {
                        ctx.cancel_quit();
                        teksilo_core::CloseResponse::Close
                    })
                    .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
                event_loop,
            )
        };
        let first = cancelling(app, "teksilo loop test: cancels the quit, first");
        let second = cancelling(app, "teksilo loop test: cancels the quit, second");
        app.wm.quit();
        app.process_pending(event_loop);
        assert_eq!(
            [open(app, first), open(app, second)]
                .iter()
                .filter(|open| **open)
                .count(),
            1,
            "the guard that cancelled closed its window and abandoned the quit"
        );
        assert!(!app.wm.quit_in_progress());
        let third = cancelling(app, "teksilo loop test: cancels the quit, third");
        app.quit_now(crate::quit::QuitSource::Signal, event_loop);
        assert!(
            !open(app, first) && !open(app, second) && !open(app, third),
            "an overruling quit is not cancelled by a guard"
        );
        assert!(app.wm.quit_completed());
        app.wm.forget_completed_quit();
        let cancelling_box = |app: &mut TeksiloAppHandler, title: &'static str| {
            let id = app.wm.create_window(
                WindowConfig::new()
                    .title(title)
                    .size(200, 120)
                    .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
                event_loop,
            );
            let winit = app.wm.winit_id_for_teksilo(id).expect("open");
            app.run_in_window(winit, event_loop, |tree, ops| {
                tree.run_with_event_context(ops, |ctx| {
                    ctx.present_message_box(
                        MessageBox::question(teksilo_i18n::lit!("Cancel the quit?"))
                            .buttons(MessageBoxButtons::OkCancel)
                            .on_result(|result, ctx| {
                                if result.button == teksilo_widgets::StandardButton::Cancel {
                                    ctx.cancel_quit();
                                }
                            }),
                    );
                });
            });
            app.post_event(event_loop);
            app.window_event(event_loop, winit, WindowEvent::RedrawRequested);
            assert!(has_box(app, id));
            id
        };
        let first = cancelling_box(app, "teksilo loop test: its box cancels, first");
        let second = cancelling_box(app, "teksilo loop test: its box cancels, second");
        app.wm.quit_forced();
        app.process_pending(event_loop);
        assert!(
            !open(app, first) && !open(app, second),
            "a forced quit is not cancelled by a dialog's Cancel arm"
        );
        assert!(app.wm.quit_completed());

        // Once a quit has completed the application is ending: a request
        // after it (systemd ends a session with SIGTERM and SIGHUP at once)
        // asks nobody again, and its reply hears the quit completed.
        let app_asks = Rc::new(Cell::new(0_usize));
        app.wm.forget_completed_quit();
        app.wm.set_app_quit_guard(Some(Rc::new({
            let asks = app_asks.clone();
            move |_ctx: &mut teksilo_core::widget::EventContext| {
                asks.set(asks.get() + 1);
                teksilo_core::CloseResponse::Close
            }
        })));
        app.quit_now(crate::quit::QuitSource::Signal, event_loop);
        app.quit_now(crate::quit::QuitSource::Signal, event_loop);
        assert_eq!(
            app_asks.get(),
            1,
            "the application's guard was asked by the first quit only"
        );
        let late = Rc::new(RefCell::new(Vec::new()));
        app.wm.request_quit_from(
            crate::quit::QuitSource::UserQuit,
            crate::quit::QuitMode::Guarded,
            Some(Box::new({
                let late = late.clone();
                move |outcome| late.borrow_mut().push(outcome)
            })),
        );
        app.process_pending(event_loop);
        assert_eq!(app_asks.get(), 1, "nor by a guarded one");
        assert_eq!(
            *late.borrow(),
            [crate::quit::QuitOutcome::Completed],
            "its reply heard the quit completed"
        );
        assert!(!app.wm.quit_in_progress());
        app.wm.set_app_quit_guard(None);
        app.wm.forget_completed_quit();

        // A source with no time to ask (a session ending now, posted as
        // Windows' session-end window does) quits at once
        // (`quit_now`): the refusing guard is asked once, reading the source, so
        // it could save, and is overruled; the box up in the window
        // answers Cancel, and every window is closed when `quit_now`
        // returns. A guard that defers is overruled too, and so is the
        // application's.
        let refuser_asks = Rc::new(Cell::new(0_usize));
        let refuser_sources: Rc<RefCell<Vec<Option<teksilo_core::QuitSource>>>> =
            Default::default();
        let refuser = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: refuser")
                .size(200, 120)
                .on_close_requested({
                    let asks = refuser_asks.clone();
                    let sources = refuser_sources.clone();
                    move |ctx| {
                        asks.set(asks.get() + 1);
                        sources.borrow_mut().push(ctx.quit_source());
                        teksilo_core::CloseResponse::Veto
                    }
                })
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        let refuser_winit = app.wm.winit_id_for_teksilo(refuser).expect("open");

        // The deferring guard asks its question with a box it only queues,
        // as a guard that ignores `ctx.quit_source()` does: the window
        // closes in the same turn, before the box could be presented, and
        // the box still answers Cancel. Dropping the queued request with
        // the window leaves `deferred_answers` empty.
        let deferrer_asks = Rc::new(Cell::new(0_usize));
        let deferred_answers: Rc<RefCell<Vec<teksilo_widgets::StandardButton>>> = Rc::default();
        let _deferrer = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: deferrer")
                .size(200, 120)
                .on_close_requested({
                    let asks = deferrer_asks.clone();
                    let answers = deferred_answers.clone();
                    move |ctx| {
                        asks.set(asks.get() + 1);
                        let answers = answers.clone();
                        ctx.present_message_box(
                            teksilo_widgets::MessageBox::question(teksilo_i18n::lit!(
                                "Save before the session ends?"
                            ))
                            .buttons(teksilo_widgets::MessageBoxButtons::OkCancel)
                            .on_result(move |result, _ctx| {
                                answers.borrow_mut().push(result.button);
                            }),
                        );
                        teksilo_core::CloseResponse::Defer(teksilo_core::CloseDecision::new())
                    }
                })
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        let app_sources: Rc<RefCell<Vec<Option<teksilo_core::QuitSource>>>> = Default::default();
        app.wm.set_app_quit_guard(Some(Rc::new({
            let sources = app_sources.clone();
            move |ctx: &mut teksilo_core::widget::EventContext| {
                sources.borrow_mut().push(ctx.quit_source());
                teksilo_core::CloseResponse::Veto
            }
        })));
        present_box(app, refuser_winit, &answers);
        app.post_event(event_loop);
        app.window_event(event_loop, refuser_winit, WindowEvent::RedrawRequested);
        assert!(has_box(app, refuser));
        const WRITTEN: teksilo_settings::SettingsKey<String> =
            teksilo_settings::SettingsKey::new("test.written", String::new);
        let on_disk = || std::fs::read_to_string(&settings_path).unwrap_or_default();
        let written = app
            .settings
            .as_ref()
            .expect("opened")
            .store
            .signal_for(&WRITTEN);
        written.set("before the session ended".to_string());
        // A request its window procedure stopped waiting for (the budget ran
        // out while the loop was busy in a native modal) arrives later, for
        // a session end already over and perhaps cancelled: it asks nobody
        // and closes nothing. Dropping the `is_expired` check quits here.
        let stale = Arc::new(AtomicBool::new(false));
        let expired = teksilo_platform::os_quit::SessionEndNow::new(stale.clone());
        expired.expire();
        let windows_before = app.wm.window_count();
        app.user_event(event_loop, AppEvent::External(Box::new(expired)));
        assert!(
            stale.load(Ordering::Acquire),
            "an expired request is still answered"
        );
        assert_eq!(app.wm.window_count(), windows_before, "it closed nothing");
        assert_eq!(refuser_asks.get(), 0, "and asked no guard");
        // As Windows' session end asks (`WM_QUERYENDSESSION`, or a lone
        // `WM_ENDSESSION`): the window procedure posts `SessionEndNow` and
        // runs the messages until it is finished.
        let session_ended = Arc::new(AtomicBool::new(false));
        app.user_event(
            event_loop,
            AppEvent::External(Box::new(teksilo_platform::os_quit::SessionEndNow::new(
                session_ended.clone(),
            ))),
        );
        assert!(
            session_ended.load(Ordering::Acquire),
            "the request is finished when the loop has handled it"
        );
        assert!(
            on_disk().contains("before the session ended"),
            "the settings are on disk when `quit_now` returns"
        );
        assert!(app.wm.is_empty(), "every window closed before it returned");
        assert_eq!(refuser_asks.get(), 1, "the refusing guard was asked once");
        assert_eq!(
            *refuser_sources.borrow(),
            [Some(teksilo_core::QuitSource::SessionEnd)],
            "and read where the quit came from"
        );
        assert_eq!(deferrer_asks.get(), 1, "the deferring guard was asked once");
        assert_eq!(
            *deferred_answers.borrow(),
            [teksilo_widgets::StandardButton::Cancel],
            "the box it queued, never shown, answered Cancel as its window closed"
        );
        assert_eq!(
            *app_sources.borrow(),
            [Some(teksilo_core::QuitSource::SessionEnd)],
            "the application's guard was asked once, and overruled"
        );
        app.wm.set_app_quit_guard(None);
        assert_eq!(
            answers.borrow().last(),
            Some(&(
                teksilo_widgets::StandardButton::Cancel,
                MessageBoxDismissal::Programmatic
            )),
            "the box answered Cancel"
        );
        assert!(!app.wm.quit_in_progress());
        assert!(
            event_loop.exiting(),
            "a completed quit ends the loop, under QuitPolicy::Explicit too"
        );
        // `exiting` writes them too: on macOS AppKit ends the process right
        // after it, and `run` never returns to flush.
        written.set("before exiting".to_string());
        app.exiting(event_loop);
        assert!(
            on_disk().contains("before exiting"),
            "the settings are on disk when `exiting` returns"
        );

        for (id, managed) in aside {
            app.wm.reinsert_managed(id, managed);
        }
    });

    // -- (n) a waker outlives the event loop harmlessly
    //
    // winit's X11 `request_redraw` unwraps a send to the event loop, which
    // panics once the loop is gone. The window's waker is disconnected three
    // times over (`exiting`, the driver's backstop, the window's `Drop`);
    // taking all three out makes this wake panic its thread.
    let waker = saved_waker
        .borrow_mut()
        .take()
        .expect("claim (l) saved the window's waker");
    std::thread::spawn(move || {
        waker.wake(WakeKind::Draw);
        waker.wake(WakeKind::Layout);
    })
    .join()
    .expect("a wake after the event loop ended must not panic");

    // -- (s) a producer that commits through the end of the loop
    //
    // It woke its window at every commit until `exiting` disconnected the
    // waker, kept committing while the windows dropped, and commits on now
    // with nobody attached. A wake reaching winit after the loop panics the
    // producer's thread on X11.
    let (source, stop, producer) = exit_flood
        .borrow_mut()
        .take()
        .expect("claim (s) started its producer");
    let ended = source.generation();
    while source.generation() < ended + 100 {
        std::thread::yield_now();
    }
    assert_eq!(
        source.stats().attachments,
        0,
        "the windows' attachments went with them"
    );
    stop.store(true, Ordering::Release);
    producer
        .join()
        .expect("a producer committing as the loop ended must not panic");
}

/// Names the scratch directory of the child process the signal tests
/// ([`a_termination_signal_quits_through_the_guards`],
/// [`a_hangup_ignored_before_the_application_started_stays_ignored`]) run;
/// set, the test is that child.
const SIGNAL_CHILD: &str = "TEKSILO_LOOP_TEST_SIGNAL_CHILD";

/// `SIGTERM` sent to a running application quits it: its window's guard is
/// asked once, reads `QuitSource::Signal`, and is overruled when it
/// refuses; the settings reach the disk; the process exits normally rather
/// than dying of the signal. The application runs in a child process (this
/// same test, told so by [`SIGNAL_CHILD`]), since the signal's
/// registration is the whole process's.
#[test]
#[ignore = "needs a display server and a wgpu adapter; CI runs it under Xvfb \
            (see the test-x11 job in .github/workflows/ci.yml)"]
fn a_termination_signal_quits_through_the_guards() {
    if let Some(dir) = std::env::var_os(SIGNAL_CHILD) {
        signal_child(std::path::PathBuf::from(dir));
        return;
    }
    let (dir, mut child) =
        start_signal_child("a_termination_signal_quits_through_the_guards", false);
    send_signal(&child, "-TERM");
    end_of_signal_child(&dir, &mut child);
}

/// A process started with `SIGHUP` ignored (`nohup`, a daemon's parent)
/// keeps ignoring it: the application does not take the signal over, so
/// `SIGHUP` asks no guard and ends nothing, while `SIGTERM` still quits
/// through the guards. Registering both signals whatever their inherited
/// disposition made `SIGHUP` quit the application under `nohup`, and kill
/// it once the loop had ended.
#[test]
#[ignore = "needs a display server and a wgpu adapter; CI runs it under Xvfb \
            (see the test-x11 job in .github/workflows/ci.yml)"]
fn a_hangup_ignored_before_the_application_started_stays_ignored() {
    if let Some(dir) = std::env::var_os(SIGNAL_CHILD) {
        signal_child(std::path::PathBuf::from(dir));
        return;
    }
    let (dir, mut child) = start_signal_child(
        "a_hangup_ignored_before_the_application_started_stays_ignored",
        true,
    );
    send_signal(&child, "-HUP");
    std::thread::sleep(Duration::from_millis(1500));
    assert!(
        child.try_wait().expect("the child is ours").is_none(),
        "the ignored SIGHUP left the application running"
    );
    assert!(!dir.path().join("guard").exists(), "and asked no guard");
    send_signal(&child, "-TERM");
    end_of_signal_child(&dir, &mut child);
}

/// Start the signal test named `test` again as the child application, with
/// `SIGHUP` ignored from before `exec` when `ignore_hangup` is set, and
/// wait until it says it is ready.
fn start_signal_child(test: &str, ignore_hangup: bool) -> (tempfile::TempDir, std::process::Child) {
    use std::os::unix::process::CommandExt;
    let dir = tempfile::tempdir().expect("a scratch directory");
    let name = format!(
        "{}::{test}",
        module_path!()
            .split_once("::")
            .map_or(module_path!(), |(_, rest)| rest)
    );
    let mut command = std::process::Command::new(std::env::current_exe().expect("this test"));
    command
        .args([name.as_str(), "--exact", "--ignored", "--test-threads=1"])
        .env(SIGNAL_CHILD, dir.path())
        .stdout(std::process::Stdio::null());
    if ignore_hangup {
        // SAFETY: between fork and exec only async-signal-safe calls are
        // allowed, and `signal` is one; an ignored disposition survives
        // `exec`, as `nohup` relies on.
        unsafe {
            command.pre_exec(|| {
                libc::signal(libc::SIGHUP, libc::SIG_IGN);
                Ok(())
            });
        }
    }
    let mut child = command.spawn().expect("the child starts");
    let ready = dir.path().join("ready");
    let started = Instant::now();
    while !ready.exists() {
        if started.elapsed() > Duration::from_secs(60) || child.try_wait().ok().flatten().is_some()
        {
            let _ = child.kill();
            panic!("the child application never got going");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    (dir, child)
}

/// Send the signal `flag` (as `kill` spells it) to `child`.
fn send_signal(child: &std::process::Child, flag: &str) {
    let killed = std::process::Command::new("kill")
        .args([flag, &child.id().to_string()])
        .status()
        .expect("kill runs");
    assert!(killed.success());
}

/// Wait for the child application sent `SIGTERM` to end, and check it
/// quit through its guard and wrote its settings.
fn end_of_signal_child(dir: &tempfile::TempDir, child: &mut std::process::Child) {
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().expect("the child is ours") {
            break status;
        }
        if started.elapsed() > Duration::from_secs(90) {
            let _ = child.kill();
            panic!("SIGTERM did not end the application");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(
        status.success(),
        "the application quit and its test passed, rather than dying of the signal: {status:?}"
    );
    assert_eq!(
        std::fs::read_to_string(dir.path().join("guard"))
            .ok()
            .as_deref(),
        Some("Some(Signal)"),
        "the window's guard was asked once, and read where the quit came from"
    );
    let settings = std::fs::read_to_string(
        teksilo_settings::AppPaths::for_testing(dir.path()).config_file("settings"),
    )
    .unwrap_or_default();
    assert!(
        settings.contains("written before the signal"),
        "the settings reached the disk: {settings:?}"
    );
}

/// The child of the signal tests: an
/// application with one refusing guard and an hour's settings debounce,
/// which says it is ready once its loop turns, then runs until something
/// ends it.
fn signal_child(dir: std::path::PathBuf) {
    const KEY: teksilo_settings::SettingsKey<String> =
        teksilo_settings::SettingsKey::new("test.written", String::new);
    let guard_file = dir.join("guard");
    let builder = TeksiloAppBuilder::new()
        .theme(teksilo_core::presets::intui::light())
        .app_paths(teksilo_settings::AppPaths::for_testing(&dir))
        .settings(
            teksilo_settings::SettingsBundle::new()
                .with_store_name("settings")
                .with_debounce(Duration::from_secs(3600)),
        )
        .settings_watch(false)
        .initial_window(
            WindowConfig::new()
                .title("teksilo loop test: signal child")
                .size(200, 120)
                .on_close_requested(move |ctx| {
                    let _ = std::fs::write(&guard_file, format!("{:?}", ctx.quit_source()));
                    teksilo_core::CloseResponse::Veto
                })
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
        );

    /// Forwards every callback; on the first `about_to_wait` writes the
    /// setting and says it is ready.
    struct Child<'a> {
        app: &'a mut TeksiloAppHandler,
        ready: Option<std::path::PathBuf>,
    }
    impl ApplicationHandler<AppEvent> for Child<'_> {
        fn resumed(&mut self, event_loop: &ActiveEventLoop) {
            self.app.resumed(event_loop);
        }
        fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
            self.app.new_events(event_loop, cause);
        }
        fn user_event(&mut self, event_loop: &ActiveEventLoop, event: AppEvent) {
            self.app.user_event(event_loop, event);
        }
        fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
            self.app.window_event(event_loop, id, event);
        }
        fn exiting(&mut self, event_loop: &ActiveEventLoop) {
            self.app.exiting(event_loop);
        }
        fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
            self.app.about_to_wait(event_loop);
            if let Some(ready) = self.ready.take() {
                let store = &self.app.settings.as_ref().expect("opened").store;
                store
                    .signal_for(&KEY)
                    .set("written before the signal".to_string());
                std::fs::write(ready, "").expect("the ready file");
            }
        }
    }

    builder.run_with(
        || {
            EventLoop::<AppEvent>::with_user_event()
                .with_x11()
                .with_any_thread(true)
                .build()
                .expect("winit could not build an X11 event loop (is DISPLAY set?)")
        },
        |mut event_loop, app| {
            let mut child = Child {
                app,
                ready: Some(dir.join("ready")),
            };
            event_loop
                .run_app_on_demand(&mut child)
                .expect("winit event loop exited with error");
        },
    );
}

/// Set, the test [`a_quit_from_the_first_mount_action_ends_the_run`] is its
/// own child process.
const STARTUP_QUIT_CHILD: &str = "TEKSILO_LOOP_TEST_STARTUP_QUIT_CHILD";

/// A window's mount action that quits on the first turn (an application
/// that handled its command line and has nothing to show) ends the run
/// normally. The startup check read the windows the quit had closed as an
/// application that would quit before showing anything, and panicked; on
/// macOS the panic crossed AppKit's launch callback and aborted the
/// process. The application runs in a child process, as winit builds one
/// event loop per process.
#[test]
#[ignore = "needs a display server and a wgpu adapter; CI runs it under Xvfb \
            (see the test-x11 job in .github/workflows/ci.yml)"]
fn a_quit_from_the_first_mount_action_ends_the_run() {
    if std::env::var_os(STARTUP_QUIT_CHILD).is_some() {
        startup_quit_child();
        return;
    }
    let name = format!(
        "{}::a_quit_from_the_first_mount_action_ends_the_run",
        module_path!()
            .split_once("::")
            .map_or(module_path!(), |(_, rest)| rest)
    );
    let mut child = std::process::Command::new(std::env::current_exe().expect("this test"))
        .args([name.as_str(), "--exact", "--ignored", "--test-threads=1"])
        .env(STARTUP_QUIT_CHILD, "1")
        .stdout(std::process::Stdio::null())
        .spawn()
        .expect("the child starts");
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().expect("the child is ours") {
            break status;
        }
        if started.elapsed() > Duration::from_secs(60) {
            let _ = child.kill();
            panic!("the application that quit while starting never ended");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(
        status.success(),
        "the application ended normally rather than panicking: {status:?}"
    );
}

/// The child of [`a_quit_from_the_first_mount_action_ends_the_run`]: one
/// window, whose root quits from its mount action.
fn startup_quit_child() {
    #[derive(Debug)]
    struct QuitsAtOnce;
    impl teksilo_core::widget::Widget for QuitsAtOnce {
        fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
            ctx.run_after_mount(|ctx| ctx.quit_forced());
            Vec::new()
        }
        fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
            proposal.resolve(0.0, 0.0).into()
        }
    }
    TeksiloAppBuilder::new()
        .theme(teksilo_core::presets::intui::light())
        .initial_window(
            WindowConfig::new()
                .title("teksilo loop test: quits while starting")
                .size(200, 120)
                .root(|tree, _state| tree.add(QuitsAtOnce)),
        )
        .run_with(
            || {
                EventLoop::<AppEvent>::with_user_event()
                    .with_x11()
                    .with_any_thread(true)
                    .build()
                    .expect("winit could not build an X11 event loop (is DISPLAY set?)")
            },
            |mut event_loop, app| {
                event_loop
                    .run_app_on_demand(app)
                    .expect("winit event loop exited with error");
                assert!(app.wm.quit_completed(), "the run ended by the quit");
            },
        );
}

/// Set, the test [`a_signal_with_no_window_open_ends_the_loop_in_its_callback`]
/// is its own child process.
const SIGNAL_NO_WINDOW_CHILD: &str = "TEKSILO_LOOP_TEST_SIGNAL_NO_WINDOW_CHILD";

/// A quit carried out at once (a termination signal, `taskkill` on
/// Windows) with no window open tells the loop to end in the callback that
/// carried it out. It was told at the turn's end, in `about_to_wait`, and
/// winit on Windows reads its exit flag only after the next message: an
/// idle application with no window, quit by `taskkill`, hung until
/// something else woke it. Runs in a child process, as winit builds one
/// event loop per process.
#[test]
#[ignore = "needs a display server and a wgpu adapter; CI runs it under Xvfb \
            (see the test-x11 job in .github/workflows/ci.yml)"]
fn a_signal_with_no_window_open_ends_the_loop_in_its_callback() {
    run_no_window_child(
        "a_signal_with_no_window_open_ends_the_loop_in_its_callback",
        "signal",
    );
}

/// The request Windows' console handler posts as the console closes
/// ([`ConsoleClosing`](teksilo_platform::os_quit::ConsoleClosing)) quits the
/// application at once, as a termination signal does, and says it has
/// finished, which the handler waits for before it lets Windows end the
/// process. Windows' default handler ended the process there, past every
/// guard. The handler itself is Windows-only, checked on a Windows run;
/// this is its routing, which is the same on every host.
#[test]
#[ignore = "needs a display server and a wgpu adapter; CI runs it under Xvfb \
            (see the test-x11 job in .github/workflows/ci.yml)"]
fn a_console_closing_request_quits_and_says_it_has_finished() {
    run_no_window_child(
        "a_console_closing_request_quits_and_says_it_has_finished",
        "console",
    );
}

/// `taskkill` without `/F` reaching winit's hidden window
/// ([`HiddenWindowClose`](teksilo_platform::os_quit::HiddenWindowClose)):
/// with no window open it quits as `SIGTERM` does, the loop told to end in
/// that callback; with a window open it runs a guarded quit as
/// `QuitSource::UserQuit`, which a guard may refuse, and the application
/// goes on. It was an overruling quit either way, so a `taskkill` that
/// picked that window (every other one minimised below it) overruled a
/// document's guard.
#[test]
#[ignore = "needs a display server and a wgpu adapter; CI runs it under Xvfb \
            (see the test-x11 job in .github/workflows/ci.yml)"]
fn taskkill_on_the_hidden_window_quits_by_whether_a_window_is_open() {
    // As the child, the one case it was started for: winit builds one
    // event loop per process.
    if let Some(what) = std::env::var_os(SIGNAL_NO_WINDOW_CHILD) {
        no_window_child(what.to_str().expect("ascii"));
        return;
    }
    run_no_window_child(
        "taskkill_on_the_hidden_window_quits_by_whether_a_window_is_open",
        "hidden",
    );
    run_no_window_child(
        "taskkill_on_the_hidden_window_quits_by_whether_a_window_is_open",
        "hidden-with-window",
    );
}

/// The GPU is lost, the last window on it is closed before it draws, and the
/// next window opens another: nothing but the process held the lost one.
#[test]
#[ignore = "needs a display server and a wgpu adapter; CI runs it under Xvfb \
            (see the test-x11 job in .github/workflows/ci.yml)"]
fn a_window_opened_after_the_last_one_on_a_lost_gpu_closed_draws() {
    run_no_window_child(
        "a_window_opened_after_the_last_one_on_a_lost_gpu_closed_draws",
        "lost-gpu",
    );
}

/// Run `test` again as [`no_window_child`], sending it `what`.
fn run_no_window_child(test: &str, what: &str) {
    if let Some(what) = std::env::var_os(SIGNAL_NO_WINDOW_CHILD) {
        no_window_child(what.to_str().expect("ascii"));
        return;
    }
    let name = format!(
        "{}::{test}",
        module_path!()
            .split_once("::")
            .map_or(module_path!(), |(_, rest)| rest)
    );
    let status = std::process::Command::new(std::env::current_exe().expect("this test"))
        .args([name.as_str(), "--exact", "--ignored", "--test-threads=1"])
        .env(SIGNAL_NO_WINDOW_CHILD, what)
        .stdout(std::process::Stdio::null())
        .status()
        .expect("the child runs");
    assert!(status.success(), "the child's claims held: {status:?}");
}

/// The child of [`a_signal_with_no_window_open_ends_the_loop_in_its_callback`]
/// and [`a_console_closing_request_quits_and_says_it_has_finished`]: an application
/// with no window, under `QuitPolicy::Explicit`, handed a termination
/// signal (`what` is `signal`) or a closing console (`console`) on its
/// first `about_to_wait`.
fn no_window_child(what: &str) {
    if what == "hidden-with-window" {
        hidden_close_with_a_window_child();
        return;
    }
    struct Child<'a> {
        app: &'a mut TeksiloAppHandler,
        sent: bool,
        console: bool,
        hidden: bool,
        lost_gpu: bool,
    }
    impl ApplicationHandler<AppEvent> for Child<'_> {
        fn resumed(&mut self, event_loop: &ActiveEventLoop) {
            self.app.resumed(event_loop);
        }
        fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
            self.app.new_events(event_loop, cause);
        }
        fn user_event(&mut self, event_loop: &ActiveEventLoop, event: AppEvent) {
            self.app.user_event(event_loop, event);
        }
        fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
            self.app.window_event(event_loop, id, event);
        }
        fn exiting(&mut self, event_loop: &ActiveEventLoop) {
            self.app.exiting(event_loop);
        }
        fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
            if !std::mem::replace(&mut self.sent, true) {
                assert!(!event_loop.exiting(), "running with no window open");
                if self.lost_gpu {
                    lose_the_gpu_with_its_last_window(self.app, event_loop);
                }
                if self.hidden {
                    self.app.user_event(
                        event_loop,
                        AppEvent::External(Box::new(teksilo_platform::os_quit::HiddenWindowClose)),
                    );
                } else if self.console {
                    let done = Arc::new(AtomicBool::new(false));
                    self.app.user_event(
                        event_loop,
                        AppEvent::External(Box::new(
                            teksilo_platform::os_quit::ConsoleClosing::new(false, done.clone()),
                        )),
                    );
                    assert!(
                        done.load(Ordering::Acquire),
                        "the console handler is told the application has finished"
                    );
                } else {
                    self.app.user_event(
                        event_loop,
                        AppEvent::External(Box::new(
                            teksilo_platform::os_quit::TerminationSignal {
                                signal: teksilo_platform::os_quit::SIGTERM,
                            },
                        )),
                    );
                }
                assert!(
                    event_loop.exiting(),
                    "the request's own callback told the loop to end"
                );
            }
            self.app.about_to_wait(event_loop);
        }
    }
    TeksiloAppBuilder::new()
        .theme(teksilo_core::presets::intui::light())
        .quit_policy(crate::QuitPolicy::Explicit)
        .run_with(
            || {
                EventLoop::<AppEvent>::with_user_event()
                    .with_x11()
                    .with_any_thread(true)
                    .build()
                    .expect("winit could not build an X11 event loop (is DISPLAY set?)")
            },
            |mut event_loop, app| {
                let mut child = Child {
                    app,
                    sent: false,
                    console: what == "console",
                    hidden: what == "hidden",
                    lost_gpu: what == "lost-gpu",
                };
                event_loop
                    .run_app_on_demand(&mut child)
                    .expect("winit event loop exited with error");
                assert!(child.sent, "the signal was sent");
                assert!(child.app.wm.quit_completed(), "the run ended by the quit");
            },
        );
}

fn lose_the_gpu_with_its_last_window(app: &mut TeksiloAppHandler, event_loop: &ActiveEventLoop) {
    let open = |app: &mut TeksiloAppHandler| {
        let id = app.wm.create_window(
            WindowConfig::new()
                .title("teksilo loop test: last on its GPU")
                .size(200, 120)
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
            event_loop,
        );
        (id, app.wm.winit_id_for_teksilo(id).expect("just created"))
    };
    let has_gpu =
        |app: &TeksiloAppHandler, id: WindowId| app.wm.windows_map()[&id].platform_window.has_gpu();
    let (last, winit) = open(app);
    app.wm.windows_map()[&winit]
        .platform_window
        .lose_gpu_for_testing();
    let started = Instant::now();
    while has_gpu(app, winit) {
        assert!(started.elapsed() < Duration::from_secs(5), "never reported");
        std::thread::sleep(Duration::from_millis(1));
    }
    app.wm.close_window(last);
    let (next, winit) = open(app);
    app.window_event(event_loop, winit, WindowEvent::RedrawRequested);
    assert!(has_gpu(app, winit), "at its first frame");
    app.wm.close_window(next);
}

/// The child of [`taskkill_on_the_hidden_window_quits_by_whether_a_window_is_open`]
/// with a window open whose guard refuses: `HiddenWindowClose` asks it once
/// with `UserQuit`, the refusal stands, and the loop goes on.
fn hidden_close_with_a_window_child() {
    static ASKED: std::sync::Mutex<Vec<Option<teksilo_core::QuitSource>>> =
        std::sync::Mutex::new(Vec::new());
    struct Child<'a> {
        app: &'a mut TeksiloAppHandler,
        sent: bool,
    }
    impl ApplicationHandler<AppEvent> for Child<'_> {
        fn resumed(&mut self, event_loop: &ActiveEventLoop) {
            self.app.resumed(event_loop);
        }
        fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
            self.app.new_events(event_loop, cause);
        }
        fn user_event(&mut self, event_loop: &ActiveEventLoop, event: AppEvent) {
            self.app.user_event(event_loop, event);
        }
        fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
            self.app.window_event(event_loop, id, event);
        }
        fn exiting(&mut self, event_loop: &ActiveEventLoop) {
            self.app.exiting(event_loop);
        }
        fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
            if !std::mem::replace(&mut self.sent, true) {
                assert_eq!(self.app.wm.window_count(), 1, "one window open");
                self.app.user_event(
                    event_loop,
                    AppEvent::External(Box::new(teksilo_platform::os_quit::HiddenWindowClose)),
                );
                assert_eq!(
                    *ASKED.lock().expect("not poisoned"),
                    [Some(teksilo_core::QuitSource::UserQuit)],
                    "the window's guard was asked, as for the Dock's Quit"
                );
                assert_eq!(
                    self.app.wm.window_count(),
                    1,
                    "its refusal stands: the window stays open"
                );
                assert!(!event_loop.exiting(), "and the application goes on");
                event_loop.exit();
            }
            self.app.about_to_wait(event_loop);
        }
    }
    TeksiloAppBuilder::new()
        .theme(teksilo_core::presets::intui::light())
        .initial_window(
            WindowConfig::new()
                .title("teksilo loop test: taskkill with a window open")
                .size(200, 120)
                .on_close_requested(|ctx| {
                    ASKED.lock().expect("not poisoned").push(ctx.quit_source());
                    teksilo_core::CloseResponse::Veto
                })
                .root(|tree, _state| tree.add(logging_leaf(&Default::default(), false))),
        )
        .run_with(
            || {
                EventLoop::<AppEvent>::with_user_event()
                    .with_x11()
                    .with_any_thread(true)
                    .build()
                    .expect("winit could not build an X11 event loop (is DISPLAY set?)")
            },
            |mut event_loop, app| {
                let mut child = Child { app, sent: false };
                event_loop
                    .run_app_on_demand(&mut child)
                    .expect("winit event loop exited with error");
                assert!(child.sent, "the request was sent");
            },
        );
}

/// Set, the test [`a_key_held_into_a_blocked_window_reaches_nothing_there`]
/// is its own child process.
const HELD_KEY_CHILD: &str = "TEKSILO_LOOP_TEST_HELD_KEY_CHILD";

/// A key held while the focus moves to a window a modal dialog blocks
/// reaches nothing in that window, and the dialog comes forward. winit makes
/// up a press for every key held as a window gains the focus (X11 and
/// Windows, `is_synthetic`): Return held on a dialog's button, its window
/// gone, used to activate what the window under it had focused. Driven with
/// real X events: the key held through XTest on the dialog, then the X
/// focus moved to the window it blocks. Where XTest holds no key (a
/// rootless Xwayland injects only through libei) it says so and skips;
/// where the key is held and no made-up press arrives, it fails. CI's
/// Xvfb runs it. Runs in a child process, as winit builds one event loop
/// per process.
#[test]
#[ignore = "needs a display server and a wgpu adapter; CI runs it under Xvfb \
            (see the test-x11 job in .github/workflows/ci.yml)"]
fn a_key_held_into_a_blocked_window_reaches_nothing_there() {
    if std::env::var_os(HELD_KEY_CHILD).is_some() {
        held_key_child();
        return;
    }
    let name = format!(
        "{}::a_key_held_into_a_blocked_window_reaches_nothing_there",
        module_path!()
            .split_once("::")
            .map_or(module_path!(), |(_, rest)| rest)
    );
    let status = std::process::Command::new(std::env::current_exe().expect("this test"))
        .args([name.as_str(), "--exact", "--ignored", "--test-threads=1"])
        .env(HELD_KEY_CHILD, "1")
        .stdout(std::process::Stdio::null())
        .status()
        .expect("the child runs");
    assert!(status.success(), "the child's claims held: {status:?}");
}

/// The child of [`a_key_held_into_a_blocked_window_reaches_nothing_there`].
fn held_key_child() {
    use std::sync::atomic::AtomicUsize;
    use teksilo_core::widget_builder::WidgetBuilder;
    use x11rb::connection::Connection as _;
    use x11rb::protocol::xproto::{ConnectionExt as _, InputFocus};
    use x11rb::protocol::xtest::ConnectionExt as _;

    /// The KeyDowns the owner's focused widget received.
    static KEYS: AtomicUsize = AtomicUsize::new(0);
    /// Return in the evdev keymap Xvfb and Xwayland start with.
    const RETURN: u8 = 36;
    const KEY_PRESS: u8 = 2;
    const KEY_RELEASE: u8 = 3;

    #[derive(Debug)]
    struct Keys;
    impl teksilo_core::widget::Widget for Keys {
        fn layout_response(&self, proposal: SizeProposal, _ctx: &LayoutContext) -> LayoutResponse {
            proposal.resolve(100.0, 100.0).into()
        }
    }

    enum Phase {
        OpenDialog,
        DialogFocused(Instant),
        HoldKey(Instant),
        OwnerFocused(Instant),
        Settle(Instant),
    }

    struct Child<'a> {
        app: &'a mut TeksiloAppHandler,
        x: teksilo_platform::x11::X11Connection,
        phase: Phase,
        owner: Option<crate::TeksiloWindowId>,
        dialog: Option<crate::TeksiloWindowId>,
        /// A made-up press reached the owner window.
        synthetic_press: bool,
        done: bool,
    }
    impl Child<'_> {
        fn focus_x(&self, window: crate::TeksiloWindowId) {
            self.x
                .conn()
                .set_input_focus(InputFocus::PARENT, xid(self.app, window), 0u32)
                .expect("send SetInputFocus");
            self.x.conn().flush().expect("flush");
        }
        fn key(&self, type_: u8) {
            self.x
                .conn()
                .xtest_fake_input(type_, RETURN, 0, self.x.root(), 0, 0, 0)
                .expect("send XTest FakeInput");
            self.x.conn().flush().expect("flush");
        }
        fn focused(&mut self, id: crate::TeksiloWindowId) -> bool {
            self.app
                .wm
                .get_by_teksilo_mut(id)
                .is_some_and(|managed| managed.focused)
        }
    }
    impl ApplicationHandler<AppEvent> for Child<'_> {
        fn resumed(&mut self, event_loop: &ActiveEventLoop) {
            self.app.resumed(event_loop);
        }
        fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
            self.app.new_events(event_loop, cause);
        }
        fn user_event(&mut self, event_loop: &ActiveEventLoop, event: AppEvent) {
            self.app.user_event(event_loop, event);
        }
        fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
            if let WindowEvent::KeyboardInput {
                event: key,
                is_synthetic: true,
                ..
            } = &event
                && key.state == ElementState::Pressed
                && self
                    .owner
                    .and_then(|owner| self.app.wm.winit_id_for_teksilo(owner))
                    == Some(id)
            {
                self.synthetic_press = true;
            }
            self.app.window_event(event_loop, id, event);
        }
        fn exiting(&mut self, event_loop: &ActiveEventLoop) {
            self.app.exiting(event_loop);
        }
        fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
            self.app.about_to_wait(event_loop);
            if self.done {
                return;
            }
            let now = Instant::now();
            match self.phase {
                Phase::OpenDialog => {
                    let owner = self.app.wm.find_window("owner").expect("the owner is open");
                    let dialog = self.app.wm.create_window(
                        WindowConfig::new()
                            .title("teksilo loop test: the dialog")
                            .size(160, 100)
                            .modal_to(owner)
                            .root(|tree, _state| {
                                tree.add(logging_leaf(&Default::default(), false))
                            }),
                        event_loop,
                    );
                    self.owner = Some(owner);
                    self.dialog = Some(dialog);
                    self.focus_x(dialog);
                    self.phase = Phase::DialogFocused(now + Duration::from_secs(10));
                }
                Phase::DialogFocused(deadline) => {
                    let dialog = self.dialog.expect("opened");
                    if self.focused(dialog) {
                        self.key(KEY_PRESS);
                        self.phase = Phase::HoldKey(now + Duration::from_millis(300));
                    } else {
                        assert!(now < deadline, "the dialog never took the X focus");
                        self.focus_x(dialog);
                    }
                }
                Phase::HoldKey(until) => {
                    if now >= until {
                        // A rootless Xwayland lists XTest but injects through
                        // libei, which a private session lacks: the key is
                        // not down, and nothing here can be tested.
                        let keymap = self
                            .x
                            .conn()
                            .query_keymap()
                            .expect("send QueryKeymap")
                            .reply()
                            .expect("read the keymap")
                            .keys;
                        if keymap[usize::from(RETURN / 8)] & (1 << (RETURN % 8)) == 0 {
                            eprintln!(
                                "a_key_held_into_a_blocked_window_reaches_nothing_there: \
                                 XTest holds no key on this X server; skipped (CI's Xvfb runs it)"
                            );
                            self.done = true;
                            event_loop.exit();
                            return;
                        }
                        let owner = self.owner.expect("open");
                        assert!(self.app.wm.is_blocked(owner), "the dialog blocks its owner");
                        crate::window_manager::activation_log::take();
                        self.focus_x(owner);
                        self.phase = Phase::OwnerFocused(now + Duration::from_secs(10));
                    }
                }
                Phase::OwnerFocused(deadline) => {
                    if self.synthetic_press {
                        self.phase = Phase::Settle(now + Duration::from_millis(300));
                    } else {
                        assert!(
                            now < deadline,
                            "no made-up press reached the owner as it took the focus \
                             (does this X server have XTest?)"
                        );
                    }
                }
                Phase::Settle(until) => {
                    if now >= until {
                        self.key(KEY_RELEASE);
                        assert_eq!(
                            KEYS.load(Ordering::Acquire),
                            0,
                            "the held key reached nothing in the blocked window"
                        );
                        let dialog = self.dialog.expect("opened");
                        let dialog_winit = self.app.wm.winit_id_for_teksilo(dialog).expect("open");
                        assert!(
                            crate::window_manager::activation_log::take().contains(&(
                                dialog_winit,
                                crate::window_manager::activation_log::Activation::Raised
                            )),
                            "and its dialog came forward"
                        );
                        self.done = true;
                        event_loop.exit();
                        return;
                    }
                }
            }
            event_loop.set_control_flow(ControlFlow::WaitUntil(now + Duration::from_millis(20)));
        }
    }

    TeksiloAppBuilder::new()
        .theme(teksilo_core::presets::intui::light())
        .initial_window(
            WindowConfig::new()
                .id("owner")
                .title("teksilo loop test: the blocked owner")
                .size(240, 160)
                .root(|tree, _state| {
                    let keys = tree.add(Keys.focusable(true).on_key(|event, _ctx| {
                        if matches!(event, teksilo_core::event::WidgetEvent::KeyDown { .. }) {
                            KEYS.fetch_add(1, Ordering::AcqRel);
                        }
                        teksilo_core::event::EventResponse::Ignored
                    }));
                    tree.focus(keys);
                    keys
                }),
        )
        .run_with(
            || {
                EventLoop::<AppEvent>::with_user_event()
                    .with_x11()
                    .with_any_thread(true)
                    .build()
                    .expect("winit could not build an X11 event loop (is DISPLAY set?)")
            },
            |mut event_loop, app| {
                let x = teksilo_platform::x11::X11Connection::open().expect("connect to $DISPLAY");
                let mut child = Child {
                    app,
                    x,
                    phase: Phase::OpenDialog,
                    owner: None,
                    dialog: None,
                    synthetic_press: false,
                    done: false,
                };
                event_loop
                    .run_app_on_demand(&mut child)
                    .expect("winit event loop exited with error");
                assert!(child.done, "the claims ran to their end");
            },
        );
}

/// Set, the test [`a_signal_before_the_loop_quits_it_as_it_starts`] is its
/// own child process, writing what it saw into the directory it names.
const WATCH_CHILD: &str = "TEKSILO_LOOP_TEST_WATCH_CHILD";

/// An application holding a `TerminationWatch` lives through a `SIGTERM`
/// that arrives before its loop, and its loop then quits as it starts: the
/// application's guard is asked once with `QuitSource::Signal`, no window is
/// built, and `run` returns. A second `SIGTERM` after `run` has returned is
/// only counted, so the shutdown that follows finishes. Without the watch
/// the first signal ended the process before the loop existed.
#[test]
#[ignore = "needs a display server and a wgpu adapter; CI runs it under Xvfb \
            (see the test-x11 job in .github/workflows/ci.yml)"]
fn a_signal_before_the_loop_quits_it_as_it_starts() {
    if let Some(dir) = std::env::var_os(WATCH_CHILD) {
        watch_child(std::path::PathBuf::from(dir));
        return;
    }
    let dir = tempfile::tempdir().expect("a scratch directory");
    let name = format!(
        "{}::a_signal_before_the_loop_quits_it_as_it_starts",
        module_path!()
            .split_once("::")
            .map_or(module_path!(), |(_, rest)| rest)
    );
    let mut child = std::process::Command::new(std::env::current_exe().expect("this test"))
        .args([name.as_str(), "--exact", "--ignored", "--test-threads=1"])
        .env(WATCH_CHILD, dir.path())
        .stdout(std::process::Stdio::null())
        .spawn()
        .expect("the child starts");
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().expect("the child is ours") {
            break status;
        }
        if started.elapsed() > Duration::from_secs(60) {
            let _ = child.kill();
            panic!("the application signalled before its loop never ended");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(
        status.success(),
        "the application lived through both signals and its claims held: {status:?}"
    );
    let read = |file: &str| std::fs::read_to_string(dir.path().join(file)).ok();
    assert_eq!(
        read("guard").as_deref(),
        Some("Some(Signal)"),
        "the application's guard was asked, and read where the quit came from"
    );
    assert_eq!(read("built"), None, "no window was built");
    assert_eq!(
        read("after").as_deref(),
        Some("2"),
        "the signal after the loop was counted"
    );
}

/// The child of [`a_signal_before_the_loop_quits_it_as_it_starts`].
fn watch_child(dir: std::path::PathBuf) {
    let send_term = || {
        let sent = std::process::Command::new("kill")
            .args(["-TERM", &std::process::id().to_string()])
            .status()
            .expect("kill runs");
        assert!(sent.success());
    };
    let wait_for = |watch: &crate::TerminationWatch, count: u32| {
        let started = Instant::now();
        while watch.signals_received() < count {
            assert!(
                started.elapsed() < Duration::from_secs(10),
                "no signal heard"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    let watch = crate::TerminationWatch::install().expect("the watch");
    send_term();
    wait_for(&watch, 1);

    let guard_file = dir.join("guard");
    let built_file = dir.join("built");
    TeksiloAppBuilder::new()
        .theme(teksilo_core::presets::intui::light())
        .termination_watch(&watch)
        .on_quit_requested(move |ctx| {
            let _ = std::fs::write(&guard_file, format!("{:?}", ctx.quit_source()));
            teksilo_core::CloseResponse::Veto
        })
        .initial_window(
            WindowConfig::new()
                .title("teksilo loop test: signalled before the loop")
                .size(200, 120)
                .root(move |tree, _state| {
                    let _ = std::fs::write(&built_file, "");
                    tree.add(logging_leaf(&Default::default(), false))
                }),
        )
        .run_with(
            || {
                EventLoop::<AppEvent>::with_user_event()
                    .with_x11()
                    .with_any_thread(true)
                    .build()
                    .expect("winit could not build an X11 event loop (is DISPLAY set?)")
            },
            |mut event_loop, app| {
                event_loop
                    .run_app_on_demand(app)
                    .expect("winit event loop exited with error");
                assert!(app.wm.quit_completed(), "the run ended by the quit");
                assert_eq!(app.wm.window_count(), 0, "and no window was opened");
            },
        );

    send_term();
    wait_for(&watch, 2);
    std::fs::write(dir.join("after"), watch.signals_received().to_string())
        .expect("the after file");
}
