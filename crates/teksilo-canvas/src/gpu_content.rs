// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! A picture drawn on the GPU by code outside the renderer.
//!
//! A widget that draws with the graphics API itself (a 3D or CAD view) puts a
//! [`GpuContentQuad`] in its frame. This crate knows neither the graphics API
//! nor what the content is: the payload is opaque here, and the renderer that
//! knows its type asks it for a texture before the window's own pass. Like a
//! live picture's quad, it carries a reference and no pixels, so caching,
//! merging and replaying the frame cost nothing.

use std::any::Any;
use std::fmt;
use std::rc::Rc;

/// The opaque content of a [`GpuContentQuad`]. `Clone` shares it.
#[derive(Clone)]
pub struct GpuContent(Rc<dyn Any>);

impl GpuContent {
    /// Wrap the payload the renderer recognises by its type.
    pub fn new(payload: Rc<dyn Any>) -> Self {
        Self(payload)
    }

    /// The payload, when it is a `T`.
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        self.0.downcast_ref()
    }

    /// Whether both hold the same payload.
    pub fn ptr_eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Debug for GpuContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "GpuContent({:p})", Rc::as_ptr(&self.0).cast::<()>())
    }
}

/// Where a [`GpuContent`] is drawn.
#[derive(Debug, Clone)]
pub struct GpuContentQuad {
    /// Logical `[x, y, width, height]`.
    pub screen: [f32; 4],
    /// What fills it.
    pub content: GpuContent,
}
