//! Reference Viewer Phase 1 Worker/GUI integration contract tests.
//!
//! Register with `#[cfg(test)] mod worker_tests;` in execution.rs.
//! Use the actual Worker and case execution API, without opening a window.
//! Test-only observation and gates do not replace the Solver or invent results.
//! Timeouts are deadlock guards only, never performance acceptance criteria.

use std::{
    sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering}, mpsc::{self, Receiver, Sender}},
    thread::{self, ThreadId},
    time::{Duration, Instant},
};

use sansacloth_reference::{
    GravitySupportLayout,
    validation::{
        BasicCaseDescriptor, CaseDescriptor, CaseExecutionOutcome, ConformityCase, GravityCase,
        Gsr007lCaseDescriptor, GsrFixtureKind, ValidationCaseResult, execute_case,
    },
};
use sansacloth_fixture::exchange::BasicExchangeScenario;

use super::{
    CommandObservation, ExecutionController, ExecutionTestHooks, NoticeEffect, ProgressInfo,
    ReceivedNotice, ReplacementFacts, Request, WorkerNotification, WorkerTestEvent,
};

const GUARD: Duration = Duration::from_secs(30);

/// Creates complete Basic or GSR input descriptors independently of the Worker.
fn request(id: u64, basic: bool) -> Request {
    let case = if basic {
        CaseDescriptor::Basic(BasicCaseDescriptor {
            scenario: BasicExchangeScenario::Sr003ConvexSide,
            gravity: GravityCase::On,
            conformity: ConformityCase::C05,
        })
    } else {
        CaseDescriptor::Gsr007l(Gsr007lCaseDescriptor {
            fixture: GsrFixtureKind::ConcaveShallow,
            support_layout: GravitySupportLayout::BothEdges,
            gravity: GravityCase::On,
            conformity: ConformityCase::C1,
        })
    };
    Request { id, case }
}

/// Pairwise condition facts for explicitly declared test replacement premises.
/// The production RequestManager still performs the actual decision.
fn facts(replaced: bool) -> ReplacementFacts {
    ReplacementFacts {
        purpose_fully_replaced: replaced,
        result_fully_replaced: replaced,
        complete_input: true,
        depends_on_prior_result: false,
        requires_individual_execution: false,
        requires_result_retention: false,
        has_other_dependents: false,
    }
}

/// Worker operation and actual GUI command-send observations.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Trace {
    Command(CommandObservation),
    Worker(WorkerTestEvent),
}

/// Transport probe with a single optional gate after the worker commits to
/// executing a Strip, immediately before returning Continue to the case API.
struct Harness {
    controller: ExecutionController,
    trace: Arc<Mutex<Vec<Trace>>>,
    event_rx: Receiver<WorkerTestEvent>,
    wake_rx: Receiver<()>,
    wake_count: Arc<AtomicUsize>,
    release: Option<Sender<()>>,
}

