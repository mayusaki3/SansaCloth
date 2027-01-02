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

/// A distinct case for testing result identity independently of Request ID.
fn different_request(id: u64) -> Request {
    let mut result = request(id);
    result.case = CaseDescriptor::Gsr007l(Gsr007lCaseDescriptor {
        fixture: GsrFixtureKind::ConcaveDeep,
        support_layout: GravitySupportLayout::OneEdge,
        gravity: GravityCase::Off,
        conformity: ConformityCase::C1,
    });
    result
}

/// Unit tests observe the actual notification-admission boundary without
/// constructing a fake Solver result. The caller keeps the original payload.
fn started(manager: &mut RequestManager, id: u64) {
    assert_eq!(manager.receive_notice(super::NoticeHeader::Started(id)),
        super::NoticeEffect::Started(id));
}

/// Constructs the identity portion of a real Completed notification.
fn completion(request: &Request) -> super::NoticeHeader {
    super::NoticeHeader::Completed { request_id: request.id, case: request.case }
}

/// Expected adoption effect includes both Case and Request identities.
fn adoption(request: &Request) -> super::NoticeEffect {
    super::NoticeEffect::AdoptCompleted { request_id: request.id, case: request.case }
}

/// RV-P1-UT-026: A superseded Completed cannot be adopted just because
/// cooperative cancellation lost the race. Late duplicates and premature
/// future-request notifications are not allowed to affect the active slot.
#[test]
fn rv_p1_ut_026_superseded_completion_is_never_adopted() {
    use super::{CancelReason, NoticeEffect as E, NoticeHeader as N};

    for cancellation_succeeded in [false, true] {
        for late_old_duplicate in [false, true] {
            let mut manager = RequestManager::default();
            enqueue(&mut manager, 1, &[]);
            let old = manager.dispatch_next().unwrap();
            started(&mut manager, 1);

            let new = different_request(2);
            assert_eq!(manager.enqueue(new, |_, _| replaceable()).unwrap().cancel_running, Some(1));
            assert!(old.cancel.load(Ordering::Acquire));
            assert!(manager.dispatch_next().is_none());
            // The future request has not been dispatched yet.
            assert_eq!(manager.receive_notice(completion(&different_request(2))), E::Ignored);
            assert_eq!(manager.active_id(), Some(1));

            let old_terminal = if cancellation_succeeded {
                N::Cancelled(1)
            } else {
                completion(&old.request)
            };
            let expected = if cancellation_succeeded {
                E::Cancelled { request_id: 1, reason: Some(CancelReason::Replacement) }
            } else {
                E::DiscardedCompleted { request_id: 1, case: old.request.case }
            };
            assert_eq!(manager.receive_notice(old_terminal), expected);

            let new = manager.dispatch_next().unwrap();
            assert_eq!(new.request.id, 2);
            assert_eq!(new.request.case, different_request(2).case);
            started(&mut manager, 2);
            if !late_old_duplicate {
                assert_eq!(manager.receive_notice(completion(&old.request)), E::Ignored);
                assert_eq!(manager.active_id(), Some(2));
            }
            assert_eq!(manager.receive_notice(completion(&new.request)), adoption(&new.request));
            if late_old_duplicate {
                assert_eq!(manager.receive_notice(completion(&old.request)), E::Ignored);
            }
            assert!(manager.active_id().is_none());
            assert!(manager.dispatch_next().is_none());
        }
    }

    // Control: before replacement is accepted, the old result is legitimate.
    let mut manager = RequestManager::default();
    enqueue(&mut manager, 1, &[]);
    let old = manager.dispatch_next().unwrap();
    started(&mut manager, 1);
    assert_eq!(manager.receive_notice(completion(&old.request)), adoption(&old.request));
    enqueue(&mut manager, 2, &[1]);
    let next = manager.dispatch_next().unwrap();
    started(&mut manager, 2);
    assert_eq!(manager.receive_notice(completion(&next.request)), adoption(&next.request));
}

/// RV-P1-UT-027: Retained requests are not discarded by latest-ID logic.
/// Test distinct and identical cases; the Request ID remains the identity.
#[test]
fn rv_p1_ut_027_required_completion_is_adopted_with_later_request_pending() {
    for same_case in [false, true] {
        let mut manager = RequestManager::default();
        enqueue(&mut manager, 1, &[]);
        let old = manager.dispatch_next().unwrap();
        started(&mut manager, 1);
        let later = if same_case { request(2) } else { different_request(2) };
        let effect = manager.enqueue(later, |_, _| ReplacementFacts {
            requires_result_retention: true, ..replaceable()
        }).unwrap();
        assert_eq!(effect.cancel_running, None);
        assert!(!old.cancel.load(Ordering::Acquire));
        assert_eq!(manager.receive_notice(completion(&old.request)), adoption(&old.request));
        let next = manager.dispatch_next().unwrap();
        assert_eq!(next.request.id, 2);
        started(&mut manager, 2);
        assert_eq!(manager.receive_notice(completion(&next.request)), adoption(&next.request));
    }
}

