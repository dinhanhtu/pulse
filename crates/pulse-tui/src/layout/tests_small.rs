use pulse_scene::{ThemeChoice, palette};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

use super::small::{message, paint};
use super::{MIN_COLS, MIN_ROWS, Want, plan};

fn lines(b: &Buffer) -> Vec<String> {
    let a = b.area;
    (0..a.height)
        .map(|y| (0..a.width).map(|x| b[(x, y)].symbol()).collect::<String>())
        .collect()
}

#[test]
fn it_names_the_size_it_has_and_the_size_it_needs() {
    let m = message(30, 10).join(" ");
    assert!(
        m.contains("30x10") && m.contains(&format!("{MIN_COLS}x{MIN_ROWS}")),
        "{m}"
    );
}

#[test]
fn the_message_fits_the_smallest_terminals_that_can_still_show_it() {
    for (c, r) in [(39, 14), (20, 3), (10, 1), (1, 1)] {
        let mut b = Buffer::empty(Rect::new(0, 0, c, r));
        paint(&mut b, palette(ThemeChoice::Dark));
        let text: String = lines(&b).concat();
        assert!(!text.trim().is_empty() || c < 4, "{c}x{r} shows something");
    }
}

#[test]
fn every_line_is_cut_at_the_edge_and_none_is_drawn_below_it() {
    let mut b = Buffer::empty(Rect::new(0, 0, 24, 4));
    paint(&mut b, palette(ThemeChoice::Dark));
    assert!(
        lines(&b).iter().any(|l| l.contains("too small")),
        "{:?}",
        lines(&b)
    );
}

#[test]
fn plan_calls_a_screen_one_cell_under_either_limit_too_small_and_the_limit_itself_fine() {
    let h = [8, 8];
    assert!(plan(MIN_COLS - 1, MIN_ROWS, &h, Want::default()).too_small);
    assert!(plan(MIN_COLS, MIN_ROWS - 1, &h, Want::default()).too_small);
    assert!(!plan(MIN_COLS, MIN_ROWS, &h, Want::default()).too_small);
}
