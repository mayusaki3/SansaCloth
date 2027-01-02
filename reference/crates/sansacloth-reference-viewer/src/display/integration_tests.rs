//! Phase 1 shared-state/display integration contracts (headless).
//! Register from display/mod.rs. The real application owns the Worker,
//! receives typed notices and dispatches display updates. Only the external
//! GL/Painter/wake sinks are substituted; CPU geometry is never fabricated.

use std::{sync::{Arc, Mutex, mpsc::{self, Receiver, Sender}}, time::{Duration, Instant}};
use glam::{DVec2, DVec3};
use sansacloth_reference::validation::{
    CaseDescriptor, CaseExecutionOutcome, ExecutionFailure, ExecutionFailureKind, GravityCase,
    NonFiniteDiagnostic, NonFiniteStage, ValidationCaseResult, execute_case,
};
use crate::execution::{
    CommandObservation, ExecutionController, ExecutionTestHooks, NoticeEffect,
    ReplacementFacts, Request, WorkerFailure, WorkerTestEvent,
};
use super::{
    CpKey, DisplayItem, DisplayObservation, DisplayPane, Frame2d, Frame3d,
    InspectorFrame, PanelMode, SectionMode, Stage, UpdateTask as T,
    ViewerApplication, ViewerState, selection_tests::state, stage_tests::fixture,
};

const GUARD: Duration = Duration::from_secs(30);
const STAGES: [Stage; 7] = [Stage::Initial, Stage::Support, Stage::Bridge,
    Stage::GravityResponse, Stage::ConformityResponse, Stage::CollisionResponse, Stage::Final];

/// Uses existing representative case metadata; result values below are from
/// the real common execution API, not the synthetic Stage fixture.
fn descriptor(basic: bool) -> CaseDescriptor { fixture(basic, GravityCase::On).input.case }

/// Independent direct execution oracle and initial adopted result.
fn real_result(case: CaseDescriptor) -> ValidationCaseResult {
    let CaseExecutionOutcome::Completed(result) = execute_case(&case, None) else {
        panic!("valid representative case");
    };
    result
}

/// Produces a typed failure fixture at the Worker case boundary. A real
/// returned Debug is copied then perturbed; the prior finite-value tests
/// independently verify detection. No successful case is substituted.
fn nonfinite(case: CaseDescriptor, value: f64) -> ExecutionFailure {
    let mut result = real_result(case);
    let mut bad = result.strips.remove(0);
    let id = bad.strip_id;
    let stable_id = bad.points[0].stable_id;
    bad.debug.final_result.positions_m[0].x = value;
    ExecutionFailure {
        kind: ExecutionFailureKind::NonFiniteResult, case, strip_id: Some(id),
        input_error: None,
        nonfinite: Some(NonFiniteDiagnostic { stage: NonFiniteStage::Final,
            strip_id: id, stable_id, field: "positions_m.x".into() }),
        abnormal_strip: Some(bad.into()),
    }
}

/// Trace produced by actual application update dispatch and the substituted
/// external presentation sink. Neither the test nor the sink creates draw data.
#[derive(Default)]
struct Probe {
    tasks: Vec<T>,
    three: Option<Frame3d>,
    two: Option<Frame2d>,
    inspector: Option<InspectorFrame>,
}

impl Probe {
    /// Start a new update pass; keep previously presented frames as caches.
    fn flush(&mut self, app: &mut ViewerApplication) {
        self.tasks.clear();
        app.update_display_with_test_sink(&mut |event| match event {
            DisplayObservation::TaskStarted(task) => {
                assert!(!self.tasks.contains(&task), "duplicate update {task:?}");
                self.tasks.push(task);
            }
            DisplayObservation::Frame3d(frame) => self.three = Some(frame),
            DisplayObservation::Frame2d(frame) => self.two = Some(frame),
            DisplayObservation::Inspector(frame) => self.inspector = Some(frame),
        }).expect("headless update");
    }
}

/// Actual GUI/application transport plus deterministic gates. A gate is used
/// only for the obsolete-terminal race, outside the request panic guard.
struct Harness {
    app: ViewerApplication,
    probe: Probe,
    commands: Arc<Mutex<Vec<CommandObservation>>>,
    events: Receiver<WorkerTestEvent>,
    wake: Receiver<()>,
    release: Option<Sender<()>>,
}

