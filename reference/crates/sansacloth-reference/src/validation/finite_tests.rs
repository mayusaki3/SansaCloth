//! Reference Viewer Phase 1 finite-value inspection contract tests.
//!
//! Staged before the validation module is implemented. Register with
//! `#[cfg(test)] mod finite_tests;` in validation/mod.rs.
//! Synthetic, structurally valid Debug results isolate the inspector from the
//! existing Solver and its assertions. No Solver call or snapshot write occurs.

use glam::DVec3;
use sansacloth_core::SurfaceReference;

use crate::{ReferenceSurfaceSolverDebug, SupportKind, SurfaceResponseResult};

use super::{ControlPointIdentity, NonFiniteStage, check_strip_finite};

const STRIP_ID: u64 = 17;
const CP_IDS: [u64; 3] = [701, 902, 113];
const NONFINITE: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

/// Generates a three-point, ordered CP mapping with stable identifiers that
/// deliberately differ from array indices and are not sorted by identifier.
fn points() -> Vec<ControlPointIdentity> {
    CP_IDS.iter().enumerate().map(|(index, &stable_id)| ControlPointIdentity {
        stable_id,
        strip_id: STRIP_ID,
        strip_order: index as u64,
        input_index: index,
    }).collect()
}

/// Constructs all acquired stage arrays with distinguishable finite values.
/// These values are synthetic inspector inputs, not physical Solver expectations.
fn finite_debug() -> ReferenceSurfaceSolverDebug {
    let positions = |height: f64| {
        vec![
            DVec3::new(-0.0, height, 0.1),
            DVec3::new(0.2, height, -0.3),
            DVec3::new(0.4, height, 0.5),
        ]
    };
    let support = vec![SupportKind::Anchor, SupportKind::Unsupported, SupportKind::Anchor];
    ReferenceSurfaceSolverDebug {
        initial_positions_m: positions(0.1),
        support: support.clone(),
        bridge_positions_m: positions(0.2),
        gravity_positions_m: positions(0.3),
        conformity_positions_m: positions(0.4),
        collision_positions_m: positions(0.5),
        final_result: SurfaceResponseResult {
            positions_m: positions(0.6),
            surface_references: [0.0, 0.5, 1.0].into_iter()
                .map(|u| SurfaceReference::new(31, u, 0.5).unwrap()).collect(),
            surface_positions_m: positions(0.0),
            surface_normals: vec![DVec3::Y; 3],
            separation_m: vec![-0.1, -0.0, 0.1],
            support,
        },
    }
}

/// Lists each numeric vector array once. Stage and field are independent
/// expected diagnostic labels, not computed by the production inspector.
const VECTOR_FIELDS: [(NonFiniteStage, [&str; 3]); 8] = [
    (NonFiniteStage::Initial, ["initial_positions_m.x", "initial_positions_m.y", "initial_positions_m.z"]),
    (NonFiniteStage::Bridge, ["bridge_positions_m.x", "bridge_positions_m.y", "bridge_positions_m.z"]),
    (NonFiniteStage::Gravity, ["gravity_positions_m.x", "gravity_positions_m.y", "gravity_positions_m.z"]),
    (NonFiniteStage::Conformity, ["conformity_positions_m.x", "conformity_positions_m.y", "conformity_positions_m.z"]),
    (NonFiniteStage::Collision, ["collision_positions_m.x", "collision_positions_m.y", "collision_positions_m.z"]),
    (NonFiniteStage::Final, ["positions_m.x", "positions_m.y", "positions_m.z"]),
    (NonFiniteStage::Final, ["surface_positions_m.x", "surface_positions_m.y", "surface_positions_m.z"]),
    (NonFiniteStage::Final, ["surface_normals.x", "surface_normals.y", "surface_normals.z"]),
];

/// Returns the specified test injection array; the index is local to this test.
fn vector_field_mut(debug: &mut ReferenceSurfaceSolverDebug, field: usize) -> &mut Vec<DVec3> {
    match field {
        0 => &mut debug.initial_positions_m,
        1 => &mut debug.bridge_positions_m,
        2 => &mut debug.gravity_positions_m,
        3 => &mut debug.conformity_positions_m,
        4 => &mut debug.collision_positions_m,
        5 => &mut debug.final_result.positions_m,
        6 => &mut debug.final_result.surface_positions_m,
        7 => &mut debug.final_result.surface_normals,
        _ => unreachable!("test field index"),
    }
}

/// Invokes a test case for every independently injected scalar component.
/// The callback receives the corrupted Debug, expected stage, CP array index,
/// and exact field label. Direct UV assignment deliberately bypasses the
/// SurfaceReference constructor, without modifying the core type.
fn for_each_nonfinite(
    original: &ReferenceSurfaceSolverDebug,
    mut visit: impl FnMut(ReferenceSurfaceSolverDebug, NonFiniteStage, usize, &'static str),
) {
    for (field, (stage, labels)) in VECTOR_FIELDS.into_iter().enumerate() {
        for (component, label) in labels.into_iter().enumerate() {
            for index in 0..CP_IDS.len() {
                for value in NONFINITE {
                    let mut debug = original.clone();
                    let vectors = vector_field_mut(&mut debug, field);
                    let mut xyz = vectors[index].to_array();
                    xyz[component] = value;
                    vectors[index] = DVec3::from_array(xyz);
                    visit(debug, stage, index, label);
                }
            }
        }
    }
    for (field, label) in ["separation_m", "surface_references.u", "surface_references.v"].into_iter().enumerate() {
        for index in 0..CP_IDS.len() {
            for value in NONFINITE {
                let mut debug = original.clone();
                match field {
                    0 => debug.final_result.separation_m[index] = value,
                    1 => debug.final_result.surface_references[index].u = value,
                    2 => debug.final_result.surface_references[index].v = value,
                    _ => unreachable!("test scalar index"),
                }
                visit(debug, NonFiniteStage::Final, index, label);
            }
        }
    }
}

/// Bit-exact snapshot of all acquired values, including array boundaries,
/// domain identifiers, and both Support arrays. Do not use f64 PartialEq
/// here because NaN != NaN and signed zero must remain distinguishable.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct DebugBits {
    vectors: [Vec<[u64; 3]>; 8],
    references: Vec<[u64; 3]>,
    separation: Vec<u64>,
    support: Vec<SupportKind>,
    final_support: Vec<SupportKind>,
}

