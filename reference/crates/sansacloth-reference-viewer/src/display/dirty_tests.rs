//! Phase 1 display invalidation and update scheduling unit-test contracts.
//! Register in display/mod.rs with `#[cfg(test)] mod dirty_tests;`.
//! This tests synchronous, pure scheduling decisions and explicit work
//! completion. No GL resource, egui frame, Solver thread or timing is used.

use glam::DVec3;
use sansacloth_reference::validation::GravityCase;
use super::{
    CpKey, DisplayChange as C, DisplayPane, DisplayUpdates, PanelMode,
    Stage, UpdateTask as T, selection_tests::state, stage_tests::fixture,
};

const ALL: [T; 14] = [
    T::Body3d, T::Cloth3d, T::Overlay3d, T::BodyResources3d,
    T::ClothResources3d, T::OverlayResources3d, T::Target3d, T::Render3d,
    T::Body2d, T::Cloth2d, T::Overlay2d, T::DrawData2d,
    T::Inspector, T::GuiFrame,
];

/// Compare work as a set and reject duplicates without pinning an order
/// among independent tasks. Prerequisite ordering is checked separately.
fn assert_tasks(actual: &[T], expected: &[T]) {
    assert_eq!(actual.len(), expected.len(), "actual={actual:?}, expected={expected:?}");
    for task in expected {
        assert!(actual.contains(task), "missing {task:?} in {actual:?}");
    }
}

/// Execute only the scheduler's ready tasks, marking each successful.
/// Bound the loop by the task count: repeated completion/requeue is a defect.
fn settle(updates: &mut DisplayUpdates) -> Vec<T> {
    let mut completed = Vec::new();
    loop {
        let ready = updates.ready_tasks();
        let Some(task) = ready.first().copied() else { break; };
        assert!(!completed.contains(&task), "duplicate work: {task:?}");
        assert!(completed.len() < ALL.len());
        assert!(updates.finish(task, true), "complete ready task");
        completed.push(task);
    }
    completed
}

/// Establish populated caches via real scheduling decisions, rather than
/// manufacturing an all-clean flag array. Both panels initially visible.
fn clean() -> DisplayUpdates {
    let mut updates = DisplayUpdates::new();
    assert_tasks(&updates.pending_tasks(), &ALL);
    assert_tasks(&settle(&mut updates), &ALL);
    assert!(updates.pending_tasks().is_empty());
    updates
}

/// RV-P1-UT-049: Exact dependency sets from a clean state. Changes are
/// already classified by the upstream state owner. No task is a Solver
/// request, and target storage is invalidated only by its own size change.
#[test]
fn rv_p1_ut_049_only_dependent_display_work_is_invalidated() {
    use T::*;
    let result = &[Body3d, Cloth3d, Overlay3d, BodyResources3d,
        ClothResources3d, OverlayResources3d, Render3d, Body2d, Cloth2d,
        Overlay2d, DrawData2d, Inspector, GuiFrame];
    let stage = &[Cloth3d, Overlay3d, ClothResources3d, OverlayResources3d,
        Render3d, Cloth2d, Overlay2d, DrawData2d, Inspector, GuiFrame];
    let cases: &[(C, &[T])] = &[
        (C::ResultAdopted { body_changed: true }, result),
        (C::ResultAdopted { body_changed: false }, stage),
        (C::StageChanged, stage),
        (C::CameraChanged, &[Render3d, GuiFrame]),
        (C::SectionPlaneChanged, &[Overlay3d, OverlayResources3d, Render3d,
            Body2d, Cloth2d, Overlay2d, DrawData2d, GuiFrame]),
        (C::SectionModeChanged, &[Body2d, Cloth2d, Overlay2d, DrawData2d, GuiFrame]),
        (C::SectionViewportChanged, &[DrawData2d, GuiFrame]),
        (C::SelectionChanged, &[Overlay3d, OverlayResources3d,
            Render3d, Overlay2d, DrawData2d, Inspector, GuiFrame]),
        (C::OverlaySettingsChanged, &[Overlay3d, OverlayResources3d,
            Render3d, Overlay2d, DrawData2d, GuiFrame]),
        (C::BodyVisibilityChanged, &[Render3d, DrawData2d, GuiFrame]),
        (C::Style3dChanged, &[Render3d, GuiFrame]),
        (C::Style2dChanged, &[DrawData2d, GuiFrame]),
        (C::Viewport3dChanged, &[Target3d, Render3d, GuiFrame]),
        (C::Viewport2dChanged, &[DrawData2d, GuiFrame]),
    ];
    for (change, expected) in cases {
        let mut updates = clean();
        updates.invalidate(*change);
        assert_tasks(&updates.pending_tasks(), expected);
        // Multiple signals before processing coalesce, not queue duplicate work.
        updates.invalidate(*change);
        assert_tasks(&updates.pending_tasks(), expected);
        assert_tasks(&settle(&mut updates), expected);
        assert!(updates.pending_tasks().is_empty());
        assert!(updates.ready_tasks().is_empty());
    }

    // Combining unrelated changes retains both dependency sets; no cache
    // or render-target recreation is implied by camera/selection changes.
    let mut updates = clean();
    updates.invalidate(C::CameraChanged);
    updates.invalidate(C::SelectionChanged);
    updates.invalidate(C::Viewport2dChanged);
    assert_tasks(&updates.pending_tasks(), &[Overlay3d, OverlayResources3d,
        Render3d, Overlay2d, DrawData2d, Inspector, GuiFrame]);
    assert_tasks(&settle(&mut updates), &[Overlay3d, OverlayResources3d,
        Render3d, Overlay2d, DrawData2d, Inspector, GuiFrame]);
}