impl Harness {
    /// Configure an already-adopted live result with an explicit Projection
    /// panel and camera; initial Fit, section geometry, and raster occlusion
    /// are separate tests.
    fn new(basic: bool, gate: Option<u64>, fault: Option<f64>) -> Self {
        let mut view = state(basic);
        view.adopt_result(real_result(descriptor(basic)));
        let mut section = view.section().clone();
        section.mode = SectionMode::Projection;
        view.set_section(section);
        let commands = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&commands);
        let (event_tx, events) = mpsc::channel();
        let (wake_tx, wake) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let execution = ExecutionController::spawn_with_test_hooks(
            Arc::new(move || { let _ = wake_tx.send(()); }),
            ExecutionTestHooks {
                command_sent: Some(Box::new(move |cmd| log.lock().unwrap().push(cmd))),
                worker_event: Some(Box::new(move |event| {
                    let _ = event_tx.send(event.clone());
                    if matches!(event, WorkerTestEvent::BeforeTerminal { request_id }
                        if gate == Some(request_id)) {
                        match release_rx.recv_timeout(GUARD) {
                            Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => {},
                            Err(mpsc::RecvTimeoutError::Timeout) => panic!("gate timeout"),
                        }
                    }
                })),
                case_failure: Some(Box::new(move |request: &Request|
                    fault.filter(|_| request.id == 1).map(|v| nonfinite(request.case, v)))),
                ..Default::default()
            }).expect("actual Worker");
        let mut app = ViewerApplication::from_parts(execution, view);
        for item in ITEMS { app.set_item_visible(item, true); }
        app.set_show_occluded_cp(true);
        let mut harness = Self { app, probe: Probe::default(), commands, events, wake,
            release: Some(release_tx) };
        harness.flush();
        harness
    }

    /// Actual application update dispatch.
    fn flush(&mut self) { self.probe.flush(&mut self.app); }

    /// Explicit calculation request only; display operations use other APIs.
    fn enqueue(&mut self, id: u64, case: CaseDescriptor, replace: bool) {
        self.app.enqueue_request(Request { id, case }, move |_, _| ReplacementFacts {
            purpose_fully_replaced: replace, result_fully_replaced: replace, complete_input: true,
            depends_on_prior_result: false, requires_individual_execution: false,
            requires_result_retention: false, has_other_dependents: false,
        }).expect("request accepted");
    }

    /// Wait for a real operation, not a fixed-duration sleep.
    fn wait_event(&self, predicate: impl Fn(&WorkerTestEvent) -> bool) {
        let deadline = Instant::now() + GUARD;
        loop {
            let event = self.events.recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .expect("operation before guard");
            if predicate(&event) { return; }
        }
    }

    /// Receive the actual queued terminal through the application's adoption path.
    fn terminal(&mut self, id: u64) -> Vec<NoticeEffect> {
        self.wait_event(|e| matches!(e, WorkerTestEvent::TerminalSent { request_id } if *request_id == id));
        self.app.poll_worker().expect("GUI receive/adopt")
    }

    /// Check no implicit calculation requests, including queued work:
    /// the real dispatch boundary must remain idle and the log unchanged.
    fn assert_executes(&mut self, ids: &[u64]) {
        assert_eq!(self.app.dispatch_ready().unwrap(), None);
        let actual: Vec<_> = self.commands.lock().unwrap().iter().filter_map(|c| match c {
            CommandObservation::Execute(id) => Some(*id), _ => None,
        }).collect();
        assert_eq!(actual, ids);
    }

    /// Normal shutdown through the application, with a bounded wait.
    fn shutdown(mut self) {
        drop(self.release.take());
        self.app.begin_shutdown().expect("shutdown");
        let deadline = Instant::now() + GUARD;
        loop {
            if self.app.poll_worker().expect("shutdown receive").contains(&NoticeEffect::Stopped) { break; }
            self.wake.recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .expect("Stopped before guard");
        }
        self.app.join_worker().expect("join");
    }
}

impl Drop for Harness {
    /// Assertion unwind must not leave a gate held.
    fn drop(&mut self) { drop(self.release.take()); }
}

