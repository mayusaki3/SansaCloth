//! Reference Viewer Phase 1 input generation and validation contract tests.
//!
//! Staged before the validation module is implemented. Register with
//! `#[cfg(test)] mod input_tests;` in validation/mod.rs.
//! The Basic oracle is the existing FixtureExchange generator; the GSR oracle
//! is the existing analytic query and GSR-007L Full Stage input construction.
//! No test in this module calls the solver or writes snapshot files.

use std::{collections::HashSet, f64::consts::FRAC_PI_2, sync::Arc};

use glam::{DQuat, DVec3};
use sansacloth_core::SurfaceReference;
use sansacloth_fixture::{
    AnalyticFixture,
    exchange::{
        BasicConformityCase, BasicExchangeScenario, BasicGravityCase, FixtureExchange,
        generate_basic_exchange,
    },
};

use crate::{AnalyticFixtureSurfaceQuery, FixtureTransform, GravitySupportLayout, SurfaceQuery};

use super::{
    BasicCaseDescriptor, BodyQueryKind, CaseDescriptor, ConformityCase, GravityCase,
    Gsr007lCaseDescriptor, GsrFixtureKind, InputErrorKind, ValidationCaseInput,
    generate_basic_input, generate_gsr_007l_input, generate_input, validate_input,
};

const BASIC_SCENARIOS: [BasicExchangeScenario; 5] = [
    BasicExchangeScenario::Sr001Flat,
    BasicExchangeScenario::Sr002ConvexUp,
    BasicExchangeScenario::Sr003ConvexSide,
    BasicExchangeScenario::Sr004ConcaveShallow,
    BasicExchangeScenario::Sr005ConcaveDeep,
];
const GSR_FIXTURES: [GsrFixtureKind; 3] = [
    GsrFixtureKind::Convex,
    GsrFixtureKind::ConcaveShallow,
    GsrFixtureKind::ConcaveDeep,
];
const SUPPORT_LAYOUTS: [GravitySupportLayout; 2] = [
    GravitySupportLayout::BothEdges,
    GravitySupportLayout::OneEdge,
];
const GRAVITY: [GravityCase; 2] = [GravityCase::Off, GravityCase::On];
const CONFORMITY: [ConformityCase; 3] = [
    ConformityCase::C0,
    ConformityCase::C05,
    ConformityCase::C1,
];
const GSR_U: [f64; 9] = [0.0, 0.20, 0.25, 0.375, 0.5, 0.625, 0.75, 0.80, 1.0];

/// Returns the 30 independent Basic test conditions and their legacy inputs.
fn basic_oracles() -> Vec<(BasicCaseDescriptor, FixtureExchange)> {
    let mut cases = Vec::new();
    for scenario in BASIC_SCENARIOS {
        for gravity in GRAVITY {
            for conformity in CONFORMITY {
                let legacy_gravity = match gravity {
                    GravityCase::Off => BasicGravityCase::Off,
                    GravityCase::On => BasicGravityCase::On,
                };
                let legacy_conformity = match conformity {
                    ConformityCase::C0 => BasicConformityCase::C0,
                    ConformityCase::C05 => BasicConformityCase::C05,
                    ConformityCase::C1 => BasicConformityCase::C1,
                };
                cases.push((
                    BasicCaseDescriptor { scenario, gravity, conformity },
                    generate_basic_exchange(scenario, legacy_gravity, legacy_conformity),
                ));
            }
        }
    }
    assert_eq!(cases.len(), 30);
    cases
}

/// Returns the 36 independent GSR test conditions without using the new catalog.
fn gsr_oracles() -> Vec<Gsr007lCaseDescriptor> {
    let mut cases = Vec::new();
    for fixture in GSR_FIXTURES {
        for support_layout in SUPPORT_LAYOUTS {
            for gravity in GRAVITY {
                for conformity in CONFORMITY {
                    cases.push(Gsr007lCaseDescriptor {
                        fixture, support_layout, gravity, conformity,
                    });
                }
            }
        }
    }
    assert_eq!(cases.len(), 36);
    cases
}

