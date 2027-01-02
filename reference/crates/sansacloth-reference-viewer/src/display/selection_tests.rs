//! Phase 1 CP selection and shared display state unit-test contracts.
//! Register in display/mod.rs with `#[cfg(test)] mod selection_tests;`.
//! Reuse the Stage display fixture. Screen candidates are synthetic logical
//! pixel inputs; no camera projection, occlusion engine, GL, or Solver needed.

use std::sync::Arc;
use glam::{DVec2, DVec3};
use sansacloth_reference::validation::{GravityCase, ValidationCaseResult};
use super::{
    CameraProjection, CameraState, CpKey, CpVisibility, PanelMode, PanelState,
    PickCandidate2d, PickCandidate3d, PickSource, PickVisibility, SectionMode,
    SectionState, Stage, ViewerState, cp_marker_visible, pick_2d, pick_3d,
    selected_marker_2d, stage_tests::fixture,
};

/// Two valid, distinguishable camera configurations. These are explicit
/// test settings, not the automatically fitted camera or product defaults.
fn camera(alternate: bool) -> CameraState {
    CameraState {
        eye_m: if alternate { DVec3::new(4.0, 2.0, 1.0) } else { DVec3::new(2.0, 1.0, 4.0) },
        target_m: if alternate { DVec3::new(0.1, 0.2, 0.3) } else { DVec3::ZERO },
        up: DVec3::Y,
        projection: if alternate { CameraProjection::Orthographic } else { CameraProjection::Perspective },
        vertical_fov_rad: if alternate { 0.7 } else { 0.9 },
        orthographic_height_m: if alternate { 2.0 } else { 3.0 },
    }
}

/// Two orthonormal, right-handed section frames, with independent 2D pan,
/// scale and mode. Units are metres and logical pixels.
fn section(alternate: bool) -> SectionState {
    SectionState {
        origin_m: if alternate { DVec3::new(0.1, 0.2, 0.3) } else { DVec3::ZERO },
        normal: if alternate { DVec3::X } else { DVec3::Z },
        u: if alternate { DVec3::Y } else { DVec3::X },
        v: if alternate { DVec3::Z } else { DVec3::Y },
        mode: if alternate { SectionMode::Projection } else { SectionMode::Section },
        pan_m: if alternate { DVec2::new(0.25, -0.5) } else { DVec2::ZERO },
        metres_per_logical_pixel: if alternate { 0.002 } else { 0.001 },
    }
}

/// Explicit arbitrary panel dimensions and auxiliary visibility switches.
fn panels(mode: PanelMode, altered: bool) -> PanelState {
    PanelState {
        mode,
        size_3d_px: if altered { DVec2::new(720.0, 410.0) } else { DVec2::new(640.0, 480.0) },
        size_2d_px: if altered { DVec2::new(380.0, 330.0) } else { DVec2::new(640.0, 480.0) },
        inspector_visible: !altered,
        settings_visible: altered,
    }
}

/// Builds a shared state after initial result adoption with an explicit
/// camera/section setup; automatic initial Fit is separately tested at UT-057.
pub(super) fn state(basic: bool) -> ViewerState {
    ViewerState::new(fixture(basic, GravityCase::On), camera(false),
        section(false), panels(PanelMode::Both, false))
}

/// A CP is identified solely by Case plus stable ID, not by Strip index.
fn key(result: &ValidationCaseResult, strip: usize, point: usize) -> CpKey {
    CpKey { case: result.input.case, stable_id: result.strips[strip].points[point].stable_id }
}

