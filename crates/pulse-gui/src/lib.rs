//! Window front end A: egui on wgpu.

pub mod app;
pub mod cards;
pub mod chart_mesh;
pub mod dialog;
pub mod frame_stats;
pub mod glide;
pub mod keys;
pub mod offscreen;
pub mod procs;
pub mod style;
pub mod view;

use std::fmt;
use std::time::Duration;

use eframe::egui;
use eframe::wgpu::rwh::{HasDisplayHandle, RawDisplayHandle};
use pulse_core::fold::FoldState;
use pulse_core::sampler::SamplerError;
use pulse_core::state::StateStore;

/// What the window needs from the command line; the binary owns parsing (CT-004).
#[derive(Debug, Clone)]
pub struct Config {
    pub interval: Duration,
    pub fold: FoldState,
    /// Name the windowing backend on stderr.
    pub debug: bool,
    /// `--read-only`: the window offers no process action at all (FR-023).
    pub read_only: bool,
    /// Where the layout is saved; a store without a path (`--no-state`) saves nothing.
    pub store: StateStore,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            interval: Duration::from_secs(1),
            fold: FoldState::default(),
            debug: false,
            read_only: false,
            store: StateStore::new(None),
        }
    }
}

#[derive(Debug)]
pub enum Error {
    Sampler(SamplerError),
    /// No display, no GPU adapter, or the surface could not be created: exit 4.
    Window(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Sampler(e) => write!(f, "cannot start sampling: {e:?}"),
            Error::Window(m) => write!(f, "cannot open the window: {m}"),
        }
    }
}

impl std::error::Error for Error {}

/// Opens the window and blocks until it closes. winit picks Wayland when a Wayland session is
/// present and falls back to X11; failure to get either surfaces as `Error::Window`.
pub fn run(cfg: Config) -> Result<(), Error> {
    cfg.sampler_config().validate().map_err(Error::Sampler)?;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("pulse")
            .with_app_id("pulse")
            .with_inner_size([460.0, 720.0])
            .with_min_inner_size([320.0, 360.0]),
        ..Default::default()
    };
    eframe::run_native(
        "pulse",
        options,
        Box::new(move |cc| {
            if cfg.debug {
                pulse_core::debug::emit("backend", &[("name", &backend(cc))]);
            }
            Ok(Box::new(app::PulseApp::new(&cc.egui_ctx, cfg)?))
        }),
    )
    .map_err(|e| Error::Window(e.to_string()))
}

fn backend(cc: &eframe::CreationContext<'_>) -> String {
    match cc.display_handle().map(|h| h.as_raw()) {
        Ok(RawDisplayHandle::Wayland(_)) => "wayland".into(),
        Ok(RawDisplayHandle::Xlib(_) | RawDisplayHandle::Xcb(_)) => "x11".into(),
        Ok(other) => format!("{other:?}"),
        Err(e) => format!("unknown ({e})"),
    }
}

impl Config {
    fn sampler_config(&self) -> pulse_core::sampler::SamplerConfig {
        pulse_core::sampler::SamplerConfig {
            interval: self.interval,
            ..Default::default()
        }
    }
}
