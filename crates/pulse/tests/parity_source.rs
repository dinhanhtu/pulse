//! QA-012 / TC-027 / SC-009 (source half): neither front end defines its own formatter or colour,
//! and both build their cards, chart geometry and palette from the shared scene.
#![cfg(all(feature = "gui", feature = "tui"))]

use std::fs;
use std::path::{Path, PathBuf};

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        if p.is_dir() {
            if name != "tests" {
                sources(&p, out);
            }
        } else if name.ends_with(".rs") && !name.starts_with("tests") {
            out.push(p);
        }
    }
}

fn front_end_sources() -> Vec<(PathBuf, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for krate in ["pulse-gui", "pulse-tui"] {
        sources(&root.join(krate).join("src"), &mut files);
    }
    files
        .into_iter()
        .map(|p| {
            let code = fs::read_to_string(&p).unwrap();
            (p, code)
        })
        .collect()
}

#[test]
fn neither_front_end_defines_its_own_formatter_or_colour() {
    let formatters = ["percent", "bytes", "rate", "cpu_share", "temp"];
    for (path, code) in front_end_sources() {
        for line in code.lines().map(|l| l.split("//").next().unwrap_or("")) {
            for f in formatters {
                assert!(
                    !line.contains(&format!("fn {f}(")),
                    "{path:?} defines its own `{f}`: {line}"
                );
            }
            let bytes = line.as_bytes();
            for lit in ["Rgb(", "from_rgb(", "Rgba(", "from_rgba8("] {
                for (i, _) in line.match_indices(lit) {
                    let next = bytes.get(i + lit.len()).copied().unwrap_or(b' ');
                    assert!(
                        !next.is_ascii_digit(),
                        "{path:?} writes a colour literal: {line}"
                    );
                }
            }
            let hex = line.match_indices('#').any(|(i, _)| {
                line.get(i + 1..i + 7)
                    .is_some_and(|h| h.chars().all(|c| c.is_ascii_hexdigit()))
            });
            assert!(!hex, "{path:?} writes a hex colour: {line}");
        }
    }
}

#[test]
fn both_front_ends_take_cards_geometry_and_palette_from_the_scene() {
    let files = front_end_sources();
    for krate in ["pulse-gui", "pulse-tui"] {
        let all: String = files
            .iter()
            .filter(|(p, _)| p.to_string_lossy().contains(krate))
            .map(|(_, c)| c.as_str())
            .collect();
        for needle in [
            "pulse_scene::cards::cards",
            "chart_geometry_into",
            "palette(",
            "fold::FoldState",
        ] {
            assert!(all.contains(needle), "{krate} no longer uses `{needle}`");
        }
    }
}