/// Returns an alternative synthetic recalculation in the same Case.
/// Moving the selected identity to another Strip/point is a selection-key
/// stress case only; it does not represent a changed product Solver topology.
fn moved_identity_result(selected: CpKey) -> ValidationCaseResult {
    let mut result = fixture(true, GravityCase::On);
    assert_eq!(result.input.case, selected.case);
    assert_eq!(result.strips[0].points[0].stable_id, selected.stable_id);
    let other = result.strips[1].points[1].stable_id;
    let mut input = result.input.as_ref().clone();
    result.strips[0].points[0].stable_id = other;
    result.strips[1].points[1].stable_id = selected.stable_id;
    input.strips[0].points[0].stable_id = other;
    input.strips[1].points[1].stable_id = selected.stable_id;
    result.input = Arc::new(input);
    result.strips[1].debug.final_result.positions_m[1] = DVec3::new(3.125, -0.25, 0.75);
    result.strips[1].debug.final_result.separation_m[1] = 0.0125;
    result
}

/// Test configuration; radius and depth are not product defaults.
const RADIUS: f64 = 5.0;
const CURSOR: DVec2 = DVec2::new(100.0, 200.0);

/// Test candidate visibility settings for the common marker/pick boundary.
fn options(show_cp: bool, show_occluded_cp: bool) -> PickVisibility {
    PickVisibility { show_cp, show_occluded_cp }
}

/// 3D candidates already have render-consistent logical pixel position and
/// positive camera-space depth in metres (smaller is nearer).
fn c3(source: PickSource, offset: DVec2, depth_m: f64, visibility: CpVisibility) -> PickCandidate3d {
    PickCandidate3d { source, logical_px: CURSOR + offset, depth_m, visibility }
}

/// 2D selection has no depth field and uses the same screen distance rule.
fn c2(source: PickSource, offset: DVec2, visibility: CpVisibility) -> PickCandidate2d {
    PickCandidate2d { source, logical_px: CURSOR + offset, visibility }
}

/// Distinct keys including two Strips and a third point. Sort by ID in
/// the test oracle so the expected tie-break does not depend on fixture IDs.
fn three_keys() -> [CpKey; 3] {
    let result = fixture(true, GravityCase::On);
    let mut keys = [key(&result, 0, 0), key(&result, 1, 0), key(&result, 0, 1)];
    keys.sort_by_key(|k| k.stable_id);
    assert!(keys[0].stable_id < keys[1].stable_id && keys[1].stable_id < keys[2].stable_id);
    keys
}

/// RV-P1-UT-039: Selecting different CPs within one Case replaces the
/// single shared key, including CPs belonging to different Strips.
#[test]
fn rv_p1_ut_039_single_selection_by_case_and_stable_id() {
    let mut state = state(true);
    let first = key(state.current_result(), 0, 0);
    let second = key(state.current_result(), 1, 0);
    let third = key(state.current_result(), 1, 1);
    assert_eq!(state.selected(), None);
    for (chosen, strip, order) in [(first, 0, 0), (second, 1, 0), (third, 1, 1), (first, 0, 0)] {
        assert!(state.select(chosen));
        assert_eq!(state.selected(), Some(chosen));
        let cp = state.selected_details().expect("shared selected CP");
        assert_eq!(cp.identity.stable_id, chosen.stable_id);
        assert_eq!(cp.identity.strip_id, strip);
        assert_eq!(cp.identity.strip_order, order);
    }
}

