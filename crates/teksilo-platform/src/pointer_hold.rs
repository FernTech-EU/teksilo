// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! Holding the system pointer for a drag that the edge of the screen must
//! not stop (`.endless_drag()`).
//!
//! [`PointerHold::take`] hides the pointer and keeps it from leaving;
//! dropping the hold shows it again where the button went down (on macOS, a
//! few points from it when the window lost the focus meanwhile). In between,
//! the event loop hands it what the system reports of the mouse, and gets the
//! distance the pointer would have gone, in logical points.
//!
//! How, per system:
//!
//! | | the pointer | its movement |
//! |---|---|---|
//! | Wayland | locked (`zwp_locked_pointer_v1`) | `zwp_relative_pointer_v1`, without acceleration |
//! | macOS | dissociated from the mouse | the event's `deltaX` / `deltaY` |
//! | Windows | clipped to one pixel | raw input (`WM_INPUT`) |
//! | X11 | put back to the middle each time it nears an edge | the difference between two positions |
//!
//! winit does the first three (`CursorGrabMode::Locked`) and refuses on X11,
//! which has no such request.
//!
//! # How far a raw unit goes
//!
//! The same hand movement should turn a view by the same amount held or not,
//! at the system's default pointer speed. On macOS a unit is a point, with
//! the system's own acceleration in it. On Wayland it is what libinput
//! reports before acceleration, normalised to a 1000 dpi mouse and counted in
//! the units surfaces are laid out in, so one point as well. On Windows it is
//! one step of the mouse, which at the default speed is one physical pixel.
//! On X11 the movement is the pointer's own. The factor is therefore 1 in the
//! unit each system counts in, and only Windows and X11 divide by the
//! window's scale.

// Used by teksilo-app (the event loop's pointer hold).

use std::sync::Arc;

use teksilo_canvas::{Point, Vec2};
use winit::dpi::{LogicalPosition, PhysicalPosition};
use winit::window::{CursorGrabMode, Window};

use crate::window_system::WindowSystem;

/// The system pointer, held. Dropping it gives the pointer back, whatever
/// ended the drag.
pub struct PointerHold {
    window: Arc<Window>,
    way: Way,
    restore_to: Point,
}

/// Where the movement is read from.
enum Way {
    /// The pointer is locked: raw device motion.
    Locked(RawUnit),
    /// X11: the pointer is moved back to the middle of the window.
    Warped(Warp),
}

impl PointerHold {
    /// Hold the pointer over `window`, which runs on `system`. `pressed_at`
    /// is where the button went down and `pointer_at` where the pointer is
    /// now, both in the window's logical points.
    ///
    /// `None`, with nothing changed, when the system refuses.
    pub fn take(
        window: Arc<Window>,
        system: WindowSystem,
        pressed_at: Point,
        pointer_at: Point,
    ) -> Option<Self> {
        let scale = window.scale_factor();
        let way = if system == WindowSystem::X11 {
            let home = visible_middle(&window)?;
            let at: PhysicalPosition<f64> = logical(pointer_at).to_physical(scale);
            hide(&window);
            Way::Warped(Warp::new((at.x, at.y), home))
        } else {
            window.set_cursor_grab(CursorGrabMode::Locked).ok()?;
            hide(&window);
            // On Wayland only a locked pointer can be given a position, which
            // the compositor applies with the window's next frame. macOS
            // would count the way back in the mouse's next movement, so there
            // the pointer is put back at the end, as on X11.
            if system == WindowSystem::Wayland {
                let _ = window.set_cursor_position(logical(pressed_at));
                window.request_redraw();
            }
            Way::Locked(RawUnit::of_this_system(&window, pointer_at))
        };
        let mut hold = Self {
            window,
            way,
            restore_to: pressed_at,
        };
        hold.return_to_the_middle();
        Some(hold)
    }

    /// Where the pointer shows again once the hold is dropped.
    pub fn restore_point(&self) -> Point {
        self.restore_to
    }

