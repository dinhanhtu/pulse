//! UI-007 / UI-008 / TC-019 through the real widgets: clicks, typing and the shared keys.

use eframe::egui::{self, Pos2};
use pulse_core::fold::{ProcMode, SortKey};
use pulse_core::procs::UnitPath;

use super::layout::{ROW_H, TOOL_H, colhead_y, cols, rows_y, tool_y};
use super::tests_rig::Rig;

fn pos(r: &Rig, x: f32, y: f32) -> Pos2 {
    r.rect().min + egui::vec2(crate::cards::PAD + x, y)
}

#[test]
fn clicking_the_header_opens_and_closes_the_panel() {
    let mut r = Rig::new(false);
    assert!(!r.view.processes_open());
    r.click(r.rect().min + egui::vec2(40.0, 40.0));
    assert!(r.view.processes_open());
    r.click(r.rect().min + egui::vec2(40.0, 40.0));
    assert!(!r.view.processes_open());
}

// UI-007 step 2: a click on a group row unfolds it, and it stays unfolded.
#[test]
fn clicking_a_group_row_unfolds_and_folds_it() {
    let mut r = Rig::new(true);
    r.load();
    assert_eq!(r.rows(), ["system.slice", "user.slice"]);
    let first = pos(&r, 60.0, rows_y() + ROW_H / 2.0);
    r.click(first);
    assert_eq!(r.rows()[..2], ["system.slice", "nginx.service"]);
    r.click(first);
    assert_eq!(r.rows(), ["system.slice", "user.slice"]);
    assert!(
        r.view
            .fold
            .folded_units
            .contains(&UnitPath::parse("/system.slice"))
    );
}

// TC-019 steps 1-2 by mouse: Flat, then the Memory head.
#[test]
fn the_flat_switch_and_the_memory_head_reorder_the_list() {
    let mut r = Rig::new(true);
    r.load();
    r.click(pos(&r, 70.0 + 35.0 + 4.0, tool_y() + TOOL_H / 2.0));
    assert_eq!(r.view.fold.proc_mode, ProcMode::Flat);
    let w = r.rect().width() - 2.0 * crate::cards::PAD;
    let memory = cols(w).mem;
    r.click(pos(&r, memory.start + 20.0, colhead_y() + 10.0));
    assert_eq!(
        (r.view.fold.sort, r.view.fold.sort_desc),
        (SortKey::Mem, true)
    );
    assert_eq!(r.rows(), ["firefox", "nginx-worker", "nginx", "sshd"]);
    r.click(pos(&r, memory.start + 20.0, colhead_y() + 10.0));
    assert_eq!(r.rows()[0], "sshd", "the sorted head flips the direction");
}