/// RV-P1-UT-040: Retain the same key across Stage, camera, section and
/// panel changes, and same-Case recomputation even if its membership moves.
#[test]
fn rv_p1_ut_040_selection_follows_stage_and_same_case_result() {
    let mut state = state(true);
    let selected = key(state.current_result(), 0, 0);
    assert!(state.select(selected));
    for stage in [Stage::Initial, Stage::Support, Stage::Bridge, Stage::GravityResponse,
        Stage::ConformityResponse, Stage::CollisionResponse, Stage::Final] {
        state.set_stage(stage);
        assert_eq!(state.selected(), Some(selected));
        let debug = &state.current_result().strips[0].debug;
        let expected = match stage {
            Stage::Initial | Stage::Support => debug.initial_positions_m[0],
            Stage::Bridge => debug.bridge_positions_m[0],
            Stage::GravityResponse => debug.gravity_positions_m[0],
            Stage::ConformityResponse => debug.conformity_positions_m[0],
            Stage::CollisionResponse => debug.collision_positions_m[0],
            Stage::Final => debug.final_result.positions_m[0],
        };
        let details = state.selected_details().unwrap();
        assert_eq!(details.position_m, expected);
        assert_eq!(details.separation_m, (stage == Stage::Final).then_some(debug.final_result.separation_m[0]));
    }
    state.set_camera(camera(true));
    assert_eq!(state.selected(), Some(selected));
    state.set_section(section(true));
    assert_eq!(state.selected(), Some(selected));
    state.set_panels(panels(PanelMode::TwoD, true));
    assert_eq!(state.selected(), Some(selected));

    state.adopt_result(moved_identity_result(selected));
    assert_eq!(state.stage(), Stage::Final);
    assert_eq!(state.selected(), Some(selected));
    let cp = state.selected_details().unwrap();
    assert_eq!(cp.identity.stable_id, selected.stable_id);
    assert_eq!(cp.identity.strip_id, 1);
    assert_eq!(cp.identity.strip_order, 1);
    assert_eq!(cp.position_m, DVec3::new(3.125, -0.25, 0.75));
    assert_eq!(cp.separation_m, Some(0.0125));
}

/// RV-P1-UT-041: Same numeric ID in a different Case must not inherit
/// selection. In the same Case, removing the selected identity also clears it.
#[test]
fn rv_p1_ut_041_case_change_or_absent_identity_clears_selection() {
    for basic in [true, false] {
        let mut state = state(basic);
        let old = key(state.current_result(), 0, 0);
        assert!(state.select(old));
        let different = fixture(basic, GravityCase::Off);
        assert_ne!(different.input.case, old.case);
        assert!(different.strips.iter().flat_map(|s| &s.points).any(|p| p.stable_id == old.stable_id));
        state.adopt_result(different);
        assert_eq!(state.selected(), None);
        assert!(state.selected_details().is_none());
        assert!(!state.select(old), "foreign Case key rejected");
        assert_eq!(state.selected(), None);

        let selected = key(state.current_result(), 0, 0);
        assert!(state.select(selected));
        let mut missing = fixture(basic, GravityCase::Off);
        let mut input = missing.input.as_ref().clone();
        // Replace only the identity in both matching arrays; the old CP key
        // is absent without creating an inconsistent-length Debug fixture.
        assert!(missing.strips.iter().flat_map(|s| &s.points).all(|p| p.stable_id != u64::MAX - 1));
        missing.strips[0].points[0].stable_id = u64::MAX - 1;
        input.strips[0].points[0].stable_id = u64::MAX - 1;
        missing.input = Arc::new(input);
        state.adopt_result(missing);
        assert_eq!(state.selected(), None);
        assert!(state.selected_details().is_none());
        assert!(!state.select(selected), "absent key rejected");
        assert_eq!(state.selected(), None);
    }
}

/// RV-P1-UT-042: Only actual CPs and their true projections are selectable.
/// Synthetic display/section points carry no CP identity at all.
#[test]
fn rv_p1_ut_042_only_real_control_point_sources_are_selectable() {
    let [k, _, _] = three_keys();
    let opt = options(true, true);
    use CpVisibility::Visible;
    for source in [PickSource::ActualCp(k), PickSource::ProjectedCp(k)] {
        assert_eq!(pick_2d(k.case, CURSOR, RADIUS, &[c2(source, DVec2::ZERO, Visible)], opt), Some(k));
    }
    assert_eq!(pick_3d(k.case, CURSOR, RADIUS,
        &[c3(PickSource::ActualCp(k), DVec2::ZERO, 1.0, Visible)], opt), Some(k));
    for source in [PickSource::Interpolated, PickSource::ClothIntersection, PickSource::BodySectionPoint] {
        assert_eq!(pick_2d(k.case, CURSOR, RADIUS, &[c2(source, DVec2::ZERO, Visible)], opt), None);
        assert_eq!(pick_3d(k.case, CURSOR, RADIUS, &[c3(source, DVec2::ZERO, 1.0, Visible)], opt), None);
        // A closer non-CP must not win against an actual selectable point.
        assert_eq!(pick_2d(k.case, CURSOR, RADIUS, &[
            c2(source, DVec2::ZERO, Visible),
            c2(PickSource::ProjectedCp(k), DVec2::X, Visible),
        ], opt), Some(k));
        assert_eq!(pick_3d(k.case, CURSOR, RADIUS, &[
            c3(source, DVec2::ZERO, 0.5, Visible),
            c3(PickSource::ActualCp(k), DVec2::X, 1.0, Visible),
        ], opt), Some(k));
    }
}