const ITEMS: [DisplayItem; 8] = [DisplayItem::Body, DisplayItem::Cloth,
    DisplayItem::Cp, DisplayItem::Anchor, DisplayItem::Support, DisplayItem::Normal,
    DisplayItem::Gravity, DisplayItem::Inspector];

/// Key lookup against the actual adopted result.
fn key(view: &ViewerState, index: usize) -> CpKey {
    let result = view.current_result();
    CpKey { case: result.input.case, stable_id: result.strips[0].points[index].stable_id }
}

/// Independently reads the selected CP's exact original Stage position.
fn position(view: &ViewerState, selected: CpKey) -> DVec3 {
    for strip in &view.current_result().strips {
        if let Some(i) = strip.points.iter().position(|p| p.stable_id == selected.stable_id) {
            let d = &strip.debug;
            return match view.stage() {
                Stage::Initial | Stage::Support => d.initial_positions_m[i],
                Stage::Bridge => d.bridge_positions_m[i], Stage::GravityResponse => d.gravity_positions_m[i],
                Stage::ConformityResponse => d.conformity_positions_m[i],
                Stage::CollisionResponse => d.collision_positions_m[i], Stage::Final => d.final_result.positions_m[i],
            };
        }
    }
    panic!("not an actual CP");
}

/// Check both actual emitted frame payloads and inspector, not three calls
/// to the same state getter. Projection coordinates remain f64 here.
fn assert_frames(h: &Harness, selected: CpKey) {
    let view = h.app.view();
    let (three, two, inspector) = (h.probe.three.as_ref().unwrap(),
        h.probe.two.as_ref().unwrap(), h.probe.inspector.as_ref().unwrap());
    assert_eq!((three.case, three.stage, three.selected), (selected.case, view.stage(), Some(selected)));
    assert_eq!((two.case, two.stage, two.selected), (selected.case, view.stage(), Some(selected)));
    assert_eq!((inspector.case, inspector.stage, inspector.selected), (selected.case, view.stage(), Some(selected)));
    let expected = position(view, selected);
    let p3 = three.cp_markers.iter().find(|p| p.key == selected).expect("actual 3D marker");
    let p2 = two.cp_markers.iter().find(|p| p.key == selected).expect("actual projected CP");
    assert_eq!(p3.world_m, expected);
    assert_eq!(p2.world_m, expected);
    let section = view.section();
    let relative = expected - section.origin_m;
    let plane = DVec2::new(relative.dot(section.u), relative.dot(section.v));
    assert!((p2.plane_m - plane).length() < 1e-12);
    let details = inspector.details.as_ref().expect("actual inspector");
    assert_eq!(details.identity.stable_id, selected.stable_id);
    assert_eq!(details.position_m, expected);
    let strip = view.current_result().strips.iter()
        .find(|s| s.points.iter().any(|p| p.stable_id == selected.stable_id)).unwrap();
    let i = strip.points.iter().position(|p| p.stable_id == selected.stable_id).unwrap();
    assert_eq!(details.separation_m, (view.stage() == Stage::Final).then_some(strip.debug.final_result.separation_m[i]));
    assert_eq!(details.surface_normal, (view.stage() == Stage::Final).then_some(strip.debug.final_result.surface_normals[i]));
}

/// RV-P1-IT-028: Actual stage operations propagate to both panel payloads
/// and inspector using a Basic and a GSR real result.
#[test]
fn rv_p1_it_028_all_stages_share_adopted_source() {
    for basic in [true, false] {
        let mut h = Harness::new(basic, None, None);
        let selected = key(h.app.view(), 0);
        assert!(h.app.select_cp(selected));
        for stage in STAGES {
            h.app.set_stage(stage);
            h.flush();
            assert_frames(&h, selected);
            h.assert_executes(&[]);
        }
        h.shutdown();
    }
}