/// Returns the combined independent 66-case test matrix.
fn all_descriptors() -> Vec<CaseDescriptor> {
    basic_oracles()
        .into_iter()
        .map(|(case, _)| CaseDescriptor::Basic(case))
        .chain(gsr_oracles().into_iter().map(CaseDescriptor::Gsr007l))
        .collect()
}

/// Returns an existing analytic fixture corresponding to a GSR condition.
fn gsr_fixture(kind: GsrFixtureKind) -> AnalyticFixture {
    match kind {
        GsrFixtureKind::Convex => AnalyticFixture::convex(),
        GsrFixtureKind::ConcaveShallow => AnalyticFixture::concave_shallow(),
        GsrFixtureKind::ConcaveDeep => AnalyticFixture::concave_deep(),
    }
}

/// RV-P1-UT-004: Preserve all Basic CP identities and inputs in strip order.
#[test]
fn rv_p1_ut_004_basic_input_control_points() {
    for (case, expected) in basic_oracles() {
        let actual = generate_basic_input(&case).expect("Basic input");
        assert_eq!(actual.case, CaseDescriptor::Basic(case));
        assert_eq!(actual.strips.len(), 7);
        let mut stable_ids = HashSet::new();

        for (strip_index, strip) in actual.strips.iter().enumerate() {
            assert_eq!(strip.strip_id, strip_index as u64);
            let mut points: Vec<_> = expected.cloth.control_points.iter()
                .filter(|cp| cp.strip_id == strip.strip_id)
                .collect();
            points.sort_by_key(|cp| cp.strip_order);

            assert_eq!(points.len(), 21);
            assert_eq!(strip.points.len(), 21);
            let input = &strip.solver_input;
            assert_eq!(input.positions_m.len(), 21);
            assert_eq!(input.surface_references.len(), 21);
            assert_eq!(input.is_anchor.len(), 21);
            assert_eq!(input.is_contact.len(), 21);

            for (index, cp) in points.iter().enumerate() {
                let identity = &strip.points[index];
                assert_eq!(identity.stable_id, cp.stable_id);
                assert_eq!(identity.strip_id, cp.strip_id);
                assert_eq!(identity.strip_order, cp.strip_order);
                assert_eq!(identity.input_index, index);
                assert!(stable_ids.insert(identity.stable_id));

                assert_eq!(input.positions_m[index], DVec3::from_array(cp.position_m));
                let reference = cp.surface_reference;
                assert_eq!(
                    input.surface_references[index],
                    SurfaceReference::new(reference.domain_id, reference.u, reference.v).unwrap()
                );
                assert_eq!(input.is_anchor[index], cp.anchor);
                assert_eq!(input.is_contact[index], cp.contact);
            }
        }
        assert_eq!(stable_ids.len(), 147, "{}", expected.case_id);
    }
}

