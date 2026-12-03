// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Cumulative row-offset table for variable-height virtualization.
//!
//! `PrefixSumOffsets` maps row index → content-space top-y in O(log n) (and
//! the inverse, y → row, by binary search), rebuilding lazily only from the
//! first dirtied row. Shared by `GridView`'s variable-height strategies and
//! the 1-D row widgets (`ListView` / `TreeView` / `TableView` / `TreeTableView`
//! via `RowMetrics`). Holders keep it behind a `RefCell` so the `&self`
//! `place_children` pass can feed measured heights back without `&mut`.

/// Per-row cumulative offsets with lazy, incremental rebuild.
#[derive(Debug)]
pub(crate) struct PrefixSumOffsets {
    /// Per-row content height (no inter-row gap).
    heights: Vec<f32>,
    /// Whether each row's height has been measured (vs. estimated).
    measured: Vec<bool>,
    gap: f32,
    top_inset: f32,
    bottom_inset: f32,
    estimated: f32,
    /// `offsets[r]` = top-y of row `r` for `r < rows`; `offsets[rows]` =
    /// total content height. Length `rows + 1`. Rebuilt lazily.
    offsets: Vec<f32>,
    /// First row needing recomputation; `None` when clean.
    dirty_from: Option<usize>,
}

impl PrefixSumOffsets {
    pub(crate) fn new(
        rows: usize,
        estimated: f32,
        gap: f32,
        top_inset: f32,
        bottom_inset: f32,
    ) -> Self {
        Self {
            heights: vec![estimated; rows],
            measured: vec![false; rows],
            gap,
            top_inset,
            bottom_inset,
            estimated,
            offsets: vec![0.0; rows + 1],
            dirty_from: Some(0),
        }
    }

    pub(crate) fn rows(&self) -> usize {
        self.heights.len()
    }

    /// Whether row `r` carries a measured (vs estimated) height.
    pub(crate) fn is_measured(&self, r: usize) -> bool {
        self.measured.get(r).copied().unwrap_or(false)
    }

    /// Drop every height back to the estimate and resize to `rows`.
    pub(crate) fn reset(&mut self, rows: usize) {
        self.heights = vec![self.estimated; rows];
        self.measured = vec![false; rows];
        self.offsets = vec![0.0; rows + 1];
        self.dirty_from = Some(0);
    }

    /// Grow or shrink to `rows`, preserving existing heights (new rows seed
    /// to the estimate). Cheaper than [`reset`](Self::reset) when only the
    /// item count changed and prior measurements should survive.
    pub(crate) fn resize(&mut self, rows: usize) {
        let old = self.heights.len();
        if rows == old {
            return;
        }
        self.heights.resize(rows, self.estimated);
        self.measured.resize(rows, false);
        self.offsets.resize(rows + 1, 0.0);
        self.mark_dirty(old.min(rows));
    }

    fn mark_dirty(&mut self, from: usize) {
        self.dirty_from = Some(self.dirty_from.map_or(from, |d| d.min(from)));
    }

    /// Record a **measured** height for row `r`; returns the delta
    /// (`new - old`) when it changed beyond a sub-pixel epsilon (else `0.0`,
    /// with no dirtying so re-measures don't oscillate). Marks the row
    /// measured.
    ///
    /// The epsilon is a *measurement-noise* filter, and only that: a
    /// height-for-width pass re-run at a slightly different width can return a
    /// height a fraction of a pixel away from the last one, and letting that
    /// through would dirty the table and shift the scroll anchor for a change
    /// nobody can see. A height the caller **declares** rather than measures
    /// carries no noise, and must not be filtered — use
    /// [`set_row_height_exact`](Self::set_row_height_exact) for that.
    pub(crate) fn set_row_height(&mut self, r: usize, h: f32) -> f32 {
        if r >= self.heights.len() {
            return 0.0;
        }
        let old = self.heights[r];
        let delta = h - old;
        self.measured[r] = true;
        if delta.abs() > 0.01 {
            self.heights[r] = h;
            self.mark_dirty(r);
            delta
        } else {
            0.0
        }
    }

