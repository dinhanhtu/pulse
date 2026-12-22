use super::*;

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

fn folded(n: usize) -> Vec<u16> {
    vec![CARD_H; n]
}

fn slots(cols: u16, rows: u16, n: usize) -> Vec<Slot> {
    plan(cols, rows, &folded(n), Want::default()).slots
}

#[test]
fn width_picks_one_two_or_three_columns() {
    let cols_for = |w| slots(w, 80, 6).iter().filter(|c| c.card.y == 0).count();
    assert_eq!(cols_for(40), 1);
    assert_eq!(cols_for(80), 2);
    assert_eq!(cols_for(100), 2);
    assert_eq!(cols_for(120), 3);
    assert_eq!(cols_for(300), 3);
}

#[test]
fn cards_fill_the_width_without_overlap_or_leaving_the_screen() {
    for (w, h, n) in [(120, 40, 7), (100, 40, 7), (50, 60, 5), (40, 50, 3)] {
        let l = plan(w, h, &folded(n), Want::default());
        assert_eq!(l.slots.len(), n, "{w}x{h}");
        for (i, a) in l.slots.iter().enumerate() {
            assert!(a.card.x + a.card.w <= w && a.card.y + a.card.h <= h);
            assert!(a.card.w >= MIN_CARD_W.min(w));
            assert!(!overlaps(a.card, l.panel), "{a:?} {:?}", l.panel);
            for b in &l.slots[i + 1..] {
                assert!(!overlaps(a.card, b.card), "{a:?} {b:?}");
            }
        }
    }
}

#[test]
fn the_chart_sits_inside_the_card_with_a_free_row_below() {
    let s = slots(100, 40, 1)[0];
    assert_eq!(s.chart.x, s.card.x + 1);
    assert_eq!(s.chart.w, s.card.w - 2);
    assert_eq!((s.chart.y, s.chart.h), (s.card.y + CHART_TOP, CHART_H));
    assert!(s.chart.y + s.chart.h < s.card.y + s.card.h);
}

#[test]
fn row_major_order_matches_the_card_list() {
    let s = slots(120, 40, 5);
    assert!(s[0].card.x < s[1].card.x && s[1].card.x < s[2].card.x);
    assert_eq!(s[3].card.y, CARD_H);
    assert_eq!(s[3].card.x, s[0].card.x);
}

#[test]
fn a_screen_below_the_minimum_gets_only_the_message() {
    for (w, h) in [(39, 40), (120, 14), (3, 3), (0, 0)] {
        let l = plan(w, h, &folded(4), Want::default());
        assert!(l.too_small, "{w}x{h}");
        assert!(l.slots.is_empty() && l.panel.h == 0);
    }
    let l = plan(MIN_COLS, MIN_ROWS, &folded(4), Want::default());
    assert!(!l.too_small);
    assert!(!l.slots.is_empty());
}

#[test]
fn the_smallest_screen_still_shows_one_card_and_the_panel_head() {
    let l = plan(MIN_COLS, MIN_ROWS, &folded(7), Want::default());
    assert_eq!(l.slots.len(), 1);
    assert!(l.panel.h >= PANEL_FOLDED);
    assert_eq!(l.status.y, MIN_ROWS - 1);
}

#[test]
fn an_expanded_card_makes_its_grid_row_taller_and_pushes_the_next_one_down() {
    let h = [CARD_H + 4, CARD_H, CARD_H, CARD_H];
    let l = plan(120, 60, &h, Want::default());
    assert_eq!(l.slots[0].card.h, CARD_H + 4);
    assert_eq!(l.slots[3].card.y, CARD_H + 4);
}

#[test]
fn a_card_never_asks_for_more_than_the_screen_can_hold_beside_the_panel() {
    let l = plan(80, 30, &[500, 8], Want::default());
    assert!(l.slots[0].card.y + l.slots[0].card.h + l.panel.h <= 29);
    assert!(l.panel.h >= PANEL_FOLDED);
}

#[test]
fn an_open_panel_takes_the_rest_of_the_screen_and_a_folded_one_does_not() {
    let open = plan(
        120,
        40,
        &folded(6),
        Want {
            panel_open: true,
            ..Want::default()
        },
    );
    assert_eq!(open.panel.y, 2 * CARD_H);
    assert_eq!(open.panel.y + open.panel.h, 39);
    let shut = plan(120, 40, &folded(6), Want::default());
    assert_eq!(shut.panel.h, PANEL_FOLDED);
}

#[test]
fn the_focused_card_scrolls_into_view_and_the_scroll_stays_put_while_it_is_visible() {
    let h = folded(6);
    let at = |anchor, first| {
        plan(
            80,
            25,
            &h,
            Want {
                anchor,
                first,
                ..Want::default()
            },
        )
    };
    assert_eq!(at(Anchor::Card(0), 0).first, 0);
    let l = at(Anchor::Card(5), 0);
    assert!(l.first > 0, "a third grid row needs scrolling at 25 rows");
    assert!(l.slots.iter().any(|s| s.card.y + s.card.h <= 24));
    let back = at(Anchor::Card(4), l.first);
    assert_eq!(back.first, l.first, "still visible, so no jump");
    assert_eq!(at(Anchor::Card(0), l.first).first, 0);
}

#[test]
fn focusing_an_open_panel_scrolls_cards_away_to_give_it_room() {
    let want = |anchor| Want {
        panel_open: true,
        anchor,
        ..Want::default()
    };
    let rows = 30;
    let seen = plan(120, rows, &folded(6), want(Anchor::Card(0)));
    let focused = plan(120, rows, &folded(6), want(Anchor::Panel));
    assert!(focused.panel.h > seen.panel.h);
    assert!(focused.panel.h >= PANEL_WANT);
}

#[test]
fn first_counts_cards_and_a_hint_past_the_end_is_clamped() {
    let l = plan(
        120,
        40,
        &folded(6),
        Want {
            first: 99,
            ..Want::default()
        },
    );
    assert!(l.first <= 3 && !l.slots.is_empty());
}

#[test]
fn growing_the_terminal_pulls_a_stale_scroll_back_so_no_room_stays_blank() {
    for anchor in [Anchor::Panel, Anchor::Card(4), Anchor::None] {
        let big = plan(
            120,
            60,
            &folded(6),
            Want {
                panel_open: true,
                anchor,
                first: 3,
            },
        );
        assert_eq!(big.first, 0, "{anchor:?}: 60 rows fit every card");
        assert_eq!(big.slots.len(), 6);
    }
}
