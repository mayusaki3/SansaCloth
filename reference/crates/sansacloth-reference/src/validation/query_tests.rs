//! Reference Viewer Phase 1 Surface Query contract tests.
//!
//! Staged before the validation module is implemented. Register with
//! `#[cfg(test)] mod query_tests;` in validation/mod.rs.
//! Test geometry is local, not a product Fixture. The mesh oracle is the
//! existing Basic exporter; the analytic oracle is AnalyticFixtureSurfaceQuery.
//! No solver execution or snapshot writing is performed.

use std::panic::catch_unwind;

use glam::DVec3;
use sansacloth_core::SurfaceReference;
use sansacloth_fixture::{
    AnalyticFixture,
    exchange::{ExchangeBodySurface, ExchangeBodyVertex},
};

use crate::{AnalyticFixtureSurfaceQuery, GravitySupportLayout, SurfaceQuery, SurfaceQueryResult};

use super::{
    ConformityCase, GravityCase, Gsr007lCaseDescriptor, GsrFixtureKind,
    ResolvedExchangeSurfaceQuery, generate_gsr_007l_input, prepare_analytic_query,
};

/// Comparison tolerance for known f64 test geometry, not a Query acceptance threshold.
const EPS: f64 = 1.0e-12;

/// Constructs one test vertex. Stored normals deliberately differ from geometric normals.
fn vertex(position_m: [f64; 3], uv: [f64; 2]) -> ExchangeBodyVertex {
    ExchangeBodyVertex {
        position_m,
        normal: [0.0, -1.0, 0.0],
        uv,
    }
}

/// Constructs a reference in the test surface's domain.
fn reference(u: f64, v: f64) -> SurfaceReference {
    SurfaceReference::new(1, u, v).expect("valid test reference")
}

/// A nondegenerate triangle with an affine mapping known independently of Query.
fn affine_surface() -> ExchangeBodySurface {
    ExchangeBodySurface {
        domain_id: 1,
        vertices: vec![
            vertex([1.0, 2.0, 3.0], [0.0, 0.0]),
            vertex([3.0, 2.0, 3.0], [1.0, 0.0]),
            vertex([1.0, 6.0, 3.0], [0.0, 1.0]),
        ],
        triangles: vec![[0, 1, 2]],
    }
}

/// Verifies a finite vector against its known expected value.
fn assert_vec(actual: DVec3, expected: DVec3) {
    assert!(actual.is_finite(), "nonfinite Query output: {actual:?}");
    assert!(
        (actual - expected).abs().max_element() <= EPS,
        "actual {actual:?}, expected {expected:?}"
    );
}

/// Verifies all three SurfaceQuery result fields.
fn assert_query(actual: SurfaceQueryResult, expected: SurfaceQueryResult) {
    assert_vec(actual.surface_position_m, expected.surface_position_m);
    assert_vec(actual.surface_normal, expected.surface_normal);
    assert!(actual.separation_m.is_finite());
    assert!(
        (actual.separation_m - expected.separation_m).abs() <= EPS,
        "actual separation {}, expected {}",
        actual.separation_m,
        expected.separation_m
    );
}

/// RV-P1-UT-011: UV interpolation and winding-dependent geometric normal.
#[test]
fn rv_p1_ut_011_mesh_query_vertices_edges_and_interior() {
    // All vertices, edge midpoints, and an interior point.
    let samples = [
        (0.0, 0.0), (1.0, 0.0), (0.0, 1.0),
        (0.5, 0.0), (0.0, 0.5), (0.5, 0.5),
        (0.25, 0.25),
    ];
    let mut mesh = affine_surface();
    let current = DVec3::new(0.0, 0.0, 5.0);
    for (winding, normal, separation) in [
        ([0, 1, 2], DVec3::Z, 2.0),
        ([0, 2, 1], DVec3::NEG_Z, -2.0),
    ] {
        mesh.triangles[0] = winding;
        let query = ResolvedExchangeSurfaceQuery::new(&mesh);
        for (u, v) in samples {
            // Explicit affine mapping; no barycentric implementation in the oracle.
            let position = DVec3::new(1.0 + 2.0 * u, 2.0 + 4.0 * v, 3.0);
            assert_query(
                query.query(current, reference(u, v)),
                SurfaceQueryResult {
                    surface_position_m: position,
                    surface_normal: normal,
                    separation_m: separation,
                },
            );
        }
    }
}

