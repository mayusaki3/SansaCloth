extends SceneTree

const SNAPSHOT := (
    "res://addons/sansacloth_validation/"
    + "reference-results/GSR-007L-integrated.json"
)

const EPSILON := 0.000001

func _initialize() -> void:
    if not FileAccess.file_exists(SNAPSHOT):
        _fail("MISSING_SNAPSHOT")
        return

    var doc = JSON.parse_string(
        FileAccess.get_file_as_string(SNAPSHOT)
    )

    if not (doc is Dictionary):
        _fail("INVALID_JSON")
        return

    if doc.get("schema", "") != "GSR-007L-integrated-v1":
        _fail("INVALID_SCHEMA")
        return

    var cases: Array = doc.get("cases", [])

    if cases.is_empty():
        _fail("NO_CASES")
        return

    var points: Array = cases[0].get("points", [])

    if points.size() != 9:
        _fail("POINT_COUNT")
        return

    var initial := PackedVector3Array()
    var final_positions := PackedVector3Array()

    for i in range(9):
        var point: Dictionary = points[i]

        if int(point.get("stable_id", -1)) != i:
            _fail("STABLE_ID")
            return

        initial.append(
            _to_vector(point["initial_position_m"])
        )

        final_positions.append(
            _to_vector(point["final_position_m"])
        )

    var mesh_instance := MeshInstance3D.new()

    if not _update_mesh(mesh_instance, final_positions):
        _fail("MESH_CREATE")
        return

    if not _compare_vertices(
        mesh_instance,
        final_positions
    ):
        _fail("FINAL_VERTEX_MISMATCH")
        return

    if not _update_mesh(mesh_instance, initial):
        _fail("RESET_MESH")
        return

    if not _compare_vertices(
        mesh_instance,
        initial
    ):
        _fail("RESET_VERTEX_MISMATCH")
        return

    if not _update_mesh(mesh_instance, final_positions):
        _fail("REAPPLY_MESH")
        return

    if not _compare_vertices(
        mesh_instance,
        final_positions
    ):
        _fail("REAPPLY_VERTEX_MISMATCH")
        return

    mesh_instance.free()

    print("SANSA_GODOT|GSR-008C|VERTICES|9")
    print("SANSA_GODOT|GSR-008C|MESH_UPDATE|PASS")
    print("SANSA_GODOT|GSR-008C|RESET|PASS")
    print("SANSA_GODOT|GSR-008C|PASS")

    quit(0)

func _to_vector(value: Array) -> Vector3:
    return Vector3(
        float(value[0]),
        float(value[1]),
        float(value[2])
    )

func _update_mesh(
    mesh_instance: MeshInstance3D,
    positions: PackedVector3Array
) -> bool:
    if positions.size() != 9:
        return false

    var arrays := []
    arrays.resize(Mesh.ARRAY_MAX)
    arrays[Mesh.ARRAY_VERTEX] = positions

    var mesh := ArrayMesh.new()
    mesh.add_surface_from_arrays(
        Mesh.PRIMITIVE_LINE_STRIP,
        arrays
    )

    if mesh.get_surface_count() != 1:
        return false

    mesh_instance.mesh = mesh

    return true

func _compare_vertices(
    mesh_instance: MeshInstance3D,
    expected: PackedVector3Array
) -> bool:
    if not (mesh_instance.mesh is ArrayMesh):
        return false

    var arrays = mesh_instance.mesh.surface_get_arrays(0)
    var actual: PackedVector3Array = (
        arrays[Mesh.ARRAY_VERTEX]
    )

    if actual.size() != expected.size():
        return false

    for i in range(expected.size()):
        if actual[i].distance_to(expected[i]) > EPSILON:
            return false

    return true

func _fail(reason: String) -> void:
    printerr(
        "SANSA_GODOT|GSR-008C|FAIL|",
        reason
    )
    quit(1)