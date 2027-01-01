// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ops::RangeInclusive;
use std::rc::Rc;

use bytemuck::{Pod, Zeroable};
use teksilo_canvas::{Point, Rect};
use teksilo_core::signal::Signal;
use teksilo_gpu::{GpuCanvas, GpuFrame, wgpu};
use teksilo_tokens::{Color, TextStyle};

use crate::batch::{Batch, List, Marks, Shared};
use crate::math::V3;
use crate::palette::{Paint, PaintData};
use crate::view::{Pass, View};

// ── What the shader has too, from `constants` ──

/// How large the text is on the sheet, in its points.
const TEXT: f32 = 26.0;
/// How high a label is, in heights of its text.
const LINE: f32 = 1.4;
/// Between a ball and the label under it, and at the ends of a label, in
/// logical points.
const GAP: f32 = 4.0;
/// Empty points of the sheet before and after a text.
const PAD: u16 = 8;
/// How high a row of the sheet is.
const ROW: u16 = 44;
const SHEET: (u16, u16) = (1024, 2048);

/// The widest text on the sheet: what is longer ends in an ellipsis.
const WIDEST: f32 = 300.0;
/// How much larger than usual a text has to be in a lighter picture.
const LIGHTER: f32 = 1.3;

pub(crate) fn constants() -> String {
    let (width, height) = SHEET;
    format!(
        "const TEXT = {TEXT:?};\nconst LINE = {LINE:?};\nconst GAP = {GAP:?};\n\
         const PAD = {PAD}.0;\nconst ROW = {ROW}.0;\n\
         const SHEET = vec2f({width}.0, {height}.0);\n"
    )
}

/// Where a text is on the sheet: the corner of its part, and how wide it is
/// without the empty points around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Place {
    x: u16,
    y: u16,
    width: u16,
}

/// Fills the sheet row after row.
#[derive(Default)]
struct Shelf {
    x: u16,
    y: u16,
}

impl Shelf {
    /// `None` when the sheet is full.
    fn place(&mut self, width: u16) -> Option<Place> {
        let all = width + 2 * PAD;
        if self.x + all > SHEET.0 {
            (self.x, self.y) = (0, self.y + ROW);
        }
        let Self { x, y } = *self;
        self.x += all;
        (y + ROW <= SHEET.1).then_some(Place { x, y, width })
    }
}

#[derive(Default)]
struct Texts {
    /// Those to have at the next drawing of the sheet, the first ones first.
    wanted: Vec<Rc<str>>,
    /// Those on the sheet.
    held: Vec<Rc<str>>,
    places: HashMap<Rc<str>, Place>,
    /// Of those on the sheet, and of the first one that did not go in.
    widths: HashMap<Rc<str>, u16>,
}

impl Texts {
    /// Fill the sheet again: with the texts that are wanted, then with those it
    /// had, as long as there is room. `measure` says how wide a text is, and
    /// `draw` is given what else it said.
    fn pack<T>(&mut self, measure: impl Fn(&str) -> (u16, T), mut draw: impl FnMut(T, Place)) {
        let wanted = std::mem::take(&mut self.wanted);
        let held = std::mem::take(&mut self.held);
        self.places.clear();
        self.widths.clear();
        let mut shelf = Shelf::default();
        for text in wanted.into_iter().chain(held) {
            if self.places.contains_key(&text) {
                continue;
            }
            let (width, measured) = measure(&text);
            self.widths.insert(text.clone(), width);
            let Some(place) = shelf.place(width) else {
                break;
            };
            draw(measured, place);
            self.places.insert(text.clone(), place);
            self.held.push(text);
        }
    }
}

/// The texts of a [`Labels`], each drawn once by Teksilo on a [`GpuCanvas`].
///
/// A sheet has room for some hundreds of texts and a model has no limit:
/// [`Labels`] asks for those it shows, the largest first, and one that is no
/// longer shown leaves when another needs its place. A new one is in the next
/// picture.
///
/// `Clone` shares it. Give its [`canvas`](Self::canvas) to
/// [`GpuView::canvas`](teksilo_gpu::GpuView::canvas), and the sheet to one
/// [`Labels`]: two would take the places of each other's texts.
#[derive(Clone)]
pub struct LabelSheet {
    texts: Rc<RefCell<Texts>>,
    /// Goes up when other texts are wanted.
    version: Signal<u64>,
    drawn: Signal<u64>,
    canvas: GpuCanvas,
}

impl std::fmt::Debug for LabelSheet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LabelSheet").finish_non_exhaustive()
    }
}

impl Default for LabelSheet {
    fn default() -> Self {
        Self::new()
    }
}

