//! Phase 1 Stage display and immutable source unit-test contracts.
//! Register in display/mod.rs with `#[cfg(test)] mod stage_tests;`.
//! Fixtures use generated input and deliberately distinguishable synthetic
//! Debug arrays; no Solver execution, GL, window, or snapshot modification.

use std::sync::Arc;
use glam::{DVec2, DVec3, Vec2, Vec3};
use sansacloth_core::SurfaceReference;
use sansacloth_fixture::exchange::BasicExchangeScenario;
use sansacloth_reference::{
    GravitySupportLayout, ReferenceSurfaceSolverDebug, SupportKind, SurfaceResponseResult,
    validation::{
        BasicCaseDescriptor, CaseDescriptor, ConformityCase, ExecutionFailure,
        ExecutionFailureKind, GravityCase, Gsr007lCaseDescriptor, GsrFixtureKind,
        NonFiniteDiagnostic, NonFiniteStage, StripResult, ValidationCaseResult, generate_input,
    },
};
use crate::execution::{CancelReason, NoticeEffect, ReceivedNotice, WorkerFailure, WorkerNotification};
use super::{
    DisplayAdmission, Stage, accept_display_notice, stage_view, derive_geometry,
    inspect_point, project_positions_f64, positions_for_gpu, positions_for_screen,
};

const STAGES: [Stage; 7] = [
    Stage::Initial, Stage::Support, Stage::Bridge, Stage::GravityResponse,
    Stage::ConformityResponse, Stage::CollisionResponse, Stage::Final,
];

/// Existing multi-Strip and single-Strip descriptors, with explicit gravity.
fn case(basic: bool, gravity: GravityCase) -> CaseDescriptor {
    if basic {
        CaseDescriptor::Basic(BasicCaseDescriptor {
            scenario: BasicExchangeScenario::Sr003ConvexSide,
            gravity, conformity: ConformityCase::C05,
        })
    } else {
        CaseDescriptor::Gsr007l(Gsr007lCaseDescriptor {
            fixture: GsrFixtureKind::ConcaveShallow,
            support_layout: GravitySupportLayout::BothEdges,
            gravity, conformity: ConformityCase::C1,
        })
    }
}

/// Creates a display-only result fixture using real input metadata and
/// independently distinguishable finite Stage arrays. Support and Final
/// support intentionally differ; this is a field-mapping oracle, not a
/// physical solver solution. Coordinates are metres, gravity is m/s².
pub(super) fn fixture(basic: bool, gravity: GravityCase) -> ValidationCaseResult {
    let input = generate_input(&case(basic, gravity)).expect("valid fixture input");
    let mut input = input.as_ref().clone();
    for strip in &mut input.strips {
        let n = strip.points.len();
        for i in 0..n {
            // Deliberate sub-f32 spacing, non-monotone Y and distinct Strip offsets.
            strip.solver_input.positions_m[i] = DVec3::new(
                1.0 + strip.strip_id as f64 * 2.0 + i as f64 * 1e-9,
                if i % 2 == 0 { 0.125 } else { -0.25 },
                i as f64 * 0.02,
            );
            strip.solver_input.is_anchor[i] = i % 3 == 0;
            strip.solver_input.is_contact[i] = i % 3 == 1;
        }
        // Distinguish an input reference from the corresponding Final reference.
        strip.solver_input.surface_references[0] =
            SurfaceReference::new(input.body.display_mesh.domain_id, 0.125, 0.25).unwrap();
        // Preserve a signed zero that must not be normalized by display conversion.
        strip.solver_input.positions_m[0].z = -0.0;
    }
    let input = Arc::new(input);
    let strips = input.strips.iter().map(|strip| {
        let initial = strip.solver_input.positions_m.clone();
        let n = initial.len();
        let positions = |offset: f64| initial.iter()
            .map(|p| *p + DVec3::new(0.0, offset, 0.0)).collect::<Vec<_>>();
        let support: Vec<_> = (0..n).map(|i| if i % 2 == 0 {
            SupportKind::Anchor
        } else { SupportKind::Unsupported }).collect();
        let final_support = support.iter().map(|s| match s {
            SupportKind::Anchor => SupportKind::Unsupported,
            SupportKind::Unsupported => SupportKind::Anchor,
        }).collect();
        let references = (0..n).map(|_| SurfaceReference::new(
            input.body.display_mesh.domain_id, 0.75, 0.5).unwrap()).collect();
        StripResult {
            strip_id: strip.strip_id,
            points: strip.points.clone(),
            debug: ReferenceSurfaceSolverDebug {
                initial_positions_m: initial.clone(),
                support,
                bridge_positions_m: positions(0.1),
                gravity_positions_m: positions(0.2),
                conformity_positions_m: positions(0.3),
                collision_positions_m: positions(0.4),
                final_result: SurfaceResponseResult {
                    positions_m: positions(0.5),
                    surface_references: references,
                    surface_positions_m: positions(0.6),
                    surface_normals: vec![DVec3::Y; n],
                    separation_m: (0..n).map(|i| if i == 0 { 0.0 } else { i as f64 * 0.001 }).collect(),
                    support: final_support,
                },
            },
        }
    }).collect();
    ValidationCaseResult { input, strips }
}

