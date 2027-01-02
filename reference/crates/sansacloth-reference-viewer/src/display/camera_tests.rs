//! Phase 1 camera and screen-coordinate unit-test contracts.
//! Register in display/mod.rs. Numerical oracles use independent known
//! coordinates, not a second invocation of the projection under test.
//! No GL, actual GUI, Solver execution, or snapshot writes.

use std::{f64::consts::FRAC_PI_2, sync::Arc};
use glam::{DVec2, DVec3};
use sansacloth_reference::validation::GravityCase;
use super::{
    CameraProjection, CameraState, CpKey, CpVisibility, PanelMode,
    PickCandidate3d, PickSource, PickVisibility, Stage, ViewDirection,
    ViewerState, Viewport, camera_mapping, orbit_camera, pan_camera,
    zoom_camera, apply_view_preset, fit_camera, pick_3d, section_to_logical_px,
    selection_tests::state, stage_tests::fixture, stage_view,
};

// Comparison tolerances, not product camera limits or visual thresholds.
const EPS: f64 = 1e-10;
const SCREEN_EPS: f64 = 1e-8;

/// Known unrotated right-handed camera: +X is right, +Y is up, looking -Z.
fn camera(projection: CameraProjection) -> CameraState {
    CameraState {
        eye_m: DVec3::new(0.0, 0.0, 4.0), target_m: DVec3::ZERO, up: DVec3::Y,
        projection, vertical_fov_rad: FRAC_PI_2, orthographic_height_m: 4.0,
    }
}

/// Screen region in global logical pixels; DPI is physical pixels per point.
fn viewport(origin_px: DVec2, size_px: DVec2, dpi: f64) -> Viewport {
    Viewport { origin_px, size_px, pixels_per_point: dpi }
}

/// Assert finite, non-degenerate camera basis and valid projection parameters.
fn assert_valid(camera: &CameraState) {
    assert!(camera.eye_m.is_finite() && camera.target_m.is_finite() && camera.up.is_finite());
    let look = camera.target_m - camera.eye_m;
    assert!(look.length() > 0.0 && look.length().is_finite());
    assert!((camera.up.length() - 1.0).abs() < EPS);
    assert!(look.normalize().cross(camera.up).length() > EPS);
    assert!(camera.vertical_fov_rad > 0.0 && camera.vertical_fov_rad < std::f64::consts::PI);
    assert!(camera.orthographic_height_m.is_finite() && camera.orthographic_height_m > 0.0);
}

/// Approximate comparisons for independent numerical oracles.
fn close2(actual: DVec2, expected: DVec2) {
    assert!((actual - expected).length() < SCREEN_EPS, "{actual:?} != {expected:?}");
}
fn close3(actual: DVec3, expected: DVec3) {
    assert!((actual - expected).length() < EPS, "{actual:?} != {expected:?}");
}

/// Check the actual renderer matrix and CPU picking projection against the
/// same independent known logical pixel coordinate. The renderer consumes
/// the mapping matrix; GPU conversion/texture orientation is covered in WT.
fn assert_projection(camera: &CameraState, vp: Viewport, world: DVec3, expected: DVec2, depth: f64) {
    let mapping = camera_mapping(camera, vp).expect("valid mapping");
    let projected = mapping.project(world).expect("in front of camera");
    close2(projected.logical_px, expected);
    assert!((projected.depth_m - depth).abs() < EPS);
    let clip = mapping.view_projection * world.extend(1.0);
    assert!(clip.is_finite() && clip.w != 0.0);
    let ndc = clip.truncate() / clip.w;
    let render_px = vp.origin_px + DVec2::new(
        (ndc.x + 1.0) * vp.size_px.x / 2.0,
        (1.0 - ndc.y) * vp.size_px.y / 2.0,
    );
    close2(render_px, expected);
    close2(render_px, projected.logical_px);
}