/// Independent required order for resources and draw operations.
/// World geometry and overlays all read the adopted source independently.
fn prerequisites(task: T) -> &'static [T] {
    match task {
        T::BodyResources3d => &[T::Body3d],
        T::ClothResources3d => &[T::Cloth3d],
        T::OverlayResources3d => &[T::Overlay3d],
        T::Render3d => &[T::BodyResources3d, T::ClothResources3d,
            T::OverlayResources3d, T::Target3d],
        T::DrawData2d => &[T::Body2d, T::Cloth2d, T::Overlay2d],
        _ => &[],
    }
}

/// Check that no ready task has a still-pending predecessor.
fn assert_ready_order(updates: &DisplayUpdates) {
    let pending = updates.pending_tasks();
    for task in updates.ready_tasks() {
        assert!(pending.contains(&task));
        assert!(prerequisites(task).iter().all(|p| !pending.contains(p)),
            "premature {task:?}: {pending:?}");
    }
}

/// Bring a selected task to its ready boundary while leaving it unfinished.
fn reach(updates: &mut DisplayUpdates, target: T) {
    for _ in 0..ALL.len() {
        assert_ready_order(updates);
        let ready = updates.ready_tasks();
        if ready.contains(&target) { return; }
        let task = ready.first().copied().expect("target must become ready");
        assert!(updates.finish(task, true));
    }
    panic!("target never ready: {target:?}");
}

