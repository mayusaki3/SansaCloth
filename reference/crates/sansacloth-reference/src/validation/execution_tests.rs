//! Reference Viewer Phase 1 common case execution contract tests.
//!
//! Register with `#[cfg(test)] mod execution_tests;` in validation/mod.rs.
//! These integration scenarios exercise the same internal orchestration as
//! the public entry point. Test-only observations and faults are confined to
//! operation boundaries; the existing Solver is not modified.

use std::{cell::RefCell, sync::Arc};

use sansacloth_fixture::exchange::BasicExchangeScenario;

use crate::{AnalyticFixtureSurfaceQuery, GravitySupportLayout, ReferenceSurfaceSolver};

use super::{
    BasicCaseDescriptor, CaseDescriptor, CaseEvent, CaseExecutionOutcome, ConformityCase,
    ExecutionControl, ExecutionFailureKind, ExecutionOperation, ExecutionTestHooks, GravityCase,
    Gsr007lCaseDescriptor, GsrFixtureKind, InputErrorKind, ResolvedExchangeSurfaceQuery,
    ValidationCaseResult, execute_case, execute_case_with_test_hooks, generate_input, validate_input,
};

/// Independent fixed-condition catalog, not derived from the execution API.
fn cases() -> Vec<CaseDescriptor> {
    let mut result = Vec::new();
    for scenario in [
        BasicExchangeScenario::Sr001Flat, BasicExchangeScenario::Sr002ConvexUp,
        BasicExchangeScenario::Sr003ConvexSide, BasicExchangeScenario::Sr004ConcaveShallow,
        BasicExchangeScenario::Sr005ConcaveDeep,
    ] {
        for gravity in [GravityCase::Off, GravityCase::On] {
            for conformity in [ConformityCase::C0, ConformityCase::C05, ConformityCase::C1] {
                result.push(CaseDescriptor::Basic(BasicCaseDescriptor { scenario, gravity, conformity }));
            }
        }
    }
    for fixture in [GsrFixtureKind::Convex, GsrFixtureKind::ConcaveShallow, GsrFixtureKind::ConcaveDeep] {
        for support_layout in [GravitySupportLayout::BothEdges, GravitySupportLayout::OneEdge] {
            for gravity in [GravityCase::Off, GravityCase::On] {
                for conformity in [ConformityCase::C0, ConformityCase::C05, ConformityCase::C1] {
                    result.push(CaseDescriptor::Gsr007l(Gsr007lCaseDescriptor {
                        fixture, support_layout, gravity, conformity,
                    }));
                }
            }
        }
    }
    assert_eq!(result.len(), 66);
    result
}

/// A multi-strip and a single-strip case with gravity/conformity enabled.
fn representatives() -> [CaseDescriptor; 2] {
    [
        CaseDescriptor::Basic(BasicCaseDescriptor {
            scenario: BasicExchangeScenario::Sr003ConvexSide,
            gravity: GravityCase::On, conformity: ConformityCase::C05,
        }),
        CaseDescriptor::Gsr007l(Gsr007lCaseDescriptor {
            fixture: GsrFixtureKind::ConcaveDeep,
            support_layout: GravitySupportLayout::OneEdge,
            gravity: GravityCase::On, conformity: ConformityCase::C1,
        }),
    ]
}

/// Fixed strip count from the approved case families.
fn strip_count(case: &CaseDescriptor) -> u64 {
    match case { CaseDescriptor::Basic(_) => 7, CaseDescriptor::Gsr007l(_) => 1 }
}

/// Local immutable projection of read-only callback payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Event {
    CaseStarted, InputGenerated, QueryPrepared,
    StripStarted(u64), StripCompleted(u64), CaseCompleted,
}

/// Map actual callback payloads to event identifiers without keeping borrows.
fn event_id(event: CaseEvent<'_>) -> Event {
    match event {
        CaseEvent::CaseStarted(_) => Event::CaseStarted,
        CaseEvent::InputGenerated(_) => Event::InputGenerated,
        CaseEvent::QueryPrepared => Event::QueryPrepared,
        CaseEvent::StripStarted(strip) => Event::StripStarted(strip.strip_id),
        CaseEvent::StripCompleted(strip) => Event::StripCompleted(strip.strip_id),
        CaseEvent::CaseCompleted(_) => Event::CaseCompleted,
    }
}

/// Unified observation log: notifications alone cannot prove that later
/// work was not performed after cancellation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trace {
    Operation(ExecutionOperation),
    Event(Event),
}

