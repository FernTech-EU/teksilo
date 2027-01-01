// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2027 FernTech

//! A floor plan: 35 streets, 3360 houses, over 100 000 pieces of wall, drawn
//! with wgpu under a scene that holds only what is being changed.
//!
//! ```bash
//! cargo run -p floor-plan --release
//! ```
//!
//! What it shows:
//! - **A [`SceneView`](teksilo_scene::SceneView) over a [`GpuView`]**
//!   ([`editor`]). The camera, the handles that resize a wall and the notes with
//!   their text editors are the scene's; the drawing reads the same four
//!   signals.
//! - **Shaders of its own among the units of `teksilo::gpu::kit`** ([`drawing`]),
//!   which give it the camera, the colors of the theme and the pass.
//! - **The GPU says what is under a click** ([`IdPick`](teksilo::gpu::kit::IdPick)).
//!   The wall found leaves the drawing for the scene, and goes back once it is no
//!   longer picked.
//! - **Hatches** with the stencil, for rooms of any shape.
//! - **Labels at any size and angle** ([`labels`]): one sheet drawn by Teksilo,
//!   that the shader samples, so the paper has them too.
//! - **The sheet of paper**: the same drawing in A1 at 300 dots per inch, black
//!   on white, whose file another thread writes.
//! - **A feature asked of the GPU**, to draw the edges of the triangles: where it
//!   is missing, the box to check is not there.

mod drawing;
mod editor;
mod labels;
mod plan;
#[cfg(test)]
mod tests;

use std::io::BufWriter;
use std::path::{Path, PathBuf};

use teksilo::core::accesskit::Live;
use teksilo::gpu::kit::Palette;
use teksilo::gpu::{
    GpuDepth, GpuExport, GpuImage, GpuRequest, GpuStatus, GpuView, GpuViewHandle, wgpu,
};
use teksilo::prelude::*;
use teksilo::widgets::{
    Button, Center, Checkbox, Expand, HStack, MaxSize, Padding, Panel, Spacer, TextWidget, VStack,
    ZStack,
};

use crate::drawing::Drawing;
use crate::editor::Editor;
use crate::plan::Plan;

/// Dots per inch, and a sheet of A1 (841 mm by 594 mm) in dots.
const DPI: f32 = 300.0;
const A1: (u32, u32) = (9933, 7016);

/// The drawing as it is on paper: what the view shows, with what is around it
/// where the sheet has another shape, black on white, its lines as thick as on a
/// screen of 96 dots per inch.
fn print(
    editor: &Editor,
    view: &GpuViewHandle,
    (width, height): (u32, u32),
    answer: impl FnOnce(Result<GpuImage, String>) + 'static,
) {
    // The image is drawn within the call, and read in the next turns.
    editor.paper.set(true);
    view.export(GpuExport::new(width, height).scale(DPI / 96.0), answer);
    editor.paper.set(false);
}

/// Under another name until it is whole: a disk that is full must not cost the
/// user the plan that was there.
fn write_png(path: &Path, image: &GpuImage) -> Result<(), png::EncodingError> {
    let part = path.with_extension("png.part");
    let written = encode_png(&part, image).and_then(|()| Ok(std::fs::rename(&part, path)?));
    if written.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    written
}

fn encode_png(path: &Path, image: &GpuImage) -> Result<(), png::EncodingError> {
    let file = BufWriter::new(std::fs::File::create(path)?);
    let mut encoder = png::Encoder::new(file, image.width, image.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let per_metre = (DPI / 0.0254).round() as u32;
    encoder.set_pixel_dims(Some(png::PixelDimensions {
        xppu: per_metre,
        yppu: per_metre,
        unit: png::Unit::Meter,
    }));
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&image.rgba)?;
    writer.finish()
}

/// Ask for a file, then draw the sheet, then write it on another thread.
fn export(editor: Editor, view: GpuViewHandle, said: Signal<String>, ctx: &mut EventContext) {
    let request = FileDialogRequest::save_file()
        .title("Export the plan")
        .default_file_name("plan.png")
        .add_filter("PNG image", &["png"]);
    let refused = said.clone();
    let asked = ctx.save_file(request, move |answer, ctx| {
        let path = match answer {
            FileDialogResult::Saved(Some(path)) => path,
            FileDialogResult::Error(error) => return said.set(format!("No file: {error}")),
            _ => return,
        };
        let Some(tasks) = ctx.app_state::<AsyncRuntimeHandle>().cloned() else {
            return said.set("Nothing here writes the plan: see `install_async`".into());
        };
        // A picked wall is in the scene and not in the drawing.
        editor.selection.clear();
        said.set("Exporting the plan".into());
        print(&editor, &view, A1, move |drawn| match drawn {
            Ok(image) => tasks.spawn_local(write(path, image, said)).detach(),
            Err(error) => said.set(format!("The plan was not exported: {error}")),
        });
    });
    if let Err(error) = asked {
        refused.set(format!("No file: {error}"));
    }
}

async fn write(path: PathBuf, image: GpuImage, said: Signal<String>) {
    let to = path.clone();
    let written = spawn_blocking(move || write_png(&to, &image)).await;
    said.set(match written {
        Ok(Ok(())) => format!("The plan is in {}", path.display()),
        Ok(Err(error)) => format!("The plan was not written: {error}"),
        Err(error) => format!("The plan was not written: {error}"),
    });
}