/// RV-P1-UT-050: No change means no work. For every work kind, a failed
/// update retains its own flag and does not unblock downstream work.
/// Only its actual successful completion clears that flag.
#[test]
fn rv_p1_ut_050_clear_only_successful_work_and_keep_failed_work() {
    let mut updates = clean();
    updates.invalidate(C::Unchanged);
    assert!(updates.pending_tasks().is_empty());
    assert!(settle(&mut updates).is_empty());
    for task in ALL {
        assert!(!updates.finish(task, true), "clean task cannot be completed");
    }
    // Both geometry/resource and resource/render barriers must be real.
    let mut initial = DisplayUpdates::new();
    for task in [T::BodyResources3d, T::ClothResources3d,
        T::OverlayResources3d, T::Render3d, T::DrawData2d] {
        assert!(!initial.ready_tasks().contains(&task));
        assert!(!initial.finish(task, true), "blocked task cannot clear its flag");
    }
    assert_tasks(&initial.pending_tasks(), &ALL);

    for target in ALL {
        let mut updates = DisplayUpdates::new();
        reach(&mut updates, target);
        let before = updates.pending_tasks();
        assert!(before.contains(&target));
        assert!(updates.finish(target, false), "record an actually attempted failure");
        assert_tasks(&updates.pending_tasks(), &before);
        assert!(updates.ready_tasks().contains(&target), "failure remains retryable");
        assert_ready_order(&updates);
        for downstream in ALL {
            if before.contains(&downstream) && prerequisites(downstream).contains(&target) {
                assert!(!updates.ready_tasks().contains(&downstream));
                assert!(!updates.finish(downstream, true), "upstream failure blocks completion");
            }
        }
        assert_tasks(&updates.pending_tasks(), &before);
        assert!(updates.finish(target, true));
        let remaining: Vec<_> = before.into_iter().filter(|t| *t != target).collect();
        assert_tasks(&updates.pending_tasks(), &remaining);
        assert!(!updates.finish(target, true), "cannot clear completed work again");
        assert_ready_order(&updates);
        assert_tasks(&settle(&mut updates), &remaining);
        assert!(updates.pending_tasks().is_empty());
    }

    // A failed offscreen draw must not recreate its already-updated
    // geometry, GPU resource data or registered colour texture storage.
    let mut updates = clean();
    updates.invalidate(C::CameraChanged);
    assert!(updates.finish(T::Render3d, false));
    assert!(updates.finish(T::GuiFrame, true));
    assert_tasks(&updates.ready_tasks(), &[T::Render3d]);
    assert_tasks(&settle(&mut updates), &[T::Render3d]);
}

/// Panel-local work, with shared Inspector and GUI intentionally separate.
fn local_tasks(pane: DisplayPane) -> &'static [T] {
    match pane {
        DisplayPane::ThreeD => &[T::Body3d, T::Cloth3d, T::Overlay3d,
            T::BodyResources3d, T::ClothResources3d, T::OverlayResources3d,
            T::Target3d, T::Render3d],
        DisplayPane::TwoD => &[T::Body2d, T::Cloth2d, T::Overlay2d, T::DrawData2d],
    }
}