/// Independently specifies operation and callback interleaving for a case.
fn expected_trace(n: u64) -> Vec<Trace> {
    use ExecutionOperation as O;
    use Trace::{Event as E, Operation as W};
    let mut trace = vec![
        E(Event::CaseStarted), W(O::GenerateInput), W(O::ValidateInput),
        E(Event::InputGenerated), W(O::PrepareQuery), E(Event::QueryPrepared),
    ];
    for id in 0..n {
        trace.extend([
            E(Event::StripStarted(id)), W(O::SolveStrip(id)), W(O::InspectStrip(id)),
            E(Event::StripCompleted(id)),
        ]);
    }
    trace.extend([W(O::AggregateCase), E(Event::CaseCompleted)]);
    trace
}

/// Extracts work only, preserving invocation order and count.
fn operations(trace: &[Trace]) -> Vec<ExecutionOperation> {
    trace.iter().filter_map(|item| match item {
        Trace::Operation(op) => Some(*op), Trace::Event(_) => None,
    }).collect()
}

/// Requires a completed outcome; no failure or cancellation is accepted.
fn completed(outcome: CaseExecutionOutcome) -> ValidationCaseResult {
    match outcome {
        CaseExecutionOutcome::Completed(result) => result,
        other => panic!("expected completed outcome, got {other:?}"),
    }
}

/// Checks full result cardinality, ordered strips, and corresponding input.
fn assert_shape(result: &ValidationCaseResult, case: &CaseDescriptor) {
    assert_eq!(&result.input.case, case);
    let n = strip_count(case);
    let cp_count = if n == 7 { 21 } else { 9 };
    assert_eq!(result.strips.len(), n as usize);
    assert_eq!(result.input.strips.len(), n as usize);
    for (index, strip) in result.strips.iter().enumerate() {
        assert_eq!(strip.strip_id, index as u64);
        let input = result.input.strips.iter().find(|s| s.strip_id == strip.strip_id).unwrap();
        assert_eq!(strip.points, input.points);
        assert_eq!(strip.points.len(), cp_count);
        assert_eq!(strip.debug.initial_positions_m, input.solver_input.positions_m);
        let debug = &strip.debug;
        for len in [
            debug.initial_positions_m.len(), debug.support.len(), debug.bridge_positions_m.len(),
            debug.gravity_positions_m.len(), debug.conformity_positions_m.len(),
            debug.collision_positions_m.len(), debug.final_result.positions_m.len(),
            debug.final_result.surface_references.len(), debug.final_result.surface_positions_m.len(),
            debug.final_result.surface_normals.len(), debug.final_result.separation_m.len(),
            debug.final_result.support.len(),
        ] {
            assert_eq!(len, cp_count);
        }
    }
}

/// Compares complete acquired data, not just the final positions.
fn assert_same(a: &ValidationCaseResult, b: &ValidationCaseResult) {
    assert_eq!(a.input.as_ref(), b.input.as_ref());
    assert_eq!(a.strips.len(), b.strips.len());
    for (x, y) in a.strips.iter().zip(&b.strips) {
        assert_eq!(x.strip_id, y.strip_id);
        assert_eq!(x.points, y.points);
        assert_eq!(x.debug, y.debug);
    }
}

/// RV-P1-IT-001: All 66 cases complete without a callback; observe 246 solves.
#[test]
fn rv_p1_it_001_execute_all_cases_without_callback() {
    let mut total = 0;
    for case in cases() {
        let result = completed(execute_case(&case, None));
        assert_shape(&result, &case);
        let mut actual = Vec::new();
        let mut observe = |op| actual.push(op);
        let outcome = execute_case_with_test_hooks(&case, None, ExecutionTestHooks {
            observe: Some(&mut observe), ..Default::default()
        });
        let observed = completed(outcome);
        assert_same(&result, &observed);
        assert_eq!(actual, operations(&expected_trace(strip_count(&case))));
        total += actual.iter().filter(|op| matches!(op, ExecutionOperation::SolveStrip(_))).count();
    }
    assert_eq!(total, 246);
}

/// RV-P1-IT-002: Continue notifications do not alter results or ordering.
#[test]
fn rv_p1_it_002_continue_callback_all_cases() {
    for case in cases() {
        let baseline = completed(execute_case(&case, None));
        let trace = RefCell::new(Vec::new());
        let mut callback = |event: CaseEvent<'_>| {
            trace.borrow_mut().push(Trace::Event(event_id(event)));
            ExecutionControl::Continue
        };
        let mut observe = |op| trace.borrow_mut().push(Trace::Operation(op));
        let result = completed(execute_case_with_test_hooks(&case, Some(&mut callback), ExecutionTestHooks {
            observe: Some(&mut observe), ..Default::default()
        }));
        assert_same(&baseline, &result);
        assert_eq!(*trace.borrow(), expected_trace(strip_count(&case)));
        // The public callback path also produces exactly the same event stream.
        let mut events = Vec::new();
        let mut public_callback = |event: CaseEvent<'_>| { events.push(event_id(event)); ExecutionControl::Continue };
        let public_result = completed(execute_case(&case, Some(&mut public_callback)));
        assert_same(&baseline, &public_result);
        let expected: Vec<_> = expected_trace(strip_count(&case)).into_iter().filter_map(|item| {
            if let Trace::Event(event) = item { Some(event) } else { None }
        }).collect();
        assert_eq!(events, expected);
    }
}