/// RV-P1-UT-028: Abnormal, foreign, duplicate, and mismatched-case notices
/// do not adopt a result, free a different active slot, or hide a failure.
#[test]
fn rv_p1_ut_028_invalid_and_abnormal_notifications_are_not_success() {
    use super::{NoticeEffect as E, NoticeHeader as N};

    for failed in [false, true] {
        let mut manager = RequestManager::default();
        enqueue(&mut manager, 1, &[]);
        let active = manager.dispatch_next().unwrap();
        started(&mut manager, 1);
        enqueue(&mut manager, 2, &[]);

        for notice in [
            N::Started(99), N::Progress(99), N::Cancelled(99), N::Failed(99),
            completion(&request(99)), completion(&request(2)),
            // Even a matching Request ID cannot legitimize a different Case.
            completion(&different_request(1)),
        ] {
            assert_eq!(manager.receive_notice(notice), E::Ignored);
            assert_eq!(manager.active_id(), Some(1));
            assert!(manager.dispatch_next().is_none());
        }

        let terminal = if failed { N::Failed(1) } else { N::Cancelled(1) };
        let expected = if failed { E::Failed(1) }
            else { E::Cancelled { request_id: 1, reason: None } };
        assert_eq!(manager.receive_notice(terminal), expected);
        let next = manager.dispatch_next().unwrap();
        started(&mut manager, 2);
        for stale in [
            N::Started(1), N::Progress(1), N::Cancelled(1), N::Failed(1),
            completion(&active.request),
        ] {
            assert_eq!(manager.receive_notice(stale), E::Ignored);
            assert_eq!(manager.active_id(), Some(2));
            assert!(manager.dispatch_next().is_none());
        }
        assert_eq!(manager.receive_notice(completion(&next.request)), adoption(&next.request));
        assert_eq!(manager.receive_notice(completion(&next.request)), E::Ignored);
        assert_eq!(manager.active_id(), None);
    }

    // A replaced request can still fail before cooperative cancellation
    // takes effect. Report its failure, without accepting any result.
    let mut manager = RequestManager::default();
    enqueue(&mut manager, 1, &[]);
    let old = manager.dispatch_next().unwrap();
    started(&mut manager, 1);
    enqueue(&mut manager, 2, &[1]);
    assert!(old.cancel.load(Ordering::Acquire));
    assert_eq!(manager.receive_notice(N::Failed(1)), E::Failed(1));
    let next = manager.dispatch_next().unwrap();
    assert_eq!(next.request.id, 2);
    started(&mut manager, 2);
    assert_eq!(manager.receive_notice(completion(&next.request)), adoption(&next.request));
}

/// RV-P1-UT-029: Sending, Started and Progress cannot release the slot.
/// Only an admitted terminal releases it. Shutdown and Stopped are distinct.
#[test]
fn rv_p1_ut_029_notification_state_transitions_gate_dispatch() {
    use super::{ExecutionState as S, NoticeEffect as E, NoticeHeader as N};

    let mut manager = RequestManager::default();
    assert_eq!(manager.execution_state(), S::Idle);
    enqueue(&mut manager, 1, &[]);
    enqueue(&mut manager, 2, &[]);
    let first = manager.dispatch_next().unwrap();
    assert_eq!(manager.execution_state(), S::Dispatched);
    assert_eq!(manager.active_id(), Some(1));
    assert!(manager.dispatch_next().is_none());
    started(&mut manager, 1);
    assert_eq!(manager.execution_state(), S::Running);
    for _ in 0..3 {
        assert_eq!(manager.receive_notice(N::Progress(1)), E::Progress(1));
        assert_eq!(manager.execution_state(), S::Running);
        assert!(manager.dispatch_next().is_none());
        assert_eq!(manager.pending_count(), 1);
    }
    assert_eq!(manager.receive_notice(completion(&first.request)), adoption(&first.request));
    assert_eq!(manager.execution_state(), S::Idle);
    let second = manager.dispatch_next().unwrap();
    assert_eq!(second.request.id, 2);
    assert_eq!(manager.execution_state(), S::Dispatched);
    started(&mut manager, 2);
    assert_eq!(manager.receive_notice(N::Failed(2)), E::Failed(2));
    assert_eq!(manager.execution_state(), S::Idle);
    assert!(manager.dispatch_next().is_none());

    assert!(manager.begin_shutdown().send_shutdown);
    assert_eq!(manager.execution_state(), S::Stopping);
    assert_eq!(manager.receive_notice(N::Stopped), E::Stopped);
    assert_eq!(manager.execution_state(), S::Stopped);
    assert_eq!(manager.receive_notice(N::Stopped), E::Ignored);
    assert!(manager.dispatch_next().is_none());
}

