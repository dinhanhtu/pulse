//! Sample-counted state that keeps the card from flickering (FR-020). No clock: one call is one
//! diagnostic sample.

use super::finding::Severity;
use super::rules::Culprit;

pub const RAISE_AFTER: u8 = 2;
pub const CLEAR_AFTER: u8 = 4;
pub const SEVERITY_UP_AFTER: u8 = 2;
pub const SEVERITY_DOWN_AFTER: u8 = 4;
pub const CULPRIT_AFTER: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Active {
    pub severity: Severity,
    pub raised_at: u32,
}

#[derive(Debug, Default)]
pub struct Track {
    active: Option<Active>,
    over: u8,
    over_min: Option<Severity>,
    clear: u8,
    change: u8,
    change_to: Option<Severity>,
}

impl Track {
    pub fn is_active(&self) -> bool {
        self.active.is_some()
    }

    /// `raw` is the level of this sample, `below_clear` whether it is under 70 % of the entry
    /// threshold. A sample between the two changes nothing except to break a streak.
    pub fn step(
        &mut self,
        raw: Option<Severity>,
        below_clear: bool,
        sample: u32,
    ) -> Option<Active> {
        match self.active {
            None => self.step_inactive(raw, sample),
            Some(_) => self.step_active(raw, below_clear),
        }
        self.active
    }

    fn step_inactive(&mut self, raw: Option<Severity>, sample: u32) {
        let Some(level) = raw else {
            self.over = 0;
            self.over_min = None;
            return;
        };
        self.over += 1;
        // The weakest level of the streak, so one spike cannot raise a finding at its peak.
        self.over_min = Some(self.over_min.map_or(level, |m| m.min(level)));
        if self.over >= RAISE_AFTER {
            self.active = Some(Active {
                severity: self.over_min.unwrap_or(level),
                raised_at: sample,
            });
            self.over = 0;
            self.over_min = None;
            self.clear = 0;
        }
    }

    fn step_active(&mut self, raw: Option<Severity>, below_clear: bool) {
        self.clear = if raw.is_none() && below_clear {
            self.clear + 1
        } else {
            0
        };
        if self.clear >= CLEAR_AFTER {
            *self = Self::default();
            return;
        }
        let Some(active) = self.active.as_mut() else {
            return;
        };
        match raw {
            Some(level) if level != active.severity => {
                self.change = if self.change_to == Some(level) {
                    self.change + 1
                } else {
                    1
                };
                self.change_to = Some(level);
                let need = if level > active.severity {
                    SEVERITY_UP_AFTER
                } else {
                    SEVERITY_DOWN_AFTER
                };
                if self.change >= need {
                    active.severity = level;
                    self.change = 0;
                    self.change_to = None;
                }
            }
            _ => {
                self.change = 0;
                self.change_to = None;
            }
        }
    }
}

/// The responsible unit changes only after `CULPRIT_AFTER` samples agree on the new one, and a
/// process name rides along with the unit it was seen under.
#[derive(Debug, Default)]
pub struct Adopt {
    current: Option<Culprit>,
    candidate: Option<Option<Culprit>>,
    agree: u8,
}

impl Adopt {
    pub fn current(&self) -> Option<&Culprit> {
        self.current.as_ref()
    }

    pub fn step(&mut self, seen: Option<Culprit>) {
        let same = |a: &Option<Culprit>, b: &Option<Culprit>| {
            a.as_ref().map(|c| &c.0) == b.as_ref().map(|c| &c.0)
        };
        if same(&self.current, &seen) {
            self.candidate = None;
            self.agree = 0;
        } else {
            self.agree = if self.candidate.as_ref().is_some_and(|c| same(c, &seen)) {
                self.agree + 1
            } else {
                1
            };
            self.candidate = Some(seen.clone());
            if self.agree >= CULPRIT_AFTER {
                self.current = seen;
                self.candidate = None;
                self.agree = 0;
            }
        }
    }

    /// The first adoption at raise time is not a change, so it needs no agreement.
    pub fn seed(&mut self, seen: Option<Culprit>) {
        *self = Self {
            current: seen,
            ..Self::default()
        };
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests;