/// Independent mapping oracle: only Support and Initial share positions.
fn expected_positions(stage: Stage, debug: &ReferenceSurfaceSolverDebug) -> &[DVec3] {
    match stage {
        Stage::Initial | Stage::Support => &debug.initial_positions_m,
        Stage::Bridge => &debug.bridge_positions_m,
        Stage::GravityResponse => &debug.gravity_positions_m,
        Stage::ConformityResponse => &debug.conformity_positions_m,
        Stage::CollisionResponse => &debug.collision_positions_m,
        Stage::Final => &debug.final_result.positions_m,
    }
}

/// RV-P1-UT-032: All seven stages borrow the exact source position arrays;
/// CP identity, Strip ordering and cardinality are unchanged.
#[test]
fn rv_p1_ut_032_stage_positions_and_identity() {
    for basic in [true, false] {
        let result = fixture(basic, GravityCase::On);
        for stage in STAGES {
            let view = stage_view(&result, stage);
            assert_eq!(view.case, result.input.case);
            assert_eq!(view.stage, stage);
            assert_eq!(view.strips.len(), if basic { 7 } else { 1 });
            for (actual, original) in view.strips.iter().zip(&result.strips) {
                assert_eq!(actual.strip_id, original.strip_id);
                assert_eq!(actual.points, original.points.as_slice());
                assert_eq!(actual.positions_m.len(), if basic { 21 } else { 9 });
                let expected = expected_positions(stage, &original.debug);
                assert_eq!(actual.positions_m, expected);
                assert!(std::ptr::eq(actual.positions_m, expected), "borrow original Stage");
            }
        }
    }
}

/// RV-P1-UT-033: Source-specific attributes stay separate. Input facts
/// remain accessible, whereas Support and Final carry only acquired results.
#[test]
fn rv_p1_ut_033_stage_attributes_use_correct_sources() {
    for basic in [true, false] {
        let result = fixture(basic, GravityCase::On);
        for stage in STAGES {
            let view = stage_view(&result, stage);
            for ((shown, original), input) in view.strips.iter().zip(&result.strips)
                .zip(&result.input.strips) {
                let debug = &original.debug;
                assert!(std::ptr::eq(shown.input, &input.solver_input));
                let support = match stage {
                    Stage::Support => Some(debug.support.as_slice()),
                    Stage::Final => Some(debug.final_result.support.as_slice()),
                    _ => None,
                };
                assert_eq!(shown.support, support);
                let final_data = (stage == Stage::Final).then_some(&debug.final_result);
                assert_eq!(shown.surface_references, final_data.map(|d| d.surface_references.as_slice()));
                assert_eq!(shown.surface_positions_m, final_data.map(|d| d.surface_positions_m.as_slice()));
                assert_eq!(shown.surface_normals, final_data.map(|d| d.surface_normals.as_slice()));
                assert_eq!(shown.separation_m, final_data.map(|d| d.separation_m.as_slice()));
                if let Some(expected) = support {
                    assert!(std::ptr::eq(shown.support.unwrap(), expected));
                }
            }
        }
    }
}

