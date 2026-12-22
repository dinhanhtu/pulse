//! The terminal and everything tied to its geometry: rebuilt whole when that geometry changes,
//! so no image placed for the old one stays behind (FE-022).

use std::io::{self, Stdout, Write};
use std::time::{Duration, Instant};

use crossterm::execute;
use crossterm::terminal::{Clear, ClearType};
use pulse_core::fold::{CardId, ThemeChoice};
use pulse_scene::model::CardModel;
use pulse_scene::{Palette, Token, palette};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::Rect;

use super::charts::ChartSet;
use super::draw::scene;
use super::sink::Sink;
use crate::graphics::{Env, ImageSink, TerminalCaps};
use crate::layout::{Anchor, Layout, Want};
use crate::ui::Ui;

/// Deletes every image, then wipes the text under them: what a new geometry starts from.
pub(super) fn wipe<S: ImageSink>(sink: &mut S, out: &mut impl Write) -> io::Result<()> {
    sink.remove_all()?;
    execute!(out, Clear(ClearType::All))
}

/// A new picture of the screen is needed when the cells, the colours or the pixel size changed.
pub(super) fn rebuild_needed(
    prev: &Layout,
    next: &Layout,
    theme_changed: bool,
    resized: bool,
) -> bool {
    prev != next || theme_changed || resized
}

pub(super) struct Screen {
    terminal: Terminal<CrosstermBackend<Stdout>>,
    pub sink: Sink,
    pub charts: ChartSet,
    pub layout: Layout,
    pub theme: ThemeChoice,
    caps: TerminalCaps,
    interval: Duration,
    /// Placements by charts that were dropped with their geometry.
    placed: u64,
}

impl Screen {
    pub fn new(caps: TerminalCaps, interval: Duration, theme: ThemeChoice) -> io::Result<Self> {
        let env = Env::from_process();
        Ok(Self {
            terminal: Terminal::new(CrosstermBackend::new(io::stdout()))?,
            sink: sink(&caps, &env, theme),
            charts: ChartSet::new(Instant::now(), cell(&caps, &env), interval),
            layout: Layout::default(),
            theme,
            caps,
            interval,
            placed: 0,
        })
    }

    pub fn size(&self) -> io::Result<(u16, u16)> {
        let s = self.terminal.size()?;
        Ok((s.width, s.height))
    }

    pub fn placed(&self) -> u64 {
        self.placed + self.charts.placed
    }

    /// Starts over for `layout`: pane origin and cell size can change with the window, so both
    /// are read again, and every image of the old geometry is deleted first.
    pub fn rebuild(&mut self, layout: Layout, theme: ThemeChoice) -> io::Result<()> {
        self.placed += self.charts.placed;
        wipe(&mut self.sink, &mut io::stdout())?;
        // Terminal::clear asks the terminal where the cursor is, which a silent one never
        // answers; resize does not. A new Terminal would do too, but dropping the old one shows
        // the cursor, and ghostty keeps painting a box where it was shown.
        let size = self.terminal.size()?;
        self.terminal
            .resize(Rect::new(0, 0, size.width, size.height))?;
        let env = Env::from_process();
        self.sink = sink(&self.caps, &env, theme);
        self.charts = ChartSet::new(Instant::now(), cell(&self.caps, &env), self.interval);
        (self.layout, self.theme) = (layout, theme);
        Ok(())
    }

    pub fn draw(
        &mut self,
        ui: &Ui,
        models: &[CardModel],
        pal: &Palette,
        live: bool,
        now: Instant,
    ) -> io::Result<()> {
        let lay = &self.layout;
        self.terminal
            .draw(|f| scene(f.buffer_mut(), lay, ui, models, pal, live, now))?;
        Ok(())
    }
}

fn cell(caps: &TerminalCaps, env: &Env) -> (u16, u16) {
    env.cell_px.unwrap_or(caps.cell_px)
}

fn sink(caps: &TerminalCaps, env: &Env, theme: ThemeChoice) -> Sink {
    let c = palette(theme).get(Token::Card);
    Sink::new(caps.graphics, env, caps.passthrough, [c.0, c.1, c.2])
}

/// What the focus needs to see: the focused card, or the whole panel.
pub(super) fn want(ui: &Ui, models: &[CardModel], first: usize) -> Want {
    let anchor = match ui.focus {
        Some(CardId::Processes) => Anchor::Panel,
        Some(id) => models
            .iter()
            .position(|m| m.id == id)
            .map_or(Anchor::None, Anchor::Card),
        None => Anchor::None,
    };
    Want {
        panel_open: ui.panel_open(),
        anchor,
        first,
    }
}
