//! The `--debug` stderr format (BE-022, CT-004 "diagnostics to stderr only"), shared by both front
//! ends so one `grep '^pulse: debug '` finds every line:
//!
//! ```text
//! pulse: debug <event> key=value key=value ...
//! ```
//!
//! One line per event, no multi-line values: a value with a space, a quote or an empty value is
//! written as a quoted string, so a line always splits on spaces. Events and their keys are listed
//! in the README.

use std::fmt::Display;

const PREFIX: &str = "pulse: debug ";

/// Formats one debug line (no trailing newline).
pub fn line(event: &str, fields: &[(&str, &dyn Display)]) -> String {
    let mut s = format!("{PREFIX}{event}");
    for (k, v) in fields {
        s.push(' ');
        s.push_str(k);
        s.push('=');
        let v = v.to_string();
        if v.is_empty() || v.contains(|c: char| c.is_whitespace() || c == '"' || c == '\\') {
            s.push_str(&format!("{v:?}"));
        } else {
            s.push_str(&v);
        }
    }
    s
}

/// A float with a fixed number of decimals, so a line does not carry `16.666666`.
pub fn fixed(v: f64, decimals: usize) -> String {
    format!("{v:.decimals$}")
}

/// Prints one debug line to stderr.
pub fn emit(event: &str, fields: &[(&str, &dyn Display)]) {
    eprintln!("{}", line(event, fields));
}

/// Reads a line written by [`line`]; `None` for any other stderr text. Used by the tests, and
/// by anything that wants to consume the diagnostics.
pub fn parse(text: &str) -> Option<(String, Vec<(String, String)>)> {
    let rest = text.strip_prefix(PREFIX)?;
    let (event, mut rest) = rest.split_once(' ').unwrap_or((rest, ""));
    let mut fields = Vec::new();
    while !rest.is_empty() {
        let (key, after) = rest.split_once('=')?;
        let (value, next) = if let Some(quoted) = after.strip_prefix('"') {
            let end = quoted.char_indices().find_map(|(i, c)| {
                let escaped = quoted[..i].chars().rev().take_while(|&b| b == '\\').count() % 2 == 1;
                (c == '"' && !escaped).then_some(i)
            })?;
            (unescape(&quoted[..end]), quoted[end + 1..].trim_start())
        } else {
            let (v, n) = after.split_once(' ').unwrap_or((after, ""));
            (v.to_string(), n)
        };
        fields.push((key.to_string(), value));
        rest = next;
    }
    Some((event.to_string(), fields))
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

#[cfg(test)]
mod tests;