/// RV-P1-UT-053: Center, horizontal and vertical directions, signs, and
/// depth-dependent perspective vs depth-independent orthographic projection.
#[test]
fn rv_p1_ut_053_perspective_and_orthographic_known_coordinates() {
    let vp = viewport(DVec2::new(24.0, 40.0), DVec2::new(800.0, 400.0), 1.0);
    let center = DVec2::new(424.0, 240.0);
    for projection in [CameraProjection::Perspective, CameraProjection::Orthographic] {
        let c = camera(projection);
        assert_projection(&c, vp, DVec3::ZERO, center, 4.0);
        let far_scale = if projection == CameraProjection::Perspective { 50.0 } else { 100.0 };
        let near_scale = 100.0;
        for sign in [-1.0, 1.0] {
            assert_projection(&c, vp, DVec3::new(sign, 0.0, 0.0),
                center + DVec2::new(sign * far_scale, 0.0), 4.0);
            assert_projection(&c, vp, DVec3::new(0.0, sign, 0.0),
                center + DVec2::new(0.0, -sign * far_scale), 4.0);
            assert_projection(&c, vp, DVec3::new(sign, 0.0, 2.0),
                center + DVec2::new(sign * near_scale, 0.0), 2.0);
        }
        let mapping = camera_mapping(&c, vp).unwrap();
        assert!(mapping.project(DVec3::new(0.0, 0.0, 5.0)).is_none(), "behind camera");
    }
}

/// RV-P1-UT-054: Orbit keeps the target and radius, pan translates both
/// endpoints, and zoom magnifies/reduces apparent size without invalid state.
#[test]
fn rv_p1_ut_054_orbit_pan_and_zoom() {
    let vp = viewport(DVec2::ZERO, DVec2::new(800.0, 600.0), 1.0);
    for projection in [CameraProjection::Perspective, CameraProjection::Orthographic] {
        let mut c = camera(projection);
        let target = c.target_m;
        assert!(orbit_camera(&mut c, FRAC_PI_2, 0.0));
        close3(c.target_m, target);
        close3(c.eye_m, DVec3::new(4.0, 0.0, 0.0));
        assert_valid(&c);
        let before = c.eye_m;
        assert!(orbit_camera(&mut c, 0.0, 0.2));
        assert!((c.eye_m - before).length() > 0.1);
        close3(c.target_m, target);
        assert!(((c.eye_m - target).length() - 4.0).abs() < EPS);
        assert_valid(&c);
        // Pole-adjacent repeated rotations must not create a degenerate basis.
        for pitch in [0.8, 0.8, -1.6, -0.8] {
            let _ = orbit_camera(&mut c, 0.0, pitch);
            assert_valid(&c);
            close3(c.target_m, target);
            assert!(((c.eye_m - target).length() - 4.0).abs() < EPS);
        }
        c = camera(projection);
        let eye_before = c.eye_m;
        let target_before = c.target_m;
        assert!(pan_camera(&mut c, DVec2::new(0.5, -0.25)));
        let delta = DVec3::new(0.5, -0.25, 0.0);
        close3(c.eye_m, eye_before + delta);
        close3(c.target_m, target_before + delta);
        close3(c.eye_m - c.target_m, eye_before - target_before);
        assert_valid(&c);
        let world = c.target_m + DVec3::X * 0.25;
        let size = |c: &CameraState| {
            let m = camera_mapping(c, vp).unwrap();
            (m.project(world).unwrap().logical_px - m.project(c.target_m).unwrap().logical_px).length()
        };
        let initial = size(&c);
        let target = c.target_m;
        assert!(zoom_camera(&mut c, 1.5));
        let zoomed = size(&c);
        assert!(zoomed > initial);
        assert_valid(&c);
        close3(c.target_m, target);
        assert!(zoom_camera(&mut c, 1.0 / 1.5));
        assert!(size(&c) < zoomed);
        assert_valid(&c);
        for invalid in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let before = c.clone();
            assert!(!zoom_camera(&mut c, invalid));
            assert_eq!(c, before);
        }
    }
}

