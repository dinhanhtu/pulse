//! The sensor cards (temperature, battery, GPU): absent hardware gives no card.

use pulse_core::fold::CardId;
use pulse_core::theme::Token;
use pulse_core::{History, SeriesId, Snapshot};

use super::card;
use crate::detail::percent_chart;
use crate::format::{percent, temp};
use crate::model::CardModel;

pub(super) fn temperature(s: &Snapshot, h: &History) -> Option<CardModel> {
    let hot = s
        .temps
        .iter()
        .max_by(|a, b| a.celsius.total_cmp(&b.celsius))?;
    let mut c = card(
        CardId::Temperature,
        "Temperature",
        Token::AccentTemp,
        temp(hot.celsius),
        hot.label.clone(),
    );
    c.chart = percent_chart(h, SeriesId::Temp(hot.label.clone()));
    Some(c)
}

pub(super) fn battery(s: &Snapshot, h: &History) -> Option<CardModel> {
    let b = s.battery.as_ref()?;
    let mut parts = vec![if b.charging { "charging" } else { "on battery" }.to_owned()];
    if let Some(w) = b.watts {
        parts.push(format!("{w:.1} W"));
    }
    if let Some(m) = b.eta_min {
        parts.push(format!("{}h {:02}m left", m / 60, m % 60));
    }
    let mut c = card(
        CardId::Battery,
        "Battery",
        Token::AccentBatt,
        percent(b.pct),
        parts.join(" \u{b7} "),
    );
    c.chart = percent_chart(h, SeriesId::BatteryPct);
    Some(c)
}

pub(super) fn gpu(s: &Snapshot, h: &History) -> Option<CardModel> {
    let g = s.gpu.as_ref()?;
    let mut c = card(
        CardId::Gpu,
        "GPU",
        Token::AccentGpu,
        percent(g.util_pct),
        String::new(),
    );
    c.chart = percent_chart(h, SeriesId::GpuUtil);
    Some(c)
}