/// RV-P1-UT-043: Inclusive radius with an exact 3-4-5 diagonal boundary.
/// Both 3D and 2D use logical pixels; distance wins before depth/ID.
#[test]
fn rv_p1_ut_043_logical_pixel_radius_and_nearest_candidate() {
    let [a, b, _] = three_keys();
    let opt = options(true, true);
    use CpVisibility::Visible;
    for (offset, eligible) in [
        (DVec2::ZERO, true), (DVec2::new(4.0, 0.0), true),
        (DVec2::new(3.0, 4.0), true), (DVec2::new(-3.0, -4.0), true),
        (DVec2::new(5.0, 0.125), false), (DVec2::new(6.0, 0.0), false),
    ] {
        let expected = eligible.then_some(a);
        assert_eq!(pick_3d(a.case, CURSOR, RADIUS,
            &[c3(PickSource::ActualCp(a), offset, 1.0, Visible)], opt), expected);
        assert_eq!(pick_2d(a.case, CURSOR, RADIUS,
            &[c2(PickSource::ProjectedCp(a), offset, Visible)], opt), expected);
    }
    assert_eq!(pick_3d(a.case, CURSOR, RADIUS, &[], opt), None);
    assert_eq!(pick_2d(a.case, CURSOR, RADIUS, &[], opt), None);
    assert_eq!(pick_3d(a.case, CURSOR, 0.0, &[c3(PickSource::ActualCp(a), DVec2::ZERO, 1.0, Visible)], opt), Some(a));
    assert_eq!(pick_2d(a.case, CURSOR, 0.0, &[c2(PickSource::ActualCp(a), DVec2::X, Visible)], opt), None);
    let mut three = [
        c3(PickSource::ActualCp(a), DVec2::new(2.0, 0.0), 0.5, Visible),
        c3(PickSource::ActualCp(b), DVec2::new(1.0, 0.0), 5.0, Visible),
    ];
    let mut two = [
        c2(PickSource::ActualCp(a), DVec2::new(2.0, 0.0), Visible),
        c2(PickSource::ProjectedCp(b), DVec2::new(1.0, 0.0), Visible),
    ];
    for _ in 0..2 {
        assert_eq!(pick_3d(a.case, CURSOR, RADIUS, &three, opt), Some(b));
        assert_eq!(pick_2d(a.case, CURSOR, RADIUS, &two, opt), Some(b));
        three.reverse(); two.reverse();
    }
}

/// RV-P1-UT-044: Exact distance ties use nearer positive camera-space
/// depth, then ascending Stable ID. Reverse input order for each variant.
#[test]
fn rv_p1_ut_044_3d_distance_depth_and_stable_id_ties() {
    let [a, b, c] = three_keys();
    let opt = options(true, true);
    use CpVisibility::Visible;
    for (depth_a, depth_b, expected) in [(2.0, 1.0, b), (1.0, 2.0, a), (1.0, 1.0, a)] {
        let mut candidates = [
            c3(PickSource::ActualCp(a), DVec2::new(-3.0, 4.0), depth_a, Visible),
            c3(PickSource::ActualCp(b), DVec2::new(3.0, 4.0), depth_b, Visible),
            c3(PickSource::ActualCp(c), DVec2::new(0.0, -5.0), 3.0, Visible),
        ];
        for _ in 0..3 {
            assert_eq!(pick_3d(a.case, CURSOR, RADIUS, &candidates, opt), Some(expected));
            candidates.rotate_left(1);
        }
        candidates.reverse();
        for _ in 0..3 {
            assert_eq!(pick_3d(a.case, CURSOR, RADIUS, &candidates, opt), Some(expected));
            candidates.rotate_left(1);
        }
    }
}

