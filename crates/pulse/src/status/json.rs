//! Minimal, zero-dependency deterministic JSON encoder for `pulse status --json`.

use std::fmt::Write as _;

use pulse_core::diag::Diagnosis;
use pulse_core::snapshot::Snapshot;
use pulse_scene::why::why_model;

pub fn format(snap: &Snapshot) -> String {
    let mut w = Writer::default();
    w.obj(|w| {
        w.u64("schema_version", 1);
        w.u64("seq", snap.seq);
        w.f64("dt_secs", snap.dt.as_secs_f64());
        w.obj_field("cpu", |w| {
            w.f32("total_pct", snap.cpu.total_pct);
            w.u64("cores", snap.cpu.per_core.len() as u64);
            w.bool("fresh", snap.cpu.fresh);
        });
        w.obj_field("memory", |w| {
            w.u64("total_bytes", snap.mem.total);
            w.u64("used_bytes", snap.mem.used);
            w.u64("available_bytes", snap.mem.available);
            w.u64("cached_bytes", snap.mem.cached);
            w.u64("buffers_bytes", snap.mem.buffers);
            w.u64("swap_total_bytes", snap.mem.swap_total);
            w.u64("swap_used_bytes", snap.mem.swap_used);
        });
        w.arr_field("disks", |w| {
            for d in &snap.disks {
                w.elem_obj(|w| {
                    w.str("dev", &d.dev);
                    w.f64("read_bps", d.read_bps);
                    w.f64("write_bps", d.write_bps);
                    w.opt_f32("busy_pct", d.busy_pct);
                    w.bool("fresh", d.fresh);
                });
            }
        });
        w.arr_field("filesystems", |w| {
            for fs in &snap.fs {
                w.elem_obj(|w| {
                    w.str("mount", &fs.mount);
                    w.u64("total_bytes", fs.total);
                    w.u64("used_bytes", fs.used);
                    w.u64("avail_bytes", fs.avail);
                });
            }
        });
        w.arr_field("networks", |w| {
            for n in &snap.nets {
                w.elem_obj(|w| {
                    w.str("iface", &n.iface);
                    w.f64("rx_bps", n.rx_bps);
                    w.f64("tx_bps", n.tx_bps);
                    w.bool("up", n.up);
                    w.bool("fresh", n.fresh);
                });
            }
        });
        w.arr_field("temperatures", |w| {
            for t in &snap.temps {
                w.elem_obj(|w| {
                    w.str("label", &t.label);
                    w.f32("celsius", t.celsius);
                });
            }
        });
        w.opt_obj_field("battery", snap.battery.as_ref(), |w, b| {
            w.f32("pct", b.pct);
            w.bool("charging", b.charging);
            w.opt_f32("watts", b.watts);
            w.opt_u64("eta_min", b.eta_min.map(u64::from));
        });
        w.opt_obj_field("gpu", snap.gpu.as_ref(), |w, g| {
            w.f32("util_pct", g.util_pct);
        });
        w.opt_obj_field("why_slow", snap.diag.as_deref(), write_diag);
    });
    w.buf
}

fn write_diag(w: &mut Writer, d: &Diagnosis) {
    let model = why_model(d);
    w.bool("ready", d.ready);
    w.u64("samples", u64::from(d.samples));
    w.str("headline", &model.headline);
    w.arr_field("findings", |w| {
        for r in &model.rows {
            w.elem_obj(|w| {
                w.str("severity", r.word);
                w.str("title", &r.title);
                w.str("sentence", r.sentence);
                w.opt_str("who", r.who.as_deref());
                w.arr_field("evidence", |w| {
                    for line in &r.evidence {
                        w.elem_str(line);
                    }
                });
            });
        }
    });
    w.opt_str("unavailable", model.unavailable_line.as_deref());
}

#[derive(Default)]
struct Writer {
    buf: String,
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

    fn obj(&mut self, f: impl FnOnce(&mut Self)) {
        self.buf.push('{');
        self.need_comma.push(false);
        f(self);
        self.need_comma.pop();
        self.buf.push('}');
    }

    fn obj_field(&mut self, k: &str, f: impl FnOnce(&mut Self)) {
        self.key(k);
        self.obj(f);
    }

    fn opt_obj_field<T>(&mut self, k: &str, v: Option<T>, f: impl FnOnce(&mut Self, T)) {
        self.key(k);
        match v {
            Some(v) => self.obj(|w| f(w, v)),
            None => self.buf.push_str("null"),
        }
    }

    fn arr_field(&mut self, k: &str, f: impl FnOnce(&mut Self)) {
        self.key(k);
        self.buf.push('[');
        self.need_comma.push(false);
        f(self);
        self.need_comma.pop();
        self.buf.push(']');
    }

    fn elem_obj(&mut self, f: impl FnOnce(&mut Self)) {
        self.comma();
        self.obj(f);
    }

    fn elem_str(&mut self, s: &str) {
        self.comma();
        push_str(&mut self.buf, s);
    }

    fn str(&mut self, k: &str, v: &str) {
        self.key(k);
        push_str(&mut self.buf, v);
    }

    fn opt_str(&mut self, k: &str, v: Option<&str>) {
        self.key(k);
        match v {
            Some(s) => push_str(&mut self.buf, s),
            None => self.buf.push_str("null"),
        }
    }

    fn bool(&mut self, k: &str, v: bool) {
        self.key(k);
        self.buf.push_str(if v { "true" } else { "false" });
    }

    fn u64(&mut self, k: &str, v: u64) {
        self.key(k);
        let _ = write!(self.buf, "{v}");
    }

    fn opt_u64(&mut self, k: &str, v: Option<u64>) {
        self.key(k);
        match v {
            Some(n) => {
                let _ = write!(self.buf, "{n}");
            }
            None => self.buf.push_str("null"),
        }
    }

    fn f32(&mut self, k: &str, v: f32) {
        self.key(k);
        if v.is_finite() {
            let _ = write!(self.buf, "{v:.2}");
        } else {
            self.buf.push_str("null");
        }
    }

    fn opt_f32(&mut self, k: &str, v: Option<f32>) {
        match v {
            Some(n) => self.f32(k, n),
            None => {
                self.key(k);
                self.buf.push_str("null");
            }
        }
    }

    fn f64(&mut self, k: &str, v: f64) {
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