/// RV-P1-UT-030: Replacement and shutdown are different cancellation
/// intentions. Tokens must not leak from one dispatched request to the next.
#[test]
fn rv_p1_ut_030_cancellation_tokens_are_request_local() {
    use std::sync::Arc;
    use super::{CancelReason, NoticeEffect as E, NoticeHeader as N};

    let mut manager = RequestManager::default();
    enqueue(&mut manager, 1, &[]);
    let first = manager.dispatch_next().unwrap();
    started(&mut manager, 1);
    assert_eq!(manager.active_cancel_reason(), None);
    assert!(!first.cancel.load(Ordering::Acquire));

    enqueue(&mut manager, 2, &[1]);
    assert!(first.cancel.load(Ordering::Acquire));
    assert_eq!(manager.active_cancel_reason(), Some(CancelReason::Replacement));
    assert_eq!(manager.receive_notice(N::Cancelled(1)),
        E::Cancelled { request_id: 1, reason: Some(CancelReason::Replacement) });
    let second = manager.dispatch_next().unwrap();
    started(&mut manager, 2);
    assert!(!Arc::ptr_eq(&first.cancel, &second.cancel));
    assert!(!second.cancel.load(Ordering::Acquire));
    assert_eq!(manager.active_cancel_reason(), None);

    let effect = manager.begin_shutdown();
    assert_eq!(effect.cancel_running, Some(2));
    assert!(second.cancel.load(Ordering::Acquire));
    assert!(first.cancel.load(Ordering::Acquire));
    assert_eq!(manager.active_cancel_reason(), Some(CancelReason::Shutdown));
    assert_eq!(manager.receive_notice(N::Cancelled(2)),
        E::Cancelled { request_id: 2, reason: Some(CancelReason::Shutdown) });
    assert!(manager.dispatch_next().is_none());
}

/// RV-P1-UT-031: Closing rejects new work, clears pending work, signals
/// the running token, and does not release the active slot prematurely.
/// A late successful result during shutdown is not a new normal result.
#[test]
fn rv_p1_ut_031_shutdown_rejects_new_work_and_drains_no_pending_work() {
    use super::{CancelReason, ExecutionState as S, NoticeEffect as E, NoticeHeader as N};

    // Idle, waiting-only, running, and running-with-replacement-pending.
    for (running, pending, replaced) in [
        (false, false, false), (false, true, false),
        (true, false, false), (true, true, false), (true, true, true),
    ] {
        let mut manager = RequestManager::default();
        let active = if running {
            enqueue(&mut manager, 1, &[]);
            let active = manager.dispatch_next().unwrap();
            started(&mut manager, 1);
            Some(active)
        } else { None };
        if pending {
            enqueue(&mut manager, 2, if replaced { &[1] } else { &[] });
            enqueue(&mut manager, 3, &[]);
        }
        let effect = manager.begin_shutdown();
        assert_eq!(effect.discarded_ids, if pending { vec![2, 3] } else { vec![] });
        assert_eq!(effect.cancel_running, running.then_some(1));
        assert!(effect.send_shutdown);
        assert_eq!(manager.execution_state(), S::Stopping);
        assert_eq!(manager.pending_count(), 0);
        assert!(manager.enqueue(request(4), |_, _| replaceable()).is_err());
        assert!(manager.dispatch_next().is_none());
        // Repeated shutdown cannot enqueue a second Shutdown or duplicate
        // the discarded IDs. Do not impose a new cancellation result.
        let again = manager.begin_shutdown();
        assert!(!again.send_shutdown);
        assert!(again.discarded_ids.is_empty());

        if let Some(active) = active {
            assert_eq!(manager.active_id(), Some(1));
            assert!(active.cancel.load(Ordering::Acquire));
            assert_eq!(manager.active_cancel_reason(), Some(CancelReason::Shutdown));
            // Test both possible terminal classes after shutdown. Replacement
            // followed by shutdown also uses the shutdown intention.
            if replaced {
                assert_eq!(manager.receive_notice(N::Cancelled(1)),
                    E::Cancelled { request_id: 1, reason: Some(CancelReason::Shutdown) });
            } else {
                assert_eq!(manager.receive_notice(completion(&active.request)),
                    E::DiscardedCompleted { request_id: 1, case: active.request.case });
            }
            assert_eq!(manager.active_id(), None);
            assert_eq!(manager.execution_state(), S::Stopping);
        }
        assert_eq!(manager.receive_notice(N::Stopped), E::Stopped);
        assert_eq!(manager.execution_state(), S::Stopped);
        assert!(manager.enqueue(request(5), |_, _| unrelated()).is_err());
        assert!(manager.dispatch_next().is_none());
    }
}
