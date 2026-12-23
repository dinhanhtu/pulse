//! Minimal zero-dependency JSON writer used by `pulse status --json`.

use std::fmt::Write as _;

#[derive(Default)]
pub(super) struct Writer {
    pub(super) buf: String,
    need_comma: Vec<bool>,
}

impl Writer {
    fn comma(&mut self) {
        if let Some(c) = self.need_comma.last_mut() {
            if *c {
                self.buf.push(',');
            }
            *c = true;
        }
    }

    fn key(&mut self, k: &str) {
        self.comma();
        push_str(&mut self.buf, k);
        self.buf.push(':');
    }

    pub(super) fn obj(&mut self, f: impl FnOnce(&mut Self)) {
        self.buf.push('{');
        self.need_comma.push(false);
        f(self);
        self.need_comma.pop();
        self.buf.push('}');
    }

    pub(super) fn obj_field(&mut self, k: &str, f: impl FnOnce(&mut Self)) {
        self.key(k);
        self.obj(f);
    }

    pub(super) fn opt_obj_field<T>(&mut self, k: &str, v: Option<T>, f: impl FnOnce(&mut Self, T)) {
        self.key(k);
        match v {
            Some(v) => self.obj(|w| f(w, v)),
            None => self.buf.push_str("null"),
        }
    }

    pub(super) fn arr_field(&mut self, k: &str, f: impl FnOnce(&mut Self)) {
        self.key(k);
        self.buf.push('[');
        self.need_comma.push(false);
        f(self);
        self.need_comma.pop();
        self.buf.push(']');
    }

    pub(super) fn elem_obj(&mut self, f: impl FnOnce(&mut Self)) {
        self.comma();
        self.obj(f);
    }

    pub(super) fn elem_str(&mut self, s: &str) {
        self.comma();
        push_str(&mut self.buf, s);
    }

    pub(super) fn str(&mut self, k: &str, v: &str) {
        self.key(k);
        push_str(&mut self.buf, v);
    }

    pub(super) fn opt_str(&mut self, k: &str, v: Option<&str>) {
        self.key(k);
        match v {
            Some(s) => push_str(&mut self.buf, s),
            None => self.buf.push_str("null"),
        }
    }

    pub(super) fn bool(&mut self, k: &str, v: bool) {
        self.key(k);
        self.buf.push_str(if v { "true" } else { "false" });
    }

    pub(super) fn u64(&mut self, k: &str, v: u64) {
        self.key(k);
        let _ = write!(self.buf, "{v}");
    }

    pub(super) fn opt_u64(&mut self, k: &str, v: Option<u64>) {
        self.key(k);
        match v {
            Some(n) => {
                let _ = write!(self.buf, "{n}");
            }
            None => self.buf.push_str("null"),
        }
    }

    pub(super) fn f32(&mut self, k: &str, v: f32) {
        self.key(k);
        if v.is_finite() {
            let _ = write!(self.buf, "{v:.2}");
        } else {
            self.buf.push_str("null");
        }
    }

    pub(super) fn opt_f32(&mut self, k: &str, v: Option<f32>) {
        match v {
            Some(n) => self.f32(k, n),
            None => {
                self.key(k);
                self.buf.push_str("null");
            }
        }
    }

    pub(super) fn f64(&mut self, k: &str, v: f64) {
        self.key(k);
        if v.is_finite() {
            let _ = write!(self.buf, "{v:.2}");
        } else {
            self.buf.push_str("null");
        }
    }
}

fn push_str(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}
