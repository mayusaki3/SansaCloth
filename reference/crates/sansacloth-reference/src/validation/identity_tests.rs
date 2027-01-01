//! Reference Viewer Phase 1 case identity contract tests.
//!
//! These tests are staged before the validation module is implemented.
//! Register this module with `#[cfg(test)] mod identity_tests;` in validation/mod.rs.
//! Expected identifiers follow the existing FixtureExchange and GSR snapshot formats,
//! not values computed by the API under test.

use std::collections::HashSet;

use sansacloth_fixture::exchange::BasicExchangeScenario;

use crate::GravitySupportLayout;

use super::{
    BasicCaseDescriptor, CaseDescriptor, ConformityCase, GravityCase, Gsr007lCaseDescriptor,
    GsrFixtureKind, basic_cases, gsr_007l_cases,
};

/// Independent Basic scenario and external identifier expectations.
const BASIC_SCENARIOS: [(BasicExchangeScenario, &str); 5] = [
    (BasicExchangeScenario::Sr001Flat, "SR-001"),
    (BasicExchangeScenario::Sr002ConvexUp, "SR-002"),
    (BasicExchangeScenario::Sr003ConvexSide, "SR-003"),
    (BasicExchangeScenario::Sr004ConcaveShallow, "SR-004"),
    (BasicExchangeScenario::Sr005ConcaveDeep, "SR-005"),
];

/// Structured gravity condition and existing external label.
const GRAVITY: [(GravityCase, &str); 2] = [(GravityCase::Off, "G0"), (GravityCase::On, "G1")];

/// Structured conformity condition, Viewer/Full Stage label, Integrated label.
const CONFORMITY: [(ConformityCase, &str, &str); 3] = [
    (ConformityCase::C0, "C0", "C0"),
    (ConformityCase::C05, "C05", "C5"),
    (ConformityCase::C1, "C1", "C10"),
];

/// Independent GSR fixture and existing snapshot label expectations.
const GSR_FIXTURES: [(GsrFixtureKind, &str); 3] = [
    (GsrFixtureKind::Convex, "convex"),
    (GsrFixtureKind::ConcaveShallow, "concave_shallow"),
    (GsrFixtureKind::ConcaveDeep, "concave_deep"),
];

/// Existing solver support layout and snapshot label.
const SUPPORT_LAYOUTS: [(GravitySupportLayout, &str); 2] = [
    (GravitySupportLayout::BothEdges, "both"),
    (GravitySupportLayout::OneEdge, "one"),
];

/// RV-P1-UT-001: Basic has exactly 30 unique structured cases and matching legacy IDs.
#[test]
fn rv_p1_ut_001_basic_case_catalog_and_identity() {
    let cases = basic_cases();
    assert_eq!(cases.len(), 30, "Basic case count");

    let mut identifiers = HashSet::new();
    for (scenario, scenario_id) in BASIC_SCENARIOS {
        for (gravity, gravity_id) in GRAVITY {
            for (conformity, conformity_id, _) in CONFORMITY {
                let expected = CaseDescriptor::Basic(BasicCaseDescriptor {
                    scenario,
                    gravity,
                    conformity,
                });
                let expected_id = format!("{scenario_id}-{conformity_id}-{gravity_id}");
                let matches: Vec<_> = cases.iter().filter(|case| *case == &expected).collect();
                assert_eq!(matches.len(), 1, "missing/duplicate {expected_id}");
                let actual_id = matches[0].viewer_case_id();
                assert_eq!(actual_id, expected_id);
                assert!(identifiers.insert(actual_id), "duplicate {expected_id}");
            }
        }
    }
    assert_eq!(identifiers.len(), 30);
}

/// RV-P1-UT-002: GSR has exactly 36 unique structured cases and Full Stage IDs.
#[test]
fn rv_p1_ut_002_gsr_case_catalog_and_identity() {
    let cases = gsr_007l_cases();
    assert_eq!(cases.len(), 36, "GSR case count");

    let mut identifiers = HashSet::new();
    for (fixture, fixture_id) in GSR_FIXTURES {
        for (support_layout, support_id) in SUPPORT_LAYOUTS {
            for (gravity, gravity_id) in GRAVITY {
                for (conformity, full_stage_id, _) in CONFORMITY {
                    let expected = CaseDescriptor::Gsr007l(Gsr007lCaseDescriptor {
                        fixture,
                        support_layout,
                        gravity,
                        conformity,
                    });
                    let expected_id =
                        format!("GSR-007L-{fixture_id}-{support_id}-{gravity_id}-{full_stage_id}");
                    let matches: Vec<_> = cases.iter().filter(|case| *case == &expected).collect();
                    assert_eq!(matches.len(), 1, "missing/duplicate {expected_id}");
                    let actual_id = matches[0].viewer_case_id();
                    assert_eq!(actual_id, expected_id);
                    assert!(identifiers.insert(actual_id), "duplicate {expected_id}");
                }
            }
        }
    }
    assert_eq!(identifiers.len(), 36);
}

/// RV-P1-UT-003: Both GSR output formats map to the same 36 conditions.
#[test]
fn rv_p1_ut_003_gsr_full_stage_and_integrated_identity() {
    let cases = gsr_007l_cases();
    assert_eq!(cases.len(), 36);

    let mut full_stage_ids = HashSet::new();
    let mut integrated_ids = HashSet::new();

    for (fixture, fixture_id) in GSR_FIXTURES {
        for (support_layout, support_id) in SUPPORT_LAYOUTS {
            for (gravity, gravity_id) in GRAVITY {
                for (conformity, full_label, integrated_label) in CONFORMITY {
                    let expected = CaseDescriptor::Gsr007l(Gsr007lCaseDescriptor {
                        fixture,
                        support_layout,
                        gravity,
                        conformity,
                    });
                    let prefix = format!("GSR-007L-{fixture_id}-{support_id}-{gravity_id}");
                    let matches: Vec<_> = cases.iter().filter(|case| *case == &expected).collect();
                    assert_eq!(matches.len(), 1, "missing/duplicate {prefix}-{full_label}");

                    let full = matches[0].viewer_case_id();
                    let integrated = matches[0]
                        .gsr_integrated_case_id()
                        .expect("GSR Integrated ID must exist");

                    assert_eq!(full, format!("{prefix}-{full_label}"));
                    assert_eq!(integrated, format!("{prefix}-{integrated_label}"));
                    assert!(full_stage_ids.insert(full));
                    assert!(integrated_ids.insert(integrated));
                }
            }
        }
    }
    assert_eq!(full_stage_ids.len(), 36);
    assert_eq!(integrated_ids.len(), 36);

    // Basic cases do not have a GSR Integrated identity.
    for case in basic_cases() {
        assert!(case.gsr_integrated_case_id().is_none());
    }
    assert_eq!(basic_cases().len() + cases.len(), 66);
}