    /// Install row `r`'s height verbatim; returns the delta. Marks the row
    /// measured.
    ///
    /// The setter for a height that comes from a caller's own callback —
    /// `ListView::item_height_fn`, `TableView::row_height_fn`,
    /// `GridView::item_height` — rather than from a measure pass. Such a height
    /// is the authority on the row's geometry, so
    /// [`set_row_height`](Self::set_row_height)'s noise epsilon is exactly
    /// wrong for it: routing an exact height through that filter silently kept
    /// the placeholder `estimated` seed whenever the declared height landed
    /// within `0.01` of it, and `RowMetrics::exact` seeds at a placeholder of
    /// `1.0` — so a table declaring, say, `1.005` px rows laid every row out at
    /// `1.0` and disagreed with the arithmetic `Uniform` mode describing the
    /// same geometry.
    pub(crate) fn set_row_height_exact(&mut self, r: usize, h: f32) -> f32 {
        if r >= self.heights.len() {
            return 0.0;
        }
        let delta = h - self.heights[r];
        self.measured[r] = true;
        if delta != 0.0 {
            self.heights[r] = h;
            self.mark_dirty(r);
        }
        delta
    }

    /// Insert `n` unmeasured rows before row `at` (clamped to the end), every
    /// row from `at` on keeping its height one slot further down.
    pub(crate) fn insert_rows(&mut self, at: usize, n: usize) {
        let at = at.min(self.heights.len());
        self.heights
            .splice(at..at, std::iter::repeat_n(self.estimated, n));
        self.measured.splice(at..at, std::iter::repeat_n(false, n));
        self.offsets.resize(self.heights.len() + 1, 0.0);
        self.mark_dirty(at);
    }

    /// Remove rows `range` (clamped), the rows after it keeping their heights.
    pub(crate) fn remove_rows(&mut self, range: std::ops::Range<usize>) {
        let end = range.end.min(self.heights.len());
        let start = range.start.min(end);
        self.heights.drain(start..end);
        self.measured.drain(start..end);
        self.offsets.truncate(self.heights.len() + 1);
        self.mark_dirty(start);
    }

    /// Move the `count` rows at `from` so the first lands at `to`, a
    /// post-removal index as in `DataChange::ItemsMoved`. Every row keeps its
    /// own height. Out-of-range blocks are ignored.
    pub(crate) fn move_rows(&mut self, from: usize, to: usize, count: usize) {
        let rows = self.heights.len();
        if count == 0 || from + count > rows || to + count > rows || from == to {
            return;
        }
        let heights: Vec<f32> = self.heights.drain(from..from + count).collect();
        let measured: Vec<bool> = self.measured.drain(from..from + count).collect();
        self.heights.splice(to..to, heights);
        self.measured.splice(to..to, measured);
        self.mark_dirty(from.min(to));
    }

    /// Invalidate rows in `[start, end)` (clamped) back to the estimate.
    pub(crate) fn invalidate(&mut self, start: usize, end: usize) {
        let end = end.min(self.heights.len());
        if start >= end {
            return;
        }
        for r in start..end {
            self.heights[r] = self.estimated;
            self.measured[r] = false;
        }
        self.mark_dirty(start);
    }

    fn rebuild(&mut self) {
        let Some(from) = self.dirty_from.take() else {
            return;
        };
        let rows = self.heights.len();
        if self.offsets.len() != rows + 1 {
            self.offsets.resize(rows + 1, 0.0);
        }
        if rows == 0 {
            self.offsets[0] = 0.0;
            return;
        }
        // Derive row `from`'s top from the clean previous row rather than the
        // stale `offsets[from]` slot, which after a resize-grow holds the old
        // *total* (baked the bottom inset, not the inter-row gap).
        let from = from.min(rows);
        let mut acc = if from == 0 {
            self.top_inset
        } else {
            self.offsets[from - 1] + self.heights[from - 1] + self.gap
        };
        for r in from..rows {
            self.offsets[r] = acc;
            acc += self.heights[r] + self.gap;
        }
        // Bottom of the last row (drop the trailing gap) plus the bottom inset.
        self.offsets[rows] = acc - self.gap + self.bottom_inset;
    }