/// RV-P1-UT-012: First qualifying triangle on a folded shared edge or vertex.
#[test]
fn rv_p1_ut_012_mesh_query_preserves_triangle_search_order() {
    let mut mesh = ExchangeBodySurface {
        domain_id: 1,
        vertices: vec![
            vertex([0.0, 0.0, 0.0], [0.25, 0.5]),
            vertex([1.0, 0.0, 0.0], [0.75, 0.5]),
            vertex([0.0, 1.0, 0.0], [0.25, 1.0]),
            vertex([0.0, 0.0, -1.0], [0.25, 0.0]),
        ],
        triangles: vec![[0, 1, 2], [1, 0, 3]],
    };
    let current = DVec3::new(0.0, 2.0, 3.0);
    for (first, second, normal, separation) in [
        ([0, 1, 2], [1, 0, 3], DVec3::Z, 3.0),
        ([1, 0, 3], [0, 1, 2], DVec3::NEG_Y, -2.0),
    ] {
        mesh.triangles = vec![first, second];
        let query = ResolvedExchangeSurfaceQuery::new(&mesh);
        for (u, x) in [(0.25, 0.0), (0.50, 0.5), (0.75, 1.0)] {
            assert_query(
                query.query(current, reference(u, 0.5)),
                SurfaceQueryResult {
                    surface_position_m: DVec3::new(x, 0.0, 0.0),
                    surface_normal: normal,
                    separation_m: separation,
                },
            );
        }
    }
}

/// First triangle uses the supplied UV geometry, while the second is an
/// unambiguous fallback. The distinct world Z planes identify the chosen triangle.
fn mesh_with_fallback(first_uv: [[f64; 2]; 3], reversed: bool) -> ExchangeBodySurface {
    ExchangeBodySurface {
        domain_id: 1,
        vertices: vec![
            vertex([0.0, 0.0, 0.0], first_uv[0]),
            vertex([1.0, 0.0, 0.0], first_uv[1]),
            vertex([0.0, 1.0, 0.0], first_uv[2]),
            vertex([0.0, 0.0, 2.0], [0.0, 0.0]),
            vertex([1.0, 0.0, 2.0], [1.0, 0.0]),
            vertex([0.0, 1.0, 2.0], [0.0, 1.0]),
        ],
        triangles: vec![if reversed { [0, 2, 1] } else { [0, 1, 2] }, [3, 4, 5]],
    }
}

/// Verifies which plane was selected and that its normal is finite and geometric.
fn assert_selected_plane(mesh: &ExchangeBodySurface, uv: [f64; 2], first: bool) {
    let query = ResolvedExchangeSurfaceQuery::new(mesh);
    let result = query.query(DVec3::new(0.0, 0.0, 4.0), reference(uv[0], uv[1]));
    let (z, normal) = if first {
        let normal = if mesh.triangles[0] == [0, 2, 1] { DVec3::NEG_Z } else { DVec3::Z };
        (0.0, normal)
    } else {
        (2.0, DVec3::Z)
    };
    assert!(result.surface_position_m.is_finite());
    assert!((result.surface_position_m.z - z).abs() <= EPS);
    assert_vec(result.surface_normal, normal);
    assert!((result.separation_m - (4.0 - z) * normal.z).abs() <= EPS);
}

/// RV-P1-UT-013: Preserve denominator and barycentric acceptance boundaries.
#[test]
fn rv_p1_ut_013_mesh_query_preserves_uv_thresholds() {
    // With a=(0,0), b=(d,0), c=(0,1), |denominator| is exactly d.
    // Reverse the winding to exercise both determinant signs.
    for (d, accept) in [
        (0.0, false),
        (5.0e-16, false),
        (1.0e-15, false),
        (2.0e-15, true),
    ] {
        for reversed in [false, true] {
            let mesh = mesh_with_fallback([[0.0, 0.0], [d, 0.0], [0.0, 1.0]], reversed);
            assert_selected_plane(&mesh, [0.0, 0.0], accept);
        }
    }

    // Each selected weight is -2*d: inside, exactly -1e-12, outside.
    // Independent constructions isolate w1, w2 and w0 respectively.
    for (d, accept) in [
        (2.5e-13, true),
        (5.0e-13, true),
        (1.0e-12, false),
    ] {
        // w1 < 0; w2=0.
        let w1 = mesh_with_fallback(
            [[d, 0.0], [d + 0.5, 0.0], [d, 0.5]], false,
        );
        assert_selected_plane(&w1, [0.0, 0.0], accept);

        // w2 < 0; w1=0.
        let w2 = mesh_with_fallback(
            [[0.0, d], [0.5, d], [0.0, d + 0.5]], false,
        );
        assert_selected_plane(&w2, [0.0, 0.0], accept);

        // w0 < 0; w1=1. Choose this geometry so 1-w1-w2=-w2 exactly.
        let w0 = mesh_with_fallback(
            [[0.0, 0.0], [0.5, 0.0], [0.0, 0.5]], false,
        );
        assert_selected_plane(&w0, [0.5, d], accept);
    }
}

