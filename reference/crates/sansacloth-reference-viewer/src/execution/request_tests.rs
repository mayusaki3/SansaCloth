//! Reference Viewer Phase 1 FIFO and replacement contract tests.
//!
//! Register with `#[cfg(test)] mod request_tests;` in execution.rs.
//! Staged before the viewer crate and execution implementation exist.
//! These tests exercise GUI-side request bookkeeping without a Worker,
//! Solver, GUI, timing dependencies, or generic request dependency graph.

use std::sync::atomic::Ordering;

use sansacloth_reference::{
    GravitySupportLayout,
    validation::{CaseDescriptor, ConformityCase, GravityCase, Gsr007lCaseDescriptor, GsrFixtureKind},
};

use super::{ReplacementFacts, Request, RequestManager};

/// Complete, valid fixed case input; request identity is separate from Case ID.
fn request(id: u64) -> Request {
    Request {
        id,
        case: CaseDescriptor::Gsr007l(Gsr007lCaseDescriptor {
            fixture: GsrFixtureKind::Convex,
            support_layout: GravitySupportLayout::BothEdges,
            gravity: GravityCase::On,
            conformity: ConformityCase::C05,
        }),
    }
}

/// Independent expected facts, not calculated by the replacement predicate.
fn replaceable() -> ReplacementFacts {
    ReplacementFacts {
        purpose_fully_replaced: true,
        result_fully_replaced: true,
        complete_input: true,
        depends_on_prior_result: false,
        requires_individual_execution: false,
        requires_result_retention: false,
        has_other_dependents: false,
    }
}

/// Same complete input, but the earlier request's purpose is not replaced.
fn unrelated() -> ReplacementFacts {
    ReplacementFacts { purpose_fully_replaced: false, ..replaceable() }
}

/// Encodes explicit pairwise test premises. Only listed earlier requests can
/// be fully replaced by this newly arriving request; no dependency graph.
fn enqueue(
    manager: &mut RequestManager,
    new_id: u64,
    replaced: &[u64],
) -> super::EnqueueEffect {
    manager.enqueue(request(new_id), |earlier, later| {
        assert_eq!(later.id, new_id);
        if replaced.contains(&earlier.id) { replaceable() } else { unrelated() }
    }).expect("request accepted")
}

/// Completes the internal active-slot bookkeeping as if a matching terminal
/// had been accepted. Actual notification handling is covered by UT-026–031
/// and Worker integration tests, not simulated as a successful Solver result.
fn drain_ids(manager: &mut RequestManager) -> Vec<u64> {
    let mut ids = Vec::new();
    while let Some(dispatched) = manager.dispatch_next() {
        let id = dispatched.request.id;
        assert!(!dispatched.cancel.load(Ordering::Acquire));
        ids.push(id);
        assert!(manager.finish_active(id));
    }
    ids
}

/// RV-P1-UT-020: Empty, single and multiple non-replacing requests.
#[test]
fn rv_p1_ut_020_fifo_preserves_registration_order() {
    let mut manager = RequestManager::default();
    assert!(manager.dispatch_next().is_none());
    assert_eq!(manager.pending_count(), 0);

    let effect = enqueue(&mut manager, 1, &[]);
    assert!(effect.discarded_ids.is_empty());
    assert_eq!(effect.cancel_running, None);
    assert_eq!(manager.pending_count(), 1);
    assert_eq!(drain_ids(&mut manager), vec![1]);
    assert!(manager.dispatch_next().is_none());

    // Synthetic unique IDs need not be sorted by the queue. FIFO order is
    // the insertion order, even if the ID values are not in ascending order.
    for id in [9, 3, 7, 2] {
        let effect = enqueue(&mut manager, id, &[]);
        assert!(effect.discarded_ids.is_empty());
        assert_eq!(effect.cancel_running, None);
    }
    assert_eq!(manager.pending_count(), 4);
    assert_eq!(drain_ids(&mut manager), vec![9, 3, 7, 2]);
    assert_eq!(manager.pending_count(), 0);
}

/// RV-P1-UT-021: R4 replaces both R2 and R3 in the GUI FIFO, but not R1.
/// R2 and R3 do not replace one another at insertion.
#[test]
fn rv_p1_ut_021_replace_waiting_requests_not_running_request() {
    let mut manager = RequestManager::default();
    enqueue(&mut manager, 1, &[]);
    let running = manager.dispatch_next().expect("R1");
    assert_eq!(running.request.id, 1);
    enqueue(&mut manager, 2, &[]);
    enqueue(&mut manager, 3, &[]);
    assert_eq!(manager.pending_count(), 2);

    let effect = enqueue(&mut manager, 4, &[2, 3]);
    assert_eq!(effect.discarded_ids, vec![2, 3]);
    assert_eq!(effect.cancel_running, None);
    assert!(!running.cancel.load(Ordering::Acquire));
    assert_eq!(manager.pending_count(), 1);
    assert!(manager.dispatch_next().is_none(), "R1 still active");
    assert!(manager.finish_active(1));
    assert_eq!(drain_ids(&mut manager), vec![4]);
}

