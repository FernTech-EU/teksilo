// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! Animation wrapper widgets — subtree wrappers that drive a
//! framework `Signal<f32>` to animate a paint-time property
//! (opacity, transform, layout slot) on the wrapped child.
//!
//! These wrappers all reuse the framework's animation infrastructure
//! (`Signal<f32>::animate_to`, `BuildContext::animate()`,
//! `MotionTokens` durations, `prefers-reduced-motion`) — they do not
//! schedule timers themselves.
//!
//! - [`Fade`] — opacity 0 ↔ 1, layout-transparent.
//! - [`Collapse`] — height 0 ↔ natural, layout-driving.
//! - [`Unroll`] — width 0 ↔ natural, layout-driving (horizontal `Collapse`).
//!
//! Spinner is a separate concern: it is a *leaf* widget (shader-driven
//! `AnimatedQuadKind::SpinnerArc`), not a subtree wrapper, and lives at
//! the crate root.

pub mod blur;
pub mod collapse;
pub mod crossfade;
pub mod cycle;
pub mod fade;
pub mod pulse;
pub mod rotate;
pub mod scale;
pub mod shake;
pub mod slide;
pub mod smooth_size;
pub mod unroll;

// `doc(no_inline)`: listed as re-exports of their modules, also where
// teksilo-widgets inlines this module, which would otherwise give each a
// second page here.
#[doc(no_inline)]
pub use blur::Blur;
#[doc(no_inline)]
pub use collapse::Collapse;
#[doc(no_inline)]
pub use crossfade::Crossfade;
#[doc(no_inline)]
pub use cycle::Cycle;
#[doc(no_inline)]
pub use fade::Fade;
#[doc(no_inline)]
pub use pulse::Pulse;
#[doc(no_inline)]
pub use rotate::Rotate;
#[doc(no_inline)]
pub use scale::{Scale, ScaleOrigin};
#[doc(no_inline)]
pub use shake::Shake;
#[doc(no_inline)]
pub use slide::{Slide, SlideEdge};
#[doc(no_inline)]
pub use smooth_size::{SmoothSize, SmoothSizeAxes};
#[doc(no_inline)]
pub use unroll::{Unroll, UnrollFrom};
