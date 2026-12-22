//! `ui.toml`: the only file pulse writes (DATA-003). Atomic replace, corrupt file tolerated.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::fold::{CardId, FoldState, ProcMode, SortKey, ThemeChoice};
use crate::procs::UnitPath;

const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    version: u32,
    theme: ThemeChoice,
    expanded: Vec<CardId>,
    folded_units: Vec<String>,
    proc_mode: ProcMode,
    sort: SortKey,
    sort_desc: bool,
    units_seeded: bool,
}

impl Default for Stored {
    fn default() -> Self {
        Self::from(&FoldState::default())
    }
}

impl From<&FoldState> for Stored {
    fn from(s: &FoldState) -> Self {
        Self {
            version: VERSION,
            theme: s.theme,
            expanded: s.expanded_cards.iter().copied().collect(),
            folded_units: s.folded_units.iter().map(|u| u.to_string()).collect(),
            proc_mode: s.proc_mode,
            sort: s.sort,
            sort_desc: s.sort_desc,
            units_seeded: s.units_seeded,
        }
    }
}

/// What counts as the user changing something: the seeding marker rides along with the next
/// change but never causes a write on its own.
fn user_view(fold: &FoldState) -> Stored {
    Stored {
        units_seeded: false,
        ..Stored::from(fold)
    }
}

/// `$XDG_STATE_HOME/pulse/ui.toml`, else `$HOME/.local/state/pulse/ui.toml`.
pub fn default_path(xdg_state_home: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    let base = match xdg_state_home.filter(|s| !s.is_empty()) {
        Some(x) => PathBuf::from(x),
        None => Path::new(home.filter(|s| !s.is_empty())?).join(".local/state"),
    };
    Some(base.join("pulse/ui.toml"))
}

pub struct Loaded {
    pub fold: FoldState,
    /// Set when the file existed but could not be used; shown once, the file is left alone.
    pub notice: Option<String>,
}

/// `path == None` is `--no-state`: nothing is read and nothing is written.
#[derive(Debug, Clone)]
pub struct StateStore {
    path: Option<PathBuf>,
    /// The settings as last read or written; `sync` writes only when they differ.
    last: Option<Stored>,
}

impl StateStore {
    pub fn new(path: Option<PathBuf>) -> Self {
        Self { path, last: None }
    }

    /// Marks `fold` as what is already on screen, so a flag override at start is not saved by
    /// itself and a corrupt file stays until the user changes something (DATA-003).
    pub fn baseline(&mut self, fold: &FoldState) {
        self.last = Some(user_view(fold));
    }

    /// Saves when a setting changed since the baseline or the last save; true when it wrote.
    pub fn sync(&mut self, fold: &FoldState) -> io::Result<bool> {
        if self.path.is_none() {
            return Ok(false);
        }
        let now = user_view(fold);
        if self.last.as_ref() == Some(&now) {
            return Ok(false);
        }
        self.save(fold)?;
        self.last = Some(now);
        Ok(true)
    }

    pub fn load(&self) -> Loaded {
        let defaults = |notice| Loaded {
            fold: FoldState::default(),
            notice,
        };
        let Some(path) = &self.path else {
            return defaults(None);
        };
        let text = match fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return defaults(None),
            Err(e) => return defaults(Some(format!("ui.toml unreadable ({e}); using defaults"))),
        };
        match toml::from_str::<Stored>(&text) {
            Ok(s) if s.version == VERSION => Loaded {
                fold: FoldState {
                    theme: s.theme,
                    expanded_cards: s.expanded.into_iter().collect(),
                    folded_units: s.folded_units.iter().map(|u| UnitPath::parse(u)).collect(),
                    proc_mode: s.proc_mode,
                    sort: s.sort,
                    sort_desc: s.sort_desc,
                    units_seeded: s.units_seeded,
                    ..FoldState::default()
                },
                notice: None,
            },
            Ok(s) => defaults(Some(format!(
                "ui.toml has version {}, expected {VERSION}; ignored",
                s.version
            ))),
            Err(e) => defaults(Some(format!(
                "ui.toml is invalid ({}); using defaults",
                e.message()
            ))),
        }
    }

    /// Temp file in the same directory, then rename, so a reader never sees half a file.
    pub fn save(&self, fold: &FoldState) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let dir = path.parent().unwrap_or(Path::new("."));
        fs::create_dir_all(dir)?;
        let text = toml::to_string(&Stored::from(fold)).map_err(io::Error::other)?;
        let tmp = dir.join(format!(".ui.toml.{}.tmp", std::process::id()));
        let mut f = fs::File::create(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        fs::rename(&tmp, path).inspect_err(|_| {
            let _ = fs::remove_file(&tmp);
        })
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_seed;
