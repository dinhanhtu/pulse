use pulse_core::fold::{CardId, FoldState};
use pulse_core::*;

use super::cards;
use super::tests::{hist, snap};
use crate::model::DetailRow;

#[test]
fn battery_and_gpu_cards_expand_with_detail_rows() {
    let mut s = snap();
    s.battery = Some(BatterySample {
        pct: 72.0,
        charging: true,
        watts: Some(18.4),
        eta_min: Some(95),
        health_pct: Some(91.0),
        cycles: Some(142),
    });
    s.gpu = Some(GpuSample {
        util_pct: 64.0,
        vram_used: Some(2 << 30),
        vram_total: Some(8 << 30),
        cur_mhz: Some(1200),
        max_mhz: Some(1800),
    });
    let mut fold = FoldState::default();
    fold.toggle_card(CardId::Battery);
    fold.toggle_card(CardId::Gpu);
    let c = cards(&s, &hist(&s), &fold);

    fn rows(d: &[DetailRow]) -> Vec<(&str, &str)> {
        d.iter()
            .map(|r| (r.label.as_str(), r.value.as_str()))
            .collect()
    }
    let bat = c.iter().find(|c| c.id == CardId::Battery).unwrap();
    assert_eq!(
        rows(&bat.detail),
        [
            ("Charge", "72%"),
            ("State", "Charging"),
            ("Power", "18.4 W"),
            ("Remaining", "1h 35m"),
            ("Health", "91%"),
            ("Cycles", "142"),
        ]
    );
    assert!(bat.detail[0].chart.is_some());

    let gpu = c.iter().find(|c| c.id == CardId::Gpu).unwrap();
    assert_eq!(
        rows(&gpu.detail),
        [
            ("Utilisation", "64%"),
            ("VRAM", "2.0 GiB of 8.0 GiB"),
            ("Clock", "1200 / 1800 MHz"),
        ]
    );
    assert!(gpu.detail[0].chart.is_some());

    // Partial battery omits Power and Remaining rows instead of showing placeholders.
    s.battery = Some(BatterySample {
        pct: 100.0,
        ..Default::default()
    });
    let c2 = cards(&s, &hist(&s), &fold);
    assert_eq!(
        c2.iter()
            .find(|c| c.id == CardId::Battery)
            .unwrap()
            .detail
            .len(),
        2
    );
}