/// RV-P1-IT-029: Click the actual emitted marker coordinates in each view.
/// The second click must replace the same application's shared selection.
#[test]
fn rv_p1_it_029_clicks_share_selection_across_views() {
    for basic in [true, false] {
        let mut h = Harness::new(basic, None, None);
        let three = h.probe.three.as_ref().unwrap();
        let a = three.cp_markers.iter().find(|p| three.cp_markers.iter()
            .filter(|q| (q.logical_px - p.logical_px).length() <= 0.01).count() == 1).expect("distinct 3D CP");
        let (a_key, a_px) = (a.key, a.logical_px);
        assert_eq!(h.app.click_3d(a_px, 0.01), Some(a_key));
        h.flush();
        assert_frames(&h, a_key);
        let two = h.probe.two.as_ref().unwrap();
        let b = two.cp_markers.iter().find(|p| p.key != a_key && two.cp_markers.iter()
            .filter(|q| (q.logical_px - p.logical_px).length() <= 0.01).count() == 1).expect("distinct 2D CP");
        let (b_key, b_px) = (b.key, b.logical_px);
        assert_eq!(h.app.click_2d(b_px, 0.01), Some(b_key));
        h.flush();
        assert_frames(&h, b_key);
        h.assert_executes(&[]);
        h.shutdown();
    }
}

/// RV-P1-IT-030: Real same-Case recalculation, then a fixed obsolete
/// Completed followed by a different Case. No manual adoption of notices.
#[test]
fn rv_p1_it_030_adoption_and_replacement_keep_selection_consistent() {
    for basic in [true, false] {
        let mut h = Harness::new(basic, Some(2), None);
        let old = key(h.app.view(), 0);
        assert!(h.app.select_cp(old));
        h.app.set_stage(Stage::Final);
        h.flush();
        h.enqueue(1, old.case, false);
        assert_eq!(h.app.dispatch_ready().unwrap(), Some(1));
        assert!(h.terminal(1).contains(&NoticeEffect::AdoptCompleted { request_id: 1, case: old.case }));
        h.flush();
        assert_frames(&h, old);
        let original = Arc::clone(&h.app.view().current_result().input);
        // Old same-Case completion is fixed before its replacement arrives.
        h.enqueue(2, old.case, false);
        assert_eq!(h.app.dispatch_ready().unwrap(), Some(2));
        h.wait_event(|e| matches!(e, WorkerTestEvent::BeforeTerminal { request_id: 2 }));
        let new_case = descriptor(!basic);
        h.enqueue(3, new_case, true);
        assert_eq!(h.app.dispatch_ready().unwrap(), None);
        h.release.take().unwrap().send(()).unwrap();
        assert!(h.terminal(2).contains(&NoticeEffect::DiscardedCompleted { request_id: 2, case: old.case }));
        h.flush();
        assert!(Arc::ptr_eq(&h.app.view().current_result().input, &original));
        assert_frames(&h, old);
        assert_eq!(h.app.dispatch_ready().unwrap(), Some(3));
        assert!(h.terminal(3).contains(&NoticeEffect::AdoptCompleted { request_id: 3, case: new_case }));
        h.flush();
        assert_eq!(h.app.view().selected(), None);
        assert_eq!(h.app.view().stage(), Stage::Final);
        assert_eq!(h.probe.three.as_ref().unwrap().case, new_case);
        assert_eq!(h.probe.two.as_ref().unwrap().case, new_case);
        let inspector = h.probe.inspector.as_ref().unwrap();
        assert_eq!(inspector.case, new_case);
        assert!(inspector.details.is_none());
        assert_eq!(h.probe.three.as_ref().unwrap().selected, None);
        assert_eq!(h.probe.two.as_ref().unwrap().selected, None);
        h.assert_executes(&[1, 2, 3]);
        h.shutdown();
    }
}