impl LabelSheet {
    /// An empty one.
    pub fn new() -> Self {
        let texts: Rc<RefCell<Texts>> = Rc::default();
        let (version, drawn) = (Signal::new(0), Signal::new(0));
        let (on, done) = (texts.clone(), drawn.clone());
        let (width, height) = (f32::from(SHEET.0), f32::from(SHEET.1));
        let canvas = GpuCanvas::new(width, height, move |canvas, ctx| {
            let Some(backend) = canvas.text_backend().cloned() else {
                return;
            };
            let style = TextStyle {
                size: TEXT,
                ..ctx.theme.typography.body.clone()
            };
            // Not held while `drawn` says so.
            let mut texts = on.borrow_mut();
            texts.pack(
                |text| {
                    let mut backend = backend.borrow_mut();
                    let layout = backend.layout_single_line(text, &style, Some(WIDEST));
                    ((layout.width.ceil() as u16).max(1), layout)
                },
                |layout, place| {
                    let at = Point::new(
                        f32::from(place.x + PAD),
                        f32::from(place.y) + (f32::from(ROW) - layout.height) / 2.0,
                    );
                    // White: the style gives the color.
                    canvas.draw_text_layout(&layout, at, Color::WHITE);
                },
            );
            drop(texts);
            done.set(done.get() + 1);
        })
        .redraw_on(&version)
        .mipmaps(true);
        Self {
            texts,
            version,
            drawn,
            canvas,
        }
    }

    /// What to give the view.
    pub fn canvas(&self) -> &GpuCanvas {
        &self.canvas
    }

    /// Goes up when the sheet has been drawn: the texts that are new on it have
    /// their width from then on.
    pub fn drawn(&self) -> &Signal<u64> {
        &self.drawn
    }

    /// Have these texts on the sheet, the first ones first and as many as there
    /// is room for. [`Labels`] does it: only to have the width of a text before
    /// a picture shows it.
    pub fn want<T: AsRef<str>>(&self, texts: impl IntoIterator<Item = T>) {
        let mut sheet = self.texts.borrow_mut();
        let (mut shelf, mut seen) = (Shelf::default(), HashSet::new());
        let mut wanted: Vec<Rc<str>> = Vec::new();
        let mut is_new = false;
        for text in texts {
            let text = text.as_ref();
            if text.is_empty() || seen.contains(text) {
                continue;
            }
            // One that was drawn says how much room it takes.
            if let Some(width) = sheet.widths.get(text)
                && shelf.place(*width).is_none()
            {
                break;
            }
            is_new |= !sheet.places.contains_key(text);
            let text: Rc<str> = text.into();
            seen.insert(text.clone());
            wanted.push(text);
        }
        if is_new {
            sheet.wanted = wanted;
            drop(sheet);
            self.version.set(self.version.get() + 1);
        }
    }

    /// Where [`LabelList::under`] shows `text` in a view, `size` logical points
    /// high, under a ball of `radius` points at `at`: for the picking, and the
    /// bounds of an [`AccessObject`](teksilo_core::AccessObject). Without width
    /// until the text is on the sheet.
    pub fn under(&self, at: Point, radius: f32, text: &str, size: f32) -> Rect {
        let place = self.texts.borrow().places.get(text).copied();
        let width = place.map_or(0.0, |place| {
            f32::from(place.width) / TEXT * size + 2.0 * GAP
        });
        Rect::new(at.x - width / 2.0, at.y + radius + GAP, width, size * LINE)
    }

