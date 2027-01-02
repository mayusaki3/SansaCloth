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
        ExecutionFailure, ExecutionFailureKind, InputErrorKind, NonFiniteDiagnostic, NonFiniteStage,
        Gsr007lCaseDescriptor, GsrFixtureKind, ValidationCaseResult, execute_case, generate_input, validate_input,
    },
};
use sansacloth_fixture::exchange::BasicExchangeScenario;

use super::{
    CommandObservation, ExecutionController, ExecutionTestHooks, NoticeEffect, ProgressInfo,
    ReceivedNotice, ReplacementFacts, Request, TransportError, WorkerFailure, WorkerNotification, WorkerTestEvent,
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

/// Test-only synchronization targets. BeforeTerminal is after the actual
/// case outcome is fixed, but before the terminal is sent to the GUI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gate {
    BeforeStrip { request_id: u64, strip_id: u64 },
    BeforeTerminal { request_id: u64 },
    TerminalSent { request_id: u64 },
}

impl Gate {
    /// Matches an observed operation, not an artificial delay.
    fn matches(self, event: &WorkerTestEvent) -> bool {
        match (self, event) {
            (Self::BeforeStrip { request_id: a, strip_id: x },
                WorkerTestEvent::BeforeStrip { request_id: b, strip_id: y }) =>
                    a == *b && x == *y,
            (Self::BeforeTerminal { request_id: a },
                WorkerTestEvent::BeforeTerminal { request_id: b }) => a == *b,
            (Self::TerminalSent { request_id: a },
                WorkerTestEvent::TerminalSent { request_id: b }) => a == *b,
            _ => false,
        }
    }
}

/// Test-only failure modes at the Worker transport boundary. Case errors
/// exercise propagation of typed failure payloads, not the reference
/// crate's already separately specified fault detection (IT-006–012).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    InputGeneration,
    InputValidation,
    QueryPreparation,
    StripExecution,
    NonFiniteResult,
    RequestPanic,
    WorkerExit,
    WorkerExitAfterTerminal,
}

/// Builds an owned diagnostic fixture using existing input/output structures.
/// In the nonfinite case the baseline Debug is obtained from a real case
/// execution, copied, and perturbed only for the transport test.
fn failure_fixture(case: CaseDescriptor, fault: Fault) -> ExecutionFailure {
    let mut failure = ExecutionFailure {
        kind: match fault {
            Fault::InputGeneration => ExecutionFailureKind::InputGeneration,
            Fault::InputValidation => ExecutionFailureKind::InputValidation,
            Fault::QueryPreparation => ExecutionFailureKind::QueryPreparation,
            Fault::StripExecution => ExecutionFailureKind::StripExecution,
            Fault::NonFiniteResult => ExecutionFailureKind::NonFiniteResult,
            _ => unreachable!("not a typed case failure"),
        },
        case,
        strip_id: None,
        input_error: None,
        nonfinite: None,
        abnormal_strip: None,
    };
    match fault {
        Fault::InputGeneration | Fault::InputValidation => {
            let original = generate_input(&case).expect("valid fixture input");
            let mut invalid = original.as_ref().clone();
            invalid.strips[0].solver_input.surface_references[0].u = f64::NAN;
            let error = validate_input(&invalid).expect_err("invalid reference");
            assert_eq!(error.kind, InputErrorKind::InvalidSurfaceReference);
            failure.strip_id = error.strip_id;
            failure.input_error = Some(error);
        }
        Fault::QueryPreparation => {}
        Fault::StripExecution => failure.strip_id = Some(0),
        Fault::NonFiniteResult => {
            let CaseExecutionOutcome::Completed(mut baseline) = execute_case(&case, None) else {
                panic!("valid baseline");
            };
            let mut strip = baseline.strips.remove(0);
            let index = strip.points.len() / 2;
            strip.debug.final_result.separation_m[index] = f64::from_bits(0x7ff8_0000_0000_0042);
            strip.debug.initial_positions_m[0].x = -0.0;
            failure.strip_id = Some(strip.strip_id);
            failure.nonfinite = Some(NonFiniteDiagnostic {
                stage: NonFiniteStage::Final,
                strip_id: strip.strip_id,
                stable_id: strip.points[index].stable_id,
                field: "separation_m".into(),
            });
            failure.abnormal_strip = Some(strip.into());
        }
        _ => unreachable!(),
    }
    failure
}

