//! A live offscreen window: scripted input goes in frame by frame and the picture comes out, so
//! pop-ups (the row menu, the confirmation, the toast) can be shown where no pointer can reach
//! the real window.

use eframe::egui::{self, Event, Pos2, Rect};
use pulse_core::History;
use pulse_core::fold::ThemeChoice;
use pulse_scene::model::CardModel;

use super::gpu::Gpu;
use super::image::Image;
use crate::glide::Glide;
use crate::view::View;
use crate::{Error, style};

pub struct Session {
    gpu: Gpu,
    ctx: egui::Context,
    size: (u32, u32),
    clock: f64,
    jobs: Vec<egui::ClippedPrimitive>,
}

impl Session {
    pub fn new(theme: ThemeChoice, size: (u32, u32)) -> Result<Self, Error> {
        let ctx = egui::Context::default();
        style::apply(&ctx, theme);
        Ok(Self {
            gpu: Gpu::software()?,
            ctx,
            size,
            clock: 0.0,
            jobs: Vec::new(),
        })
    }

    /// One frame of `view` with `events`; returns every text it painted and where.
    pub fn frame(
        &mut self,
        view: &mut View,
        models: &[CardModel],
        hist: &History,
        events: Vec<Event>,
    ) -> Vec<(String, Rect)> {
        self.clock += 0.25;
        let screen = egui::vec2(self.size.0 as f32, self.size.1 as f32);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
            events,
            time: Some(self.clock),
            ..Default::default()
        };
        let mut out = self.ctx.run_ui(input, |ui| {
            view.handle_keys(ui.ctx(), models);
            view.overview(
                ui,
                models,
                hist,
                &Glide::new(true),
                std::time::Instant::now(),
            );
        });
        self.gpu.apply_textures(&out.textures_delta);
        out.textures_delta.clear();
        let spots = out
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => {
                    let text: String = t.galley.rows.iter().map(|r| r.text()).collect();
                    Some((text, t.galley.rect.translate(t.pos.to_vec2())))
                }
                _ => None,
            })
            .collect();
        self.jobs = self.ctx.tessellate(out.shapes, out.pixels_per_point);
        spots
    }

    /// The last frame as a picture.
    pub fn image(&mut self) -> Image {
        self.gpu.draw(&self.jobs, self.size, 1.0)
    }
}