    fn place(&self, text: &str) -> [u16; 4] {
        let place = self.texts.borrow().places.get(text).copied();
        place.map_or([0; 4], |Place { x, y, width }| [x, y, width, 0])
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct Item {
    at: [f32; 3],
    /// Of the ball it is under, below 0 for none.
    radius: f32,
    paint: PaintData,
    /// On the sheet, without width where it is not there.
    place: [u16; 4],
}

/// Labels to give a [`Labels`].
#[derive(Debug, Clone, Default)]
pub struct LabelList {
    origin: V3,
    items: Vec<Item>,
    texts: Vec<Rc<str>>,
}

impl LabelList {
    /// Count every position from `origin`: see
    /// [`LineList::origin`](crate::LineList::origin).
    pub fn origin(&mut self, origin: impl Into<[f64; 3]>) -> &mut Self {
        self.origin = origin.into();
        self
    }

    /// A text with its middle at a position.
    pub fn label(
        &mut self,
        at: impl Into<[f32; 3]>,
        text: &str,
        paint: impl Into<Paint>,
    ) -> &mut Self {
        self.push(at.into(), -1.0, text, paint.into())
    }

    /// A text below a ball, whose `radius` is in units of the model. It is as far
    /// as the ball: what hides one hides the other.
    pub fn under(
        &mut self,
        at: impl Into<[f32; 3]>,
        radius: f32,
        text: &str,
        paint: impl Into<Paint>,
    ) -> &mut Self {
        self.push(at.into(), radius.max(0.0), text, paint.into())
    }

    fn push(&mut self, at: [f32; 3], radius: f32, text: &str, paint: Paint) -> &mut Self {
        self.items.push(Item {
            at,
            radius,
            paint: paint.into(),
            place: [0; 4],
        });
        self.texts.push(text.into());
        self
    }
}

impl List for LabelList {
    fn origin(&self) -> V3 {
        self.origin
    }

    fn bytes(&self) -> &[u8] {
        bytemuck::cast_slice(&self.items)
    }

    fn count(&self) -> u32 {
        self.items.len() as u32
    }
}

/// Text in the picture, which faces the eye and which a nearer object hides.
///
/// Its style gives its size, in logical points times the user's text scale or in
/// units of the model, its color, and the plate behind it
/// ([`Look::on`](crate::Look::on)).
pub struct Labels {
    batch: Batch<LabelList>,
    sheet: LabelSheet,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// The sheet as it was last drawn, with what gives it to the shader.
    texture: Option<(wgpu::TextureView, wgpu::BindGroup)>,
    /// What is shown, to know which texts are wanted.
    shown: LabelList,
    sizes: RangeInclusive<f32>,
    lighter: bool,
}

impl Labels {
    /// With the texts of `sheet`, whose canvas the view was given.
    pub fn new(view: &View, sheet: &LabelSheet) -> Self {
        let strip = wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        };
        let items = wgpu::VertexBufferLayout {
            array_stride: size_of::<Item>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &wgpu::vertex_attr_array![
                0 => Float32x3, 1 => Float32, 2 => Unorm8x4, 3 => Uint32, 4 => Uint32,
                5 => Uint16x4
            ],
        };
        let pipeline = view.unit_pipeline("label", strip, items, Some(&view.sheet_layout));
        Self {
            batch: Batch::new(view, pipeline, Shared::default()),
            sheet: sheet.clone(),
            layout: view.sheet_layout.clone(),
            sampler: view.device().create_sampler(&wgpu::SamplerDescriptor {
                label: Some("teksilo_gpu_kit"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                ..Default::default()
            }),
            texture: None,
            shown: LabelList::default(),
            sizes: 8.0..=TEXT,
            lighter: false,
        }
    }

    /// The size below which a text is not drawn, and the one it does not grow
    /// past, in logical points for a user who did not ask for larger text: 8 and
    /// 26 without it. It is blurred past 26.
    pub fn sizes(self, sizes: RangeInclusive<f32>) -> Self {
        Self { sizes, ..self }
    }

    /// Show the labels of `version`: see [`Lines::sync`](crate::Lines::sync).
    /// `fill` lists them again when the sheet was drawn, too.
    ///
    /// Call it at each picture: it also asks for the texts the camera has come
    /// to.
    pub fn sync<V: PartialEq + 'static>(
        &mut self,
        frame: &GpuFrame<'_>,
        version: V,
        fill: impl FnOnce(&mut LabelList),
    ) {
        self.texture(frame);
        let (sheet, shown) = (&self.sheet, &mut self.shown);
        self.batch.sync((version, sheet.drawn.get()), |list| {
            fill(list);
            for (item, text) in list.items.iter_mut().zip(&list.texts) {
                item.place = sheet.place(text);
            }
            *shown = list.clone();
        });
    }

    /// The sheet is another texture each time it was drawn.
    fn texture(&mut self, frame: &GpuFrame<'_>) {
        let view = frame.canvas(&self.sheet.canvas);
        if self.texture.as_ref().is_some_and(|(old, _)| *old == view) {
            return;
        }
        let group = frame
            .device()
            .create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("teksilo_gpu_kit"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            });
        self.texture = Some((view, group));
    }

    /// Show the state of some of them.
    pub fn mark(&mut self, marks: Marks) {
        self.batch.marks = marks;
    }

    /// Leave out the smallest, and ask for no new text, as long as it is `true`:
    /// while the camera moves, as [`Motion`](crate::Motion) says.
    pub fn lighter(&mut self, lighter: bool) {
        self.lighter = lighter;
    }