/// Transport probe with a single optional test-only gate.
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
        Self::spawn_at(gate.map(|(request_id, strip_id)| Gate::BeforeStrip { request_id, strip_id }))
    }

    /// Starts the same real Worker with a selected operation-boundary gate.
    fn spawn_at(gate: Option<Gate>) -> Self {
        Self::spawn_with_fault(gate, None)
    }

    /// Adds a fault confined to request 1; subsequent requests use the real
    /// case execution path. No test hook creates a successful case outcome.
    fn spawn_with_fault(gate: Option<Gate>, fault: Option<Fault>) -> Self {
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
                if gate.is_some_and(|target| target.matches(&event)) {
                    // A dropped sender releases the gate during teardown.
                    // A timeout is a test failure, not a successful release.
                    match release_rx.recv_timeout(GUARD) {
                        Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => {},
                        Err(mpsc::RecvTimeoutError::Timeout) => panic!("test gate timed out"),
                    }
                }
                // The first panic is inside the request's catch_unwind;
                // the second is after it, during the real thread send path.
                if fault == Some(Fault::RequestPanic) && matches!(event,
                    WorkerTestEvent::BeforeStrip { request_id: 1, strip_id: 0 }) {
                    panic!("RV-P1-IT-022 request-local panic");
                }
                if fault == Some(Fault::WorkerExit) && matches!(event,
                    WorkerTestEvent::BeforeTerminal { request_id: 1 }) {
                    panic!("RV-P1-IT-023 worker transport panic");
                }
                if fault == Some(Fault::WorkerExitAfterTerminal) && matches!(event,
                    WorkerTestEvent::TerminalSent { request_id: 1 }) {
                    panic!("RV-P1-IT-027 worker transport panic after terminal");
                }
            })),
            case_failure: Some(Box::new(move |request: &Request| {
                match fault {
                    Some(f @ (Fault::InputGeneration | Fault::InputValidation |
                        Fault::QueryPreparation | Fault::StripExecution | Fault::NonFiniteResult))
                        if request.id == 1 => Some(failure_fixture(request.case, f)),
                    _ => None,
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

/// Verifies the exact before/after order of actual committed Strip calls.
/// AfterStrip must be observed after a successful returned Debug, even when
/// the StripCompleted callback returns Cancel and suppresses case completion.
fn assert_strip_prefix(trace: &[Trace], id: u64, count: u64) {
    let actual: Vec<_> = trace.iter().filter_map(|event| match event {
        Trace::Worker(WorkerTestEvent::BeforeStrip { request_id, strip_id })
            if *request_id == id => Some((true, *strip_id)),
        Trace::Worker(WorkerTestEvent::AfterStrip { request_id, strip_id })
            if *request_id == id => Some((false, *strip_id)),
        _ => None,
    }).collect();
    let expected: Vec<_> = (0..count).flat_map(|strip| [(true, strip), (false, strip)]).collect();
    assert_eq!(actual, expected, "actual Strip execution for request {id}");
}

/// Requires precisely one actual cancellation terminal with no normal result.
fn cancelled(notices: &[ReceivedNotice], id: u64) {
    use super::CancelReason;
    let terminals: Vec<_> = notices.iter().filter(|n| is_terminal(&n.notification, id)).collect();
    assert_eq!(terminals.len(), 1);
    let terminal = terminals[0];
    assert!(matches!(&terminal.notification,
        WorkerNotification::Cancelled { request_id } if *request_id == id));
    assert_eq!(terminal.effect,
        NoticeEffect::Cancelled { request_id: id, reason: Some(CancelReason::Replacement) });
}

/// Completes a committed Strip then checks the next cancellation boundary.
/// The gate is after the Continue decision so the in-flight Strip must run.
fn assert_replacement_at_strip(basic: bool, strip_id: u64) {
    let mut h = Harness::spawn(Some((1, strip_id)));
    h.enqueue(request(1, basic), &[]);
    assert_eq!(h.controller.dispatch_ready().unwrap(), Some(1));
    h.wait_event(|e| matches!(e, WorkerTestEvent::BeforeStrip { request_id: 1, strip_id: s } if *s == strip_id));
    let effect = h.enqueue(request(2, !basic), &[1]);
    assert_eq!(effect.cancel_running, Some(1));
    assert!(effect.discarded_ids.is_empty());
    assert_eq!(h.controller.dispatch_ready().unwrap(), None);
    assert!(!h.trace().iter().any(|e| matches!(e,
        Trace::Worker(WorkerTestEvent::AfterStrip { request_id: 1, strip_id: s }) if *s == strip_id)));
    h.release_gate();

    // Even after the terminal has actually been sent, dispatch waits until
    // its receipt by GUI. Cancellation cannot release the slot by itself.
    h.wait_event(|e| matches!(e, WorkerTestEvent::TerminalSent { request_id: 1 }));
    assert_eq!(h.controller.dispatch_ready().unwrap(), None);
    cancelled(&h.receive_terminal(1), 1);
    assert_eq!(h.controller.dispatch_ready().unwrap(), Some(2));
    completed(&h.receive_terminal(2), 2, request(2, !basic).case);
    assert_eq!(h.controller.dispatch_ready().unwrap(), None);

    let trace = h.shutdown();
    assert_executed(&trace, &[1, 2]);
    assert_strip_prefix(&trace, 1, strip_id + 1);
    assert_strip_prefix(&trace, 2, if basic { 1 } else { 7 });
}

/// RV-P1-IT-017: First or middle Basic Strip completes, no later Strip runs.
#[test]
fn rv_p1_it_017_basic_cooperative_replacement() {
    for strip_id in [0, 3] {
        assert_replacement_at_strip(true, strip_id);
    }
}

/// RV-P1-IT-018: GSR cannot interrupt its one committed Strip. At the
/// returned Strip boundary the obsolete request is cancelled, not adopted.
#[test]
fn rv_p1_it_018_gsr_cooperative_replacement() {
    assert_replacement_at_strip(false, 0);
}

/// Each replacement condition is independently false, all others satisfied.
fn incomplete_replacement_facts() -> [ReplacementFacts; 7] {
    [
        ReplacementFacts { purpose_fully_replaced: false, ..facts(true) },
        ReplacementFacts { result_fully_replaced: false, ..facts(true) },
        ReplacementFacts { complete_input: false, ..facts(true) },
        ReplacementFacts { depends_on_prior_result: true, ..facts(true) },
        ReplacementFacts { requires_individual_execution: true, ..facts(true) },
        ReplacementFacts { requires_result_retention: true, ..facts(true) },
        ReplacementFacts { has_other_dependents: true, ..facts(true) },
    ]
}

/// RV-P1-IT-019: Every failed complete-replacement condition preserves the
/// running request and its result, even though a new request is queued.
#[test]
fn rv_p1_it_019_ineligible_replacement_continues_running_request() {
    for basic in [true, false] {
        for premise in incomplete_replacement_facts() {
            let mut h = Harness::spawn(Some((1, 0)));
            h.enqueue(request(1, basic), &[]);
            assert_eq!(h.controller.dispatch_ready().unwrap(), Some(1));
            h.wait_event(|e| matches!(e,
                WorkerTestEvent::BeforeStrip { request_id: 1, strip_id: 0 }));
            let effect = h.controller.enqueue(request(2, !basic), |earlier, later| {
                assert_eq!((earlier.id, later.id), (1, 2));
                premise
            }).expect("later request accepted");
            assert_eq!(effect.cancel_running, None);
            assert!(effect.discarded_ids.is_empty());
            assert_eq!(h.controller.dispatch_ready().unwrap(), None);
            h.release_gate();

            h.wait_event(|e| matches!(e, WorkerTestEvent::TerminalSent { request_id: 1 }));
            assert_eq!(h.controller.dispatch_ready().unwrap(), None);
            completed(&h.receive_terminal(1), 1, request(1, basic).case);
            assert_eq!(h.controller.dispatch_ready().unwrap(), Some(2));
            completed(&h.receive_terminal(2), 2, request(2, !basic).case);
            let trace = h.shutdown();
            assert_executed(&trace, &[1, 2]);
            assert_strip_prefix(&trace, 1, if basic { 7 } else { 1 });
            assert_strip_prefix(&trace, 2, if basic { 1 } else { 7 });
        }
    }
}

/// Requires an actual Completed payload that the GUI correctly did not
/// adopt. A real result is not equivalent to a displayed result.
fn discarded_completion(notices: &[ReceivedNotice], id: u64, case: CaseDescriptor) {
    let terminals: Vec<_> = notices.iter().filter(|n| is_terminal(&n.notification, id)).collect();
    assert_eq!(terminals.len(), 1);
    let terminal = terminals[0];
    assert_eq!(terminal.effect, NoticeEffect::DiscardedCompleted { request_id: id, case });
    let WorkerNotification::Completed { result, .. } = &terminal.notification else {
        panic!("expected actual obsolete Completed, not synthetic cancellation");
    };
    assert_eq!(result.input.case, case);
}

/// RV-P1-IT-020: Fix the race order using operation observations instead
/// of delays. A completed old case may be superseded before its terminal
/// is sent, after send but before receipt, or after legitimate receipt.
#[test]
fn rv_p1_it_020_terminal_race_cannot_overwrite_replacement() {
    for basic in [true, false] {
        for timing in 0..3 {
            let gate = (timing == 0).then_some(Gate::BeforeTerminal { request_id: 1 });
            let mut h = Harness::spawn_at(gate);
            let old_case = request(1, basic).case;
            let new_case = request(2, !basic).case;
            h.enqueue(request(1, basic), &[]);
            assert_eq!(h.controller.dispatch_ready().unwrap(), Some(1));

            if timing == 0 {
                h.wait_event(|e| matches!(e, WorkerTestEvent::BeforeTerminal { request_id: 1 }));
                assert!(!h.trace().iter().any(|e| matches!(e,
                    Trace::Worker(WorkerTestEvent::TerminalSent { request_id: 1 }))));
                assert_eq!(h.enqueue(request(2, !basic), &[1]).cancel_running, Some(1));
                assert_eq!(h.controller.dispatch_ready().unwrap(), None);
                h.release_gate();
            } else {
                h.wait_event(|e| matches!(e, WorkerTestEvent::TerminalSent { request_id: 1 }));
                if timing == 2 {
                    // Legitimate prior adoption; the new request has not yet
                    // been accepted. It will subsequently replace the display.
                    completed(&h.receive_terminal(1), 1, old_case);
                    assert_eq!(h.enqueue(request(2, !basic), &[1]).cancel_running, None);
                } else {
                    // Terminal is in the channel, but GUI has not received it.
                    assert_eq!(h.enqueue(request(2, !basic), &[1]).cancel_running, Some(1));
                    assert_eq!(h.controller.dispatch_ready().unwrap(), None);
                }
            }

            if timing != 2 {
                discarded_completion(&h.receive_terminal(1), 1, old_case);
            }
            assert_eq!(h.controller.dispatch_ready().unwrap(), Some(2));
            completed(&h.receive_terminal(2), 2, new_case);
            assert_eq!(h.controller.dispatch_ready().unwrap(), None);
            let trace = h.shutdown();
            assert_executed(&trace, &[1, 2]);
            assert_strip_prefix(&trace, 1, if basic { 7 } else { 1 });
            assert_strip_prefix(&trace, 2, if basic { 1 } else { 7 });
        }
    }
}

/// Compares the entire returned abnormal Debug without floating-point equality
/// on NaN. Array boundaries, Support and SurfaceReference IDs are preserved.
fn assert_debug_original(a: &sansacloth_reference::ReferenceSurfaceSolverDebug,
    b: &sansacloth_reference::ReferenceSurfaceSolverDebug) {
    let av = [&a.initial_positions_m, &a.bridge_positions_m, &a.gravity_positions_m,
        &a.conformity_positions_m, &a.collision_positions_m, &a.final_result.positions_m,
        &a.final_result.surface_positions_m, &a.final_result.surface_normals];
    let bv = [&b.initial_positions_m, &b.bridge_positions_m, &b.gravity_positions_m,
        &b.conformity_positions_m, &b.collision_positions_m, &b.final_result.positions_m,
        &b.final_result.surface_positions_m, &b.final_result.surface_normals];
    for (x, y) in av.into_iter().zip(bv) {
        assert_eq!(x.len(), y.len());
        for (p, q) in x.iter().zip(y) {
            assert_eq!(p.to_array().map(f64::to_bits), q.to_array().map(f64::to_bits));
        }
    }
    assert_eq!(a.support, b.support);
    assert_eq!(a.final_result.support, b.final_result.support);
    let refs = |d: &sansacloth_reference::ReferenceSurfaceSolverDebug| {
        d.final_result.surface_references.iter()
            .map(|r| (r.domain_id, r.u.to_bits(), r.v.to_bits())).collect::<Vec<_>>()
    };
    assert_eq!(refs(a), refs(b));
    assert_eq!(
        a.final_result.separation_m.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        b.final_result.separation_m.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
}

/// Requires one real Failed notification and preserves its typed payload.
fn failed(notices: &[ReceivedNotice], id: u64) -> &WorkerFailure {
    let terminals: Vec<_> = notices.iter().filter(|n| is_terminal(&n.notification, id)).collect();
    assert_eq!(terminals.len(), 1);
    assert_eq!(terminals[0].effect, NoticeEffect::Failed(id));
    let WorkerNotification::Failed { failure, .. } = &terminals[0].notification else {
        panic!("expected Failed, not success or cancellation");
    };
    failure
}

/// Checks the entire case-failure identity and optional diagnostic original.
fn assert_failure_payload(actual: &ExecutionFailure, expected: &ExecutionFailure) {
    assert_eq!(actual.kind, expected.kind);
    assert_eq!(actual.case, expected.case);
    assert_eq!(actual.strip_id, expected.strip_id);
    match (&actual.input_error, &expected.input_error) {
        (Some(a), Some(b)) => {
            assert_eq!(a.kind, b.kind);
            assert_eq!(a.case, b.case);
            assert_eq!(a.strip_id, b.strip_id);
            assert_eq!(a.stable_id, b.stable_id);
        }
        (None, None) => {}
        _ => panic!("input error payload lost or invented"),
    }
    match (&actual.nonfinite, &expected.nonfinite) {
        (Some(a), Some(b)) => {
            assert_eq!(a.stage, b.stage);
            assert_eq!(a.strip_id, b.strip_id);
            assert_eq!(a.stable_id, b.stable_id);
            assert_eq!(a.field, b.field);
        }
        (None, None) => {}
        _ => panic!("nonfinite diagnostic lost or invented"),
    }
    match (&actual.abnormal_strip, &expected.abnormal_strip) {
        (Some(a), Some(b)) => {
            assert_eq!(a.strip_id, b.strip_id);
            assert_eq!(a.points, b.points);
            assert_debug_original(&a.debug, &b.debug);
        }
        (None, None) => {}
        _ => panic!("abnormal Strip lost or invented"),
    }
}

/// RV-P1-IT-021: Every ordinary abnormal terminal preserves classification,
/// identity and payload. The next valid request executes on the same Worker,
/// and no failed request is silently repeated.
#[test]
fn rv_p1_it_021_terminal_failures_allow_next_request() {
    for basic in [true, false] {
        // Real cooperative cancellation, with subsequent request recovery.
        assert_replacement_at_strip(basic, 0);
        for fault in [Fault::InputGeneration, Fault::InputValidation,
            Fault::QueryPreparation, Fault::StripExecution, Fault::NonFiniteResult] {
            let mut h = Harness::spawn_with_fault(None, Some(fault));
            let case = request(1, basic).case;
            let expected = failure_fixture(case, fault);
            h.enqueue(request(1, basic), &[]);
            h.enqueue(request(2, !basic), &[]);
            assert_eq!(h.controller.dispatch_ready().unwrap(), Some(1));
            h.wait_event(|e| matches!(e, WorkerTestEvent::TerminalSent { request_id: 1 }));
            assert_eq!(h.controller.dispatch_ready().unwrap(), None);
            let notices = h.receive_terminal(1);
            let WorkerFailure::Case(actual) = failed(&notices, 1) else {
                panic!("expected typed case failure: {fault:?}");
            };
            assert_failure_payload(actual, &expected);
            assert_eq!(h.controller.dispatch_ready().unwrap(), Some(2));
            completed(&h.receive_terminal(2), 2, request(2, !basic).case);
            assert_eq!(h.controller.dispatch_ready().unwrap(), None);
            let trace = h.shutdown();
            assert_executed(&trace, &[1, 2]);
            assert_strip_prefix(&trace, 2, if basic { 1 } else { 7 });
        }
    }
}

/// RV-P1-IT-022: A panic in the real request callback unwinds through the
/// Worker request boundary. No debug has returned for the committed Strip.
/// The actual Solver assertion path is tested separately in reference IT-012.
#[test]
fn rv_p1_it_022_request_panic_caught_and_worker_reused() {
    for basic in [true, false] {
        let mut h = Harness::spawn_with_fault(None, Some(Fault::RequestPanic));
        h.enqueue(request(1, basic), &[]);
        h.enqueue(request(2, !basic), &[]);
        assert_eq!(h.controller.dispatch_ready().unwrap(), Some(1));
        h.wait_event(|e| matches!(e, WorkerTestEvent::TerminalSent { request_id: 1 }));
        assert_eq!(h.controller.dispatch_ready().unwrap(), None);
        let notices = h.receive_terminal(1);
        let WorkerFailure::Panic { message } = failed(&notices, 1) else {
            panic!("panic must remain a distinct failure");
        };
        assert!(message.contains("RV-P1-IT-022 request-local panic"));
        assert!(!notices.iter().any(|n| matches!(&n.notification,
            WorkerNotification::Progress { request_id: 1,
                progress: ProgressInfo::StripCompleted { .. } })));
        assert_eq!(h.controller.dispatch_ready().unwrap(), Some(2));
        completed(&h.receive_terminal(2), 2, request(2, !basic).case);
        assert_eq!(h.controller.dispatch_ready().unwrap(), None);
        let trace = h.shutdown();
        assert_executed(&trace, &[1, 2]);
        let old_strips: Vec<_> = trace.iter().filter(|e| matches!(e,
            Trace::Worker(WorkerTestEvent::BeforeStrip { request_id: 1, .. }
                | WorkerTestEvent::AfterStrip { request_id: 1, .. }))).collect();
        assert_eq!(old_strips, vec![&Trace::Worker(
            WorkerTestEvent::BeforeStrip { request_id: 1, strip_id: 0 })]);
        assert_strip_prefix(&trace, 2, if basic { 1 } else { 7 });
    }
}

/// RV-P1-IT-023: A thread panic outside the request guard drops the actual
/// notification sender. GUI detects disconnection and the finished handle,
/// without a fabricated terminal or automatic replay. Manual restart creates
/// a fresh Worker and only a new request is processed.
#[test]
fn rv_p1_it_023_worker_exit_detected_and_manually_restarted() {
    for basic in [true, false] {
        let mut h = Harness::spawn_with_fault(Some(Gate::BeforeTerminal { request_id: 1 }),
            Some(Fault::WorkerExit));
        h.enqueue(request(1, basic), &[]);
        assert_eq!(h.controller.dispatch_ready().unwrap(), Some(1));
        h.wait_event(|e| matches!(e, WorkerTestEvent::BeforeTerminal { request_id: 1 }));
        let old_thread = h.controller.worker_thread_id().expect("original Worker");
        let before = h.controller.poll_notifications().expect("GUI receives progress");
        assert!(!before.is_empty());
        assert!(before.iter().all(|n| !is_terminal(&n.notification, 1)));
        h.release_gate();

        // Actual thread termination, not a synthetic Stopped or Failed notice.
        let deadline = Instant::now() + GUARD;
        while !h.controller.worker_is_finished() {
            assert!(Instant::now() < deadline, "Worker exit before guard");
            thread::yield_now();
        }
        let error = h.controller.poll_notifications().expect_err("real channel disconnected");
        assert!(matches!(error, TransportError::WorkerDisconnected { active_request_id: Some(1) }));
        assert!(h.controller.is_faulted());
        assert!(h.controller.worker_is_finished());
        assert_eq!(h.controller.worker_thread_id(), Some(old_thread));
        assert!(h.controller.dispatch_ready().is_err());
        assert!(h.controller.enqueue(request(2, !basic), |_, _| facts(false)).is_err());

        let trace = h.trace();
        assert_eq!(trace.iter().filter(|e| matches!(e,
            Trace::Command(CommandObservation::Execute(1)))).count(), 1);
        assert_eq!(trace.iter().filter(|e| matches!(e,
            Trace::Worker(WorkerTestEvent::RequestStarted { request_id: 1, .. }))).count(), 1);
        assert!(!trace.iter().any(|e| matches!(e,
            Trace::Worker(WorkerTestEvent::TerminalSent { request_id: 1 }))));
        assert_strip_prefix(&trace, 1, if basic { 7 } else { 1 });

        h.controller.restart_worker().expect("manual restart joins old Worker and creates new one");
        assert!(!h.controller.is_faulted());
        assert_ne!(h.controller.worker_thread_id(), Some(old_thread));
        assert!(h.controller.worker_thread_id().is_some());
        assert_eq!(h.controller.dispatch_ready().unwrap(), None, "no automatic retry");
        assert!(h.controller.poll_notifications().unwrap().is_empty());

        // Manual restart uses the ordinary real execution path, not the
        // old fault hooks. It retains the GUI wake adapter for new notices.
        h.enqueue(request(3, !basic), &[]);
        assert_eq!(h.controller.dispatch_ready().unwrap(), Some(3));
        let notices = h.receive_terminal(3);
        completed(&notices, 3, request(3, !basic).case);
        assert!(notices.iter().all(|n| match &n.notification {
            WorkerNotification::Started { request_id } |
            WorkerNotification::Progress { request_id, .. } |
            WorkerNotification::Completed { request_id, .. } |
            WorkerNotification::Cancelled { request_id } |
            WorkerNotification::Failed { request_id, .. } => *request_id == 3,
            WorkerNotification::Stopped => false,
        }));
        assert_eq!(h.controller.dispatch_ready().unwrap(), None);
        let _ = h.shutdown();
    }
}


/// Requests shutdown through the real controller and checks that the
/// accepted pending work is discarded once. Repeated calls must not send
/// another Shutdown or reopen admission.
fn begin_checked_shutdown(h: &mut Harness, discarded: &[u64], active: Option<u64>) {
    let effect = h.controller.begin_shutdown().expect("shutdown accepted");
    assert_eq!(effect.discarded_ids, discarded);
    assert_eq!(effect.cancel_running, active);
    assert!(effect.send_shutdown);
    assert!(h.controller.enqueue(request(99, true), |_, _| facts(false)).is_err());
    assert_eq!(h.controller.dispatch_ready().unwrap(), None);
    let again = h.controller.begin_shutdown().expect("idempotent shutdown");
    assert!(!again.send_shutdown);
    assert!(again.discarded_ids.is_empty());
}

/// Observes actual thread completion, without sleeping or relying on the
/// duration of a calculation. The deadline is only a deadlock guard.
fn wait_worker_finished(h: &Harness) {
    let deadline = Instant::now() + GUARD;
    while !h.controller.worker_is_finished() {
        assert!(Instant::now() < deadline, "Worker did not exit before guard");
        thread::yield_now();
    }
}

/// Receives all remaining notifications through the real GUI boundary until
/// Stopped, verifies its uniqueness, observes thread exit, and joins.
/// It deliberately does not initiate shutdown or release a held gate.
fn finish_checked_shutdown(h: &mut Harness) -> Vec<ReceivedNotice> {
    let deadline = Instant::now() + GUARD;
    let mut notices = Vec::new();
    loop {
        notices.extend(h.controller.poll_notifications().expect("normal shutdown poll"));
        if notices.iter().any(|n| matches!(&n.notification, WorkerNotification::Stopped)) {
            break;
        }
        h.wake_rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .expect("Stopped before guard");
    }
    assert_eq!(notices.iter().filter(|n| matches!(&n.notification,
        WorkerNotification::Stopped)).count(), 1);
    let stopped = notices.last().expect("Stopped notification");
    assert!(matches!(&stopped.notification, WorkerNotification::Stopped));
    assert_eq!(stopped.effect, NoticeEffect::Stopped);
    wait_worker_finished(h);
    h.controller.join().expect("normal Worker joined");
    assert!(h.controller.worker_thread_id().is_none(), "joined handle released");
    assert!(h.controller.poll_notifications().unwrap().is_empty(),
        "normal disconnect must not produce another terminal or Stopped");
    assert!(h.controller.enqueue(request(100, false), |_, _| facts(false)).is_err());
    assert_eq!(h.controller.dispatch_ready().unwrap(), None);
    assert!(!h.controller.is_faulted(), "ordinary shutdown is not transport failure");
    notices
}

/// Validates the exact actual command-send order including the one Shutdown.
/// No pending or post-shutdown request may be sent, even if not executed.
fn assert_shutdown_commands(trace: &[Trace], active: bool) {
    let commands: Vec<_> = trace.iter().filter_map(|entry| match entry {
        Trace::Command(command) => Some(command.clone()),
        _ => None,
    }).collect();
    let expected = if active {
        vec![CommandObservation::Execute(1), CommandObservation::Shutdown]
    } else {
        vec![CommandObservation::Shutdown]
    };
    assert_eq!(commands, expected);
}

/// Confirms that every received request notification belongs to the only
/// dispatched request; the worker lifecycle notice has no Request ID.
fn assert_shutdown_notice_ids(notices: &[ReceivedNotice], id: u64) {
    for notice in notices {
        match &notice.notification {
            WorkerNotification::Started { request_id }
            | WorkerNotification::Progress { request_id, .. }
            | WorkerNotification::Completed { request_id, .. }
            | WorkerNotification::Cancelled { request_id }
            | WorkerNotification::Failed { request_id, .. } => assert_eq!(*request_id, id),
            WorkerNotification::Stopped => {}
        }
    }
}

/// RV-P1-IT-024: Idle Worker, with or without undispatched FIFO work.
/// Admission closes before Shutdown; the real thread exits and is joined.
#[test]
fn rv_p1_it_024_idle_worker_shutdown() {
    for pending in [false, true] {
        let mut h = Harness::spawn(None);
        if pending {
            h.enqueue(request(2, true), &[]);
            h.enqueue(request(3, false), &[]);
        }
        let discarded: &[u64] = if pending { &[2, 3] } else { &[] };
        begin_checked_shutdown(&mut h, discarded, None);
        let notices = finish_checked_shutdown(&mut h);
        assert_eq!(notices.len(), 1, "only Stopped, no request was dispatched");
        let trace = h.trace();
        assert_shutdown_commands(&trace, false);
        assert!(!trace.iter().any(|e| matches!(e, Trace::Worker(
            WorkerTestEvent::RequestStarted { .. } | WorkerTestEvent::BeforeStrip { .. }
            | WorkerTestEvent::AfterStrip { .. } | WorkerTestEvent::TerminalSent { .. }))));
    }
}

/// Checks cooperative exit at a committed Strip's actual callback boundary.
/// The real Solver call is permitted to finish before any stop or join.
fn assert_shutdown_at_strip(basic: bool, strip_id: u64) {
    use super::CancelReason;
    let mut h = Harness::spawn(Some((1, strip_id)));
    h.enqueue(request(1, basic), &[]);
    assert_eq!(h.controller.dispatch_ready().unwrap(), Some(1));
    h.wait_event(|e| matches!(e, WorkerTestEvent::BeforeStrip { request_id: 1, strip_id: s }
        if *s == strip_id));
    h.enqueue(request(2, !basic), &[]);
    h.enqueue(request(3, basic), &[]);
    begin_checked_shutdown(&mut h, &[2, 3], Some(1));
    let mut notices = h.controller.poll_notifications().expect("nonblocking while gated");
    assert!(!notices.is_empty());
    assert!(notices.iter().all(|n| !is_terminal(&n.notification, 1)
        && !matches!(&n.notification, WorkerNotification::Stopped)));
    assert!(!h.controller.worker_is_finished());
    assert!(!h.trace().iter().any(|e| matches!(e,
        Trace::Worker(WorkerTestEvent::AfterStrip { request_id: 1, strip_id: s }) if *s == strip_id)));
    assert_shutdown_commands(&h.trace(), true);

    h.release_gate();
    notices.extend(finish_checked_shutdown(&mut h));
    assert_shutdown_notice_ids(&notices, 1);
    let terminal: Vec<_> = notices.iter().filter(|n| is_terminal(&n.notification, 1)).collect();
    assert_eq!(terminal.len(), 1);
    assert!(matches!(&terminal[0].notification, WorkerNotification::Cancelled { request_id: 1 }));
    assert_eq!(terminal[0].effect, NoticeEffect::Cancelled {
        request_id: 1, reason: Some(CancelReason::Shutdown),
    });
    let trace = h.trace();
    assert_shutdown_commands(&trace, true);
    assert_executed(&trace, &[1]);
    assert_strip_prefix(&trace, 1, strip_id + 1);
    // Committed work returned a real Debug and passed its finite check,
    // not a fabricated early stop. Later Strip calls must not appear.
    let completed_strips: Vec<_> = notices.iter().filter_map(|n| match &n.notification {
        WorkerNotification::Progress { request_id: 1,
            progress: ProgressInfo::StripCompleted { strip_id } } => Some(*strip_id),
        _ => None,
    }).collect();
    assert_eq!(completed_strips, (0..=strip_id).collect::<Vec<_>>());
}

/// RV-P1-IT-025: Basic shutdown during the first and a middle committed
/// Strip. All waiting requests are discarded and no later Strip starts.
#[test]
fn rv_p1_it_025_basic_shutdown_waits_for_committed_strip() {
    for strip_id in [0, 3] {
        assert_shutdown_at_strip(true, strip_id);
    }
}

/// RV-P1-IT-026: GSR's single committed Strip finishes normally at the
/// Solver boundary, but its case is cancelled by the shutdown intention.
#[test]
fn rv_p1_it_026_gsr_shutdown_waits_for_single_strip() {
    assert_shutdown_at_strip(false, 0);
}

/// RV-P1-IT-027 normal variant: shutdown before terminal send, after send
/// but before GUI receipt, or after legitimate receipt. A previously fixed
/// Completed result cannot be changed into a cancellation on shutdown.
fn assert_shutdown_terminal_race(basic: bool, timing: u8) {
    let gate = (timing == 0).then_some(Gate::BeforeTerminal { request_id: 1 });
    let mut h = Harness::spawn_at(gate);
    let case = request(1, basic).case;
    h.enqueue(request(1, basic), &[]);
    assert_eq!(h.controller.dispatch_ready().unwrap(), Some(1));
    if timing == 0 {
        h.wait_event(|e| matches!(e, WorkerTestEvent::BeforeTerminal { request_id: 1 }));
    } else {
        h.wait_event(|e| matches!(e, WorkerTestEvent::TerminalSent { request_id: 1 }));
    }
    let mut notices = Vec::new();
    if timing == 2 {
        notices = h.receive_terminal(1);
        completed(&notices, 1, case);
    }
    h.enqueue(request(2, !basic), &[]);
    begin_checked_shutdown(&mut h, &[2], (timing != 2).then_some(1));
    if timing == 0 {
        h.release_gate();
    }
    notices.extend(finish_checked_shutdown(&mut h));
    if timing == 2 {
        completed(&notices, 1, case);
    } else {
        discarded_completion(&notices, 1, case);
    }
    assert_shutdown_notice_ids(&notices, 1);
    let trace = h.trace();
    assert_shutdown_commands(&trace, true);
    assert_executed(&trace, &[1]);
    assert_strip_prefix(&trace, 1, if basic { 7 } else { 1 });
}

/// RV-P1-IT-027 abnormal variant: hold the real transport just before or
/// after its terminal send. Once shutdown is accepted, the thread panics
/// outside the request guard. A sent result must be drained before reporting
/// disconnect; an unsent result cannot be reconstructed as a terminal.
fn assert_shutdown_disconnect(basic: bool, terminal_sent: bool) {
    let (gate, fault) = if terminal_sent {
        (Gate::TerminalSent { request_id: 1 }, Fault::WorkerExitAfterTerminal)
    } else {
        (Gate::BeforeTerminal { request_id: 1 }, Fault::WorkerExit)
    };
    let mut h = Harness::spawn_with_fault(Some(gate), Some(fault));
    let case = request(1, basic).case;
    h.enqueue(request(1, basic), &[]);
    assert_eq!(h.controller.dispatch_ready().unwrap(), Some(1));
    h.wait_event(|e| gate.matches(e));
    h.enqueue(request(2, !basic), &[]);
    // Drain progress in the before-send variant. In the after-send variant,
    // intentionally leave the real terminal in the channel until disconnect.
    let mut notices = if terminal_sent { Vec::new() } else {
        let before = h.controller.poll_notifications().expect("progress before exit");
        assert!(!before.is_empty());
        assert!(before.iter().all(|n| !is_terminal(&n.notification, 1)));
        before
    };
    begin_checked_shutdown(&mut h, &[2], Some(1));
    h.release_gate();
    wait_worker_finished(&h);
    if terminal_sent {
        notices.extend(h.controller.poll_notifications().expect("drain sent terminal before disconnect"));
        discarded_completion(&notices, 1, case);
    }
    let error = h.controller.poll_notifications().expect_err("real abnormal disconnect during shutdown");
    let expected_active = (!terminal_sent).then_some(1);
    assert!(matches!(error, TransportError::WorkerDisconnected { active_request_id }
        if active_request_id == expected_active));
    assert!(h.controller.is_faulted());
    assert_shutdown_notice_ids(&notices, 1);
    assert!(!notices.iter().any(|n| matches!(&n.notification, WorkerNotification::Stopped)));
    if !terminal_sent {
        assert!(notices.iter().all(|n| !is_terminal(&n.notification, 1)));
    }
    assert!(h.controller.enqueue(request(3, basic), |_, _| facts(false)).is_err());
    // Even in the abnormal path the failed thread must be reaped, and
    // its panic must not be reported as a successful ordinary join.
    assert!(h.controller.join().is_err());
    assert!(h.controller.worker_thread_id().is_none());
    assert!(h.controller.is_faulted());
    let trace = h.trace();
    assert_shutdown_commands(&trace, true);
    assert_eq!(trace.iter().filter(|e| matches!(e,
        Trace::Worker(WorkerTestEvent::RequestStarted { request_id: 1, .. }))).count(), 1);
    assert_eq!(trace.iter().filter(|e| matches!(e,
        Trace::Worker(WorkerTestEvent::TerminalSent { request_id: 1 }))).count(),
        if terminal_sent { 1 } else { 0 });
    assert_strip_prefix(&trace, 1, if basic { 7 } else { 1 });
}

/// RV-P1-IT-027: Normal and abnormal shutdown/terminal order variants
/// for Basic and GSR. No automatic retry or double terminal adoption.
#[test]
fn rv_p1_it_027_shutdown_terminal_and_disconnect_order() {
    for basic in [true, false] {
        for timing in 0..3 {
            assert_shutdown_terminal_race(basic, timing);
        }
        for terminal_sent in [false, true] {
            assert_shutdown_disconnect(basic, terminal_sent);
        }
    }
}
