extends SceneTree

const SimulationRuntime = preload(
    "res://addons/sansacloth_validation/simulation_runtime.gd"
)

const MeshUpdateAdapter = preload(
    "res://addons/sansacloth_validation/mesh_update_adapter.gd"
)

const SNAPSHOT := (
    "res://addons/sansacloth_validation/"
    + "reference-results/GSR-007L-integrated.json"
)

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

    if cases.size() != 36:
        _fail("CASE_COUNT")
        return

    # Select a case where the final geometry differs from the initial.
    var case_data: Dictionary = {}
    var epsilon := float(doc["comparison_epsilon"])

    for candidate in cases:
        var changed := false

        for point in candidate["points"]:
            if _vec(point["initial_position_m"]).distance_to(
                _vec(point["final_position_m"])
            ) > epsilon:
                changed = true
                break

        if changed:
            case_data = candidate
            break

    if case_data.is_empty():
        _fail("NO_MOVEMENT_CASE")
        return

    var runtime = SimulationRuntime.new()
    var adapter = MeshUpdateAdapter.new()
    var target := MeshInstance3D.new()

    if not runtime.initialize(case_data, doc):
        _fail("RUNTIME_INITIALIZE")
        return

    if not adapter.initialize(
        target,
        runtime.get_positions()
    ):
        _fail("MESH_INITIALIZE")
        return

    if not _matches(
        adapter.get_positions(),
        case_data,
        "initial_position_m",
        epsilon
    ):
        _fail("INITIAL_POSITIONS")
        return

    # Paused tick: no solver execution, no mesh update.
    if runtime.tick():
        _fail("PAUSED_TICK")
        return

    if adapter.update_count != 0:
        _fail("PAUSED_UPDATE_COUNT")
        return

    if not _matches(
        adapter.get_positions(),
        case_data,
        "initial_position_m",
        epsilon
    ):
        _fail("PAUSED_POSITIONS")
        return

    # Step: solve and update the mesh.
    if not runtime.step():
        _fail("STEP")
        return

    if not adapter.update_positions(
        runtime.get_positions()
    ):
        _fail("STEP_MESH_UPDATE")
        return

    if adapter.update_count != 1:
        _fail("STEP_UPDATE_COUNT")
        return

    if not _matches(
        adapter.get_positions(),
        case_data,
        "final_position_m",
        epsilon
    ):
        _fail("STEP_FINAL_POSITIONS")
        return

    # Running tick: solve and update again.
    runtime.resume()

    if not runtime.tick():
        _fail("RUNNING_TICK")
        return

    if not adapter.update_positions(
        runtime.get_positions()
    ):
        _fail("RUNNING_MESH_UPDATE")
        return

    if adapter.update_count != 2:
        _fail("RUNNING_UPDATE_COUNT")
        return

    if not _matches(
        adapter.get_positions(),
        case_data,
        "final_position_m",
        epsilon
    ):
        _fail("RUNNING_FINAL_POSITIONS")
        return

    # Reset: restore initial geometry.
    runtime.reset()

    if not adapter.update_positions(
        runtime.get_positions()
    ):
        _fail("RESET_MESH_UPDATE")
        return

    if adapter.update_count != 3:
        _fail("RESET_UPDATE_COUNT")
        return

    if not _matches(
        adapter.get_positions(),
        case_data,
        "initial_position_m",
        epsilon
    ):
        _fail("RESET_INITIAL_POSITIONS")
        return

    # Re-step must reproduce the same final geometry.
    if not runtime.step():
        _fail("RESTEP")
        return

    if not adapter.update_positions(
        runtime.get_positions()
    ):
        _fail("RESTEP_MESH_UPDATE")
        return

    if adapter.update_count != 4:
        _fail("RESTEP_UPDATE_COUNT")
        return

    if not _matches(
        adapter.get_positions(),
        case_data,
        "final_position_m",
        epsilon
    ):
        _fail("RESTEP_FINAL_POSITIONS")
        return

    print(
        "SANSA_GODOT|GSR-008C|RUNTIME_MESH|CASE|",
        case_data["case_id"]
    )

    print(
        "SANSA_GODOT|GSR-008C|RUNTIME_MESH|VERTICES|",
        adapter.get_positions().size()
    )

    print(
        "SANSA_GODOT|GSR-008C|RUNTIME_MESH|UPDATES|",
        adapter.update_count
    )

    print("SANSA_GODOT|GSR-008C|RUNTIME_MESH|PAUSED|PASS")
    print("SANSA_GODOT|GSR-008C|RUNTIME_MESH|STEP|PASS")
    print("SANSA_GODOT|GSR-008C|RUNTIME_MESH|RUNNING|PASS")
    print("SANSA_GODOT|GSR-008C|RUNTIME_MESH|RESET|PASS")
    print("SANSA_GODOT|GSR-008C|RUNTIME_MESH|RESTEP|PASS")
    print("SANSA_GODOT|GSR-008C|RUNTIME_MESH|PASS")

    adapter.clear()
    target.free()

    quit(0)

func _matches(
    actual: PackedVector3Array,
    case_data: Dictionary,
    field: String,
    epsilon: float
) -> bool:
    var points: Array = case_data["points"]

    if actual.size() != points.size():
        return false

    for i in range(points.size()):
        var expected := _vec(points[i][field])

        if actual[i].distance_to(expected) > epsilon:
            return false

    return true

func _vec(value: Array) -> Vector3:
    return Vector3(
        float(value[0]),
        float(value[1]),
        float(value[2])
    )

func _fail(reason: String) -> void:
    printerr(
        "SANSA_GODOT|GSR-008C|RUNTIME_MESH|FAIL|",
        reason
    )
    quit(1)