    /// The window the pointer is held over.
    pub fn window_id(&self) -> winit::window::WindowId {
        self.window.id()
    }

    /// The mouse moved by `delta` raw units. `None` where the movement is
    /// read from the pointer instead ([`pointer_moved`](Self::pointer_moved)).
    pub fn mouse_moved(&mut self, delta: (f64, f64)) -> Option<Vec2> {
        match &mut self.way {
            Way::Locked(unit) => unit.points(delta, self.window.scale_factor()),
            Way::Warped(_) => None,
        }
    }

    /// The system reported the pointer at `at`, in physical pixels of the
    /// window. `None` where the pointer is locked: what it reports then is
    /// its own doing (the lock, a warp), not the user's.
    pub fn pointer_moved(&mut self, at: PhysicalPosition<f64>) -> Option<Vec2> {
        let Way::Warped(warp) = &mut self.way else {
            return None;
        };
        let (dx, dy) = warp.moved_to((at.x, at.y));
        let scale = self.window.scale_factor();
        self.return_to_the_middle();
        (dx != 0.0 || dy != 0.0).then(|| Vec2::new((dx / scale) as f32, (dy / scale) as f32))
    }

    /// On X11, move the pointer back to the middle when it has gone far
    /// enough from it.
    fn return_to_the_middle(&mut self) {
        if let Way::Warped(warp) = &mut self.way
            && let Some((x, y)) = warp.due()
        {
            let _ = self.window.set_cursor_position(PhysicalPosition::new(x, y));
        }
    }
}

impl Drop for PointerHold {
    fn drop(&mut self) {
        match self.way {
            Way::Locked(_) => {
                let _ = self.window.set_cursor_grab(CursorGrabMode::None);
                // On Windows, where the pointer stood a few points away since
                // the drag began. On Wayland it is there already, and a
                // pointer that is not locked cannot be given a position.
                //
                // Not once the focus is gone on macOS: the system has shown
                // the pointer by then, which would jump, and a pointer that is
                // moved there does not hear the mouse for a quarter of a
                // second, in the program the user went to.
                #[cfg(any(target_os = "macos", target_os = "windows"))]
                if cfg!(target_os = "windows") || self.window.has_focus() {
                    let _ = self.window.set_cursor_position(logical(self.restore_to));
                }
            }
            Way::Warped(_) => {
                let _ = self.window.set_cursor_position(logical(self.restore_to));
            }
        }
        show(&self.window);
    }
}

fn logical(p: Point) -> LogicalPosition<f64> {
    LogicalPosition::new(f64::from(p.x), f64::from(p.y))
}

/// Hide the pointer. On macOS through `NSCursor`, which acts at once: winit
/// goes through the view's cursor rectangles, which AppKit leaves alone while
/// a button is down.
fn hide(window: &Window) {
    #[cfg(target_os = "macos")]
    {
        let _ = window;
        objc2_app_kit::NSCursor::hide();
    }
    #[cfg(not(target_os = "macos"))]
    window.set_cursor_visible(false);
}

/// Show the pointer again: one call for each [`hide`], which `NSCursor`
/// counts.
fn show(window: &Window) {
    #[cfg(target_os = "macos")]
    {
        let _ = window;
        objc2_app_kit::NSCursor::unhide();
    }
    #[cfg(not(target_os = "macos"))]
    window.set_cursor_visible(true);
}

/// The middle of the part of `window` that is on its monitor, and how far
/// from it the pointer may go, in the window's physical pixels.
///
/// The visible part, because the system keeps the pointer on the screen and a
/// middle outside it would never be reached. `None` when nothing of the
/// window is on a monitor.
fn visible_middle(window: &Window) -> Option<Home> {
    let size = window.inner_size();
    let window_rect = Span2 {
        from: (0.0, 0.0),
        to: (f64::from(size.width), f64::from(size.height)),
    };
    let on_screen = window
        .inner_position()
        .ok()
        .zip(window.current_monitor())
        .map(|(origin, monitor)| {
            let (at, size) = (monitor.position(), monitor.size());
            let from = (f64::from(at.x - origin.x), f64::from(at.y - origin.y));
            Span2 {
                from,
                to: (
                    from.0 + f64::from(size.width),
                    from.1 + f64::from(size.height),
                ),
            }
        });
    Home::in_visible_part(window_rect, on_screen)
}