/// RV-P1-UT-034: A known zero separation is not missing, and input Contact
/// or SurfaceReference is not a Solver-derived contact or reference.
#[test]
fn rv_p1_ut_034_missing_data_is_not_zero_or_final() {
    for basic in [true, false] {
        let result = fixture(basic, GravityCase::On);
        let strip = &result.strips[0];
        let input = &result.input.strips[0].solver_input;
        for stage in STAGES {
            let view = stage_view(&result, stage);
            for i in [0, 1] {
                let cp = inspect_point(&view, strip.points[i].stable_id).expect("actual CP");
                assert_eq!(cp.input_contact, input.is_contact[i]);
                assert_eq!(cp.input_reference, input.surface_references[i]);
                if stage == Stage::Final {
                    assert_eq!(cp.separation_m, Some(strip.debug.final_result.separation_m[i]));
                    assert_eq!(cp.surface_reference, Some(strip.debug.final_result.surface_references[i]));
                    assert_ne!(cp.surface_reference, Some(cp.input_reference));
                    assert_eq!(cp.surface_normal, Some(DVec3::Y));
                    assert_eq!(cp.surface_position_m, Some(strip.debug.final_result.surface_positions_m[i]));
                } else {
                    assert_eq!(cp.separation_m, None);
                    assert_eq!(cp.surface_normal, None);
                    assert_eq!(cp.surface_position_m, None);
                    assert_eq!(cp.surface_reference, None);
                }
            }
        }
        let view = stage_view(&result, Stage::Final);
        assert_eq!(inspect_point(&view, strip.points[0].stable_id).unwrap().separation_m, Some(0.0));
        assert!(inspect_point(&view, u64::MAX).is_none());
    }
}

/// RV-P1-UT-035: Body mesh and Cloth points/segments remain separate.
/// Expected edges are generated independently from each source Strip,
/// never from the flattened CP sequence or geometric proximity.
#[test]
fn rv_p1_ut_035_geometry_preserves_actual_points_and_topology() {
    for basic in [true, false] {
        let result = fixture(basic, GravityCase::On);
        let mesh = &result.input.body.display_mesh;
        for stage in STAGES {
            let view = stage_view(&result, stage);
            let geometry = derive_geometry(&view);
            assert_eq!(geometry.body.positions_m, mesh.vertices.iter()
                .map(|v| DVec3::from_array(v.position_m)).collect::<Vec<_>>());
            assert_eq!(geometry.body.triangles, mesh.triangles);
            let mut expected_segments = Vec::new();
            let mut offset = 0;
            for strip in &result.strips {
                let positions = expected_positions(stage, &strip.debug);
                for (i, (identity, position)) in strip.points.iter().zip(positions).enumerate() {
                    let point = &geometry.cloth.points[offset + i];
                    assert_eq!(&point.identity, identity);
                    assert_eq!(point.position_m, *position);
                }
                for i in 1..positions.len() {
                    expected_segments.push([offset + i - 1, offset + i]);
                }
                offset += positions.len();
            }
            assert_eq!(geometry.cloth.points.len(), offset);
            assert_eq!(geometry.cloth.segments, expected_segments);
            // The Cloth geometry contract is line-only, with no invented faces.
        }
    }
}

