//! Fixed-capacity ring with explicit gap entries (DATA-001, DATA-002).

use std::collections::VecDeque;
use std::time::Instant;

#[derive(Debug, Clone, PartialEq)]
pub struct Entry<T> {
    pub seq: u64,
    pub at: Instant,
    /// `None` is a gap: charts break the line there.
    pub value: Option<T>,
}

/// Oldest-first ring that overwrites the oldest entry once `cap` is reached.
#[derive(Debug, Clone)]
pub struct Series<T> {
    cap: usize,
    buf: VecDeque<Entry<T>>,
    present: usize,
}

impl<T> Series<T> {
    pub const fn empty() -> Self {
        Self {
            cap: 0,
            buf: VecDeque::new(),
            present: 0,
        }
    }

    pub fn new(cap: usize) -> Self {
        Self {
            cap,
            buf: VecDeque::with_capacity(cap),
            present: 0,
        }
    }

    pub fn push(&mut self, seq: u64, at: Instant, value: Option<T>) {
        if self.cap == 0 {
            return;
        }
        if self.buf.len() == self.cap
            && let Some(old) = self.buf.pop_front()
            && old.value.is_some()
        {
            self.present -= 1;
        }
        self.present += usize::from(value.is_some());
        self.buf.push_back(Entry { seq, at, value });
    }

    pub fn len(&self) -> usize {
        self.buf.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    pub fn cap(&self) -> usize {
        self.cap
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &Entry<T>> + ExactSizeIterator {
        self.buf.iter()
    }

    pub fn get(&self, i: usize) -> Option<&Entry<T>> {
        self.buf.get(i)
    }

    pub fn last(&self) -> Option<&Entry<T>> {
        self.buf.back()
    }

    #[cfg(test)]
    pub(super) fn allocated(&self) -> usize {
        self.buf.capacity()
    }

    /// True while at least one entry in the window holds a value.
    pub fn has_value(&self) -> bool {
        self.present > 0
    }
}
