//! The panel header card: the subtitle names the scan period (CT-001 1.4). The period is formatted
//! here, not in `pulse-scene`: it is one GUI label and a new scene formatter would amend CT-002.

use std::time::Duration;

use pulse_core::fold::CardId;
use pulse_core::theme::Token;
use pulse_scene::model::CardModel;

use super::ProcPanel;

impl ProcPanel {
    pub(super) fn header_model(&self) -> CardModel {
        let (value, subtitle) = if self.loaded {
            let (p, u) = self.totals;
            let units = format!("{u} units");
            let sub = self
                .period
                .map_or(units.clone(), |p| format!("{units} · {}", every(p)));
            (format!("{p} processes"), sub)
        } else {
            ("By unit".to_owned(), "read while open".to_owned())
        };
        CardModel {
            id: CardId::Processes,
            title: "Processes".to_owned(),
            value,
            subtitle,
            accent: Token::AccentCpu,
            chart: None,
            detail: Vec::new(),
            expanded: false,
        }
    }
}

/// "every 2 s", "every 2.5 s".
pub fn every(period: Duration) -> String {
    let secs = format!("{:.1}", period.as_secs_f64());
    format!("every {} s", secs.strip_suffix(".0").unwrap_or(&secs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_seconds_drop_the_decimal_and_halves_keep_it() {
        for (ms, want) in [
            (2000, "every 2 s"),
            (2500, "every 2.5 s"),
            (3000, "every 3 s"),
            (5000, "every 5 s"),
        ] {
            assert_eq!(every(Duration::from_millis(ms)), want);
        }
    }
}