/// RV-P1-UT-055: Viewpoint naming is the side of the target from which
/// it is viewed. Explicit pole up axes avoid singular look-at bases.
#[test]
fn rv_p1_ut_055_six_view_presets_have_valid_orientation() {
    let vp = viewport(DVec2::ZERO, DVec2::new(640.0, 480.0), 1.0);
    for projection in [CameraProjection::Perspective, CameraProjection::Orthographic] {
        let mut c = camera(projection);
        c.target_m = DVec3::new(1.0, 2.0, 3.0);
        c.eye_m = c.target_m + DVec3::Z * 4.0;
        let target = c.target_m;
        let presets = [
            (ViewDirection::PositiveX, DVec3::X, DVec3::Y),
            (ViewDirection::NegativeX, -DVec3::X, DVec3::Y),
            (ViewDirection::PositiveY, DVec3::Y, -DVec3::Z),
            (ViewDirection::NegativeY, -DVec3::Y, DVec3::Z),
            (ViewDirection::PositiveZ, DVec3::Z, DVec3::Y),
            (ViewDirection::NegativeZ, -DVec3::Z, DVec3::Y),
        ];
        for (direction, side, up) in presets {
            assert!(apply_view_preset(&mut c, direction));
            close3(c.target_m, target);
            close3(c.eye_m - target, side * 4.0);
            close3(c.up, up);
            assert_eq!(c.projection, projection);
            assert_valid(&c);
            let mapping = camera_mapping(&c, vp).unwrap();
            let center = mapping.project(target).unwrap().logical_px;
            close2(center, DVec2::new(320.0, 240.0));
            let above = mapping.project(target + up * 0.1).unwrap().logical_px;
            assert!(above.y < center.y);
            let right = (-side).cross(up);
            let right_px = mapping.project(target + right * 0.1).unwrap().logical_px;
            assert!(right_px.x > center.x);
        }
    }
}

/// The independent eight corners of an off-origin, anisotropic AABB.
fn box_points() -> Vec<DVec3> {
    let mut points = Vec::new();
    for x in [-2.0, 4.0] {
        for y in [1.0, 2.0] {
            for z in [-1.0, 3.0] {
                points.push(DVec3::new(x, y, z));
            }
        }
    }
    points
}

/// Verify every point is in front of camera and within the region. The
/// exact Fit distance and margin are intentionally not prescribed.
fn assert_inside(c: &CameraState, vp: Viewport, points: &[DVec3]) {
    let map = camera_mapping(c, vp).expect("valid fit mapping");
    for p in points {
        let projected = map.project(*p).expect("fit in front of camera");
        let local = projected.logical_px - vp.origin_px;
        assert!(local.x >= -SCREEN_EPS && local.y >= -SCREEN_EPS
            && local.x <= vp.size_px.x + SCREEN_EPS && local.y <= vp.size_px.y + SCREEN_EPS,
            "outside fit: {p:?} => {local:?}");
        assert!(projected.depth_m > 0.0);
    }
}

/// Collect actual Body and all Stage Cloth positions without using the
/// camera implementation's bounds calculation.
fn actual_points(view: &ViewerState) -> Vec<DVec3> {
    let result = view.current_result();
    let mut points: Vec<_> = result.input.body.display_mesh.vertices.iter()
        .map(|v| DVec3::from_array(v.position_m)).collect();
    let stage = stage_view(result, view.stage());
    for strip in &stage.strips { points.extend_from_slice(strip.positions_m); }
    points
}