/// RV-P1-IT-003: Arc identity, CP mapping and all Debug fields match direct Solver.
#[test]
fn rv_p1_it_003_result_matches_direct_solver_and_input_arc() {
    for case in cases() {
        let mut acquired = None;
        let mut before = None;
        let mut callback = |event: CaseEvent<'_>| {
            if let CaseEvent::InputGenerated(input) = event {
                acquired = Some(Arc::clone(input));
                before = Some(input.as_ref().clone());
            }
            ExecutionControl::Continue
        };
        let result = completed(execute_case(&case, Some(&mut callback)));
        let source = acquired.expect("InputGenerated must expose original input");
        assert!(Arc::ptr_eq(&source, &result.input));
        let before = before.expect("original input snapshot");
        assert_eq!(source.as_ref(), &before);
        assert_shape(&result, &case);
        for (input, strip) in source.strips.iter().zip(&result.strips) {
            assert_eq!(input.strip_id, strip.strip_id);
            let expected = match case {
                CaseDescriptor::Basic(_) => {
                    let query = ResolvedExchangeSurfaceQuery::new(&source.body.display_mesh);
                    ReferenceSurfaceSolver::solve_with_debug(&input.solver_input, &query, source.settings)
                }
                CaseDescriptor::Gsr007l(_) => {
                    let query = AnalyticFixtureSurfaceQuery { fixture: source.body.analytic_fixture.clone() };
                    ReferenceSurfaceSolver::solve_with_debug(&input.solver_input, &query, source.settings)
                }
            };
            assert_eq!(strip.debug, expected);
        }
        // Same source remains unchanged after direct Solver comparison as well.
        assert_eq!(source.as_ref(), &before);
    }
}

/// RV-P1-IT-004: Cancel at every allowed boundary, including every Basic strip.
#[test]
fn rv_p1_it_004_cancel_stops_actual_work() {
    let mut count = 0;
    for case in representatives() {
        let expected = expected_trace(strip_count(&case));
        for (index, item) in expected.iter().enumerate() {
            let Trace::Event(target) = *item else { continue };
            if target == Event::CaseCompleted { continue; }
            let trace = RefCell::new(Vec::new());
            let mut callback = |event: CaseEvent<'_>| {
                let event = event_id(event);
                trace.borrow_mut().push(Trace::Event(event));
                if event == target { ExecutionControl::Cancel } else { ExecutionControl::Continue }
            };
            let mut observe = |op| trace.borrow_mut().push(Trace::Operation(op));
            let outcome = execute_case_with_test_hooks(&case, Some(&mut callback), ExecutionTestHooks {
                observe: Some(&mut observe), ..Default::default()
            });
            assert!(matches!(outcome, CaseExecutionOutcome::Cancelled { .. }), "{target:?}");
            assert_eq!(trace.borrow().as_slice(), &expected[..=index], "{target:?}");
            count += 1;
        }
    }
    assert_eq!(count, 22);
}

/// RV-P1-IT-005: Cancellation at terminal notification is too late.
#[test]
fn rv_p1_it_005_case_completed_cancel_is_ignored() {
    for case in representatives() {
        let baseline = completed(execute_case(&case, None));
        let trace = RefCell::new(Vec::new());
        let mut callback = |event: CaseEvent<'_>| {
            let event = event_id(event);
            trace.borrow_mut().push(Trace::Event(event));
            if event == Event::CaseCompleted { ExecutionControl::Cancel } else { ExecutionControl::Continue }
        };
        let mut observe = |op| trace.borrow_mut().push(Trace::Operation(op));
        let result = completed(execute_case_with_test_hooks(&case, Some(&mut callback), ExecutionTestHooks {
            observe: Some(&mut observe), ..Default::default()
        }));
        assert_same(&baseline, &result);
        assert_eq!(*trace.borrow(), expected_trace(strip_count(&case)));
    }
}