    pub(crate) fn total(&mut self) -> f32 {
        self.rebuild();
        let rows = self.heights.len();
        if rows == 0 { 0.0 } else { self.offsets[rows] }
    }

    pub(crate) fn row_top(&mut self, r: usize) -> f32 {
        self.rebuild();
        let rows = self.heights.len();
        if rows == 0 {
            return self.top_inset;
        }
        self.offsets[r.min(rows)]
    }

    pub(crate) fn row_height(&self, r: usize) -> f32 {
        self.heights.get(r).copied().unwrap_or(self.estimated)
    }

    /// The row whose vertical span contains `y` (clamped to a valid row).
    pub(crate) fn row_at(&mut self, y: f32) -> usize {
        self.rebuild();
        let rows = self.heights.len();
        if rows == 0 {
            return 0;
        }
        // Degenerate table: every row-top is identical, because every height
        // AND the gap are zero. `partition_point` has no meaningful answer
        // over an all-equal slice — it resolves to the LAST tied index, which
        // would report the final row for a table that occupies no space at
        // all, and disagrees with `RowMetrics::uniform`, whose `step <= 0.0`
        // early return answers row 0 for the same geometry. Answer 0 here so
        // the two descriptions of one geometry agree.
        //
        // Compared against `offsets[0]` rather than `0.0` so a non-zero
        // `top_inset` (which shifts every row-top equally) still counts as
        // degenerate.
        //
        // This is deliberately narrower than resolving ties to the FIRST
        // index in general. A PARTIALLY degenerate table — a single
        // zero-height row between two real ones, i.e. heights `[50, 0, 50]`
        // giving offsets `[0, 50, 50, 100]` — must keep the last-tie answer:
        // at `y = 50` the right row is 2, the real row starting there, not
        // the invisible row 1. That raw index is used directly as the
        // drop-target identity in TreeView / TreeTableView DnD and as the
        // hit-tested tile in GridView, so answering with a zero-height row
        // would silently retarget a drop onto an invisible row. Mixed
        // zero/non-zero heights are ordinary — `item_height_fn` /
        // `row_height_fn` / `item_height` are public callbacks with no floor
        // above 0.0, and spacing defaults to 0.0 — so that path is reachable
        // and is pinned by
        // `row_at_at_a_boundary_lands_on_real_content_not_a_zero_height_row`
        // below.
        // Offsets are non-decreasing, so `offsets[rows - 1] <= offsets[0]`
        // means every row-top is equal. That alone is not enough: heights
        // `[0, 0, 50]` also ties every top (offsets `[0, 0, 0, 50]`) while row
        // 2 genuinely owns 50 px, and answering 0 there would be wrong. The
        // table is degenerate only when NO row owns any span, so the last
        // row's height must be zero too.
        if self.offsets[rows - 1] <= self.offsets[0] && self.heights[rows - 1] <= 0.0 {
            return 0;
        }
        // Number of row-tops <= y; the containing row is one less.
        let pp = self.offsets[..rows].partition_point(|&o| o <= y);
        pp.saturating_sub(1).min(rows - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimated_offsets_and_total() {
        // 4 rows, height 50, gap 8, no insets → tops 0, 58, 116, 174;
        // total = bottom of last row = 174 + 50 = 224.
        let mut p = PrefixSumOffsets::new(4, 50.0, 8.0, 0.0, 0.0);
        assert_eq!(p.row_top(0), 0.0);
        assert_eq!(p.row_top(1), 58.0);
        assert_eq!(p.row_top(2), 116.0);
        assert_eq!(p.row_top(3), 174.0);
        assert_eq!(p.total(), 224.0);
    }

    #[test]
    fn insets_offset_the_content() {
        // top inset 10, bottom inset 6.
        let mut p = PrefixSumOffsets::new(2, 50.0, 8.0, 10.0, 6.0);
        assert_eq!(p.row_top(0), 10.0);
        assert_eq!(p.row_top(1), 68.0);
        // bottom of last row = 68 + 50 = 118; + bottom inset 6 = 124.
        assert_eq!(p.total(), 124.0);
    }

    #[test]
    fn set_row_height_returns_delta_and_shifts_following() {
        let mut p = PrefixSumOffsets::new(3, 50.0, 8.0, 0.0, 0.0);
        // Row 0 grows 50 → 90 (delta +40); rows 1, 2 shift down by 40.
        let delta = p.set_row_height(0, 90.0);
        assert!((delta - 40.0).abs() < 0.01);
        assert_eq!(p.row_top(1), 98.0); // 90 + 8
        assert_eq!(p.row_top(2), 156.0); // 98 + 50 + 8
        // Re-setting to the same value yields zero delta (no oscillation).
        assert_eq!(p.set_row_height(0, 90.0), 0.0);
    }

    #[test]
    fn inserted_rows_push_measured_heights_down_with_their_rows() {
        let mut p = PrefixSumOffsets::new(3, 10.0, 0.0, 0.0, 0.0);
        p.set_row_height(0, 40.0);
        p.set_row_height(2, 70.0);
        p.insert_rows(1, 2);
        assert_eq!(p.rows(), 5);
        assert_eq!(p.row_height(0), 40.0);
        assert!(!p.is_measured(1) && !p.is_measured(2));
        assert_eq!(p.row_height(1), 10.0);
        assert_eq!(p.row_height(4), 70.0);
        assert!(p.is_measured(4));
        assert_eq!(p.row_top(4), 40.0 + 10.0 + 10.0 + 10.0);
        assert_eq!(p.total(), 140.0);
    }

    #[test]
    fn removed_rows_take_only_their_own_heights() {
        let mut p = PrefixSumOffsets::new(4, 10.0, 0.0, 0.0, 0.0);
        p.set_row_height(3, 70.0);
        p.remove_rows(0..2);
        assert_eq!(p.rows(), 2);
        assert_eq!(p.row_height(1), 70.0);
        assert!(p.is_measured(1));
        assert_eq!(p.row_top(1), 10.0);
        assert_eq!(p.total(), 80.0);
    }

    #[test]
    fn moved_rows_keep_their_heights() {
        let mut p = PrefixSumOffsets::new(4, 10.0, 0.0, 0.0, 0.0);
        p.set_row_height(0, 40.0);
        // Row 0 to the end: removed, then reinserted at post-removal index 3.
        p.move_rows(0, 3, 1);
        assert_eq!(p.row_height(3), 40.0);
        assert!(p.is_measured(3));
        assert_eq!(p.row_top(3), 30.0);
        assert_eq!(p.total(), 70.0);
    }

    #[test]
    fn row_at_maps_y_to_row() {
        let mut p = PrefixSumOffsets::new(4, 50.0, 8.0, 0.0, 0.0);
        assert_eq!(p.row_at(0.0), 0);
        assert_eq!(p.row_at(57.0), 0);
        assert_eq!(p.row_at(58.0), 1);
        assert_eq!(p.row_at(200.0), 3);
        assert_eq!(p.row_at(99999.0), 3); // clamps to last row
    }

    #[test]
    fn an_exact_height_within_the_noise_epsilon_is_still_installed() {
        // `set_row_height`'s epsilon is a measurement-noise filter: a
        // height-for-width pass re-run at a slightly different width may return
        // a fraction of a pixel less, and letting that dirty the table would
        // shift the scroll anchor for a change nobody can see. A height the
        // caller *declares* carries no noise, and discarding it kept the
        // placeholder `estimated` seed — which is how `RowMetrics::exact`, whose
        // placeholder is 1.0, laid out a table of 1.005 px rows at 1.0 px each.
        let mut p = PrefixSumOffsets::new(2, 1.0, 0.0, 0.0, 0.0);

        assert_eq!(
            p.set_row_height(0, 1.005),
            0.0,
            "the measure path absorbs it as jitter"
        );
        assert_eq!(p.row_height(0), 1.0, "…and keeps the estimate");

        let delta = p.set_row_height_exact(1, 1.005);
        assert!((delta - 0.005).abs() < 1e-6, "delta={delta}");
        assert_eq!(p.row_height(1), 1.005, "a declared height is installed");
        // …and the table rebuilt around it, rather than staying stale.
        assert!((p.total() - 2.005).abs() < 1e-5, "total={}", p.total());
    }

    #[test]
    fn an_exact_height_that_did_not_change_costs_no_rebuild() {
        // No epsilon does not mean no guard: re-declaring the same height is
        // still a no-op, so a full `invalidate_from` re-sweep over unchanged
        // rows does not dirty the table.
        let mut p = PrefixSumOffsets::new(2, 50.0, 0.0, 0.0, 0.0);
        p.set_row_height_exact(0, 90.0);
        assert_eq!(p.set_row_height_exact(0, 90.0), 0.0);
        assert_eq!(p.row_top(1), 90.0);
    }

    #[test]
    fn resize_preserves_measured_heights() {
        let mut p = PrefixSumOffsets::new(2, 50.0, 8.0, 0.0, 0.0);
        p.set_row_height(0, 90.0);
        p.resize(4); // append two estimated rows
        assert_eq!(p.rows(), 4);
        assert_eq!(p.row_top(1), 98.0); // row 0's measured height preserved
        assert!(p.is_measured(0));
        assert!(!p.is_measured(2));
    }

    #[test]
    fn resize_grow_uses_gap_not_bottom_inset_for_appended_rows() {
        // Regression: after a grow, the newly-appended row's top must continue
        // the inter-row gap, not reuse the stale total (which had baked the
        // bottom inset). Heights 50, gap 8, bottom inset 100.
        let mut p = PrefixSumOffsets::new(2, 50.0, 8.0, 0.0, 100.0);
        let _ = p.total(); // force a rebuild so offsets[2] = old total
        p.resize(4);
        // Row 2 top = row1_top(58) + height(50) + gap(8) = 116 — NOT
        // 58 + 50 + 100 (bottom inset).
        assert_eq!(p.row_top(2), 116.0);
        assert_eq!(p.row_top(3), 174.0);
        // New total adds the bottom inset once, at the end.
        assert_eq!(p.total(), 174.0 + 50.0 + 100.0);
    }

    #[test]
    fn invalidate_resets_to_estimate() {
        let mut p = PrefixSumOffsets::new(3, 50.0, 8.0, 0.0, 0.0);
        p.set_row_height(0, 90.0);
        p.invalidate(0, 1);
        assert!(!p.is_measured(0));
        assert_eq!(p.row_top(1), 58.0); // back to estimate
    }
}

/// Property-based tests for [`PrefixSumOffsets`].
///
/// `PrefixSumOffsets` is `pub(crate)`, so a `tests/` integration file can't
/// reach it at all; this module lives inline (after the existing `mod
/// tests`, so the example-based coverage stays the first thing a reader
/// hits) and seeds heights through [`set_row_height_exact`], which installs
/// what it is given. [`set_row_height`] would not: its sub-pixel epsilon is a
/// measurement-noise filter, so it silently no-ops when the new height lands
/// within `0.01` of the seeded `estimated` — which would make an
/// oracle-driven test's own setup lie about what heights are actually
/// installed. (This helper used to reach into the private fields to dodge
/// that; the epsilon has since been moved off the declared-height path, where
/// it was also mis-seeding `RowMetrics::exact` in production.)
///
/// This table is a binary search over a monotone cumulative-sum array —
/// classic proptest territory: `row_at`'s `partition_point` call assumes
/// the offsets slice is sorted, and the one thing that can make several
/// consecutive offsets compare *equal* (still sorted, but with ties) is a
/// run of zero-height rows combined with a zero gap. An earlier,
/// unfinished investigation (`zzz_debug_probe_zero_height_rows`) suspected
/// this tie could push `row_at`/`insertion_index` out of range or off the
/// row they should report; the generators below deliberately construct
/// exactly that degenerate shape (heavily-weighted-toward-zero heights,
/// heavily-weighted-toward-zero gaps, explicit runs of zero-height rows
/// around a guaranteed positive one) so the properties are exercised
/// against it, not just against "nice" tables.
///
/// Contracts asserted:
///   1. `row_top` is monotonically non-decreasing across the row index,
///      even across a zero-height/zero-gap tie run.
///   2. `row_at` always returns an index in `0..rows` (or `0` for an empty
///      table) for every finite `y` — negative, zero, in-range, and far
///      beyond the table's total.
///   3. `row_at` is monotone non-decreasing as `y` increases.
///   4. `row_at` agrees with an independent linear-scan oracle for any `y`
///      strictly inside a row of POSITIVE height, even when that row is
///      flanked by runs of zero-height rows.
///   5. `total()` conserves the sum of every row height plus the `rows-1`
///      inter-row gaps plus the insets (CONSERVATION, f32 epsilon).
///
/// 256 cases per property (the workspace default), except the boundary
/// property below, which pins its own 512; override the rest with
/// `PROPTEST_CASES=4096 cargo test -p teksilo-widgets-collections --lib row_offsets`.
#[cfg(test)]
mod proptests {
    use super::*;
    use proptest::prelude::*;

    // Zero heights are the degenerate case under investigation: with a
    // zero gap they make consecutive prefix-sum offsets compare equal,
    // which is exactly what stresses `partition_point`'s tie-breaking in
    // `row_at`. Weighted so runs of zero are common, not rare.
    fn arb_height() -> impl Strategy<Value = f32> {
        prop_oneof![
            4 => Just(0.0_f32),
            1 => Just(1.0_f32),
            3 => 0.5f32..400.0f32,
        ]
    }

    // Bounded to at most 40 rows (well under the task's 60-row ceiling);
    // each row is one f32 plus one bool, so the largest table here is a
    // few hundred bytes — the thing this suite needs generous length for
    // is the *chance* of a long zero-height run, not memory headroom.
    fn arb_heights(max_len: usize) -> impl Strategy<Value = Vec<f32>> {
        prop::collection::vec(arb_height(), 0..=max_len)
    }

    // A run of guaranteed-zero rows, used to build explicit zero-height
    // "moats" around a row we then probe with the linear-scan oracle.
    fn arb_zero_run(max_len: usize) -> impl Strategy<Value = Vec<f32>> {
        prop::collection::vec(Just(0.0_f32), 0..=max_len)
    }

    fn arb_positive_height() -> impl Strategy<Value = f32> {
        0.5f32..400.0f32
    }

    // A zero gap is required to actually collide consecutive offsets;
    // weighted heavily toward it for the same reason as `arb_height`, but
    // a nonzero gap must stay reachable so both regimes get covered.
    fn arb_gap() -> impl Strategy<Value = f32> {
        prop_oneof![3 => Just(0.0_f32), 1 => 0.5f32..20.0f32]
    }

    fn arb_inset() -> impl Strategy<Value = f32> {
        prop_oneof![1 => Just(0.0_f32), 1 => 0.0f32..50.0f32]
    }

    // Wide enough to comfortably exceed any total this suite can build
    // (<=40 rows * (400 max height + 20 max gap) ~= 16_800), and explicitly
    // includes negative y and the exact origin.
    fn arb_y() -> impl Strategy<Value = f32> {
        prop_oneof![
            1 => Just(0.0_f32),
            1 => -500.0f32..0.0f32,
            1 => 0.0f32..2000.0f32,
            1 => Just(100_000.0_f32),
        ]
    }

    /// Independent re-derivation of a row's top offset by direct
    /// summation — deliberately NOT sharing code with
    /// `PrefixSumOffsets::rebuild`'s incremental/dirty-region bookkeeping,
    /// so it can catch a bug in that incremental machinery rather than
    /// just re-running it.
    fn linear_row_top(heights: &[f32], gap: f32, top_inset: f32, row: usize) -> f32 {
        let mut acc = top_inset;
        for h in &heights[..row.min(heights.len())] {
            acc += h + gap;
        }
        acc
    }

    fn expected_total(heights: &[f32], gap: f32, top_inset: f32, bottom_inset: f32) -> f32 {
        let rows = heights.len();
        if rows == 0 {
            return 0.0;
        }
        let sum_heights: f32 = heights.iter().sum();
        top_inset + sum_heights + (rows as f32 - 1.0) * gap + bottom_inset
    }

    /// Builds a table with EXACTLY the given heights, through
    /// [`PrefixSumOffsets::set_row_height_exact`] — the setter for a height
    /// the caller declares rather than measures. `set_row_height` would
    /// silently no-op, and thus desync the oracle from what is actually
    /// installed, whenever a generated height landed within `0.01` of the
    /// placeholder `estimated` seed.
    fn build(heights: &[f32], gap: f32, top_inset: f32, bottom_inset: f32) -> PrefixSumOffsets {
        let mut p = PrefixSumOffsets::new(heights.len(), 0.0, gap, top_inset, bottom_inset);
        for (r, &h) in heights.iter().enumerate() {
            p.set_row_height_exact(r, h);
        }
        p
    }

    // ── 1. offsets are monotonically non-decreasing, zero-height runs included ──
    proptest! {
        #[test]
        fn row_top_is_monotonically_non_decreasing_across_the_row_index(
            heights in arb_heights(40),
            gap in arb_gap(),
            top_inset in arb_inset(),
            bottom_inset in arb_inset(),
        ) {
            let mut p = build(&heights, gap, top_inset, bottom_inset);
            let rows = heights.len();
            for i in 0..rows.saturating_sub(1) {
                let a = p.row_top(i);
                let b = p.row_top(i + 1);
                prop_assert!(
                    a <= b,
                    "row_top regressed: row_top({})={} > row_top({})={} (heights={:?}, gap={})",
                    i, a, i + 1, b, heights, gap,
                );
            }
            if rows > 0 {
                let last_top = p.row_top(rows - 1);
                let total = p.total();
                // `total()` and `row_top()` reach the same value by different
                // accumulation orders, so they can disagree in the last f32 ulp
                // (observed: 4.56097 vs 4.5609703 for a single zero-height row
                // under a 4.56 top inset). Compare with a tolerance scaled to
                // the magnitude involved — asserting an exact float ordering
                // across two summation paths tests IEEE rounding, not the
                // offset table.
                let tol = 1e-4 * total.abs().max(last_top.abs()).max(1.0);
                prop_assert!(
                    total >= last_top - tol,
                    "total()={} fell below the last row's own top {} by more than {} (heights={:?}, gap={})",
                    total, last_top, tol, heights, gap,
                );
            }
        }
    }

    // ── 2. row_at always returns an in-range index for every finite y ──
    proptest! {
        #[test]
        fn row_at_returns_an_in_range_index_for_every_finite_y(
            heights in arb_heights(40),
            gap in arb_gap(),
            y in arb_y(),
        ) {
            let mut p = build(&heights, gap, 0.0, 0.0);
            let rows = heights.len();
            let r = p.row_at(y);
            if rows == 0 {
                prop_assert_eq!(r, 0, "row_at on an empty table must be 0, got {}", r);
            } else {
                prop_assert!(
                    r < rows,
                    "row_at({}) = {} is out of range for {} rows (heights={:?}, gap={})",
                    y, r, rows, heights, gap,
                );
            }
        }
    }

    // ── 3. row_at is monotone non-decreasing in y ──
    proptest! {
        #[test]
        fn row_at_is_monotone_non_decreasing_in_y(
            heights in arb_heights(40),
            gap in arb_gap(),
            y1 in arb_y(),
            y2 in arb_y(),
        ) {
            let (lo, hi) = if y1 <= y2 { (y1, y2) } else { (y2, y1) };
            let mut p = build(&heights, gap, 0.0, 0.0);
            let r_lo = p.row_at(lo);
            let r_hi = p.row_at(hi);
            prop_assert!(
                r_lo <= r_hi,
                "row_at({}) = {} > row_at({}) = {}, not monotone (heights={:?}, gap={})",
                lo, r_lo, hi, r_hi, heights, gap,
            );
        }
    }

    // ── 3b. a boundary y skips zero-height rows onto real content ──
    // The PARTIALLY degenerate table, which nothing in this repo covered
    // before: a run of zero-height rows sandwiched between two real ones, so
    // several rows share one offset while the table as a whole occupies real
    // space. `row_at` must resolve such a tie to the row that actually OWNS
    // the span starting there — the one after the zero run — never to a
    // zero-height row, which is invisible and may not even be a sibling of
    // what the user sees.
    //
    // This pins the behaviour a blanket "resolve ties to the first index"
    // fix would have broken. That fix was considered for the fully
    // degenerate all-zero case and rejected precisely because it would
    // retarget this one: `row_at`'s raw result is the drop-target identity
    // in TreeView / TreeTableView DnD and the hit-tested tile in GridView,
    // so a zero-height answer silently drops onto an invisible row while the
    // insertion line still renders in the visually correct place. See the
    // narrower degeneracy check in `row_at`.
    proptest! {
        #![proptest_config(ProptestConfig { cases: 512, ..ProptestConfig::default() })]
        #[test]
        fn row_at_at_a_boundary_lands_on_real_content_not_a_zero_height_row(
            leading_height in arb_positive_height(),
            zero_run in 1usize..=6,
            trailing_height in arb_positive_height(),
            top_inset in prop_oneof![Just(0.0f32), 0.5f32..40.0f32],
        ) {
            // heights = [positive, 0 x zero_run, positive], gap 0 so the zero
            // rows all tie with the leading row's bottom edge.
            let mut heights = vec![leading_height];
            heights.extend(std::iter::repeat_n(0.0f32, zero_run));
            heights.push(trailing_height);
            let last = heights.len() - 1;

            let mut p = build(&heights, 0.0, top_inset, 0.0);
            // The shared offset: bottom of the leading row, where every
            // zero-height row and the trailing row all begin.
            let boundary = p.row_top(last);

            let got = p.row_at(boundary);
            prop_assert_eq!(
                got, last,
                "row_at({}) = {} landed on a zero-height row; expected the \
                 trailing real row {} (heights={:?}, top_inset={})",
                boundary, got, last, heights, top_inset,
            );
            prop_assert!(
                p.row_height(got) > 0.0,
                "row_at({}) = {} resolved to a row of height {}, which owns no \
                 span (heights={:?}, top_inset={})",
                boundary, got, p.row_height(got), heights, top_inset,
            );
        }
    }

    // ── 4. row_at oracle: a y strictly inside a positive-height row's band ──
    proptest! {
        #[test]
        fn row_at_matches_a_linear_scan_oracle_inside_a_positive_band(
            zeros_before in arb_zero_run(15),
            target_height in arb_positive_height(),
            zeros_after in arb_zero_run(15),
            gap in arb_gap(),
            frac in 0.001f32..0.999f32,
        ) {
            let target_index = zeros_before.len();
            let mut heights = zeros_before.clone();
            heights.push(target_height);
            heights.extend(zeros_after.iter().copied());

            let mut p = build(&heights, gap, 0.0, 0.0);
            let target_top = linear_row_top(&heights, gap, 0.0, target_index);
            let y = target_top + target_height * frac;

            let r = p.row_at(y);
            let band_end = target_top + target_height;
            prop_assert_eq!(
                r, target_index,
                "y={} sits strictly inside row {}'s band [{}, {}) but row_at returned {} \
                 (heights={:?}, gap={})",
                y, target_index, target_top, band_end, r, heights, gap,
            );
        }
    }

    // ── 5. total() conserves the sum of heights, inter-row gaps and insets ──
    proptest! {
        #[test]
        fn total_conserves_the_sum_of_heights_and_gaps_and_insets(
            heights in arb_heights(40),
            gap in arb_gap(),
            top_inset in arb_inset(),
            bottom_inset in arb_inset(),
        ) {
            let mut p = build(&heights, gap, top_inset, bottom_inset);
            let expected = expected_total(&heights, gap, top_inset, bottom_inset);
            let actual = p.total();
            prop_assert!(
                (actual - expected).abs() < 0.05,
                "total()={} but the direct sum of heights+gaps+insets is {} \
                 (heights={:?}, gap={}, top_inset={}, bottom_inset={})",
                actual, expected, heights, gap, top_inset, bottom_inset,
            );
        }
    }
}
