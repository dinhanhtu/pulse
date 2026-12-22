//! One key map for both front ends (FR-014): the window feeds it egui key events, the
//! terminal feeds it crossterm ones, and both get the same commands back.
//! Commands that only change what is shown go through [`apply_view`]; focus, signals and
//! quitting need front-end state, so those are left to the caller.

use pulse_core::actions::Sig;
use pulse_core::fold::{CardId, FoldState, ProcMode, SortKey};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Space,
    Tab,
    BackTab,
    Esc,
    Backspace,
    Char(char),
    Ctrl(char),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KeyMode {
    #[default]
    Normal,
    /// The search box has the keyboard: letters are text, not commands.
    Filter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    FocusNext,
    FocusPrev,
    Toggle,
    Expand,
    Collapse,
    SortBy(SortKey),
    ToggleMode,
    ToggleTheme,
    StartFilter,
    FilterChar(char),
    FilterBackspace,
    FilterAccept,
    FilterCancel,
    Signal(Sig),
    Renice,
    Cancel,
    Quit,
}

pub fn map(key: Key, mode: KeyMode) -> Option<Command> {
    use Command::*;
    let nav = match key {
        Key::Up => Some(FocusPrev),
        Key::Down | Key::Tab => Some(FocusNext),
        Key::BackTab => Some(FocusPrev),
        Key::Ctrl('c') => Some(Quit),
        _ => None,
    };
    if nav.is_some() {
        return nav;
    }
    if mode == KeyMode::Filter {
        return match key {
            Key::Enter => Some(FilterAccept),
            Key::Esc => Some(FilterCancel),
            Key::Backspace => Some(FilterBackspace),
            Key::Char(c) if !c.is_control() => Some(FilterChar(c)),
            Key::Space => Some(FilterChar(' ')),
            _ => None,
        };
    }
    Some(match key {
        Key::Left => Collapse,
        Key::Right => Expand,
        Key::Enter | Key::Space => Toggle,
        Key::Esc => Cancel,
        Key::Char('k') => FocusPrev,
        Key::Char('j') => FocusNext,
        Key::Char('h') => Collapse,
        Key::Char('l') => Expand,
        Key::Char('q') => Quit,
        Key::Char('f') => ToggleMode,
        Key::Char('/') => StartFilter,
        Key::Char('t') => ToggleTheme,
        Key::Char('c') => SortBy(SortKey::Cpu),
        Key::Char('m') => SortBy(SortKey::Mem),
        Key::Char('p') => SortBy(SortKey::Pid),
        Key::Char('n') => SortBy(SortKey::Name),
        Key::Char('u') => SortBy(SortKey::User),
        Key::Char('x') => Signal(Sig::Term),
        Key::Char('X') => Signal(Sig::Kill),
        Key::Char('z') => Signal(Sig::Stop),
        Key::Char('Z') => Signal(Sig::Cont),
        Key::Char('r') => Renice,
        _ => return None,
    })
}

/// Applies the commands that only touch the view state. Returns false for the ones the caller
/// must handle itself.
pub fn apply_view(cmd: Command, fold: &mut FoldState, mode: &mut KeyMode) -> bool {
    match cmd {
        Command::SortBy(k) => fold.set_sort(k),
        Command::ToggleMode => {
            fold.proc_mode = match fold.proc_mode {
                ProcMode::Grouped => ProcMode::Flat,
                ProcMode::Flat => ProcMode::Grouped,
            }
        }
        Command::ToggleTheme => fold.toggle_theme(),
        Command::StartFilter => *mode = KeyMode::Filter,
        Command::FilterChar(c) => fold.filter.push(c),
        Command::FilterBackspace => {
            fold.filter.pop();
        }
        Command::FilterAccept => *mode = KeyMode::Normal,
        Command::FilterCancel => {
            fold.filter.clear();
            *mode = KeyMode::Normal;
        }
        _ => return false,
    }
    true
}

/// The card `dir` steps (+1 / -1) from `cur`, wrapping; with no current card it starts at the
/// first (forward) or the last (backward).
pub fn step_focus(ids: &[CardId], cur: Option<CardId>, dir: isize) -> Option<CardId> {
    let n = ids.len() as isize;
    let at = cur.and_then(|c| ids.iter().position(|&i| i == c));
    let next = match at {
        Some(i) => (i as isize + dir).rem_euclid(n.max(1)),
        None if dir > 0 => 0,
        None => n - 1,
    };
    ids.get(usize::try_from(next).ok()?).copied()
}

/// What a fold command asks of a card or a group: None toggles, Some(x) sets it to open (true) or
/// folded (false).
pub fn want(cmd: Command) -> Option<bool> {
    match cmd {
        Command::Toggle => None,
        Command::Expand => Some(true),
        _ => Some(false),
    }
}

/// `want` None toggles; Some(x) only acts when the card is not already in that state. True when
/// the fold changed.
pub fn set_expanded(fold: &mut FoldState, id: Option<CardId>, want: Option<bool>) -> bool {
    let Some(id) = id else { return false };
    if want.is_some_and(|w| w == fold.is_expanded(id)) {
        return false;
    }
    fold.toggle_card(id);
    true
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_focus;
