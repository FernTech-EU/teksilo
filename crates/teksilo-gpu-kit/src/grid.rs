// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use crate::lines::Lines;
use crate::orbit::Orbit;
use crate::palette::Style;
use crate::view::{Pass, View};

/// How many steps it goes each way.
const REACH: i32 = 10;

/// A grid on the ground, z = 0, around what an [`Orbit`] looks at. Its step is
/// 1, 2 or 5 times a power of ten of the model's units, and follows the zoom.
pub struct Grid(Lines);

impl Grid {
    /// See [`step`](Self::step) for how large it is.
    pub fn new(view: &View) -> Self {
        Self(Lines::new(view))
    }

    /// From one line to the next, as `camera` sees them.
    pub fn step(camera: &Orbit) -> f64 {
        let wanted = camera.distance * 0.04;
        let power = 10_f64.powf(wanted.log10().floor());
        let digit = match wanted / power {
            d if d < 1.5 => 1.0,
            d if d < 3.5 => 2.0,
            d if d < 7.5 => 5.0,
            _ => 10.0,
        };
        digit * power
    }

    /// The grid `camera` sees. It goes to the GPU only when its step changes or
    /// the camera has gone over a line.
    pub fn sync(&mut self, camera: &Orbit, style: Style) {
        let step = Self::step(camera);
        let [x, y, _] = camera.target.map(|v| (v / step).round() * step);
        self.0.sync((step, x, y, style), |lines| {
            lines.origin([x, y, 0.0]);
            let reach = (f64::from(REACH) * step) as f32;
            for i in -REACH..=REACH {
                let at = (f64::from(i) * step) as f32;
                lines
                    .segment([at, -reach, 0.0], [at, reach, 0.0], style)
                    .segment([-reach, at, 0.0], [reach, at, 0.0], style);
            }
        });
    }

    /// Once per picture.
    pub fn draw(&self, pass: &mut Pass<'_>) {
        self.0.draw(pass);
    }
}