/// RV-P1-UT-056: Fit an independently known range, then Fit actual
/// Body/Cloth at the current Stage. Focus uses a real selected CP location.
#[test]
fn rv_p1_ut_056_fit_contains_body_cloth_and_focuses_current_cp() {
    for projection in [CameraProjection::Perspective, CameraProjection::Orthographic] {
        for size in [DVec2::new(800.0, 400.0), DVec2::new(300.0, 600.0)] {
            let vp = viewport(DVec2::new(10.0, 20.0), size, 1.0);
            let mut c = camera(projection);
            let points = box_points();
            assert!(fit_camera(&mut c, &points, vp));
            assert_valid(&c);
            assert_inside(&c, vp, &points);
            assert_eq!(c.projection, projection);
            for invalid in [vec![], vec![DVec3::new(f64::NAN, 0.0, 0.0)]] {
                let before = c.clone();
                assert!(!fit_camera(&mut c, &invalid, vp));
                assert_eq!(c, before);
            }
            let single = [DVec3::new(2.0, 3.0, 4.0)];
            assert!(fit_camera(&mut c, &single, vp));
            assert_valid(&c);
            assert_inside(&c, vp, &single);
        }
        for basic in [true, false] {
            let mut view = state(basic);
            view.set_camera(camera(projection));
            view.set_stage(Stage::Final);
            let vp = viewport(DVec2::ZERO, DVec2::new(640.0, 480.0), 1.0);
            let source = Arc::clone(&view.current_result().input);
            let original: Vec<_> = view.current_result().strips.iter()
                .map(|s| (s.points.clone(), s.debug.clone())).collect();
            let points = actual_points(&view);
            assert!(view.fit_current(vp));
            assert_inside(view.camera(), vp, &points);
            let before = view.camera().clone();
            assert!(!view.focus_selected_cp());
            assert_eq!(view.camera(), &before);
            let selected = CpKey { case: view.current_result().input.case,
                stable_id: view.current_result().strips[0].points[1].stable_id };
            assert!(view.select(selected));
            let expected = view.current_result().strips[0].debug.final_result.positions_m[1];
            assert!(view.focus_selected_cp());
            close3(view.camera().target_m, expected);
            let m = camera_mapping(view.camera(), vp).unwrap();
            close2(m.project(expected).unwrap().logical_px, vp.size_px * 0.5);
            assert!(Arc::ptr_eq(&view.current_result().input, &source));
            assert_eq!(view.current_result().strips.len(), original.len());
            for (s, (ids, debug)) in view.current_result().strips.iter().zip(&original) {
                assert_eq!(&s.points, ids);
                assert_eq!(&s.debug, debug);
            }
        }
    }
}

/// RV-P1-UT-057: The first-result adoption boundary performs automatic
/// Fit once. Every later result or panel/Stage change preserves user pose.
#[test]
fn rv_p1_ut_057_first_adoption_fits_only_once() {
    for basic in [true, false] {
        let configured = state(basic);
        let panel = configured.panels().clone();
        let vp = viewport(DVec2::ZERO, panel.size_3d_px, 1.0);
        let mut seed = camera(CameraProjection::Perspective);
        // Deliberately far from the fixture, guaranteeing initial Fit matters.
        seed.eye_m += DVec3::splat(100.0);
        seed.target_m += DVec3::splat(100.0);
        let mut view = ViewerState::from_first_result(
            fixture(basic, GravityCase::On), seed.clone(),
            configured.section().clone(), panel, vp,
        ).expect("first result fit");
        assert_ne!(view.camera(), &seed);
        assert_inside(view.camera(), vp, &actual_points(&view));

        let mut user = view.camera().clone();
        assert!(pan_camera(&mut user, DVec2::new(0.5, 0.25)));
        view.set_camera(user.clone());
        view.set_stage(Stage::Final);
        assert_eq!(view.camera(), &user);
        for family in [basic, !basic, !basic, basic] {
            view.adopt_result(fixture(family, GravityCase::On));
            assert_eq!(view.camera(), &user);
            let mut layout = view.panels().clone();
            layout.mode = PanelMode::TwoD;
            layout.size_3d_px += DVec2::new(20.0, 10.0);
            view.set_panels(layout.clone());
            assert_eq!(view.camera(), &user);
            layout.mode = PanelMode::Both;
            view.set_panels(layout);
            assert_eq!(view.camera(), &user);
        }
        // An explicit Fit is still permitted after automatic Fit was used.
        let vp = viewport(DVec2::ZERO, view.panels().size_3d_px, 1.0);
        assert!(view.fit_current(vp));
        assert_inside(view.camera(), vp, &actual_points(&view));
    }
}