fn toolbar(
    editor: &Editor,
    view: &GpuViewHandle,
    said: &Signal<String>,
    wireframe: WidgetId,
) -> impl Widget + use<> {
    let camera = |name: &'static str, moves: fn(&Editor)| {
        let editor = editor.clone();
        Button::new(lit!(name)).on_activate_fn(move |_| moves(&editor))
    };
    let (editor, view, said) = (editor.clone(), view.clone(), said.clone());
    Padding::uniform(8.0).child(
        HStack::new()
            .spacing(12.0)
            .child(camera("Whole plan", |editor| {
                editor.camera.look_at(editor.plan.extent())
            }))
            .child(camera("Zoom in", |editor| editor.camera.zoom_by(1.5)))
            .child(camera("Zoom out", |editor| {
                editor.camera.zoom_by(1.0 / 1.5)
            }))
            .child(camera("Add a note", Editor::add_note))
            .child(
                Button::new(lit!("Export\u{2026}")).on_activate_fn(move |ctx| {
                    export(editor.clone(), view.clone(), said.clone(), ctx)
                }),
            )
            .child(Spacer::new())
            .child(wireframe)
            .child(
                Checkbox::new(Signal::new(false))
                    .label(lit!("Dark theme"))
                    .on_change(|dark, ctx| {
                        ctx.set_theme(if dark { intui::dark() } else { intui::light() })
                    }),
            ),
    )
}

/// What takes the picture's place when it cannot be drawn.
fn failure(view: &GpuViewHandle) -> impl Widget + use<> {
    let reason = view.status().map(|status| match status {
        GpuStatus::Failed(reason) => format!("The plan is not drawn: {reason}."),
        _ => String::new(),
    });
    let redraw = view.redraw();
    let content = VStack::new()
        .spacing(10.0)
        .child(TextWidget::new(lit!("")).text(reason))
        .child(Button::new(lit!("Draw it again")).on_activate_fn(move |_| redraw.request()))
        .access_live(Live::Polite);
    Center::new().child(Panel::new().child(MaxSize::width(380.0).child(content)))
}

/// The window's content.
struct PlanWindow {
    editor: Editor,
    /// The view, for the tests.
    #[cfg(test)]
    view: std::rc::Rc<std::cell::OnceCell<GpuViewHandle>>,
    root: Option<WidgetId>,
}

impl PlanWindow {
    fn new(editor: Editor) -> Self {
        Self {
            editor,
            #[cfg(test)]
            view: Default::default(),
            root: None,
        }
    }
}

impl std::fmt::Debug for PlanWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PlanWindow")
    }
}

impl Widget for PlanWindow {
    fn build(&mut self, ctx: &mut BuildContext) -> Vec<WidgetId> {
        let editor = self.editor.clone();
        let palette = Palette::signal(ctx).map(drawing::styled);
        let (wireframe, has_wireframe) = (ctx.signal(false), ctx.signal(false));
        let sheet = labels::sheet(&editor.plan);
        let drawing = Drawing {
            editor: editor.clone(),
            sheet: sheet.clone(),
            palette: palette.clone(),
            wireframe: wireframe.clone(),
            has_wireframe: has_wireframe.clone(),
            answered: 0,
        };
        let camera = &editor.camera;
        let view = GpuView::new(drawing)
            .label(lit!("Floor plan"))
            .samples(4)
            // For the stencil.
            .depth(GpuDepth::Depth24PlusStencil8)
            .canvas(&sheet)
            .redraw_on(&camera.pan_x)
            .redraw_on(&camera.pan_y)
            .redraw_on(&camera.zoom)
            .redraw_on(&camera.rotation)
            .redraw_on(editor.plan.version())
            .redraw_on(&editor.ask)
            .redraw_on(&editor.current)
            .redraw_on(&wireframe)
            .redraw_on(&palette);
        let handle = view.handle();
        #[cfg(test)]
        let _ = self.view.set(handle.clone());

        let failure_id = ctx.add(Expand::new().child(failure(&handle)));
        let failed = handle.status().map(|s| matches!(s, GpuStatus::Failed(_)));
        ctx.visible_when(failure_id, failed);
        let wireframe_id = ctx.add(Checkbox::new(wireframe).label(lit!("Wireframe")));
        ctx.visible_when(wireframe_id, has_wireframe);

        let (layers, says) = editor.attach(view, ctx);
        let said = ctx.signal(String::new());
        let status = Padding::uniform(6.0).child(
            HStack::new()
                .child(TextWidget::new(lit!("")).text(says))
                .child(Spacer::new())
                .child(
                    TextWidget::new(lit!(""))
                        .text(said.clone())
                        .access_live(Live::Polite),
                ),
        );
        let root = ctx.add(
            VStack::new()
                .child(toolbar(&editor, &handle, &said, wireframe_id))
                .child(Expand::new().child(ZStack::new().child(layers).child(failure_id)))
                .child(status),
        );
        self.root = Some(root);
        vec![root]
    }

    fn layout_response(&self, proposal: SizeProposal, ctx: &LayoutContext) -> LayoutResponse {
        self.root
            .and_then(|id| ctx.child_size(id, proposal))
            .unwrap_or_else(|| proposal.resolve(0.0, 0.0))
            .into()
    }

    fn children(&self) -> Vec<WidgetId> {
        self.root.into_iter().collect()
    }
}

fn main() {
    TeksiloAppBuilder::new()
        .install_automation_bridge_in_debug()
        .install_inspector_in_debug()
        .install_file_dialog()
        .install_async()
        // A wish: the program runs without it.
        .gpu_request(GpuRequest::new().features(wgpu::Features::POLYGON_MODE_LINE))
        .theme(intui::light())
        .initial_window(
            WindowConfig::new()
                .title("Teksilo floor plan")
                .size(1100, 720)
                .root(|tree, _state| tree.add(PlanWindow::new(Editor::new(Plan::new())))),
        )
        .run();
}