/// RV-P1-IT-031: Hidden panel dispatch is deferred while the visible
/// panel and inspector advance; the first restored payload is latest.
#[test]
fn rv_p1_it_031_hidden_panel_uses_latest_shared_state_on_return() {
    for (hidden, mode) in [(DisplayPane::ThreeD, PanelMode::TwoD), (DisplayPane::TwoD, PanelMode::ThreeD)] {
        let mut h = Harness::new(true, None, None);
        let mut layout = h.app.view().panels().clone();
        layout.mode = mode;
        h.app.set_panels(layout.clone());
        h.flush();
        for (stage, index) in [(Stage::Bridge, 0), (Stage::GravityResponse, 1), (Stage::Final, 2)] {
            h.app.set_stage(stage);
            let selected = key(h.app.view(), index);
            assert!(h.app.select_cp(selected));
            layout.size_3d_px += DVec2::new(12.0, 7.0);
            layout.size_2d_px += DVec2::new(4.0, 3.0);
            h.app.set_panels(layout.clone());
            h.flush();
            let (forbidden, required) = if hidden == DisplayPane::ThreeD {
                (&[T::Body3d, T::Cloth3d, T::Overlay3d, T::BodyResources3d,
                    T::ClothResources3d, T::OverlayResources3d, T::Target3d, T::Render3d][..], T::DrawData2d)
            } else { (&[T::Body2d, T::Cloth2d, T::Overlay2d, T::DrawData2d][..], T::Render3d) };
            assert!(h.probe.tasks.iter().all(|t| !forbidden.contains(t)));
            assert!(h.probe.tasks.contains(&required));
            assert_eq!(h.probe.inspector.as_ref().unwrap().selected, Some(selected));
            assert_eq!(h.probe.inspector.as_ref().unwrap().stage, stage);
        }
        layout.mode = PanelMode::Both;
        h.app.set_panels(layout);
        h.flush();
        assert_frames(&h, key(h.app.view(), 2));
        h.assert_executes(&[]);
        h.shutdown();
    }
}

/// Compare actual task-start events as a set (independent work order free).
fn assert_tasks(actual: &[T], expected: &[T]) {
    assert_eq!(actual.len(), expected.len(), "{actual:?}");
    assert!(expected.iter().all(|t| actual.contains(t)), "{actual:?}");
}

/// RV-P1-IT-032: Real application operations wire to display invalidation,
/// without re-running Solver or mutating adopted input/Debug.
#[test]
fn rv_p1_it_032_local_operations_update_only_dependencies() {
    for basic in [true, false] {
        let mut h = Harness::new(basic, None, None);
        let original = Arc::clone(&h.app.view().current_result().input);
        let debug: Vec<_> = h.app.view().current_result().strips.iter().map(|s| (s.points.clone(), s.debug.clone())).collect();
        let old_section = h.app.view().section().clone();
        let mut camera = h.app.view().camera().clone();
        camera.eye_m += DVec3::X;
        h.app.set_camera(camera.clone());
        h.flush();
        assert_tasks(&h.probe.tasks, &[T::Render3d, T::GuiFrame]);
        assert_eq!(h.app.view().section(), &old_section);
        let mut section = old_section;
        section.origin_m += DVec3::Z * 0.1;
        h.app.set_section(section.clone());
        h.flush();
        assert_tasks(&h.probe.tasks, &[T::Overlay3d, T::OverlayResources3d, T::Render3d,
            T::Body2d, T::Cloth2d, T::Overlay2d, T::DrawData2d, T::GuiFrame]);
        assert_eq!(h.app.view().camera(), &camera);
        let chosen = key(h.app.view(), 1);
        assert!(h.app.select_cp(chosen));
        h.app.set_item_visible(DisplayItem::Anchor, false);
        h.flush();
        assert_tasks(&h.probe.tasks, &[T::Overlay3d, T::OverlayResources3d,
            T::Render3d, T::Overlay2d, T::DrawData2d, T::Inspector, T::GuiFrame]);
        h.app.set_camera(camera);
        h.app.set_section(section);
        h.app.set_item_visible(DisplayItem::Anchor, false);
        h.flush();
        assert!(h.probe.tasks.is_empty(), "unchanged operations");
        assert!(Arc::ptr_eq(&h.app.view().current_result().input, &original));
        for (s, (points, expected)) in h.app.view().current_result().strips.iter().zip(&debug) {
            assert_eq!(&s.points, points); assert_eq!(&s.debug, expected);
        }
        h.assert_executes(&[]);
        h.shutdown();
    }
}

