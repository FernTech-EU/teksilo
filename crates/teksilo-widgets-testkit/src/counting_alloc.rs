// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The one counting global allocator the probes share.
//!
//! A binary has one global allocator, so the probes of each widget crate live
//! in a test binary of their own (`tests/alloc_probes/`), which installs
//! [`CountingAllocator`]:
//!
//! ```ignore
//! #[global_allocator]
//! static ALLOCATOR: teksilo_widgets_testkit::counting_alloc::CountingAllocator =
//!     teksilo_widgets_testkit::counting_alloc::CountingAllocator;
//! ```
//!
//! [`serial`] panics when it is not installed, so a probe never measures
//! nothing and passes.
//! It forwards to [`System`] and counts, per thread, the bytes asked for and
//! the allocations at least as large as a threshold the thread sets. The
//! counters are thread-locals, so a test reads only what its own thread
//! allocated.
//!
//! The probes also run one at a time. Per-thread counters keep another
//! thread's allocations out of a measurement, but not the work a shared,
//! lazily built structure does: a table, cache or registry that lives in the
//! process is filled by whichever thread touches it first, and that thread
//! pays for it. Run side by side, one probe could pay inside its measured
//! window for something another probe would otherwise have paid for in its
//! own, which is how a work ratio drifts with what else runs. So every test
//! in this binary takes [`serial`] first and holds it to the end, and the
//! measuring functions refuse to run on a thread that does not hold it. That
//! does not depend on the order libtest picks, nor on `--test-threads`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The system allocator, counting what each thread asks it for. Install it as
/// the binary's `#[global_allocator]` (see the module documentation).
pub struct CountingAllocator;

thread_local! {
    /// Bytes this thread has asked for so far. A `const` thread-local of a
    /// type with no destructor never allocates, so the allocator may use it.
    static ALLOCATED: Cell<u64> = const { Cell::new(0) };

    /// The size from which this thread's allocations are counted in
    /// [`LARGE`]. `usize::MAX` counts none.
    static LARGE_FROM: Cell<usize> = const { Cell::new(usize::MAX) };

    /// Allocations of at least [`LARGE_FROM`] bytes this thread has made
    /// while that threshold was set.
    static LARGE: Cell<u64> = const { Cell::new(0) };

    /// Whether this thread holds [`SERIAL`].
    static SERIALISED: Cell<bool> = const { Cell::new(false) };
}

fn count(bytes: usize) {
    // `try_with` because a thread being torn down may still free and allocate.
    let _ = ALLOCATED.try_with(|total| total.set(total.get().saturating_add(bytes as u64)));
    if LARGE_FROM
        .try_with(Cell::get)
        .is_ok_and(|from| bytes >= from)
    {
        let _ = LARGE.try_with(|total| total.set(total.get() + 1));
    }
}

// SAFETY: every method forwards its arguments unchanged to `System`, which
// upholds the `GlobalAlloc` contract; counting touches no allocator state.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(layout.size());
        // SAFETY: the caller's contract is `System::alloc`'s.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count(layout.size());
        // SAFETY: the caller's contract is `System::alloc_zeroed`'s.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count(new_size);
        // SAFETY: the caller's contract is `System::realloc`'s.
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the caller's contract is `System::dealloc`'s.
        unsafe { System.dealloc(ptr, layout) }
    }
}

/// Held by the test running now; see the module documentation.
static SERIAL: Mutex<()> = Mutex::new(());

/// Proof that this thread holds `SERIAL`; dropping it lets the next test
/// run.
pub struct Serial {
    _guard: MutexGuard<'static, ()>,
}

impl Drop for Serial {
    fn drop(&mut self) {
        SERIALISED.with(|held| held.set(false));
    }
}

/// Waits until no other test of this binary runs, and keeps it so until the
/// returned value is dropped. Every test here calls it first:
/// `let _serial = serial();`.
///
/// A test that panicked poisons the lock; the next one takes it anyway, since
/// the lock guards no data, only the order of the tests.
pub fn serial() -> Serial {
    let guard = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    SERIALISED.with(|held| held.set(true));
    let before = ALLOCATED.with(Cell::get);
    std::hint::black_box(Box::new([0u8; 64]));
    assert!(
        ALLOCATED.with(Cell::get) > before,
        "`counting_alloc::CountingAllocator` is not this binary's global allocator: \
         install it with `#[global_allocator]` in the probes' `main.rs`"
    );
    Serial { _guard: guard }
}

fn assert_serialised() {
    assert!(
        SERIALISED.with(Cell::get),
        "a probe measured without holding `counting_alloc::serial()`: \
         take it at the start of the test, so no other probe runs beside it"
    );
}

/// Bytes allocated on this thread while `work` runs.
pub fn bytes_allocated_during(work: impl FnOnce()) -> u64 {
    assert_serialised();
    let before = ALLOCATED.with(Cell::get);
    work();
    ALLOCATED.with(Cell::get) - before
}

/// Allocations of at least `min_bytes` made on this thread while `work` runs.
pub fn allocations_of_at_least_during(min_bytes: usize, work: impl FnOnce()) -> u64 {
    assert_serialised();

    /// Puts the threshold back even when `work` panics, so a later test on
    /// the same thread (`--test-threads=1`) does not count with it.
    struct Restore(usize);
    impl Drop for Restore {
        fn drop(&mut self) {
            LARGE_FROM.with(|from| from.set(self.0));
        }
    }

    let _restore = Restore(LARGE_FROM.with(|from| from.replace(min_bytes)));
    let before = LARGE.with(Cell::get);
    work();
    LARGE.with(Cell::get) - before
}