/// RV-P1-IT-006: Input generation errors and invalid generated input must
/// stop before Query preparation or any Solver work, with identity preserved.
#[test]
fn rv_p1_it_006_input_failure_prevents_solver() {
    use ExecutionOperation as O;
    for case in representatives() {
        let base = generate_input(&case).unwrap();
        for mutation in 0..4 {
            let mut invalid = base.as_ref().clone();
            let strip = &mut invalid.strips[0];
            match mutation {
                0 => strip.solver_input.surface_references[0].u = f64::NAN,
                1 => strip.solver_input.positions_m[0].x = f64::INFINITY,
                2 => strip.points[1].stable_id = strip.points[0].stable_id,
                3 => { strip.solver_input.is_anchor.pop(); }
                _ => unreachable!(),
            }
            let expected = validate_input(&invalid).expect_err("invalid test input");
            let kind = match mutation {
                0 => InputErrorKind::InvalidSurfaceReference,
                1 => InputErrorKind::NonFinitePosition,
                2 => InputErrorKind::DuplicateStableId,
                3 => InputErrorKind::ArrayLengthMismatch,
                _ => unreachable!(),
            };
            assert_eq!(expected.kind, kind);
            for generation_failure in [false, true] {
                let injected = if generation_failure { Err(expected.clone()) } else { Ok(Arc::new(invalid.clone())) };
                let trace = RefCell::new(Vec::new());
                let mut callback = |event: CaseEvent<'_>| {
                    trace.borrow_mut().push(Trace::Event(event_id(event)));
                    ExecutionControl::Continue
                };
                let mut observe = |op| trace.borrow_mut().push(Trace::Operation(op));
                let outcome = execute_case_with_test_hooks(&case, Some(&mut callback), ExecutionTestHooks {
                    observe: Some(&mut observe), input_override: Some(injected), ..Default::default()
                });
                let CaseExecutionOutcome::Failed(failure) = outcome else { panic!("input failure expected") };
                assert_eq!(failure.kind, if generation_failure {
                    ExecutionFailureKind::InputGeneration
                } else { ExecutionFailureKind::InputValidation });
                assert_eq!(failure.case, case);
                let actual = failure.input_error.expect("input error identity");
                assert_eq!(actual.kind, expected.kind);
                assert_eq!(actual.case, expected.case);
                assert_eq!(actual.strip_id, expected.strip_id);
                assert_eq!(actual.stable_id, expected.stable_id);
                let mut prefix = vec![Trace::Event(Event::CaseStarted), Trace::Operation(O::GenerateInput)];
                if !generation_failure { prefix.push(Trace::Operation(O::ValidateInput)); }
                assert_eq!(*trace.borrow(), prefix);
            }
        }
    }
}

/// RV-P1-IT-007: Query and Strip execution failures stop at the failing
/// operation, without successful completion or executing subsequent strips.
#[test]
fn rv_p1_it_007_query_and_execution_failures_stop_case() {
    use ExecutionOperation as O;
    for case in representatives() {
        let mut faults = vec![(O::PrepareQuery, ExecutionFailureKind::QueryPreparation, None)];
        for strip_id in 0..strip_count(&case) {
            faults.push((O::SolveStrip(strip_id), ExecutionFailureKind::StripExecution, Some(strip_id)));
        }
        for (operation, kind, strip_id) in faults {
            let trace = RefCell::new(Vec::new());
            let mut callback = |event: CaseEvent<'_>| {
                trace.borrow_mut().push(Trace::Event(event_id(event)));
                ExecutionControl::Continue
            };
            let mut observe = |op| trace.borrow_mut().push(Trace::Operation(op));
            let outcome = execute_case_with_test_hooks(&case, Some(&mut callback), ExecutionTestHooks {
                observe: Some(&mut observe), fail_operation: Some(operation), ..Default::default()
            });
            let CaseExecutionOutcome::Failed(failure) = outcome else { panic!("operation failure expected") };
            assert_eq!(failure.kind, kind);
            assert_eq!(failure.case, case);
            assert_eq!(failure.strip_id, strip_id);
            assert!(failure.input_error.is_none());
            let expected = expected_trace(strip_count(&case));
            let end = expected.iter().position(|item| *item == Trace::Operation(operation)).unwrap();
            assert_eq!(trace.borrow().as_slice(), &expected[..=end]);
        }
    }
}

/// RV-P1-IT-008: An intervening different case cannot affect repeated results.
#[test]
fn rv_p1_it_008_independent_case_reexecution() {
    let [basic, gsr] = representatives();
    for (a, b) in [(basic, gsr), (gsr, basic)] {
        let first = completed(execute_case(&a, None));
        let intervening = completed(execute_case(&b, None));
        let again = completed(execute_case(&a, None));
        assert_shape(&intervening, &b);
        assert_same(&first, &again);
    }
}
