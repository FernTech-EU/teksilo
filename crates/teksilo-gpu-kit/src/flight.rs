// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use std::cell::RefCell;
use std::rc::Rc;

use teksilo_core::animation_builder::AnimationSpec;
use teksilo_core::build_context::BuildContext;
use teksilo_core::signal::Signal;

use crate::orbit::Orbit;

/// Brings a camera somewhere else in a smooth move, or at once for a user who
/// asked for less motion. It ends early when anything else moves the camera:
/// the user has taken it.
///
/// Make it in `build`, in a widget that lives as long as the view.
#[derive(Debug, Clone)]
pub struct Flight {
    camera: Signal<Orbit>,
    route: Rc<RefCell<Option<Route>>>,
    progress: Signal<f32>,
    motion: AnimationSpec,
}

#[derive(Debug, Clone, Copy)]
struct Route {
    from: Orbit,
    to: Orbit,
    /// Where it last put the camera.
    here: Orbit,
}

impl Flight {
    /// With the theme's normal duration, `ctx.animate().normal().ease_in_out()`.
    pub fn new(camera: &Signal<Orbit>, ctx: &mut BuildContext) -> Self {
        let motion = ctx.animate().normal().ease_in_out();
        let progress = ctx.animated_signal(1.0);
        let route: Rc<RefCell<Option<Route>>> = Rc::default();
        let (on, moving) = (camera.clone(), route.clone());
        ctx.effect(&progress, move |t| {
            let Some(mut route) = moving.take() else {
                return;
            };
            if on.get() != route.here {
                return;
            }
            route.here = if *t < 1.0 {
                route.from.lerp(&route.to, f64::from(*t))
            } else {
                route.to
            };
            *moving.borrow_mut() = Some(route);
            on.set(route.here);
        });
        Self {
            camera: camera.clone(),
            route,
            progress,
            motion,
        }
    }

    /// Another duration and easing.
    pub fn motion(self, motion: AnimationSpec) -> Self {
        Self { motion, ..self }
    }

    /// Go there from where the camera is.
    pub fn to(&self, to: Orbit) {
        *self.route.borrow_mut() = None;
        self.progress.set(0.0);
        let from = self.camera.get();
        *self.route.borrow_mut() = Some(Route {
            from,
            to,
            here: from,
        });
        self.motion.to_or_snap(&self.progress, 1.0);
    }
}