/// RV-P1-UT-022: A required result must remain between replaced entries
/// and the new tail. The same condition extends to multiple survivors.
#[test]
fn rv_p1_ut_022_mixed_replacement_retains_required_requests() {
    for (pending, replaced, survivors) in [
        (vec![2, 3], vec![2], vec![3]),
        (vec![2, 3, 4, 5, 6], vec![2, 4, 6], vec![3, 5]),
    ] {
        let mut manager = RequestManager::default();
        enqueue(&mut manager, 1, &[]);
        let running = manager.dispatch_next().unwrap();
        for &id in &pending {
            enqueue(&mut manager, id, &[]);
        }
        let newest = 20;
        let effect = manager.enqueue(request(newest), |earlier, later| {
            assert_eq!(later.id, newest);
            if replaced.contains(&earlier.id) {
                replaceable()
            } else {
                // Complete replacement otherwise holds, but the individual
                // result has to be retained.
                ReplacementFacts { requires_result_retention: true, ..replaceable() }
            }
        }).unwrap();
        assert_eq!(effect.discarded_ids, replaced);
        assert_eq!(effect.cancel_running, None);
        assert!(!running.cancel.load(Ordering::Acquire));
        assert_eq!(manager.pending_count(), survivors.len() + 1);
        assert!(manager.finish_active(1));
        let mut expected = survivors;
        expected.push(newest);
        assert_eq!(drain_ids(&mut manager), expected);
    }
}

/// Seven independent negative premises, preserving all other conditions.
fn negative_facts() -> [ReplacementFacts; 7] {
    [
        ReplacementFacts { purpose_fully_replaced: false, ..replaceable() },
        ReplacementFacts { result_fully_replaced: false, ..replaceable() },
        ReplacementFacts { complete_input: false, ..replaceable() },
        ReplacementFacts { depends_on_prior_result: true, ..replaceable() },
        ReplacementFacts { requires_individual_execution: true, ..replaceable() },
        ReplacementFacts { requires_result_retention: true, ..replaceable() },
        ReplacementFacts { has_other_dependents: true, ..replaceable() },
    ]
}

/// RV-P1-UT-023: Each failed condition alone prevents waiting replacement.
/// A larger request ID, same case, or other six true conditions are not enough.
#[test]
fn rv_p1_ut_023_each_replacement_condition_is_required() {
    for (index, facts) in negative_facts().into_iter().enumerate() {
        let mut manager = RequestManager::default();
        enqueue(&mut manager, 1, &[]);
        let effect = manager.enqueue(request(99), |earlier, later| {
            assert_eq!((earlier.id, later.id), (1, 99));
            facts
        }).unwrap();
        assert!(effect.discarded_ids.is_empty(), "condition {index}");
        assert_eq!(effect.cancel_running, None);
        assert_eq!(manager.pending_count(), 2);
        assert_eq!(drain_ids(&mut manager), vec![1, 99]);
    }
    // Positive control: the same pair with all conditions satisfied.
    let mut manager = RequestManager::default();
    enqueue(&mut manager, 1, &[]);
    let effect = enqueue(&mut manager, 99, &[1]);
    assert_eq!(effect.discarded_ids, vec![1]);
    assert_eq!(drain_ids(&mut manager), vec![99]);
}

/// RV-P1-UT-024: Every nonempty subset of four waiting entries can be removed
/// independently, and the unaffected entries retain their relative order.
#[test]
fn rv_p1_ut_024_replace_arbitrary_fifo_positions() {
    let pending = [8_u64, 4, 6, 2];
    for mask in 1_u8..16 {
        let mut manager = RequestManager::default();
        for id in pending {
            enqueue(&mut manager, id, &[]);
        }
        let mut replaced = Vec::new();
        let mut survivors = Vec::new();
        for (index, id) in pending.into_iter().enumerate() {
            if mask & (1_u8 << index) != 0 { replaced.push(id); }
            else { survivors.push(id); }
        }

        let effect = enqueue(&mut manager, 100, &replaced);
        assert_eq!(effect.discarded_ids, replaced, "mask {mask}");
        assert_eq!(effect.cancel_running, None);
        assert_eq!(manager.pending_count(), survivors.len() + 1);
        survivors.push(100);
        assert_eq!(drain_ids(&mut manager), survivors, "mask {mask}");
    }
}

/// RV-P1-UT-025: Cancellation targets the running request only when fully
/// replaceable. Pending removal and active cancellation are independent.
#[test]
fn rv_p1_ut_025_running_cancellation_requires_full_replacement() {
    let variants = std::iter::once((true, replaceable()))
        .chain(negative_facts().into_iter().map(|facts| (false, facts)));
    for (active_replaceable, facts) in variants {
        for discard_waiting in [false, true] {
            let mut manager = RequestManager::default();
            enqueue(&mut manager, 1, &[]);
            let running = manager.dispatch_next().unwrap();
            enqueue(&mut manager, 2, &[]);
            let effect = manager.enqueue(request(3), |earlier, later| {
                assert_eq!(later.id, 3);
                match earlier.id {
                    1 => facts,
                    2 if discard_waiting => replaceable(),
                    2 => unrelated(),
                    _ => panic!("unexpected existing request"),
                }
            }).unwrap();

            assert_eq!(effect.cancel_running, active_replaceable.then_some(1));
            assert_eq!(running.cancel.load(Ordering::Acquire), active_replaceable);
            assert_eq!(effect.discarded_ids, if discard_waiting { vec![2] } else { vec![] });
            // Setting the flag is not a terminal notification, so nothing
            // can be dispatched until actual terminal bookkeeping completes.
            assert!(manager.dispatch_next().is_none());
            assert!(manager.finish_active(1));
            let expected = if discard_waiting { vec![3] } else { vec![2, 3] };
            assert_eq!(drain_ids(&mut manager), expected);
        }
    }
}