/// Captures a complete Debug snapshot without floating-point arithmetic.
pub(super) fn bits(debug: &ReferenceSurfaceSolverDebug) -> DebugBits {
    let vectors = [
        &debug.initial_positions_m,
        &debug.bridge_positions_m,
        &debug.gravity_positions_m,
        &debug.conformity_positions_m,
        &debug.collision_positions_m,
        &debug.final_result.positions_m,
        &debug.final_result.surface_positions_m,
        &debug.final_result.surface_normals,
    ].map(|values| values.iter().map(|v| v.to_array().map(f64::to_bits)).collect());
    DebugBits {
        vectors,
        references: debug.final_result.surface_references.iter()
            .map(|r| [r.domain_id, r.u.to_bits(), r.v.to_bits()]).collect(),
        separation: debug.final_result.separation_m.iter().map(|v| v.to_bits()).collect(),
        support: debug.support.clone(),
        final_support: debug.final_result.support.clone(),
    }
}

/// RV-P1-UT-017: Accept every finite field without changing acquired data.
/// The inspector is a finite-value gate, not a physical plausibility check.
#[test]
fn rv_p1_ut_017_finite_debug_is_accepted() {
    let points = points();
    let ordinary = finite_debug();
    let mut boundary = ordinary.clone();
    boundary.gravity_positions_m[1] = DVec3::new(f64::MAX, -f64::MAX, f64::from_bits(1));
    boundary.final_result.separation_m[2] = -f64::MIN_POSITIVE;
    for debug in [ordinary, boundary] {
        let before = bits(&debug);
        check_strip_finite(STRIP_ID, &points, &debug).expect("all values finite");
        assert_eq!(bits(&debug), before);
    }
}

/// RV-P1-UT-018: Locate NaN and either infinity at every acquired numeric
/// field, vector component, and CP. Support has no separate position array.
#[test]
fn rv_p1_ut_018_nonfinite_debug_locates_stage_strip_cp_and_field() {
    let points = points();
    let original = finite_debug();
    let mut count = 0;
    for_each_nonfinite(&original, |debug, stage, index, field| {
        let diagnostic = check_strip_finite(STRIP_ID, &points, &debug)
            .expect_err("non-finite result must be rejected");
        assert_eq!(diagnostic.stage, stage, "{field}, CP index {index}");
        assert_eq!(diagnostic.strip_id, STRIP_ID);
        assert_eq!(diagnostic.stable_id, CP_IDS[index]);
        assert_eq!(diagnostic.field, field, "CP index {index}");
        count += 1;
    });
    assert_eq!(count, 243);
}

/// RV-P1-UT-019: Preserve acquired diagnostics bit-for-bit, including NaN,
/// infinities, signed zeros, identifiers, support values, and array lengths.
/// A multi-error case with custom NaN payloads must not be repaired or truncated.
#[test]
fn rv_p1_ut_019_nonfinite_debug_preserves_original_bits() {
    let points = points();
    let original = finite_debug();
    let mut count = 0;
    for_each_nonfinite(&original, |debug, _stage, _index, _field| {
        let before = bits(&debug);
        assert!(check_strip_finite(STRIP_ID, &points, &debug).is_err());
        assert_eq!(bits(&debug), before);
        count += 1;
    });
    assert_eq!(count, 243);

    let mut multiple = original;
    multiple.initial_positions_m[0].x = f64::from_bits(0x7ff8_0000_0000_0042);
    multiple.final_result.surface_references[2].v = f64::from_bits(0xfff8_0000_0000_0017);
    multiple.final_result.separation_m[1] = f64::NEG_INFINITY;
    let before = bits(&multiple);
    let diagnostic = check_strip_finite(STRIP_ID, &points, &multiple)
        .expect_err("multiple non-finite fields");
    // There is no mandated ordering for multiple faults. At least one actual
    // fault must be accurately identified; the entire original must survive.
    assert_eq!(diagnostic.strip_id, STRIP_ID);
    assert!(
        (diagnostic.stage == NonFiniteStage::Initial
            && diagnostic.stable_id == CP_IDS[0]
            && diagnostic.field == "initial_positions_m.x")
        || (diagnostic.stage == NonFiniteStage::Final
            && diagnostic.stable_id == CP_IDS[2]
            && diagnostic.field == "surface_references.v")
        || (diagnostic.stage == NonFiniteStage::Final
            && diagnostic.stable_id == CP_IDS[1]
            && diagnostic.field == "separation_m"),
        "diagnostic does not identify an injected fault: {diagnostic:?}"
    );
    assert_eq!(bits(&multiple), before);
    assert_eq!(points.iter().map(|p| p.stable_id).collect::<Vec<_>>(), CP_IDS);
}