/// RV-P1-UT-014: Separation follows the current cloth position, including sign.
#[test]
fn rv_p1_ut_014_mesh_query_signed_separation() {
    let mesh = affine_surface();
    let query = ResolvedExchangeSurfaceQuery::new(&mesh);
    let logical_reference = reference(0.25, 0.25);
    let surface = DVec3::new(1.5, 3.0, 3.0);
    for separation in [0.5, 0.0, -0.25] {
        let current = surface + DVec3::new(0.25, -0.5, separation);
        assert_query(
            query.query(current, logical_reference),
            SurfaceQueryResult {
                surface_position_m: surface,
                surface_normal: DVec3::Z,
                separation_m: separation,
            },
        );
    }
}

/// RV-P1-UT-015: Prepared GSR Query uses the analytic fixture, not display mesh.
#[test]
fn rv_p1_ut_015_gsr_query_preserves_analytic_behavior() {
    for (kind, fixture) in [
        (GsrFixtureKind::Convex, AnalyticFixture::convex()),
        (GsrFixtureKind::ConcaveShallow, AnalyticFixture::concave_shallow()),
        (GsrFixtureKind::ConcaveDeep, AnalyticFixture::concave_deep()),
    ] {
        let case = Gsr007lCaseDescriptor {
            fixture: kind,
            support_layout: GravitySupportLayout::BothEdges,
            gravity: GravityCase::Off,
            conformity: ConformityCase::C0,
        };
        let input = generate_gsr_007l_input(&case).expect("GSR input");
        let oracle = AnalyticFixtureSurfaceQuery { fixture };
        let prepared = prepare_analytic_query(&input.body);

        // Independently perturb the display mesh in a copy. Do not change the
        // analytic fixture, logical surface reference or original case input.
        let mut changed_body = input.body.clone();
        assert!(!changed_body.display_mesh.vertices.is_empty());
        for vertex in &mut changed_body.display_mesh.vertices {
            vertex.position_m[2] += 10.0;
        }
        let changed_query = prepare_analytic_query(&changed_body);

        for u in [0.0, 0.20, 0.25, 0.375, 0.5, 0.625, 0.75, 0.80, 1.0] {
            for v in [0.0, 0.5, 1.0] {
                let logical_reference = reference(u, v);
                let surface = oracle.query(DVec3::ZERO, logical_reference);
                for offset in [-0.02, 0.0, 0.03] {
                    let current = surface.surface_position_m + surface.surface_normal * offset;
                    let expected = oracle.query(current, logical_reference);
                    assert_query(prepared.query(current, logical_reference), expected);
                    assert_query(changed_query.query(current, logical_reference), expected);
                }
            }
        }
    }
}

/// RV-P1-UT-016: Preserve direct Query failure for wrong domain or uncovered UV.
#[test]
fn rv_p1_ut_016_mesh_query_rejects_unresolvable_reference() {
    let mesh = affine_surface();
    let query = ResolvedExchangeSurfaceQuery::new(&mesh);

    // A covered UV with the wrong domain and an in-range UV outside the triangle.
    for logical_reference in [
        SurfaceReference::new(2, 0.25, 0.25).unwrap(),
        reference(0.9, 0.9),
    ] {
        let result = catch_unwind(|| query.query(DVec3::ZERO, logical_reference));
        assert!(result.is_err(), "invalid reference was resolved: {logical_reference:?}");
    }
}