/// RV-P1-UT-058: Mathematical projection is in logical pixels; FBO
/// physical dimensions and input conversion account for DPI exactly once.
/// 2D plane coordinates are a separate orthogonal screen mapping.
#[test]
fn rv_p1_ut_058_viewport_dpi_and_picking_agree() {
    let state = state(true);
    let key = CpKey { case: state.current_result().input.case,
        stable_id: state.current_result().strips[0].points[0].stable_id };
    let c = camera(CameraProjection::Perspective);
    let mut section = state.section().clone();
    section.pan_m = DVec2::new(0.25, -0.5);
    section.metres_per_logical_pixel = 0.01;
    for size in [DVec2::new(800.0, 400.0), DVec2::new(400.0, 800.0), DVec2::new(600.0, 600.0)] {
        for dpi in [1.0, 1.25, 2.0] {
            let vp = viewport(DVec2::new(35.0, 70.0), size, dpi);
            let center = vp.origin_px + size * 0.5;
            let expected = center + DVec2::new(size.y / 8.0, -size.y / 8.0);
            let world = DVec3::new(1.0, 1.0, 0.0);
            assert_projection(&c, vp, world, expected, 4.0);
            let map = camera_mapping(&c, vp).unwrap();
            let marker = map.project(world).unwrap();
            let physical = (expected - vp.origin_px) * dpi;
            assert_eq!(vp.framebuffer_size_px(), Some([(size.x * dpi) as u32, (size.y * dpi) as u32]));
            let click = vp.framebuffer_to_logical_px(physical).unwrap();
            close2(click, expected);
            assert_eq!(pick_3d(key.case, click, 0.01, &[PickCandidate3d {
                source: PickSource::ActualCp(key), logical_px: marker.logical_px,
                depth_m: marker.depth_m, visibility: CpVisibility::Visible,
            }], PickVisibility { show_cp: true, show_occluded_cp: true }), Some(key));

            close2(section_to_logical_px(&section, vp, section.pan_m).unwrap(), center);
            close2(section_to_logical_px(&section, vp, section.pan_m + DVec2::new(0.1, 0.2)).unwrap(),
                center + DVec2::new(10.0, -20.0));
        }
    }
    for vp in [
        viewport(DVec2::ZERO, DVec2::new(0.0, 600.0), 1.0),
        viewport(DVec2::ZERO, DVec2::new(600.0, 0.0), 1.0),
        viewport(DVec2::ZERO, DVec2::new(-1.0, 600.0), 1.0),
        viewport(DVec2::ZERO, DVec2::new(f64::NAN, 600.0), 1.0),
        viewport(DVec2::ZERO, DVec2::new(600.0, f64::INFINITY), 1.0),
        viewport(DVec2::new(f64::NAN, 0.0), DVec2::splat(600.0), 1.0),
        viewport(DVec2::ZERO, DVec2::splat(600.0), 0.0),
        viewport(DVec2::ZERO, DVec2::splat(600.0), -1.0),
        viewport(DVec2::ZERO, DVec2::splat(600.0), f64::NAN),
        viewport(DVec2::ZERO, DVec2::splat(600.0), f64::INFINITY),
    ] {
        assert!(camera_mapping(&c, vp).is_none());
        assert!(vp.framebuffer_size_px().is_none());
        assert!(vp.framebuffer_to_logical_px(DVec2::ZERO).is_none());
        assert!(section_to_logical_px(&section, vp, DVec2::ZERO).is_none());
    }
}