/// A rectangle by two corners.
#[derive(Clone, Copy, Debug)]
struct Span2 {
    from: (f64, f64),
    to: (f64, f64),
}

/// The place a warped pointer is put back to.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Home {
    at: (f64, f64),
    /// How far from it the pointer may go before it is put back.
    reach: f64,
}

impl Home {
    fn in_visible_part(window: Span2, screen: Option<Span2>) -> Option<Self> {
        let screen = screen.unwrap_or(window);
        let from = (
            window.from.0.max(screen.from.0),
            window.from.1.max(screen.from.1),
        );
        let to = (window.to.0.min(screen.to.0), window.to.1.min(screen.to.1));
        let (width, height) = (to.0 - from.0, to.1 - from.1);
        // A pointer needs room to move in: a sliver would be warped on every
        // event.
        if width < 8.0 || height < 8.0 {
            return None;
        }
        Some(Self {
            // A whole pixel: a warp goes to one, and its event is recognised
            // by its position.
            at: (
                (from.0 + width / 2.0).floor(),
                (from.1 + height / 2.0).floor(),
            ),
            reach: width.min(height) / 4.0,
        })
    }
}

/// The pointer's movement, read from positions that jump back to
/// [`Home`] now and then.
///
/// A jump is a request the server serves later, so positions from before it
/// may still arrive after it was asked for. Until its own event is seen, a
/// position counts as coming after the jump when it is nearer the middle than
/// the last one: the jump is only asked for when the two are far apart.
#[derive(Debug)]
struct Warp {
    home: Home,
    last: (f64, f64),
    /// A jump has been asked for and not seen yet.
    jumping: bool,
}

impl Warp {
    fn new(at: (f64, f64), home: Home) -> Self {
        Self {
            home,
            last: at,
            jumping: false,
        }
    }

    /// The pointer is at `at`: how far it moved.
    fn moved_to(&mut self, at: (f64, f64)) -> (f64, f64) {
        if self.jumping && distance(at, self.home.at) < distance(at, self.last) {
            self.jumping = false;
            self.last = self.home.at;
        }
        let delta = (at.0 - self.last.0, at.1 - self.last.1);
        self.last = at;
        delta
    }

    /// Where to put the pointer now, if it is far enough from the middle.
    fn due(&mut self) -> Option<(f64, f64)> {
        if self.jumping || distance(self.last, self.home.at) <= self.home.reach {
            return None;
        }
        self.jumping = true;
        Some(self.home.at)
    }
}

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// What a unit of raw device motion is worth.
#[allow(dead_code, reason = "a system builds one of the two; both are tested")]
#[derive(Debug)]
enum RawUnit {
    /// Logical points (Wayland, macOS).
    Points,
    /// Windows: steps of a mouse, or positions of an absolute device.
    Windows(WindowsMotion),
}

impl RawUnit {
    #[cfg(target_os = "windows")]
    fn of_this_system(window: &Window, pointer_at: Point) -> Self {
        Self::Windows(WindowsMotion::new(windows_screens(window, pointer_at)))
    }

    #[cfg(not(target_os = "windows"))]
    fn of_this_system(_window: &Window, _pointer_at: Point) -> Self {
        Self::Points
    }

    fn points(&mut self, delta: (f64, f64), scale: f64) -> Option<Vec2> {
        let (x, y) = match self {
            Self::Points => delta,
            Self::Windows(motion) => {
                let (x, y) = motion.moved(delta)?;
                (x / scale, y / scale)
            }
        };
        (x != 0.0 || y != 0.0).then(|| Vec2::new(x as f32, y as f32))
    }
}

/// The full range of an absolute device's coordinate on Windows.
const ABSOLUTE_RANGE: f64 = 65535.0;