/// RV-P1-UT-045: A 2D distance tie has no camera depth criterion.
/// All permutations select the smallest Stable ID.
#[test]
fn rv_p1_ut_045_2d_ties_use_stable_id_only() {
    let [a, b, c] = three_keys();
    let opt = options(true, true);
    use CpVisibility::Visible;
    let mut candidates = [
        c2(PickSource::ProjectedCp(a), DVec2::new(-3.0, 4.0), Visible),
        c2(PickSource::ActualCp(b), DVec2::new(3.0, 4.0), Visible),
        c2(PickSource::ProjectedCp(c), DVec2::new(0.0, -5.0), Visible),
    ];
    for _ in 0..3 {
        assert_eq!(pick_2d(a.case, CURSOR, RADIUS, &candidates, opt), Some(a));
        candidates.rotate_left(1);
    }
    candidates.reverse();
    for _ in 0..3 {
        assert_eq!(pick_2d(a.case, CURSOR, RADIUS, &candidates, opt), Some(a));
        candidates.rotate_left(1);
    }
}

/// RV-P1-UT-046: Visibility admission precedes distance/depth/ID ranking.
/// 'Occluded' is an upstream observation, not a depth-buffer algorithm.
/// The same marker-visibility rule is shared with selection; hiding markers
/// does not erase a previously selected CP.
#[test]
fn rv_p1_ut_046_pick_visibility_matches_display_settings() {
    let [hidden, occluded, visible] = three_keys();
    use CpVisibility::{Hidden, Occluded, Visible};
    let mut three = [
        c3(PickSource::ActualCp(hidden), DVec2::ZERO, 0.1, Hidden),
        c3(PickSource::ActualCp(occluded), DVec2::X, 0.5, Occluded),
        c3(PickSource::ActualCp(visible), DVec2::new(2.0, 0.0), 2.0, Visible),
    ];
    let mut two = [
        c2(PickSource::ActualCp(hidden), DVec2::ZERO, Hidden),
        c2(PickSource::ProjectedCp(occluded), DVec2::X, Occluded),
        c2(PickSource::ProjectedCp(visible), DVec2::new(2.0, 0.0), Visible),
    ];
    for show_cp in [false, true] {
        for show_occluded_cp in [false, true] {
            let opt = options(show_cp, show_occluded_cp);
            assert!(!cp_marker_visible(Hidden, opt));
            assert_eq!(cp_marker_visible(Visible, opt), show_cp);
            assert_eq!(cp_marker_visible(Occluded, opt), show_cp && show_occluded_cp);
            let expected = if !show_cp { None } else if show_occluded_cp { Some(occluded) } else { Some(visible) };
            for _ in 0..2 {
                assert_eq!(pick_3d(visible.case, CURSOR, RADIUS, &three, opt), expected);
                assert_eq!(pick_2d(visible.case, CURSOR, RADIUS, &two, opt), expected);
                three.reverse(); two.reverse();
            }
        }
    }
    // At equal distance/depth the invisible smallest ID cannot beat a
    // visible candidate. A foreign Case must never become a CP selection.
    let foreign_result = fixture(false, GravityCase::On);
    let foreign = key(&foreign_result, 0, 0);
    assert_eq!(pick_3d(visible.case, CURSOR, RADIUS, &[
        c3(PickSource::ActualCp(hidden), DVec2::X, 1.0, Hidden),
        c3(PickSource::ActualCp(visible), DVec2::X, 1.0, Visible),
        c3(PickSource::ActualCp(foreign), DVec2::ZERO, 0.5, Visible),
    ], options(true, false)), Some(visible));
    assert_eq!(pick_2d(visible.case, CURSOR, RADIUS, &[
        c2(PickSource::ProjectedCp(hidden), DVec2::X, Hidden),
        c2(PickSource::ProjectedCp(visible), DVec2::X, Visible),
        c2(PickSource::ProjectedCp(foreign), DVec2::ZERO, Visible),
    ], options(true, false)), Some(visible));
}

