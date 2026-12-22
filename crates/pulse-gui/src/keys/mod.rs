//! egui key events -> the shared key map of `pulse-scene` (CT-002), so the window and the
//! terminal read the same keys.

use eframe::egui::{Event, Key as EKey, Modifiers};
use pulse_scene::keys::Key;

pub fn translate(e: &Event) -> Option<Key> {
    match e {
        Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } => named(*key, *modifiers),
        // Space also arrives as text; the key event already covered it.
        Event::Text(t) => {
            let mut chars = t.chars();
            let c = chars
                .next()
                .filter(|c| !c.is_whitespace() && !c.is_control())?;
            chars.next().is_none().then_some(Key::Char(c))
        }
        _ => None,
    }
}

fn named(key: EKey, m: Modifiers) -> Option<Key> {
    Some(match key {
        EKey::ArrowUp => Key::Up,
        EKey::ArrowDown => Key::Down,
        EKey::ArrowLeft => Key::Left,
        EKey::ArrowRight => Key::Right,
        EKey::Enter => Key::Enter,
        EKey::Space => Key::Space,
        EKey::Tab if m.shift => Key::BackTab,
        EKey::Tab => Key::Tab,
        EKey::Escape => Key::Esc,
        EKey::Backspace => Key::Backspace,
        EKey::C if m.ctrl => Key::Ctrl('c'),
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
