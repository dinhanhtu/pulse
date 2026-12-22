//! Shared by the parity tests: every text each front end drew, with its colour.

use std::time::Instant;

use eframe::egui::{self, Color32, Shape};
use pulse_core::History;
use pulse_core::fold::ThemeChoice;
use pulse_core::theme::palette;
use pulse_gui::cards::{CardPainter, Focus};
use pulse_gui::glide::Glide;
use pulse_scene::model::CardModel;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;

pub type Texts = Vec<(String, [u8; 3])>;

fn rgb(c: Color32) -> [u8; 3] {
    [c.r(), c.g(), c.b()]
}

/// Every text the window drew, with the colour it drew it in.
/// `instant` skips the open/close easing, so an expanded card is drawn fully open.
pub fn window_texts(models: &[CardModel], h: &History, theme: ThemeChoice, instant: bool) -> Texts {
    let ctx = egui::Context::default();
    pulse_gui::style::apply(&ctx, theme);
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1000.0, 1200.0),
        )),
        ..Default::default()
    };
    let mut painter = CardPainter::default();
    painter.reduce_motion = instant;
    let (glide, pal) = (Glide::new(false), palette(theme));
    let mut run = |ui: &mut egui::Ui| {
        painter.show(
            ui,
            models,
            (h, pal, &glide, Instant::now()),
            Focus::default(),
        );
    };
    for _ in 0..2 {
        ctx.run_ui(input.clone(), &mut run)
            .drop_without_applying_deltas();
    }
    let out = ctx.run_ui(input, &mut run);
    let texts = out
        .shapes
        .iter()
        .filter_map(|c| match &c.shape {
            Shape::Text(t) => {
                let own = t.galley.job.sections[0].format.color;
                let c = t
                    .override_text_color
                    .unwrap_or(if own == Color32::PLACEHOLDER {
                        t.fallback_color
                    } else {
                        own
                    });
                Some((t.galley.text().to_string(), rgb(c)))
            }
            _ => None,
        })
        .collect();
    out.drop_without_applying_deltas();
    texts
}

fn flush(out: &mut Vec<(String, [u8; 3])>, run: &mut Option<(String, [u8; 3])>) {
    if let Some((t, c)) = run.take()
        && !t.trim().is_empty()
    {
        out.push((t.trim().to_string(), c));
    }
}

/// Every text the terminal put in a card's first two rows, with its colour.
/// `open` gives each card its full open height and reads every row, not only the first two.
pub fn terminal_texts(models: &[CardModel], theme: ThemeChoice, open: bool) -> Texts {
    let height = |m: &CardModel| {
        if open {
            pulse_tui::cards::card_height(m)
        } else {
            pulse_tui::layout::CARD_H
        }
    };
    let rows = if open { 60 } else { 40 };
    let heights: Vec<u16> = models.iter().map(height).collect();
    let slots = pulse_tui::layout::plan(120, rows, &heights, Default::default()).slots;
    let mut buf = Buffer::empty(Rect::new(0, 0, 120, rows));
    pulse_tui::cards::paint(&mut buf, &slots, models, palette(theme), false);
    let mut out = Vec::new();
    for s in &slots {
        let used = if open { s.card.h } else { 2 };
        for y in s.card.y..s.card.y + used {
            let mut run: Option<(String, [u8; 3])> = None;
            for x in s.card.x..s.card.x + s.card.w {
                let cell = &buf[(x, y)];
                let Color::Rgb(r, g, b) = cell.fg else {
                    flush(&mut out, &mut run);
                    continue;
                };
                match run.as_mut() {
                    Some((t, c)) if *c == [r, g, b] => t.push_str(cell.symbol()),
                    _ => {
                        flush(&mut out, &mut run);
                        run = Some((cell.symbol().to_string(), [r, g, b]));
                    }
                }
            }
            flush(&mut out, &mut run);
        }
    }
    out
}