/// RV-P1-UT-005: Preserve Basic Body geometry, world pose and solver settings.
#[test]
fn rv_p1_ut_005_basic_body_and_solver_conditions() {
    for (case, expected) in basic_oracles() {
        let actual = generate_basic_input(&case).expect("Basic input");
        let (fixture, transform, layout) = match case.scenario {
            BasicExchangeScenario::Sr001Flat => (
                AnalyticFixture::flat(), FixtureTransform::IDENTITY, GravitySupportLayout::BothEdges,
            ),
            BasicExchangeScenario::Sr002ConvexUp => (
                AnalyticFixture::convex(), FixtureTransform::IDENTITY, GravitySupportLayout::BothEdges,
            ),
            BasicExchangeScenario::Sr003ConvexSide => (
                AnalyticFixture::convex(),
                FixtureTransform {
                    rotation: DQuat::from_rotation_z(-FRAC_PI_2),
                    translation_m: DVec3::ZERO,
                },
                GravitySupportLayout::OneEdge,
            ),
            BasicExchangeScenario::Sr004ConcaveShallow => (
                AnalyticFixture::concave_shallow(), FixtureTransform::IDENTITY, GravitySupportLayout::BothEdges,
            ),
            BasicExchangeScenario::Sr005ConcaveDeep => (
                AnalyticFixture::concave_deep(), FixtureTransform::IDENTITY, GravitySupportLayout::BothEdges,
            ),
        };

        assert_eq!(actual.body.query_kind, BodyQueryKind::Mesh);
        assert_eq!(actual.body.analytic_fixture, fixture);
        assert_eq!(actual.body.transform, transform);
        // The legacy mesh is already in world space; no second rotation is expected.
        assert_eq!(actual.body.display_mesh, expected.body_surface);
        assert_eq!(actual.settings.quasi_static_gravity_scale, 0.1);
        assert_eq!(actual.settings.conformity_reach_m, 0.02);
        assert_eq!(actual.settings.collision_tolerance_m, expected.inputs.collision_tolerance_m);
        assert_eq!(actual.settings.collision_tolerance_m, 0.0);

        assert_eq!(actual.strips.len(), 7);
        for strip in &actual.strips {
            let input = &strip.solver_input;
            assert_eq!(input.gravity_m_per_s2, DVec3::from_array(expected.inputs.world_gravity_m_per_s2));
            assert_eq!(input.characteristic_length_m, 0.10);
            assert_eq!(input.conformity, expected.inputs.conformity);
            assert_eq!(input.support_layout, layout);
            assert_eq!(input.supported_strip, vec![true; 21]);
        }
    }
}

/// RV-P1-UT-006: Preserve the nine GSR CPs and original analytic initial positions.
#[test]
fn rv_p1_ut_006_gsr_input_control_points() {
    for case in gsr_oracles() {
        let actual = generate_gsr_007l_input(&case).expect("GSR input");
        assert_eq!(actual.case, CaseDescriptor::Gsr007l(case));
        assert_eq!(actual.strips.len(), 1);
        let strip = &actual.strips[0];
        assert_eq!(strip.strip_id, 0);
        assert_eq!(strip.points.len(), 9);
        assert_eq!(strip.solver_input.positions_m.len(), 9);
        assert_eq!(strip.solver_input.surface_references.len(), 9);

        let query = AnalyticFixtureSurfaceQuery { fixture: gsr_fixture(case.fixture) };
        for (index, u) in GSR_U.into_iter().enumerate() {
            let identity = &strip.points[index];
            assert_eq!(identity.stable_id, index as u64);
            assert_eq!(identity.strip_id, 0);
            assert_eq!(identity.strip_order, index as u64);
            assert_eq!(identity.input_index, index);

            let reference = SurfaceReference::new(1, u, 0.5).unwrap();
            let surface = query.query(DVec3::ZERO, reference);
            let mut position = surface.surface_position_m + surface.surface_normal * 0.015;
            if index == 4 {
                position -= surface.surface_normal * 0.025;
            }
            assert_eq!(strip.solver_input.surface_references[index], reference);
            assert_eq!(strip.solver_input.positions_m[index], position);
        }
    }
}