/// A screen area an absolute device may be reporting over, and where in it
/// the pointer was when it was locked.
#[derive(Clone, Copy, Debug)]
struct Screen {
    size: (f64, f64),
    pointer: (f64, f64),
}

/// Windows' raw motion, which is not always a motion.
///
/// A mouse reports steps. A tablet, and the mouse of a virtual machine or of
/// a remote desktop, reports **positions**, from 0 to 65535 over the screen,
/// and winit hands both over as a delta. Taken for steps, the first position
/// would throw a view thousands of pixels away.
///
/// They are told apart on the first report. The pointer is locked, so its
/// place on the screen is known: a position says the same place, and steps,
/// which are small numbers, only say it in the top left corner, where they
/// are taken for steps. A report of thousands is a position wherever it is:
/// the hand went far since the pointer was locked. An absolute device cannot
/// go past the edge of its own range, so its drag still ends there.
#[derive(Debug)]
struct WindowsMotion {
    screens: Vec<Screen>,
    kind: Option<WindowsDevice>,
}

#[derive(Clone, Copy, Debug)]
enum WindowsDevice {
    Steps,
    Positions { screen: Screen, last: (f64, f64) },
}

impl WindowsMotion {
    #[cfg_attr(
        not(target_os = "windows"),
        allow(dead_code, reason = "built on Windows only, tested everywhere")
    )]
    fn new(screens: Vec<Screen>) -> Self {
        Self {
            screens,
            kind: None,
        }
    }

    /// The movement in physical pixels, if this report says one.
    fn moved(&mut self, raw: (f64, f64)) -> Option<(f64, f64)> {
        match &mut self.kind {
            None => {
                let far = |s: &&Screen| distance(s.place(raw), s.pointer);
                let absolute = self
                    .screens
                    .iter()
                    .find(|s| s.is_where_the_pointer_is(raw))
                    .or_else(|| {
                        let screens = self.screens.iter().filter(|_| is_too_far_for_steps(raw));
                        screens.min_by(|a, b| far(a).total_cmp(&far(b)))
                    });
                if let Some(&screen) = absolute {
                    let last = screen.place(raw);
                    self.kind = Some(WindowsDevice::Positions { screen, last });
                    Some((last.0 - screen.pointer.0, last.1 - screen.pointer.1))
                } else {
                    self.kind = Some(WindowsDevice::Steps);
                    Some(raw)
                }
            }
            Some(WindowsDevice::Steps) => Some(raw),
            Some(WindowsDevice::Positions { screen, last }) => {
                let at = screen.place(raw);
                let delta = (at.0 - last.0, at.1 - last.1);
                *last = at;
                Some(delta)
            }
        }
    }
}

/// Whether no mouse goes that far between two reports: a tenth of the range,
/// and never back, since a position is not negative.
fn is_too_far_for_steps(raw: (f64, f64)) -> bool {
    raw.0.min(raw.1) >= 0.0 && raw.0.max(raw.1) > ABSOLUTE_RANGE / 10.0
}

impl Screen {
    /// The pixel an absolute report names.
    fn place(&self, raw: (f64, f64)) -> (f64, f64) {
        (
            raw.0 / ABSOLUTE_RANGE * self.size.0,
            raw.1 / ABSOLUTE_RANGE * self.size.1,
        )
    }

    /// Whether `raw`, read as a position, is about where the pointer is, and
    /// that is not the corner where a few steps would read the same.
    fn is_where_the_pointer_is(&self, raw: (f64, f64)) -> bool {
        // The hand has moved on by one report since the pointer was locked.
        const NEAR: f64 = 0.05;
        let at = self.place(raw);
        let near = |a: f64, b: f64, size: f64| (a - b).abs() <= NEAR * size;
        let in_the_corner = self.pointer.0 <= 2.0 * NEAR * self.size.0
            && self.pointer.1 <= 2.0 * NEAR * self.size.1
            && raw.0.max(raw.1) < 1000.0;
        !in_the_corner
            && near(at.0, self.pointer.0, self.size.0)
            && near(at.1, self.pointer.1, self.size.1)
    }
}

