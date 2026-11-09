extends SceneTree

# GSR-008C-07-08-07: Display mode regression test.
# Verifies reference placement and solver/mesh invariance.
# This test does not verify rendered pixels or keyboard input.

const SCENE_PATH := (
    "res://validation/sansacloth_validation.tscn"
)

const EPSILON := 0.000001


func _initialize() -> void:
    call_deferred("_run_test")


func _run_test() -> void:
    var packed_scene: PackedScene = load(SCENE_PATH)

    if packed_scene == null:
        _fail("SCENE_LOAD")
        return

    var scene: Node3D = packed_scene.instantiate()
    root.add_child(scene)

    await process_frame

    var solver: MeshInstance3D = scene.get_node_or_null(
        "SolverClothMesh"
    )

    if solver == null:
        _fail("SOLVER_MESH")
        return

    var reference: MeshInstance3D = solver.get_node_or_null(
        "InitialShapeReference"
    )

    if reference == null:
        _fail("REFERENCE_MESH")
        return

    var runtime = scene.get("_runtime")

    if runtime == null:
        _fail("RUNTIME")
        return

    var initial_positions: PackedVector3Array = (
        runtime.get_positions()
    )

    var initial_mesh_positions: PackedVector3Array = (
        _read_mesh_positions(solver)
    )

    if initial_positions.size() != 9:
        _fail("SOLVER_VERTEX_COUNT")
        return

    if initial_mesh_positions.size() != 9:
        _fail("MESH_VERTEX_COUNT")
        return

    if not scene.get("_comparison_separated"):
        _fail("INITIAL_MODE")
        return

    print("SANSA_GODOT|GSR-008C|DISPLAY_TEST|INITIAL|PASS")

    var offset: float = scene.get(
        "comparison_vertical_offset_m"
    )

    var scale_value: float = scene.get(
        "solver_display_scale"
    )

    var expected_local_offset: float = offset / absf(scale_value)

    if absf(reference.position.y - expected_local_offset) > EPSILON:
        _fail("SEPARATED_OFFSET")
        return

    print("SANSA_GODOT|GSR-008C|DISPLAY_TEST|OFFSET|PASS")

    scene.set("_comparison_separated", false)
    scene.call("_apply_comparison_display_mode")

    if reference.position.distance_to(Vector3.ZERO) > EPSILON:
        _fail("OVERLAY_OFFSET")
        return

    print("SANSA_GODOT|GSR-008C|DISPLAY_TEST|OVERLAY|PASS")

    scene.set("_comparison_separated", true)
    scene.call("_apply_comparison_display_mode")

    if absf(reference.position.y - expected_local_offset) > EPSILON:
        _fail("RESTORE_OFFSET")
        return

    print("SANSA_GODOT|GSR-008C|DISPLAY_TEST|RESTORE|PASS")

    var final_positions: PackedVector3Array = (
        runtime.get_positions()
    )

    var final_mesh_positions: PackedVector3Array = (
        _read_mesh_positions(solver)
    )

    if not _same_positions(initial_positions, final_positions):
        _fail("SOLVER_CHANGED")
        return

    print("SANSA_GODOT|GSR-008C|DISPLAY_TEST|SOLVER|PASS")

    if not _same_positions(
        initial_mesh_positions,
        final_mesh_positions
    ):
        _fail("MESH_CHANGED")
        return

    print("SANSA_GODOT|GSR-008C|DISPLAY_TEST|MESH|PASS")

    print("SANSA_GODOT|GSR-008C|DISPLAY_TEST|PASS")
    quit(0)


# Read the vertex buffer of the current shape.
# Returns an empty array when the mesh is unavailable.
func _read_mesh_positions(target: MeshInstance3D) -> PackedVector3Array:
    if not (target.mesh is ArrayMesh):
        return PackedVector3Array()

    var array_mesh: ArrayMesh = target.mesh

    if array_mesh.get_surface_count() != 1:
        return PackedVector3Array()

    var arrays: Array = array_mesh.surface_get_arrays(0)

    return arrays[Mesh.ARRAY_VERTEX]


# Compare two vertex arrays using the test tolerance.
# Returns true only when all corresponding vertices match.
func _same_positions(
    a: PackedVector3Array,
    b: PackedVector3Array
) -> bool:
    if a.size() != b.size():
        return false

    for i in range(a.size()):
        if a[i].distance_to(b[i]) > EPSILON:
            return false

    return true


# Report a failed assertion and return a nonzero exit code.
func _fail(reason: String) -> void:
    push_error("GSR-008C-07-08-07: " + reason)
    print("SANSA_GODOT|GSR-008C|DISPLAY_TEST|FAIL|" + reason)
    quit(1)