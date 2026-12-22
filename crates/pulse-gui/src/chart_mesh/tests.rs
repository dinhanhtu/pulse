use eframe::egui::{Color32, Pos2};
use pulse_scene::geometry::ChartGeometry;

use super::*;

/// `cuts` are the indices where the history has a gap.
fn geo(points: &[[f32; 2]], cuts: &[usize]) -> ChartGeometry {
    let mut edges = vec![0];
    edges.extend_from_slice(cuts);
    edges.push(points.len());
    ChartGeometry {
        outline: points.to_vec(),
        baseline_y: 100.0,
        segments: edges.windows(2).map(|w| w[0]..w[1]).collect(),
        scale_max: 1.0,
    }
}

fn ramp(n: usize) -> Vec<[f32; 2]> {
    (0..n)
        .map(|i| [i as f32 * 10.0, 40.0 + (i % 3) as f32 * 10.0])
        .collect()
}

const ACCENT: Color32 = Color32::from_rgb(0x6a, 0xa6, 0xff);

fn mesh_of(g: &ChartGeometry, ppp: f32) -> Mesh {
    let mut m = Mesh::default();
    build_into(&mut m, g, Pos2::new(5.0, 7.0), ppp, ACCENT);
    m
}

// TC-001 / UI-002: nothing to draw before the first samples arrive.
#[test]
fn empty_or_single_point_segments_draw_nothing() {
    assert!(mesh_of(&ChartGeometry::default(), 1.0).is_empty());
    assert!(mesh_of(&geo(&[[3.0, 4.0]], &[]), 1.0).is_empty());
}

#[test]
fn indices_are_valid_triangles_and_nothing_is_nan() {
    let m = mesh_of(&geo(&ramp(20), &[]), 1.0);
    assert_eq!(m.indices.len() % 3, 0);
    assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
    assert!(
        m.vertices
            .iter()
            .all(|v| v.pos.x.is_finite() && v.pos.y.is_finite())
    );
    assert_eq!(m.vertices.len(), 20 * 6);
    assert_eq!(m.indices.len(), 19 * 8 * 3);
}

// UI-002: a soft fill (gradient to transparent at the baseline) under a feathered edge.
#[test]
fn fill_fades_out_and_edge_is_feathered() {
    let m = mesh_of(&geo(&ramp(4), &[]), 1.0);
    let col = |k: usize| m.vertices[k].color.a();
    assert!(
        col(0) > 0 && col(0) < 160,
        "fill starts translucent: {}",
        col(0)
    );
    assert_eq!(col(1), 0, "fill is fully transparent at the baseline");
    assert_eq!(
        (col(2), col(3), col(4), col(5)),
        (0, 255, 255, 0),
        "feather, core, core, feather"
    );
    let (a, b) = (m.vertices[2].pos.y, m.vertices[5].pos.y);
    assert!(
        b - a >= 4.0,
        "the soft edge spans several pixels: {}",
        b - a
    );
}

#[test]
fn vertices_stay_inside_the_chart_plus_feather() {
    let g = geo(&ramp(30), &[]);
    let m = mesh_of(&g, 1.0);
    for v in &m.vertices {
        assert!(
            v.pos.x >= 5.0 - 0.01 && v.pos.x <= 5.0 + 290.0 + 0.01,
            "{:?}",
            v.pos
        );
        assert!(
            v.pos.y >= 7.0 + 30.0 - FEATHER - 0.01 && v.pos.y <= 7.0 + 100.0 + 0.01,
            "{:?}",
            v.pos
        );
    }
}

#[test]
fn coordinates_are_divided_by_pixels_per_point() {
    let g = geo(&ramp(5), &[]);
    let (one, two) = (mesh_of(&g, 1.0), mesh_of(&g, 2.0));
    assert_eq!(one.vertices.len(), two.vertices.len());
    // Vertex 0 is the first outline point: (0, 40) px relative to the origin (5, 7).
    assert_eq!(one.vertices[0].pos, Pos2::new(5.0, 47.0));
    assert_eq!(two.vertices[0].pos, Pos2::new(5.0, 27.0));
}

// A hole in the history must not be bridged by a triangle (CT-002 segments).
#[test]
fn gaps_split_the_mesh() {
    let m = mesh_of(&geo(&ramp(8), &[3]), 1.0);
    assert_eq!(m.vertices.len(), 8 * 6);
    for t in m.indices.chunks(3) {
        let side = |i: u32| i as usize >= 3 * 6;
        assert!(
            t.iter().all(|&i| side(i) == side(t[0])),
            "triangle crosses the gap: {t:?}"
        );
    }
}

#[test]
fn rebuilding_replaces_the_previous_mesh() {
    let g = geo(&ramp(10), &[]);
    let mut m = mesh_of(&g, 1.0);
    build_into(&mut m, &g, Pos2::ZERO, 1.0, ACCENT);
    assert_eq!(m.vertices.len(), 60);
    build_into(&mut m, &ChartGeometry::default(), Pos2::ZERO, 1.0, ACCENT);
    assert!(m.is_empty());
}