/// RV-P1-IT-033: Actual Worker Failed transport, diagnostic original
/// preserved; no normal geometry generation or resource submission from it.
#[test]
fn rv_p1_it_033_failed_diagnostic_never_enters_normal_display() {
    for basic in [true, false] {
        for value in [f64::from_bits(0x7ff8_0000_0000_0042), f64::INFINITY, f64::NEG_INFINITY] {
            let mut h = Harness::new(basic, None, Some(value));
            let failed_case = descriptor(!basic);
            let original = Arc::clone(&h.app.view().current_result().input);
            h.enqueue(1, failed_case, false);
            assert_eq!(h.app.dispatch_ready().unwrap(), Some(1));
            assert!(h.terminal(1).contains(&NoticeEffect::Failed(1)));
            h.flush();
            assert!(h.probe.tasks.iter().all(|t| matches!(t, T::GuiFrame | T::Inspector)));
            assert!(Arc::ptr_eq(&h.app.view().current_result().input, &original));
            let WorkerFailure::Case(failure) = h.app.last_failure().expect("diagnostic") else {
                panic!("typed failure");
            };
            assert_eq!(failure.case, failed_case);
            assert_eq!(failure.kind, ExecutionFailureKind::NonFiniteResult);
            let diagnostic = failure.nonfinite.as_ref().unwrap();
            let bad = failure.abnormal_strip.as_ref().unwrap();
            assert_eq!(diagnostic.stage, NonFiniteStage::Final);
            assert_eq!(diagnostic.field, "positions_m.x");
            assert_eq!(diagnostic.strip_id, bad.strip_id);
            assert_eq!(diagnostic.stable_id, bad.points[0].stable_id);
            assert_eq!(bad.debug.final_result.positions_m[0].x.to_bits(), value.to_bits());
            assert!(h.probe.three.as_ref().unwrap().cp_markers.iter().all(|p| p.world_m.is_finite()));
            assert!(h.probe.two.as_ref().unwrap().cp_markers.iter().all(|p| p.world_m.is_finite()));
            h.assert_executes(&[1]);
            h.shutdown();
        }
    }
}

/// RV-P1-IT-034: Each display option changes actual submitted primitives,
/// not just its flag. Other item counts are preserved in the same view.
#[test]
fn rv_p1_it_034_visibility_options_do_not_fabricate_stage_data() {
    for basic in [true, false] {
        let mut h = Harness::new(basic, None, None);
        let selected = key(h.app.view(), 0);
        assert!(h.app.select_cp(selected));
        h.app.set_stage(Stage::Final);
        h.flush();
        let items = &ITEMS[..7];
        for item in items {
            let counts: Vec<_> = items.iter().map(|i| (h.probe.three.as_ref().unwrap().item_count(*i),
                h.probe.two.as_ref().unwrap().item_count(*i))).collect();
            assert!(counts[items.iter().position(|i| i == item).unwrap()].0 > 0, "fixture has {item:?}");
            h.app.set_item_visible(*item, false);
            h.flush();
            for (i, before) in items.iter().zip(&counts) {
                let after = (h.probe.three.as_ref().unwrap().item_count(*i),
                    h.probe.two.as_ref().unwrap().item_count(*i));
                assert_eq!(after, if i == item { (0, 0) } else { *before });
            }
            h.app.set_item_visible(*item, true);
            h.flush();
            for (i, before) in items.iter().zip(&counts) {
                assert_eq!((h.probe.three.as_ref().unwrap().item_count(*i),
                    h.probe.two.as_ref().unwrap().item_count(*i)), *before);
            }
        }
        h.app.set_item_visible(DisplayItem::Inspector, false);
        h.flush();
        assert!(!h.probe.tasks.contains(&T::Inspector));
        assert!(!h.app.view().panels().inspector_visible);
        h.app.set_stage(Stage::Support);
        h.flush();
        assert!(!h.probe.tasks.contains(&T::Inspector));
        h.app.set_item_visible(DisplayItem::Inspector, true);
        h.flush();
        assert!(h.probe.tasks.contains(&T::Inspector));
        assert_frames(&h, selected);
        h.app.set_stage(Stage::Bridge);
        h.flush();
        assert_eq!(h.probe.three.as_ref().unwrap().item_count(DisplayItem::Normal), 0);
        assert_eq!(h.probe.two.as_ref().unwrap().item_count(DisplayItem::Normal), 0);
        assert!(h.probe.inspector.as_ref().unwrap().details.as_ref().unwrap().surface_normal.is_none());
        h.assert_executes(&[]);
        h.shutdown();
    }
}