/// RV-P1-UT-007: Preserve the complete GSR solver input conditions.
#[test]
fn rv_p1_ut_007_gsr_solver_conditions() {
    for case in gsr_oracles() {
        let actual = generate_gsr_007l_input(&case).expect("GSR input");
        assert_eq!(actual.body.query_kind, BodyQueryKind::Analytic);
        assert_eq!(actual.body.analytic_fixture, gsr_fixture(case.fixture));
        assert_eq!(actual.body.transform, FixtureTransform::IDENTITY);
        assert_eq!(actual.settings.quasi_static_gravity_scale, 0.1);
        assert_eq!(actual.settings.conformity_reach_m, 0.02);
        assert_eq!(actual.settings.collision_tolerance_m, 0.005);
        assert_eq!(actual.strips.len(), 1);

        let input = &actual.strips[0].solver_input;
        let anchors: Vec<_> = (0..9).map(|i| {
            i == 0 || (i == 8 && case.support_layout == GravitySupportLayout::BothEdges)
        }).collect();
        let gravity = match case.gravity {
            GravityCase::Off => DVec3::ZERO,
            GravityCase::On => DVec3::new(0.0, -9.80665, 0.0),
        };
        let conformity = match case.conformity {
            ConformityCase::C0 => 0.0,
            ConformityCase::C05 => 0.5,
            ConformityCase::C1 => 1.0,
        };
        assert_eq!(input.is_anchor, anchors);
        assert_eq!(input.is_contact, vec![false; 9]);
        assert_eq!(input.supported_strip, vec![true; 9]);
        assert_eq!(input.support_layout, case.support_layout);
        assert_eq!(input.gravity_m_per_s2, gravity);
        assert_eq!(input.characteristic_length_m, 0.10);
        assert_eq!(input.conformity, conformity);
    }
}

/// RV-P1-UT-008: The unified dispatcher preserves every field of all 66 inputs.
#[test]
fn rv_p1_ut_008_unified_and_individual_generation_agree() {
    let cases = all_descriptors();
    assert_eq!(cases.len(), 66);
    for case in cases {
        let individual = match case {
            CaseDescriptor::Basic(basic) => generate_basic_input(&basic),
            CaseDescriptor::Gsr007l(gsr) => generate_gsr_007l_input(&gsr),
        }.expect("individual input");
        let unified = generate_input(&case).expect("unified input");
        assert_eq!(unified.case, case);
        assert_eq!(individual.as_ref(), unified.as_ref(), "{case:?}");
        validate_input(unified.as_ref()).expect("valid generated input");
    }
}

/// RV-P1-UT-009: Repeated/interleaved generation preserves identities and raw input.
#[test]
fn rv_p1_ut_009_input_generation_is_repeatable_and_case_scoped() {
    let cases = all_descriptors();
    assert_eq!(cases.len(), 66);
    for (index, case) in cases.iter().enumerate() {
        let first = generate_input(case).expect("first input");
        let preserved = first.as_ref().clone();
        let other_case = &cases[(index + 1) % cases.len()];
        let other = generate_input(other_case).expect("different input");
        let second = generate_input(case).expect("repeated input");

        assert_eq!(first.as_ref(), &preserved);
        assert_eq!(second.as_ref(), &preserved);
        assert_eq!(first.case, *case);
        assert_eq!(other.case, *other_case);
        assert_ne!(first.case, other.case);
        let first_id = first.strips[0].points[0].stable_id;
        let other_id = other.strips[0].points[0].stable_id;
        assert_eq!(first_id, other_id);
        assert_ne!((first.case, first_id), (other.case, other_id));
    }
}

/// Checks classification and target of an invalid common input.
fn expect_input_error(
    input: &ValidationCaseInput,
    kind: InputErrorKind,
    strip_id: u64,
    stable_id: Option<u64>,
) {
    let error = validate_input(input).expect_err("invalid input accepted");
    assert_eq!(error.kind, kind);
    assert_eq!(error.case, input.case);
    assert_eq!(error.strip_id, Some(strip_id));
    assert_eq!(error.stable_id, stable_id);
}