/// RV-P1-UT-036: The inspector/overlay values use the selected CP and Stage.
/// Preserve metres and the input gravity vector, not a normalized direction
/// or fallback gravity when the fixture has gravity disabled.
#[test]
fn rv_p1_ut_036_inspector_and_overlay_values() {
    for basic in [true, false] {
        for gravity in [GravityCase::Off, GravityCase::On] {
            let result = fixture(basic, gravity);
            for stage in STAGES {
                let view = stage_view(&result, stage);
                for (strip, input) in result.strips.iter().zip(&result.input.strips) {
                    let source = &input.solver_input;
                    let expected_gravity = (gravity == GravityCase::On).then_some(source.gravity_m_per_s2);
                    if gravity == GravityCase::Off { assert_eq!(source.gravity_m_per_s2, DVec3::ZERO); }
                    for (i, identity) in strip.points.iter().enumerate() {
                        let cp = inspect_point(&view, identity.stable_id).expect("selected CP");
                        assert_eq!(&cp.identity, identity);
                        assert_eq!(cp.position_m, expected_positions(stage, &strip.debug)[i]);
                        assert_eq!(cp.input_anchor, source.is_anchor[i]);
                        assert_eq!(cp.gravity_m_per_s2, expected_gravity);
                        assert_eq!(cp.support, match stage {
                            Stage::Support => Some(strip.debug.support[i]),
                            Stage::Final => Some(strip.debug.final_result.support[i]),
                            _ => None,
                        });
                        assert_eq!(cp.surface_normal, (stage == Stage::Final)
                            .then_some(strip.debug.final_result.surface_normals[i]));
                        assert_eq!(cp.separation_m, (stage == Stage::Final)
                            .then_some(strip.debug.final_result.separation_m[i]));
                    }
                }
            }
        }
    }
}

/// RV-P1-UT-037: Project in f64 before screen conversion, and separately
/// convert to f32 at the GPU boundary. Repeated generation must not change
/// any input, Body, original Debug, CP correspondence or signed zero.
#[test]
fn rv_p1_ut_037_derivation_does_not_round_source() {
    for basic in [true, false] {
        let result = fixture(basic, GravityCase::On);
        let original_input = result.input.as_ref().clone();
        let original_debug: Vec<_> = result.strips.iter().map(|s| s.debug.clone()).collect();
        let original_ids: Vec<_> = result.strips.iter().map(|s| (s.strip_id, s.points.clone())).collect();
        let origin = DVec3::new(1.0, 0.0, 0.0);
        for stages in [STAGES, [Stage::Final, Stage::CollisionResponse, Stage::ConformityResponse,
            Stage::GravityResponse, Stage::Bridge, Stage::Support, Stage::Initial]] {
            for stage in stages {
                let view = stage_view(&result, stage);
                let geometry = derive_geometry(&view);
                let positions: Vec<DVec3> = geometry.cloth.points.iter().map(|p| p.position_m).collect();
                let gpu: Vec<Vec3> = positions_for_gpu(&positions);
                let plane: Vec<DVec2> = project_positions_f64(&positions, origin, DVec3::X, DVec3::Y);
                let screen: Vec<Vec2> = positions_for_screen(&plane);
                assert_eq!(gpu.len(), positions.len());
                assert_eq!(plane.len(), positions.len());
                assert_eq!(screen.len(), positions.len());
                for i in 0..positions.len() {
                    let p = positions[i];
                    let expected = DVec2::new(p.x - origin.x, p.y - origin.y);
                    assert_eq!(gpu[i], p.as_vec3());
                    assert_eq!(plane[i], expected);
                    assert_eq!(screen[i], expected.as_vec2());
                }
                assert_eq!(gpu[0].x, gpu[1].x, "sub-f32 test spacing");
                assert_ne!(plane[0].x, plane[1].x, "projection must retain f64 difference");
                assert_ne!(screen[0].x, screen[1].x, "convert after origin subtraction");
            }
        }
        assert_eq!(result.input.as_ref(), &original_input);
        for (i, strip) in result.strips.iter().enumerate() {
            assert_eq!(&strip.debug, &original_debug[i]);
            assert_eq!(strip.strip_id, original_ids[i].0);
            assert_eq!(&strip.points, &original_ids[i].1);
            assert_eq!(strip.debug.initial_positions_m[0].z.to_bits(), (-0.0_f64).to_bits());
            assert_eq!(result.input.strips[i].solver_input.positions_m[0].z.to_bits(), (-0.0_f64).to_bits());
        }
    }
}

