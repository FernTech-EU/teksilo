// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The paint pass of a text surface: a laid-out document, its selection,
//! caret and inline images, onto a canvas. The field draws through it, and so
//! do the rich text and code editors; what they use is listed in
//! [`crate::runtime`].

pub(crate) mod image_cache;
pub(crate) mod paint;