/// RV-P1-UT-047: The actual Section-derived candidate list changes when
/// a CP leaves/re-enters the section. A crossing/interpolated point must not
/// masquerade as the selected CP. Retain the identity independently.
#[test]
fn rv_p1_ut_047_section_outside_keeps_selection_without_marker() {
    for basic in [true, false] {
        let mut state = state(basic);
        let selected = key(state.current_result(), 0, 0);
        let other = key(state.current_result(), 0, 1);
        assert!(state.select(selected));
        let opt = options(true, false);
        let first = c2(PickSource::ActualCp(selected), DVec2::new(2.0, 3.0), CpVisibility::Visible);
        assert_eq!(selected_marker_2d(&state, &[first], opt), Some(first.logical_px));

        let mut moved = section(false);
        moved.origin_m = DVec3::new(0.0, 0.0, 0.5);
        state.set_section(moved);
        let outside = [
            c2(PickSource::ClothIntersection, DVec2::ZERO, CpVisibility::Visible),
            c2(PickSource::ActualCp(other), DVec2::X, CpVisibility::Visible),
        ];
        assert_eq!(selected_marker_2d(&state, &outside, opt), None);
        assert_eq!(state.selected(), Some(selected));
        assert!(state.selected_details().is_some());

        state.set_section(section(false));
        let returned = c2(PickSource::ActualCp(selected), DVec2::new(-1.0, 2.0), CpVisibility::Visible);
        assert_eq!(selected_marker_2d(&state, &[returned], opt), Some(returned.logical_px));
        assert_eq!(selected_marker_2d(&state, &[returned], options(false, false)), None);
        assert_eq!(state.selected(), Some(selected), "hidden marker is not deselection");
    }
}

/// RV-P1-UT-048: Layout, area sizes and auxiliary panel toggles do not
/// discard the adopted result, Stage or selection, or couple camera/section.
#[test]
fn rv_p1_ut_048_layout_changes_preserve_common_and_local_state() {
    for basic in [true, false] {
        let mut state = state(basic);
        let selected = key(state.current_result(), 0, 0);
        state.set_stage(Stage::GravityResponse);
        assert!(state.select(selected));
        let source = Arc::clone(&state.current_result().input);
        let original: Vec<_> = state.current_result().strips.iter()
            .map(|s| (s.strip_id, s.points.clone(), s.debug.clone())).collect();
        state.set_camera(camera(true));
        assert_eq!(state.section(), &section(false));
        state.set_section(section(true));
        assert_eq!(state.camera(), &camera(true));
        for mode in [PanelMode::ThreeD, PanelMode::TwoD, PanelMode::Both] {
            for altered in [false, true] {
                for inspector_visible in [false, true] {
                    for settings_visible in [false, true] {
                        let mut layout = panels(mode, altered);
                        layout.inspector_visible = inspector_visible;
                        layout.settings_visible = settings_visible;
                        state.set_panels(layout.clone());
                        assert_eq!(state.panels(), &layout);
                        assert_eq!(state.stage(), Stage::GravityResponse);
                        assert_eq!(state.selected(), Some(selected));
                        assert_eq!(state.camera(), &camera(true));
                        assert_eq!(state.section(), &section(true));
                        assert!(Arc::ptr_eq(&state.current_result().input, &source));
                        assert_eq!(state.current_result().strips.len(), original.len());
                        for (strip, (id, points, debug)) in state.current_result().strips.iter().zip(&original) {
                            assert_eq!(strip.strip_id, *id);
                            assert_eq!(&strip.points, points);
                            assert_eq!(&strip.debug, debug);
                        }
                    }
                }
            }
        }
    }
}
