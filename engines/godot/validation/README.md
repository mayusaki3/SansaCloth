# SansaCloth Godot Validation (bootstrap)

This validation scaffold includes verified GSR-007K / GSR-007L
analytic fixture numerical parity, GSR-001 EditorPlugin scene
generation, and GSR-008B / GSR-008C interactive validation.

The validation runtime supports pause, step, reset, fixture-driven
solver execution, and visual mesh comparison.

Production SansaCloth solver integration with arbitrary garment
meshes remains unverified.

## Setup

1. Create a Godot 4 project (or use a disposable existing one).
2. Copy the `addons/sansacloth_validation` directory into the Godot project's `res://addons/`.
3. In **Project > Project Settings > Plugins**, enable **SansaCloth Validation**.
4. In **Project > Tools**, select **SansaCloth: Setup Validation Scene**.
5. Open `res://validation/sansacloth_validation.tscn` and use **Run Current Scene (F6)**.
6. Use the following controls in the running validation scene:
   - Up / Down: Move the cloth placeholder.
   - Enter: Reset the cloth placeholder position.
   - Space: Toggle simulation running / paused.
   - N: Execute one simulation step.
   - R: Reset the simulation.
   - V: Toggle separated / overlay comparison display.

The setup is non-destructive: it does not overwrite an existing scene. Generated scenes stay available after running. The scene uses Godot's native Y-up coordinates and metres.

## Validation status

- EditorPlugin load: **PASS (GSR-001)**.
- Scene generation and persistence: **PASS (GSR-001 / GSR-008C-07-09)**.
- Existing scene non-overwrite: **PASS (GSR-001 / GSR-008C-07-09)**.
- Simulation controller: **PASS (GSR-008B)**.
- Fixture-driven solver adapter: **PASS (GSR-008C)**.
- Simulation runtime integration: **PASS (GSR-008C)**.
- Validation mesh update: **PASS (GSR-008C)**.
- Initial shape / solver shape comparison: **PASS (GSR-008C)**.
- Separated / overlay display switching: **PASS (GSR-008C)**.
- Reference fixture numerical parity: **PASS (GSR-007K / GSR-007L)**.
- Production garment mesh integration: **UNVERIFIED**.
- Cross-platform compatibility: **UNVERIFIED**.

The GSR-008C validation mesh is generated and updated from
fixture-driven solver output. This does not establish integration
with arbitrary production garment meshes.
## Next implementation gate

GSR-008B / GSR-008C establish interactive operation and
fixture-driven solver-to-mesh integration in the Godot
validation environment.

The next implementation gate is production garment mesh
integration, including topology handling, vertex mapping,
runtime updates, and validation against the Rust reference
where applicable.

Keep generated runtime output separate from tracked
reference fixtures.
## GSR-007L execution

Verified on 2026-10-24 using Godot 4.7.2 stable.

- Cases: 36
- Points: 324
- Contacts: 61
- Maximum position error: 7.50856e-9 m
- Tolerance: 1e-6
- Mismatches: 0
- Exit code: 0

Run from a disposable Godot project containing
the repository's addons/sansacloth_validation.

Test script:
`res://addons/sansacloth_validation/tests/gsr_007l_integrated_parity_test.gd`

Reference snapshot:
`res://addons/sansacloth_validation/reference-results/GSR-007L-integrated.json`

The test independently computes the integrated
solver pipeline and compares its results with
the Rust reference snapshot.

This result does not establish EditorPlugin,
interactive scene, real mesh, or cross-platform
validation.

## GSR-001 execution

Verified on 2026-10-28 using Godot 4.7.2 stable
on Windows 11 with the Compatibility renderer.

- EditorPlugin load: PASS
- Validation scene generation: PASS
- Scene persistence: PASS
- Required nodes: PASS
- Existing scene detection: PASS
- Non-overwrite: PASS

The generated scene was reopened after restarting
Godot Editor. Repeating Setup Validation Scene
reported SANSA_GODOT|SETUP|EXISTS.

The scene SHA256 remained unchanged.

This verification does not establish real mesh
integration, interactive solver operation or
cross-platform compatibility.

## GSR-008B / GSR-008C verification result

Environment:
- Godot: 4.7.2 stable
- Platform: Windows 11
- Renderer: Compatibility / OpenGL 3.3
- GPU: NVIDIA GeForce RTX 4050 Laptop GPU

Verified capabilities:
- Simulation pause, step, and reset
- Fixture-driven solver adapter
- Solver runtime integration
- Runtime mesh vertex updates
- Initial shape and solver shape visualization
- Separated / overlay comparison switching
- Editor-generated validation scene initialization

Solver adapter comparison:
- Cases: 36
- Points: 324
- Maximum position error: 7.50856e-9 m
- Mismatches: 0

Final automated regression:
- Controller: PASS
- Mesh update: PASS
- Solver adapter: PASS
- Simulation runtime: PASS
- Runtime-to-mesh integration: PASS
- Display mode: PASS
- Total: 6 / 6 PASS

GSR-008C-07-09 generated-scene regression:
- Scene generation: PASS
- Camera position: PASS
- Required nodes: PASS
- Solver initialization: PASS
- Initial separated display: PASS
- Existing scene non-overwrite: PASS
- Total: 6 / 6 PASS

Generated scene SHA256:
25DB9D49E1A0F614A9000B151A35B4F29B517CC46CE3DE025E022145F4EDE382

Scope:
Fixture-driven validation runtime and generated validation mesh.
Production garment mesh integration and cross-platform
compatibility remain unverified.
