//! Offscreen render of the overview (QA-005, TC-037): the same `View` as the window, drawn with
//! egui-wgpu into a texture on a software Vulkan device and read back, so a golden image can pin
//! the look without a compositor or a GPU.

mod gpu;
pub mod image;
mod session;
pub use session::Session;
#[cfg(test)]
mod tests;

use std::time::Instant;

use eframe::egui;
use pulse_core::History;
use pulse_core::fold::{FoldState, ThemeChoice};
use pulse_scene::model::CardModel;

use crate::glide::Glide;
use crate::view::View;
use crate::{Error, style};
use image::Image;

/// Frames run before the one that is drawn: egui lays out and uploads the font atlas over the
/// first few, and chart scales ease per frame, so a fixed count makes the output repeatable.
const SETTLE_FRAMES: usize = 3;

pub fn render_overview(
    models: &[CardModel],
    hist: &History,
    theme: ThemeChoice,
    size: (u32, u32),
    ppp: f32,
) -> Result<Image, Error> {
    let mut gpu = gpu::Gpu::software()?;
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(ppp);
    style::apply(&ctx, theme);
    let fold = FoldState {
        theme,
        reduce_motion: true,
        ..FoldState::default()
    };
    let mut view = View::new(fold);
    let glide = Glide::new(true);
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(size.0 as f32 / ppp, size.1 as f32 / ppp),
        )),
        ..Default::default()
    };
    let mut jobs = Vec::new();
    for _ in 0..=SETTLE_FRAMES {
        let mut out = ctx.run_ui(input.clone(), |ui| {
            view.overview(ui, models, hist, &glide, Instant::now());
        });
        gpu.apply_textures(&out.textures_delta);
        out.textures_delta.clear();
        jobs = ctx.tessellate(out.shapes, out.pixels_per_point);
    }
    Ok(gpu.draw(&jobs, size, ppp))
}
