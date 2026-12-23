//! Main loop of the terminal front end (FE-020, FE-021, FE-022): one thread, one sample a second,
//! text through ratatui and only the charts whose picture changed through the image sink.

mod cadence;
pub mod charts;
mod draw;
mod report;
mod screen;
mod sink;

use std::time::{Duration, Instant};

use crossterm::event::{self, Event};
use pulse_core::VisibleSet;
use pulse_core::debug;
use pulse_core::fold::CardId;
use pulse_core::sampler::{Sampler, SamplerConfig};
use pulse_scene::cards::cards;
use pulse_scene::palette;
use pulse_scene::scan::is_new;
use pulse_scene::visible::visible_set;

use self::report::{persist, report_detection, report_refusal};
use self::screen::{Screen, rebuild_needed, want};
use crate::cards::card_height;
use crate::graphics::detect::{TermIo, detect};
use crate::graphics::{Env, ImageSink, NoGraphics, Reason, TerminalCaps};
use crate::input::translate;
use crate::layout::{plan, plan_wide_tail};
use crate::term::Guard;
use crate::ui::Ui;
use crate::{Config, Error};

/// The first real sample comes quickly so the first screen is not a whole interval of zeros.
const FIRST_SAMPLE: Duration = Duration::from_millis(250);

pub fn run(cfg: Config) -> Result<(), Error> {
    let env = Env::from_process();
    if !env.is_tty {
        return Err(NoGraphics {
            reason: Reason::NotATty,
        }
        .into());
    }
    let guard = Guard::enter()?;
    let caps = detect(&mut TermIo::stdio(), cfg.forced, &env).inspect_err(|e| {
        if cfg.debug {
            report_refusal(e);
        }
    })?;
    if cfg.debug {
        report_detection(&cfg, caps);
    }
    let started = Instant::now();
    let placed = session(&cfg, &guard, caps);
    drop(guard);
    let placed = placed?;
    if cfg.debug {
        let secs = started.elapsed().as_secs_f32();
        debug::emit(
            "frames",
            &[("placed", &placed), ("secs", &debug::fixed(secs.into(), 1))],
        );
    }
    Ok(())
}

fn session(cfg: &Config, guard: &Guard, caps: TerminalCaps) -> Result<u64, Error> {
    let interval = cfg.interval;
    let mut sampler = Sampler::new(SamplerConfig {
        interval,
        ..SamplerConfig::default()
    })?;
    guard.screen(caps.graphics, caps.in_tmux)?;
    let mut store = cfg.store.clone();
    store.baseline(&cfg.fold);
    let mut ui = Ui::new(cfg.fold.clone(), cfg.read_only);
    let mut screen = Screen::new(caps, interval, ui.fold.theme)?;
    let mut snap = sampler.latest();
    let mut hist = sampler.history();
    let mut models = cards(&snap, &hist, &ui.fold);
    let (mut visible, mut scanned, mut new_scan) = (VisibleSet::default(), None, false);
    let mut next_sample = Instant::now() + FIRST_SAMPLE;
    let mut toast_end = None;
    let (mut resized, mut dirty, mut live) = (true, true, false);
    // Charts wait for the first sample; until then only the text is drawn.
    let (mut sampled, mut have_sample) = (false, false);
    'main: loop {
        let now = Instant::now();
        if now >= next_sample {
            snap = sampler.sample();
            hist = sampler.history();
            new_scan = is_new(scanned.as_ref(), snap.procs.as_ref());
            scanned.clone_from(&snap.procs);
            // A cycle that overran must not trigger a burst of catch-up cycles.
            next_sample = (next_sample + interval).max(now + interval / 2);
            (dirty, sampled, have_sample) = (true, true, true);
        }
        if toast_end.is_some_and(|t| now >= t) {
            (toast_end, dirty) = (None, true);
        }
        let need = visible_set(&ui.fold, false);
        if need != visible {
            // An opened panel should not wait out a whole interval for its first scan.
            if need.processes && !visible.processes {
                next_sample = next_sample.min(now + FIRST_SAMPLE);
            }
            (visible, dirty) = (need, true);
            sampler.set_visible(need);
        }
        if dirty {
            models = cards(&snap, &hist, &ui.fold);
            let table = snap.procs.as_deref().filter(|_| ui.panel_open());
            ui.procs.sync(table, &mut ui.fold, new_scan);
            persist(&mut store, &ui.fold, cfg.debug);
            new_scan = false;
            let (cols, rows) = screen.size()?;
            let heights: Vec<u16> = models.iter().map(card_height).collect();
            let lay = if models.last().is_some_and(|m| m.id == CardId::Why) {
                plan_wide_tail(
                    cols,
                    rows,
                    &heights,
                    want(&ui, &models, screen.layout.first),
                )
            } else {
                plan(
                    cols,
                    rows,
                    &heights,
                    want(&ui, &models, screen.layout.first),
                )
            };
            let theme = ui.fold.theme != screen.theme;
            if rebuild_needed(&screen.layout, &lay, theme, resized) {
                screen.rebuild(lay, ui.fold.theme)?;
                (resized, live) = (false, false);
            }
            let pal = palette(ui.fold.theme);
            let shown = &models[screen.layout.first.min(models.len())..];
            if have_sample {
                let slots = &screen.layout.slots;
                screen.charts.refresh(slots, shown, &hist, pal, sampled);
            }
            screen.draw(&ui, &models, pal, live, now)?;
            (dirty, sampled, live) = (false, false, true);
        }
        screen.charts.flush(&mut screen.sink, Instant::now())?;
        let wake = [screen.charts.next_due(), Some(next_sample), toast_end]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(next_sample);
        if event::poll(wake.saturating_duration_since(Instant::now()))? {
            let mut ids: Vec<CardId> = models.iter().map(|m| m.id).collect();
            ids.push(CardId::Processes);
            // Everything already waiting is applied before the next frame is drawn.
            loop {
                match event::read()? {
                    Event::Key(k) => {
                        if let Some(key) = translate(k) {
                            if ui.key(key, &ids, Instant::now()) {
                                break 'main;
                            }
                            dirty = true;
                        }
                    }
                    Event::Resize(..) => (resized, dirty) = (true, true),
                    _ => {}
                }
                if !event::poll(Duration::ZERO)? {
                    break;
                }
            }
            toast_end = ui.dialog.toast_due(Instant::now());
        }
    }
    // A change and `q` can arrive in one batch, before the next frame would have saved it.
    persist(&mut store, &ui.fold, cfg.debug);
    screen.sink.remove_all()?;
    Ok(screen.placed())
}

#[cfg(test)]
pub(crate) mod tests;

#[cfg(test)]
mod tests_cadence;

#[cfg(test)]
mod tests_screen;
