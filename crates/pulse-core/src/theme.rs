//! Colour tokens, one palette per theme. Both front ends map these to their own colour types so
//! the two never disagree about what "accent_cpu" means.

use crate::fold::ThemeChoice;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub u8);

const fn rgb(hex: u32) -> Rgba {
    Rgba((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255)
}

impl Rgba {
    /// WCAG 2.x relative luminance of the sRGB colour (alpha ignored: tokens are opaque).
    pub fn luminance(self) -> f64 {
        let lin = |c: u8| {
            let c = c as f64 / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(self.0) + 0.7152 * lin(self.1) + 0.0722 * lin(self.2)
    }

    pub fn contrast(self, other: Rgba) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Token {
    Bg,
    Card,
    CardHover,
    Text,
    TextDim,
    AccentCpu,
    AccentMem,
    AccentDisk,
    AccentNet,
    AccentTemp,
    AccentBatt,
    AccentGpu,
    Warn,
    Crit,
    Danger,
    Focus,
}

impl Token {
    pub const ALL: [Token; 16] = [
        Token::Bg,
        Token::Card,
        Token::CardHover,
        Token::Text,
        Token::TextDim,
        Token::AccentCpu,
        Token::AccentMem,
        Token::AccentDisk,
        Token::AccentNet,
        Token::AccentTemp,
        Token::AccentBatt,
        Token::AccentGpu,
        Token::Warn,
        Token::Crit,
        Token::Danger,
        Token::Focus,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub bg: Rgba,
    pub card: Rgba,
    pub card_hover: Rgba,
    pub text: Rgba,
    pub text_dim: Rgba,
    pub accent_cpu: Rgba,
    pub accent_mem: Rgba,
    pub accent_disk: Rgba,
    pub accent_net: Rgba,
    pub accent_temp: Rgba,
    pub accent_batt: Rgba,
    pub accent_gpu: Rgba,
    pub warn: Rgba,
    pub crit: Rgba,
    pub danger: Rgba,
    pub focus: Rgba,
}

impl Palette {
    pub fn get(&self, t: Token) -> Rgba {
        match t {
            Token::Bg => self.bg,
            Token::Card => self.card,
            Token::CardHover => self.card_hover,
            Token::Text => self.text,
            Token::TextDim => self.text_dim,
            Token::AccentCpu => self.accent_cpu,
            Token::AccentMem => self.accent_mem,
            Token::AccentDisk => self.accent_disk,
            Token::AccentNet => self.accent_net,
            Token::AccentTemp => self.accent_temp,
            Token::AccentBatt => self.accent_batt,
            Token::AccentGpu => self.accent_gpu,
            Token::Warn => self.warn,
            Token::Crit => self.crit,
            Token::Danger => self.danger,
            Token::Focus => self.focus,
        }
    }
}

pub const DARK: Palette = Palette {
    bg: rgb(0x14171c),
    card: rgb(0x1c2027),
    card_hover: rgb(0x232932),
    text: rgb(0xe6e9ee),
    text_dim: rgb(0x9aa3b0),
    accent_cpu: rgb(0x6aa6ff),
    accent_mem: rgb(0xb78cf0),
    accent_disk: rgb(0xf0b45a),
    accent_net: rgb(0x5ccfa4),
    accent_temp: rgb(0xf08a6a),
    accent_batt: rgb(0x8bd35f),
    accent_gpu: rgb(0xe58fc4),
    warn: rgb(0xe8c25a),
    crit: rgb(0xff5f5f),
    danger: rgb(0xff6b6b),
    focus: rgb(0x7fb4ff),
};

pub const LIGHT: Palette = Palette {
    bg: rgb(0xf4f5f7),
    card: rgb(0xffffff),
    card_hover: rgb(0xeef0f3),
    text: rgb(0x1b1f26),
    text_dim: rgb(0x566070),
    accent_cpu: rgb(0x1f5fcc),
    accent_mem: rgb(0x7b3fc4),
    accent_disk: rgb(0x9a5800),
    accent_net: rgb(0x0b7a5a),
    accent_temp: rgb(0xb8431f),
    accent_batt: rgb(0x3b7d12),
    accent_gpu: rgb(0xa8327f),
    warn: rgb(0x8c6400),
    crit: rgb(0xb3202a),
    danger: rgb(0xc0262d),
    focus: rgb(0x1f5fcc),
};

pub fn palette(theme: ThemeChoice) -> &'static Palette {
    match theme {
        ThemeChoice::Dark => &DARK,
        ThemeChoice::Light => &LIGHT,
    }
}

#[cfg(test)]
mod tests;
