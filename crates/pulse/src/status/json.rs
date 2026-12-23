//! Deterministic JSON encoder for `pulse status --json` (`schema_version = 1`).

use pulse_core::diag::Diagnosis;
use pulse_core::snapshot::Snapshot;
use pulse_core::sysinfo::SystemInfo;
use pulse_scene::why::why_model;

use super::json_writer::Writer;

pub fn format(snap: &Snapshot, info: &SystemInfo) -> String {
    let mut w = Writer::default();
    w.obj(|w| {
        w.u64("schema_version", 1);
        w.u64("seq", snap.seq);
        w.f64("dt_secs", snap.dt.as_secs_f64());
        w.obj_field("system", |w| write_system(w, info));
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
            w.opt_f32("health_pct", b.health_pct);
            w.opt_u64("cycles", b.cycles.map(u64::from));
        });
        w.opt_obj_field("gpu", snap.gpu.as_ref(), |w, g| {
            w.f32("util_pct", g.util_pct);
            w.opt_u64("vram_used_bytes", g.vram_used);
            w.opt_u64("vram_total_bytes", g.vram_total);
            w.opt_u64("cur_mhz", g.cur_mhz.map(u64::from));
            w.opt_u64("max_mhz", g.max_mhz.map(u64::from));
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

fn write_system(w: &mut Writer, info: &SystemInfo) {
    w.opt_str("cpu_model", info.cpu_model.as_deref());
    w.opt_str("manufacturer", info.manufacturer.as_deref());
    w.opt_str("product_name", info.product_name.as_deref());
    w.opt_str("kernel", info.kernel.as_deref());
    w.opt_str("os_name", info.os_name.as_deref());
    w.arr_field("disks", |w| {
        for d in &info.disks {
            w.elem_obj(|w| {
                w.str("dev", &d.dev);
                w.opt_str("model", d.model.as_deref());
                w.str("kind", d.kind);
            });
        }
    });
    w.arr_field("wireless", |w| {
        for wl in &info.wireless {
            w.elem_obj(|w| {
                w.str("iface", &wl.iface);
                w.opt_f32("link_quality", wl.link_quality);
                w.opt_f32("signal_dbm", wl.signal_dbm);
            });
        }
    });
    w.arr_field("links", |w| {
        for l in &info.links {
            w.elem_obj(|w| {
                w.str("iface", &l.iface);
                w.opt_str("mac", l.mac.as_deref());
                w.bool("up", l.up);
                w.bool("vpn", l.vpn);
            });
        }
    });
}
