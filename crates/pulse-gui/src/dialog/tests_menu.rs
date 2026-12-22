//! UI-010 / TC-022: what a row may not do, and why it says so.

use super::tests::{fake, my_uid, term};
use super::*;

#[test]
fn a_refused_request_opens_no_dialog_and_shows_its_reason() {
    let mut d = Dialog::new(false);
    let cases = [
        (fake(1, my_uid(), 0), Reason::IsInit),
        (fake(std::process::id(), my_uid(), 0), Reason::IsSelf),
        (fake(4_000_000, my_uid() + 1, 0), Reason::NotOwner),
    ];
    for (sub, why) in cases {
        d.request(term(), &sub);
        assert!(!d.is_open(), "{why:?}");
        assert_eq!(d.toast_text(), Some(reason_text(why)), "{why:?}");
    }
}

#[test]
fn the_menu_disables_each_entry_with_the_cores_reason() {
    let mut d = Dialog::new(false);
    let refusals = |d: &mut Dialog, s: &Subject| -> Vec<Option<Reason>> {
        d.menu(s).iter().map(|e| e.refusal).collect()
    };
    let none = vec![None; 5];
    assert_eq!(refusals(&mut d, &fake(4_000_000, my_uid(), 0)), none);
    let other = refusals(&mut d, &fake(4_000_000, my_uid() + 1, 0));
    assert_eq!(other, vec![Some(Reason::NotOwner); 5]);
    let init = refusals(&mut d, &fake(1, my_uid(), 0));
    assert_eq!(init, vec![Some(Reason::IsInit); 5]);
    let mut at_limit = vec![None; 4];
    at_limit.push(Some(Reason::WouldRaisePriority));
    assert_eq!(refusals(&mut d, &fake(4_000_000, my_uid(), 19)), at_limit);
    assert!(!d.is_open(), "asking leaves nothing open");

    let mut ro = Dialog::new(true);
    assert!(!ro.enabled());
    let all = refusals(&mut ro, &fake(4_000_000, my_uid(), 0));
    assert_eq!(all, vec![Some(Reason::ReadOnly); 5]);
}

#[test]
fn every_reason_has_its_own_text() {
    let all = [
        Reason::NotOwner,
        Reason::IsInit,
        Reason::IsSelf,
        Reason::IdentityChanged,
        Reason::WouldRaisePriority,
        Reason::ReadOnly,
        Reason::Gone,
        Reason::Busy,
        Reason::Expired,
    ];
    let mut texts: Vec<_> = all.iter().map(|&r| reason_text(r)).collect();
    assert!(texts.iter().all(|t| t.len() > 8));
    texts.sort_unstable();
    texts.dedup();
    assert_eq!(texts.len(), all.len());
}
