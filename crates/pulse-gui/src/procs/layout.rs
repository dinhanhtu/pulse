//! Pure numbers of the process panel: heights, which columns fit, how a CPU share reads.

use std::ops::Range;

use pulse_core::fold::{ProcMode, SortKey};

use crate::cards::{PAD, card_height};

pub const ROW_H: f32 = 24.0;
pub const TOOL_H: f32 = 30.0;
pub const COLHEAD_H: f32 = 22.0;
pub const TOOL_GAP: f32 = 6.0;
/// Rows shown before the list scrolls: the panel never outgrows the window it sits in.
pub const MAX_ROWS: usize = 14;
/// Room for the disclosure triangle in front of every name.
pub const TRI_W: f32 = 16.0;
pub const INDENT: f32 = 14.0;
/// Below this width pid and user are left out; the pid then follows the name.
const WIDE: f32 = 520.0;

/// What a sort head does when it is not obvious.
pub fn head_hint(key: SortKey, mode: ProcMode) -> Option<&'static str> {
    // CT-002 sorts units by name for these keys; the key only orders the processes in them.
    let units_ignore = matches!(key, SortKey::Pid | SortKey::User) && mode == ProcMode::Grouped;
    units_ignore.then_some("Orders the processes inside each unit; units stay in name order")
}

pub fn head_height() -> f32 {
    card_height(false)
}

pub fn visible_rows(n: usize) -> usize {
    n.clamp(1, MAX_ROWS)
}

/// Tool row, column heads and the list, relative to the panel's top.
pub fn body_height(n: usize) -> f32 {
    TOOL_H + TOOL_GAP + COLHEAD_H + visible_rows(n) as f32 * ROW_H + PAD
}

pub fn panel_height(n: usize, open: f32) -> f32 {
    head_height() + open * body_height(n)
}

pub fn tool_y() -> f32 {
    head_height()
}

#[cfg(test)]
pub fn colhead_y() -> f32 {
    tool_y() + TOOL_H + TOOL_GAP
}

#[cfg(test)]
pub fn rows_y() -> f32 {
    colhead_y() + COLHEAD_H
}

/// Horizontal extents inside a row, from its left edge. The name takes what the numbers leave.
#[derive(Debug, Clone, PartialEq)]
pub struct Cols {
    pub name: Range<f32>,
    pub count: Range<f32>,
    pub pid: Option<Range<f32>>,
    pub user: Option<Range<f32>>,
    pub cpu: Range<f32>,
    pub mem: Range<f32>,
}

pub fn cols(w: f32) -> Cols {
    let mut right = w;
    let mut take = |width: f32| {
        let span = (right - width)..right;
        right -= width;
        span
    };
    let mem = take(78.0);
    let cpu = take(64.0);
    let wide = w >= WIDE;
    let user = wide.then(|| take(96.0));
    let pid = wide.then(|| take(64.0));
    let count = take(48.0);
    Cols {
        name: 0.0..right,
        count,
        pid,
        user,
        cpu,
        mem,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_rows_drop_pid_and_user_but_keep_room_for_the_name() {
        let c = cols(400.0);
        assert!(c.pid.is_none() && c.user.is_none());
        assert!(c.name.end >= 200.0, "{c:?}");
        assert_eq!(c.mem.end, 400.0);
        assert!(c.cpu.end <= c.mem.start && c.count.end <= c.cpu.start);
    }

    #[test]
    fn wide_rows_show_pid_and_user_in_order() {
        let c = cols(640.0);
        let (pid, user) = (c.pid.clone().unwrap(), c.user.clone().unwrap());
        assert!(c.count.end <= pid.start && pid.end <= user.start && user.end <= c.cpu.start);
        assert!(c.name.end > 250.0);
    }

    #[test]
    fn the_list_height_is_bounded_and_never_zero() {
        assert_eq!(visible_rows(0), 1);
        assert_eq!(visible_rows(3000), MAX_ROWS);
        assert_eq!(panel_height(5, 0.0), head_height());
        assert!(panel_height(3000, 1.0) < 560.0);
    }
}