impl Harness {
    /// Starts the actual Worker with optional gate; dropping the sender
    /// releases a gate even if an assertion unwinds the test.
    fn spawn(gate: Option<(u64, u64)>) -> Self {
        let trace = Arc::new(Mutex::new(Vec::new()));
        let (event_tx, event_rx) = mpsc::channel();
        let (wake_tx, wake_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let wake_count = Arc::new(AtomicUsize::new(0));
        let wake_counter = Arc::clone(&wake_count);
        let worker_trace = Arc::clone(&trace);
        let command_trace = Arc::clone(&trace);
        let hooks = ExecutionTestHooks {
            worker_event: Some(Box::new(move |event: WorkerTestEvent| {
                worker_trace.lock().unwrap().push(Trace::Worker(event.clone()));
                let _ = event_tx.send(event.clone());
                if let WorkerTestEvent::BeforeStrip { request_id, strip_id } = event {
                    if gate == Some((request_id, strip_id)) {
                        // A timeout or dropped sender releases the test gate.
                        // Never indefinitely block teardown on a broken test.
                        match release_rx.recv_timeout(GUARD) {
                            Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => {},
                            Err(mpsc::RecvTimeoutError::Timeout) => panic!("test gate timed out"),
                        }
                    }
                }
            })),
            command_sent: Some(Box::new(move |command| {
                command_trace.lock().unwrap().push(Trace::Command(command));
            })),
            ..Default::default()
        };
        let controller = ExecutionController::spawn_with_test_hooks(
            Arc::new(move || {
                wake_counter.fetch_add(1, Ordering::SeqCst);
                let _ = wake_tx.send(());
            }), hooks,
        ).expect("start Worker");
        Self { controller, trace, event_rx, wake_rx, wake_count, release: Some(release_tx) }
    }

    /// Registers through the real GUI-facing request coordinator.
    fn enqueue(&mut self, request: Request, replaced: &[u64]) -> super::EnqueueEffect {
        self.controller.enqueue(request, |earlier, _| facts(replaced.contains(&earlier.id)))
            .expect("request accepted")
    }

    /// Waits for an actual Worker observation, with a bounded deadlock guard.
    fn wait_event(&self, mut predicate: impl FnMut(&WorkerTestEvent) -> bool) {
        let deadline = Instant::now() + GUARD;
        loop {
            let event = self.event_rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .expect("Worker observation before guard");
            if predicate(&event) { return; }
        }
    }

    /// Releases the committed Strip boundary, or fails if already released.
    fn release_gate(&mut self) {
        self.release.take().expect("one release").send(()).expect("gate waiting");
    }

    /// Reads one snapshot of actual send/operation observations.
    fn trace(&self) -> Vec<Trace> {
        self.trace.lock().unwrap().clone()
    }

    /// Drains via the actual nonblocking GUI receive method. Wakes are hints;
    /// read until the matching terminal is received, not until a fixed delay.
    fn receive_terminal(&mut self, id: u64) -> Vec<ReceivedNotice> {
        let deadline = Instant::now() + GUARD;
        let mut all = Vec::new();
        loop {
            all.extend(self.controller.poll_notifications().expect("GUI poll"));
            if all.iter().any(|notice| is_terminal(&notice.notification, id)) {
                return all;
            }
            self.wake_rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .expect("terminal notification before guard");
        }
    }

    /// Stops and joins the real Worker on the ordinary idle shutdown path.
    /// The Stopped observation is consumed before the potentially blocking join.
    fn shutdown(mut self) -> Vec<Trace> {
        drop(self.release.take());
        self.controller.begin_shutdown().expect("shutdown");
        let deadline = Instant::now() + GUARD;
        loop {
            let notices = self.controller.poll_notifications().expect("shutdown poll");
            if notices.iter().any(|n| matches!(&n.notification, WorkerNotification::Stopped)) {
                break;
            }
            self.wake_rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .expect("Stopped before guard");
        }
        self.controller.join().expect("Worker joined");
        self.trace()
    }
}

impl Drop for Harness {
    /// Ensure assertion failures do not leave a test gate held during teardown.
    fn drop(&mut self) { drop(self.release.take()); }
}

/// All terminal classifications, independent of GUI admission outcome.
fn is_terminal(notification: &WorkerNotification, id: u64) -> bool {
    match notification {
        WorkerNotification::Completed { request_id, .. }
        | WorkerNotification::Cancelled { request_id }
        | WorkerNotification::Failed { request_id, .. } => *request_id == id,
        _ => false,
    }
}

/// Extracts the sole successful result; errors/cancellations are not success.
fn completed(notices: &[ReceivedNotice], id: u64, case: CaseDescriptor) -> &ValidationCaseResult {
    let terminals: Vec<_> = notices.iter().filter(|n| is_terminal(&n.notification, id)).collect();
    assert_eq!(terminals.len(), 1);
    let notice = terminals[0];
    assert_eq!(notice.effect, NoticeEffect::AdoptCompleted { request_id: id, case });
    let WorkerNotification::Completed { result, .. } = &notice.notification else {
        panic!("expected real Completed");
    };
    assert_eq!(result.input.case, case);
    result
}

/// All actual Execute sends and Worker request entries in their respective order.
fn assert_executed(trace: &[Trace], expected: &[u64]) {
    let sent: Vec<_> = trace.iter().filter_map(|e| match e {
        Trace::Command(CommandObservation::Execute(id)) => Some(*id), _ => None,
    }).collect();
    let entered: Vec<_> = trace.iter().filter_map(|e| match e {
        Trace::Worker(WorkerTestEvent::RequestStarted { request_id, thread_id }) =>
            Some((*request_id, *thread_id)),
        _ => None,
    }).collect();
    assert_eq!(sent, expected);
    assert_eq!(entered.iter().map(|(id, _)| *id).collect::<Vec<_>>(), expected);
    let worker: ThreadId = entered[0].1;
    assert_ne!(worker, thread::current().id(), "dedicated Worker");
    assert!(entered.iter().all(|(_, id)| *id == worker));
    let mut active = None;
    let mut completed_ids = Vec::new();
    for event in trace {
        match event {
            Trace::Worker(WorkerTestEvent::RequestStarted { request_id, .. }) => {
                assert!(active.replace(*request_id).is_none(), "overlapping requests");
            }
            Trace::Worker(WorkerTestEvent::TerminalSent { request_id }) => {
                assert_eq!(active.take(), Some(*request_id));
                completed_ids.push(*request_id);
            }
            _ => {}
        }
    }
    assert!(active.is_none());
    assert_eq!(completed_ids, expected);
}

/// RV-P1-IT-013: FIFO sends one request at a time to the same dedicated
/// Worker. A terminal queued in the channel is not yet a GUI receipt.
#[test]
fn rv_p1_it_013_single_worker_serial_fifo() {
    let mut h = Harness::spawn(None);
    for (id, basic) in [(1, true), (2, false), (3, true)] {
        h.enqueue(request(id, basic), &[]);
    }
    for (id, basic) in [(1, true), (2, false), (3, true)] {
        assert_eq!(h.controller.dispatch_ready().unwrap(), Some(id));
        h.wait_event(|e| matches!(e, WorkerTestEvent::TerminalSent { request_id } if *request_id == id));
        // Worker has sent its terminal but GUI has not polled it.
        assert_eq!(h.controller.dispatch_ready().unwrap(), None);
        let notices = h.receive_terminal(id);
        completed(&notices, id, request(id, basic).case);
    }
    assert_eq!(h.controller.dispatch_ready().unwrap(), None);
    assert_executed(&h.shutdown(), &[1, 2, 3]);
}

/// RV-P1-IT-014: Normal Basic/GSR use one notification channel. Validate
/// Started, successful Strip order, terminal uniqueness, payload and identity.
#[test]
fn rv_p1_it_014_worker_notification_and_result_payload() {
    let mut h = Harness::spawn(None);
    for (id, basic, count) in [(1, true, 7), (2, false, 1)] {
        let wake_before = h.wake_count.load(Ordering::SeqCst);
        let req = request(id, basic);
        let case = req.case;
        h.enqueue(req, &[]);
        assert_eq!(h.controller.dispatch_ready().unwrap(), Some(id));
        let notices = h.receive_terminal(id);
        h.wait_event(|e| matches!(e, WorkerTestEvent::TerminalSent { request_id } if *request_id == id));
        assert_eq!(h.wake_count.load(Ordering::SeqCst) - wake_before, notices.len(),
            "every sent notice, including terminal, requests repaint");
        assert!(matches!(&notices.first().unwrap().notification,
            WorkerNotification::Started { request_id } if *request_id == id));
        assert_eq!(notices.iter().filter(|n| matches!(&n.notification,
            WorkerNotification::Started { request_id } if *request_id == id)).count(), 1);
        let mut started_strips = Vec::new();
        let mut completed_strips = Vec::new();
        for n in &notices[1..notices.len()-1] {
            let WorkerNotification::Progress { request_id, progress } = &n.notification else {
                panic!("only progress between Started and terminal");
            };
            assert_eq!(*request_id, id);
            assert_eq!(n.effect, NoticeEffect::Progress(id));
            // Typed, lightweight progress metadata; no Debug payload.
            match progress {
                ProgressInfo::StripStarted { strip_id } => started_strips.push(*strip_id),
                ProgressInfo::StripCompleted { strip_id } => {
                    assert_eq!(started_strips.last(), Some(strip_id));
                    completed_strips.push(*strip_id);
                }
                _ => {}
            }
        }
        assert_eq!(started_strips, (0..count).collect::<Vec<_>>());
        assert_eq!(completed_strips, (0..count).collect::<Vec<_>>());
        assert!(is_terminal(&notices.last().unwrap().notification, id));
        let actual = completed(&notices, id, case);
        let CaseExecutionOutcome::Completed(expected) = execute_case(&case, None) else {
            panic!("direct case baseline failed");
        };
        assert_eq!(actual.input.as_ref(), expected.input.as_ref());
        assert_eq!(actual.strips.len(), expected.strips.len());
        for (a, b) in actual.strips.iter().zip(&expected.strips) {
            assert_eq!(a.strip_id, b.strip_id);
            assert_eq!(a.points, b.points);
            assert_eq!(a.debug, b.debug);
        }
    }
    assert_executed(&h.shutdown(), &[1, 2]);
}

/// RV-P1-IT-015: GUI poll returns while the committed Strip is gated.
/// The gate is released only after GUI poll and request registration return.
#[test]
fn rv_p1_it_015_nonblocking_gui_and_notification_wakes() {
    let mut h = Harness::spawn(Some((1, 0)));
    let case = request(1, true).case;
    h.enqueue(request(1, true), &[]);
    assert_eq!(h.controller.dispatch_ready().unwrap(), Some(1));
    h.wait_event(|e| matches!(e, WorkerTestEvent::BeforeStrip { request_id: 1, strip_id: 0 }));
    h.wake_rx.recv_timeout(GUARD).expect("notification causes repaint wake");
    let initial = h.controller.poll_notifications().expect("returns while Worker is gated");
    assert!(!initial.is_empty());
    assert!(initial.iter().all(|n| !is_terminal(&n.notification, 1)));
    assert!(initial.iter().any(|n| matches!(&n.notification,
        WorkerNotification::Progress { request_id: 1, progress: ProgressInfo::StripStarted { strip_id: 0 } })));
    while h.wake_rx.try_recv().is_ok() {}
    assert!(h.controller.poll_notifications().unwrap().is_empty());
    assert!(h.wake_rx.try_recv().is_err(), "empty poll must not request a repaint");
    h.enqueue(request(2, false), &[]);
    assert_eq!(h.controller.dispatch_ready().unwrap(), None);
    assert!(!h.trace().iter().any(|e| matches!(e,
        Trace::Worker(WorkerTestEvent::AfterStrip { request_id: 1, strip_id: 0 }))));
    h.release_gate();
    // Strip progress after release must wake the GUI; the terminal is
    // then received through the same nonblocking polling path.
    h.wake_rx.recv_timeout(GUARD).expect("progress/terminal wake");
    let rest = h.receive_terminal(1);
    completed(&rest, 1, case);
    assert_eq!(h.controller.dispatch_ready().unwrap(), Some(2));
    completed(&h.receive_terminal(2), 2, request(2, false).case);
    assert_executed(&h.shutdown(), &[1, 2]);
}

/// RV-P1-IT-016: R1 is retained while R4 fully replaces waiting R2 and R3.
/// Observe real command sends and actual Worker execution, not just FIFO size.
#[test]
fn rv_p1_it_016_discarded_pending_requests_never_execute() {
    let mut h = Harness::spawn(Some((1, 0)));
    h.enqueue(request(1, true), &[]);
    assert_eq!(h.controller.dispatch_ready().unwrap(), Some(1));
    h.wait_event(|e| matches!(e, WorkerTestEvent::BeforeStrip { request_id: 1, strip_id: 0 }));
    h.enqueue(request(2, false), &[]);
    h.enqueue(request(3, true), &[]);
    let effect = h.enqueue(request(4, false), &[2, 3]);
    assert_eq!(effect.discarded_ids, vec![2, 3]);
    assert_eq!(effect.cancel_running, None);
    assert_eq!(h.controller.dispatch_ready().unwrap(), None);
    h.release_gate();
    completed(&h.receive_terminal(1), 1, request(1, true).case);
    assert_eq!(h.controller.dispatch_ready().unwrap(), Some(4));
    completed(&h.receive_terminal(4), 4, request(4, false).case);
    assert_eq!(h.controller.dispatch_ready().unwrap(), None);
    let trace = h.shutdown();
    assert_executed(&trace, &[1, 4]);
    assert_eq!(trace.iter().filter(|e| matches!(e,
        Trace::Worker(WorkerTestEvent::AfterStrip { request_id: 1, .. }))).count(), 7);
    assert_eq!(trace.iter().filter(|e| matches!(e,
        Trace::Worker(WorkerTestEvent::AfterStrip { request_id: 4, .. }))).count(), 1);
}