    /// Once per picture: see [`Lines::draw`](crate::Lines::draw). After what is
    /// behind them where they have no plate, or one that is translucent.
    pub fn draw(&mut self, pass: &mut Pass<'_>) {
        let Some((_, texture)) = &self.texture else {
            return;
        };
        let [text_scale, _] = pass.globals.scales;
        let text = pass.globals.scale * text_scale;
        let least = if self.lighter { LIGHTER } else { 1.0 };
        self.batch.sizes = [self.sizes.start() * text * least, self.sizes.end() * text];
        if let Some(count) = self.batch.bind(pass) {
            pass.set_bind_group(2, texture, &[]);
            pass.draw(0..4, 0..count);
        }
        if !self.lighter {
            self.want(pass);
        }
    }

    /// Ask for the texts in the view, those that would be the largest first: of
    /// one style, the nearest.
    fn want(&self, pass: &Pass<'_>) {
        let globals = &pass.globals;
        let [width, height] = globals.size;
        let m = globals.clip_from_origin;
        let up = m[0][1].hypot(m[1][1]).hypot(m[2][1]) * height * 0.5;
        let text_scale = globals.scale * globals.scales[0];
        let offset = pass.offset(self.shown.origin);
        let [smallest, largest] = self.batch.sizes;
        let size = |item: &Item| {
            let p: [f32; 3] = std::array::from_fn(|i| item.at[i] + offset[i]);
            let [x, y, w] = [0, 1, 3]
                .map(|row| m[0][row] * p[0] + m[1][row] * p[1] + m[2][row] * p[2] + m[3][row]);
            if w < globals.near || w <= 0.0 {
                return None;
            }
            let style = globals.palette.styles[(item.paint.style & 15) as usize];
            let per_unit = up / w;
            let unit = if style.in_model_units == 0 {
                text_scale
            } else {
                per_unit
            };
            let asked = style.width * unit;
            let size = asked.min(largest);
            // In device pixels from the top left, and how far it may reach.
            let (x, y) = ((x / w + 1.0) * 0.5 * width, (1.0 - y / w) * 0.5 * height);
            let across = WIDEST / TEXT * size * 0.5 + GAP * globals.scale;
            let down = item.radius.max(0.0) * per_unit + 2.0 * GAP * globals.scale + LINE * size;
            (size >= smallest
                && x > -across
                && x < width + across
                && y > -down
                && y < height + LINE * size)
                .then_some(asked)
        };
        let mut wanted: Vec<(f32, &Rc<str>)> = self
            .shown
            .items
            .iter()
            .zip(&self.shown.texts)
            .filter_map(|(item, text)| Some((size(item)?, text)))
            .collect();
        wanted.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.sheet.want(wanted.into_iter().map(|(_, text)| text));
    }
}

pub(crate) fn sheet_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty,
        count: None,
    };
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("teksilo_gpu_kit"),
        entries: &[
            entry(
                0,
                wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
            ),
            entry(
                1,
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            ),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shelf_is_filled_row_after_row_until_there_is_no_room() {
        let mut shelf = Shelf::default();
        let places: Vec<Place> = std::iter::from_fn(|| shelf.place(300)).collect();
        // Three in a row, and as many rows as there is room for.
        assert_eq!(places.len(), 3 * 46);
        let Place { x, y, width } = places[4];
        assert_eq!((x, y, width), (316, 44, 300));
        let last = places.last().unwrap();
        assert!(last.x + last.width + 2 * PAD <= SHEET.0 && last.y + ROW <= SHEET.1);
    }

    /// As the canvas does it, with a width of 100 for every text.
    fn draw(sheet: &LabelSheet) {
        let mut texts = sheet.texts.borrow_mut();
        texts.pack(|_| (100, ()), |(), _| ());
    }

    #[test]
    fn a_text_leaves_only_when_another_needs_its_place() {
        let sheet = LabelSheet::new();
        let version = || sheet.version.get();
        sheet.want(["Water", "Needs"]);
        assert_eq!(version(), 1);
        draw(&sheet);
        sheet.want(["Needs", ""]);
        assert_eq!(version(), 1, "it is there");
        sheet.want(["Energy"]);
        draw(&sheet);
        assert_eq!(version(), 2);
        sheet.want(["Water", "Needs", "Energy"]);
        assert_eq!(version(), 2, "all of them are");

        let many: Vec<String> = (0..1000).map(|n| n.to_string()).collect();
        sheet.want(many.iter().map(String::as_str).chain(["Water"]));
        draw(&sheet);
        assert_eq!(version(), 3);
        assert_eq!(sheet.place("Water"), [0; 4]);
        let room = 8 * 46;
        assert!(sheet.place(&many[room - 1])[2] > 0);
        assert_eq!(sheet.place(&many[room]), [0; 4]);
        sheet.want(&many);
        assert_eq!(version(), 3, "there is no room for more");
    }
}