/// RV-P1-UT-051: Both directions of hiding one panel. Pending tasks are
/// retained but not ready. The current shared source still advances through
/// genuine ViewerState operations. The update planner stores only work
/// kinds, not queued snapshots; actual panel dispatch is covered in IT-031.
#[test]
fn rv_p1_ut_051_hidden_panel_defers_and_coalesces_latest_state() {
    for (hidden, visible_mode) in [
        (DisplayPane::ThreeD, PanelMode::TwoD),
        (DisplayPane::TwoD, PanelMode::ThreeD),
    ] {
        let mut view = state(true);
        let mut updates = clean();
        let local = local_tasks(hidden);
        let mut layout = view.panels().clone();
        layout.mode = visible_mode;
        view.set_panels(layout);
        updates.set_visible(hidden, false);
        assert_tasks(&settle(&mut updates), &[T::GuiFrame]);
        updates.set_visible(hidden, false);
        assert!(updates.pending_tasks().is_empty(), "unchanged visibility");
        // A size change while hidden is deferred, including 3D target storage.
        updates.invalidate(if hidden == DisplayPane::ThreeD {
            C::Viewport3dChanged
        } else { C::Viewport2dChanged });
        assert_tasks(&settle(&mut updates), &[T::GuiFrame]);
        assert!(updates.pending_tasks().iter().all(|t| local.contains(t)));

        for (basic, stage) in [(false, Stage::Bridge), (true, Stage::GravityResponse),
            (false, Stage::Final)] {
            let mut result = fixture(basic, GravityCase::On);
            // A unique latest result coordinate, independent of any cached
            // older display data. This is not a change to the actual Solver.
            if stage == Stage::Final {
                result.strips[0].debug.final_result.positions_m[0] = DVec3::new(17.0, 3.0, -2.0);
            }
            let key = CpKey { case: result.input.case,
                stable_id: result.strips[0].points[0].stable_id };
            view.adopt_result(result);
            updates.invalidate(C::ResultAdopted { body_changed: true });
            view.set_stage(stage);
            updates.invalidate(C::StageChanged);
            assert!(view.select(key));
            updates.invalidate(C::SelectionChanged);
            updates.invalidate(C::OverlaySettingsChanged);
            assert!(updates.ready_tasks().iter().all(|t| !local.contains(t)));
            let pending_hidden: Vec<_> = updates.pending_tasks().into_iter()
                .filter(|t| local.contains(t)).collect();
            assert!(!pending_hidden.is_empty());
            for task in &pending_hidden {
                assert!(!updates.finish(*task, true), "hidden work must not be completed");
            }
            let ran = settle(&mut updates);
            assert!(ran.contains(&T::Inspector));
            assert!(ran.contains(&T::GuiFrame));
            assert!(ran.contains(&if hidden == DisplayPane::ThreeD { T::DrawData2d } else { T::Render3d }));
            assert!(ran.iter().all(|t| !local.contains(t)));
            assert_tasks(&updates.pending_tasks(), &pending_hidden);
            assert_eq!(view.stage(), stage);
            assert_eq!(view.selected(), Some(key));
            assert!(view.selected_details().is_some());
        }
        // Latest shared values are retained regardless of panel visibility.
        assert_eq!(view.stage(), Stage::Final);
        assert_eq!(view.selected_details().unwrap().position_m, DVec3::new(17.0, 3.0, -2.0));
        assert!(updates.ready_tasks().is_empty());
        let pending = updates.pending_tasks();
        let mut layout = view.panels().clone();
        layout.mode = PanelMode::Both;
        view.set_panels(layout);
        updates.set_visible(hidden, true);
        let mut expected = pending;
        expected.push(T::GuiFrame);
        assert_tasks(&updates.pending_tasks(), &expected);
        assert_tasks(&settle(&mut updates), &expected);
        assert_eq!(view.selected_details().unwrap().position_m, DVec3::new(17.0, 3.0, -2.0));
        assert!(updates.pending_tasks().is_empty());

        // A hide/show cycle with valid retained caches only needs GUI;
        // resizing is an independent explicit invalidation.
        updates.set_visible(hidden, false);
        assert_tasks(&settle(&mut updates), &[T::GuiFrame]);
        updates.set_visible(hidden, true);
        assert_tasks(&settle(&mut updates), &[T::GuiFrame]);
    }
}

/// RV-P1-UT-052: Request ID/status notification and GUI frame request are
/// not dirty 3D geometry or offscreen render work. A 3D-only invalidation
/// requests a GUI frame but remains independently pending when that frame
/// request is serviced.
#[test]
fn rv_p1_ut_052_gui_frame_and_render_are_independent_of_request_id() {
    let mut updates = clean();
    updates.invalidate(C::RequestIdChanged);
    assert!(updates.pending_tasks().is_empty());
    updates.invalidate(C::WorkerProgress);
    assert_tasks(&updates.pending_tasks(), &[T::GuiFrame]);
    updates.invalidate(C::GuiRepaintRequested);
    assert_tasks(&settle(&mut updates), &[T::GuiFrame]);

    updates.invalidate(C::CameraChanged);
    assert_tasks(&updates.pending_tasks(), &[T::Render3d, T::GuiFrame]);
    updates.invalidate(C::RequestIdChanged);
    assert!(updates.finish(T::GuiFrame, true));
    assert_tasks(&updates.pending_tasks(), &[T::Render3d]);
    updates.invalidate(C::RequestIdChanged);
    assert_tasks(&updates.pending_tasks(), &[T::Render3d]);
    assert!(updates.finish(T::Render3d, true));
    assert!(updates.pending_tasks().is_empty());

    // Worker progress during a pending Stage update does not clear any
    // previously dirtied task or mark the offscreen target for recreation.
    updates.invalidate(C::StageChanged);
    let pending = updates.pending_tasks();
    updates.invalidate(C::WorkerProgress);
    updates.invalidate(C::RequestIdChanged);
    assert_tasks(&updates.pending_tasks(), &pending);
    assert!(!updates.pending_tasks().contains(&T::Target3d));
    assert_tasks(&settle(&mut updates), &pending);
    assert!(updates.ready_tasks().is_empty());
}