/// RV-P1-UT-010: Reject invalid references, nonfinite positions, duplicate IDs
/// and mismatched parallel arrays without silently repairing input.
#[test]
fn rv_p1_ut_010_invalid_input_is_rejected_without_repair() {
    // Basic supplies multiple strips; GSR supplies the one-strip analytic variant.
    let basic = CaseDescriptor::Basic(BasicCaseDescriptor {
        scenario: BasicExchangeScenario::Sr001Flat,
        gravity: GravityCase::Off,
        conformity: ConformityCase::C0,
    });
    let gsr = CaseDescriptor::Gsr007l(Gsr007lCaseDescriptor {
        fixture: GsrFixtureKind::Convex,
        support_layout: GravitySupportLayout::BothEdges,
        gravity: GravityCase::Off,
        conformity: ConformityCase::C0,
    });
    for case in [basic, gsr] {
        let original: Arc<ValidationCaseInput> = generate_input(&case).expect("valid original");
        let preserved = original.as_ref().clone();
        validate_input(original.as_ref()).expect("valid original");

        let strip_id = original.strips[0].strip_id;
        let cp_id = original.strips[0].points[0].stable_id;
        let cp = Some(cp_id);

        // The struct's public fields allow negative tests that bypass its constructor.
        for axis in 0..2 {
            for bad in [-0.01, 1.01, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut invalid = preserved.clone();
                let reference = &mut invalid.strips[0].solver_input.surface_references[0];
                if axis == 0 { reference.u = bad; } else { reference.v = bad; }
                expect_input_error(&invalid, InputErrorKind::InvalidSurfaceReference, strip_id, cp);
                let after = invalid.strips[0].solver_input.surface_references[0];
                assert_eq!(if axis == 0 { after.u.to_bits() } else { after.v.to_bits() }, bad.to_bits());
            }
        }

        let mut invalid = preserved.clone();
        invalid.strips[0].solver_input.surface_references[0].domain_id = 2;
        expect_input_error(&invalid, InputErrorKind::InvalidSurfaceReference, strip_id, cp);
        assert_eq!(invalid.strips[0].solver_input.surface_references[0].domain_id, 2);

        for axis in 0..3 {
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut invalid = preserved.clone();
                let original_position = invalid.strips[0].solver_input.positions_m[0];
                let mut components = original_position.to_array();
                components[axis] = bad;
                invalid.strips[0].solver_input.positions_m[0] = DVec3::from_array(components);
                expect_input_error(&invalid, InputErrorKind::NonFinitePosition, strip_id, cp);
                assert_eq!(
                    invalid.strips[0].solver_input.positions_m[0].to_array().map(f64::to_bits),
                    components.map(f64::to_bits)
                );
            }
        }

        let mut invalid = preserved.clone();
        invalid.strips[0].points[1].stable_id = cp_id;
        expect_input_error(&invalid, InputErrorKind::DuplicateStableId, strip_id, cp);
        assert_eq!(invalid.strips[0].points[1].stable_id, cp_id);

        if original.strips.len() > 1 {
            let mut invalid = preserved.clone();
            let next_strip_id = invalid.strips[1].strip_id;
            invalid.strips[1].points[0].stable_id = cp_id;
            expect_input_error(&invalid, InputErrorKind::DuplicateStableId, next_strip_id, cp);
            assert_eq!(invalid.strips[1].points[0].stable_id, cp_id);
        }

        // Independently shorten each parallel array and the CP identity array.
        for field in 0..6 {
            let mut invalid = preserved.clone();
            let strip = &mut invalid.strips[0];
            match field {
                0 => { let _ = strip.solver_input.positions_m.pop(); }
                1 => { let _ = strip.solver_input.surface_references.pop(); }
                2 => { let _ = strip.solver_input.is_anchor.pop(); }
                3 => { let _ = strip.solver_input.is_contact.pop(); }
                4 => { let _ = strip.solver_input.supported_strip.pop(); }
                5 => { let _ = strip.points.pop(); }
                _ => unreachable!(),
            }
            let before = invalid.clone();
            expect_input_error(&invalid, InputErrorKind::ArrayLengthMismatch, strip_id, None);
            assert_eq!(invalid, before);
        }

        assert_eq!(original.as_ref(), &preserved);
        validate_input(original.as_ref()).expect("original remains valid");
    }
}
