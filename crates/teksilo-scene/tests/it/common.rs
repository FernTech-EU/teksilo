// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Helpers shared by the modules of the `it` binary.

use std::any::Any;
use std::cell::Cell;
use std::panic::{self, AssertUnwindSafe};
use std::sync::Once;

thread_local! {
    /// Whether the current thread is inside [`quiet_panics`].
    static QUIET: Cell<bool> = const { Cell::new(false) };
}

/// Run `f` and catch its panic, without the panic hook printing it.
///
/// The panic hook belongs to the whole process, and the tests of this binary
/// run on many threads at once. Swapping the hook for a silent one around `f`
/// (what each file did on its own) races: two overlapping callers can restore
/// each other's silent hook and leave it installed for good, and any other
/// test that fails meanwhile loses its message. Instead, one hook is installed
/// once, guarded by a [`Once`], that defers to the previous hook except on a
/// thread currently inside this function, so only the deliberate panic is
/// muted, whatever the thread count or the order the tests run in.
pub fn quiet_panics<R>(f: impl FnOnce() -> R) -> Result<R, Box<dyn Any + Send>> {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        let previous = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            if !QUIET.with(Cell::get) {
                previous(info);
            }
        }));
    });

    /// Restores the thread's previous state even when `f` unwinds, so a
    /// nested call does not unmute its caller.
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            QUIET.with(|quiet| quiet.set(self.0));
        }
    }
    let _restore = Restore(QUIET.with(|quiet| quiet.replace(true)));
    panic::catch_unwind(AssertUnwindSafe(f))
}
