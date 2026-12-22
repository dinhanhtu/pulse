//! crossterm key events -> the shared key map of `pulse-scene` (CT-002), so the terminal reads
//! the same keys as the window (FR-032).

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use pulse_scene::keys::Key;

/// A held key repeats, so a repeat counts; a release (only sent when the terminal speaks the
/// enhanced keyboard protocol) never does.
pub fn translate(e: KeyEvent) -> Option<Key> {
    if e.kind == KeyEventKind::Release {
        return None;
    }
    let m = e.modifiers;
    Some(match e.code {
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Enter => Key::Enter,
        KeyCode::Esc => Key::Esc,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::BackTab => Key::BackTab,
        KeyCode::Tab if m.contains(KeyModifiers::SHIFT) => Key::BackTab,
        KeyCode::Tab => Key::Tab,
        KeyCode::Char(c) if m.contains(KeyModifiers::CONTROL) => Key::Ctrl(c),
        KeyCode::Char(_) if m.contains(KeyModifiers::ALT) => return None,
        KeyCode::Char(' ') => Key::Space,
        KeyCode::Char(c) => Key::Char(c),
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