/// RV-P1-UT-038: Only an adopted Completed notification may provide normal
/// display data. Cancelled, obsolete Completed, and typed abnormal payloads
/// must not produce geometry. Compare the diagnostic NaN by its exact bits.
#[test]
fn rv_p1_ut_038_only_adopted_completion_enters_normal_display() {
    for basic in [true, false] {
        let normal = fixture(basic, GravityCase::On);
        let case = normal.input.case;
        let admitted = accept_display_notice(ReceivedNotice {
            notification: WorkerNotification::Completed { request_id: 1, result: normal },
            effect: NoticeEffect::AdoptCompleted { request_id: 1, case },
        });
        let DisplayAdmission::Ready(result) = admitted else { panic!("adopted result"); };
        assert_eq!(result.input.case, case);
        assert!(!derive_geometry(&stage_view(&result, Stage::Final)).cloth.points.is_empty());

        assert!(matches!(accept_display_notice(ReceivedNotice {
            notification: WorkerNotification::Cancelled { request_id: 2 },
            effect: NoticeEffect::Cancelled { request_id: 2, reason: Some(CancelReason::Replacement) },
        }), DisplayAdmission::Cancelled));
        assert!(matches!(accept_display_notice(ReceivedNotice {
            notification: WorkerNotification::Completed { request_id: 3,
                result: fixture(basic, GravityCase::On) },
            effect: NoticeEffect::DiscardedCompleted { request_id: 3, case },
        }), DisplayAdmission::Ignored));

        for coordinate in [false, true] {
            for value in [f64::from_bits(0x7ff8_0000_0000_0042), f64::INFINITY, f64::NEG_INFINITY] {
                let mut result = fixture(basic, GravityCase::On);
                let mut bad = result.strips.remove(0);
                let expected_debug = bad.debug.clone();
                let expected_points = bad.points.clone();
                let id = bad.strip_id;
                let stable_id = bad.points[0].stable_id;
                let field = if coordinate {
                    bad.debug.final_result.positions_m[0].x = value;
                    "positions_m.x"
                } else {
                    bad.debug.final_result.separation_m[0] = value;
                    "separation_m"
                };
                let failure = ExecutionFailure {
                    kind: ExecutionFailureKind::NonFiniteResult, case, strip_id: Some(id),
                    input_error: None,
                    nonfinite: Some(NonFiniteDiagnostic { stage: NonFiniteStage::Final,
                        strip_id: id, stable_id, field: field.into() }),
                    abnormal_strip: Some(bad.into()),
                };
                let admitted = accept_display_notice(ReceivedNotice {
                    notification: WorkerNotification::Failed { request_id: 4,
                        failure: WorkerFailure::Case(failure) },
                    effect: NoticeEffect::Failed(4),
                });
                let DisplayAdmission::Failed(WorkerFailure::Case(actual)) = admitted else {
                    panic!("diagnostic only, never normal geometry");
                };
                assert_eq!(actual.kind, ExecutionFailureKind::NonFiniteResult);
                assert_eq!(actual.case, case);
                assert_eq!(actual.strip_id, Some(id));
                let diagnostic = actual.nonfinite.as_ref().expect("original diagnostic");
                assert_eq!(diagnostic.stage, NonFiniteStage::Final);
                assert_eq!(diagnostic.strip_id, id);
                assert_eq!(diagnostic.stable_id, stable_id);
                assert_eq!(diagnostic.field, field);
                let original = actual.abnormal_strip.as_ref().expect("original Strip");
                assert_eq!(original.strip_id, id);
                assert_eq!(original.points, expected_points);
                let mut comparison = original.debug.clone();
                if coordinate {
                    assert_eq!(original.debug.final_result.positions_m[0].x.to_bits(), value.to_bits());
                    comparison.final_result.positions_m[0].x = expected_debug.final_result.positions_m[0].x;
                } else {
                    assert_eq!(original.debug.final_result.separation_m[0].to_bits(), value.to_bits());
                    comparison.final_result.separation_m[0] = expected_debug.final_result.separation_m[0];
                }
                assert_eq!(comparison, expected_debug);
                assert!(actual.input_error.is_none());
            }
        }

        let panic = accept_display_notice(ReceivedNotice {
            notification: WorkerNotification::Failed { request_id: 5,
                failure: WorkerFailure::Panic { message: "test panic".into() } },
            effect: NoticeEffect::Failed(5),
        });
        assert!(matches!(panic, DisplayAdmission::Failed(WorkerFailure::Panic { message })
            if message == "test panic"));
    }
}