/// The two areas an absolute device reports over on Windows: the main screen,
/// or all of them together (`MOUSE_VIRTUAL_DESKTOP`).
#[cfg(target_os = "windows")]
fn windows_screens(window: &Window, pointer_at: Point) -> Vec<Screen> {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, SM_CXSCREEN, SM_CXVIRTUALSCREEN, SM_CYSCREEN, SM_CYVIRTUALSCREEN,
        SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    };

    let Ok(origin) = window.inner_position() else {
        return Vec::new();
    };
    let at: PhysicalPosition<f64> = logical(pointer_at).to_physical(window.scale_factor());
    let pointer = (f64::from(origin.x) + at.x, f64::from(origin.y) + at.y);
    // SAFETY: reads a system setting; no argument can be wrong.
    let metric = |index| f64::from(unsafe { GetSystemMetrics(index) });
    let corner = (metric(SM_XVIRTUALSCREEN), metric(SM_YVIRTUALSCREEN));
    vec![
        Screen {
            size: (metric(SM_CXSCREEN), metric(SM_CYSCREEN)),
            pointer,
        },
        Screen {
            size: (metric(SM_CXVIRTUALSCREEN), metric(SM_CYVIRTUALSCREEN)),
            pointer: (pointer.0 - corner.0, pointer.1 - corner.1),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home() -> Home {
        Home::in_visible_part(
            Span2 {
                from: (0.0, 0.0),
                to: (800.0, 600.0),
            },
            None,
        )
        .expect("a window has a middle")
    }

    /// An X server that knows one pointer: events come in the order they
    /// happened, and a warp is served only when the client's request arrives.
    struct Server {
        pointer: (f64, f64),
        edge: (f64, f64),
        events: std::collections::VecDeque<(f64, f64)>,
    }

    impl Server {
        fn hand(&mut self, dx: f64, dy: f64) {
            self.place((self.pointer.0 + dx, self.pointer.1 + dy));
        }
        fn place(&mut self, at: (f64, f64)) {
            self.pointer = (
                at.0.clamp(-200.0, self.edge.0),
                at.1.clamp(-200.0, self.edge.1),
            );
            self.events.push_back(self.pointer);
        }
    }

    /// Three screens' width to the right, a few events always on their way
    /// when a warp is asked for: every pixel counts once.
    #[test]
    fn a_warped_pointer_goes_as_far_as_the_hand_whatever_is_in_flight() {
        for in_flight in 0..4 {
            let mut server = Server {
                pointer: (700.0, 300.0),
                edge: (1100.0, 900.0),
                events: Default::default(),
            };
            let mut warp = Warp::new((700.0, 300.0), home());
            if let Some(at) = warp.due() {
                server.place(at);
            }
            let (mut x, mut y) = (0.0, 0.0);
            let mut read = |warp: &mut Warp, server: &mut Server| {
                let at = server.events.pop_front().expect("an event");
                let (dx, dy) = warp.moved_to(at);
                x += dx;
                y += dy;
                if let Some(at) = warp.due() {
                    server.place(at);
                }
            };
            for _ in 0..600 {
                server.hand(10.0, -1.0);
                while server.events.len() > in_flight {
                    read(&mut warp, &mut server);
                }
            }
            while !server.events.is_empty() {
                read(&mut warp, &mut server);
            }
            assert_eq!((x, y), (6000.0, -600.0), "{in_flight} events in flight");
        }
    }

    #[test]
    fn a_pointer_that_stays_near_the_middle_is_left_alone() {
        let mut warp = Warp::new((400.0, 300.0), home());
        assert_eq!(warp.due(), None);
        assert_eq!(warp.moved_to((450.0, 320.0)), (50.0, 20.0));
        assert_eq!(warp.due(), None);
        warp.moved_to((560.0, 300.0));
        assert_eq!(warp.due(), Some((400.0, 300.0)));
        assert_eq!(warp.due(), None, "asked once, until it is seen");
    }

    #[test]
    fn the_middle_is_that_of_the_part_on_the_screen() {
        let window = Span2 {
            from: (0.0, 0.0),
            to: (1000.0, 600.0),
        };
        // The window hangs out of the right edge: 400 of it show.
        let screen = Span2 {
            from: (-1520.0, -100.0),
            to: (400.0, 980.0),
        };
        let home = Home::in_visible_part(window, Some(screen)).expect("400 pixels show");
        assert_eq!(home.at, (200.0, 300.0));
        assert_eq!(home.reach, 100.0);
        let gone = Span2 {
            from: (-1520.0, -100.0),
            to: (3.0, 980.0),
        };
        assert_eq!(Home::in_visible_part(window, Some(gone)), None);
    }

    fn screens(pointer: (f64, f64)) -> Vec<Screen> {
        vec![
            Screen {
                size: (1920.0, 1080.0),
                pointer,
            },
            Screen {
                size: (3840.0, 1080.0),
                pointer: (pointer.0 + 1920.0, pointer.1),
            },
        ]
    }

    #[test]
    fn a_mouse_on_windows_reports_steps() {
        let mut motion = WindowsMotion::new(screens((960.0, 540.0)));
        assert_eq!(motion.moved((3.0, -2.0)), Some((3.0, -2.0)));
        assert_eq!(motion.moved((4000.0, 2000.0)), Some((4000.0, 2000.0)));
        // In the corner too, where small numbers could be a position.
        let mut motion = WindowsMotion::new(screens((40.0, 30.0)));
        assert_eq!(motion.moved((3.0, 2.0)), Some((3.0, 2.0)));
        assert_eq!(motion.moved((5.0, 5.0)), Some((5.0, 5.0)));
    }

    #[test]
    fn a_virtual_machines_mouse_on_windows_reports_positions() {
        for (index, pointer) in [(0, (960.0, 540.0)), (1, (-400.0, 500.0)), (0, (40.0, 30.0))] {
            let screen = screens(pointer)[index];
            let raw = |dx: f64, dy: f64| {
                (
                    (screen.pointer.0 + dx) / screen.size.0 * ABSOLUTE_RANGE,
                    (screen.pointer.1 + dy) / screen.size.1 * ABSOLUTE_RANGE,
                )
            };
            let mut motion = WindowsMotion::new(screens(pointer));
            let (mut x, mut y) = (0.0, 0.0);
            for step in 1..=10 {
                let (dx, dy) = motion
                    .moved(raw(f64::from(step) * 6.0, f64::from(step) * 3.0))
                    .expect("a movement");
                x += dx;
                y += dy;
            }
            assert!(
                (x - 60.0).abs() < 0.01 && (y - 30.0).abs() < 0.01,
                "{pointer:?}: went {x}, {y}"
            );
        }
    }

    /// A quarter of the screen between the lock and the first report.
    #[test]
    fn a_first_position_far_from_the_pointer_is_not_taken_for_a_step() {
        let screen = screens((960.0, 540.0))[0];
        let mut motion = WindowsMotion::new(vec![screen, screen]);
        let raw = (1440.0 / 1920.0 * ABSOLUTE_RANGE, 0.5 * ABSOLUTE_RANGE);
        let (x, y) = motion.moved(raw).expect("a movement");
        assert!((x - 480.0).abs() < 0.01 && y.abs() < 0.01, "{x}, {y}");
    }

    #[test]
    fn a_step_is_a_pixel_on_windows_and_a_point_elsewhere() {
        let mut windows = RawUnit::Windows(WindowsMotion::new(Vec::new()));
        assert_eq!(
            windows.points((30.0, -15.0), 1.5),
            Some(Vec2::new(20.0, -10.0))
        );
        assert_eq!(
            RawUnit::Points.points((30.0, -15.0), 1.5),
            Some(Vec2::new(30.0, -15.0))
        );
        assert_eq!(RawUnit::Points.points((0.0, 0.0), 1.0), None);
    }
}
