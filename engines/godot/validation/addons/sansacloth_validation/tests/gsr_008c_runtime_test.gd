extends SceneTree

const SimulationRuntime = preload(
    "res://addons/sansacloth_validation/simulation_runtime.gd"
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

    var cases: Array = doc.get("cases", [])

    if cases.size() != 36:
        _fail("CASE_COUNT")
        return

    var runtime = SimulationRuntime.new()
    var case_data: Dictionary = cases[0]

    if not runtime.initialize(case_data, doc):
        _fail("INITIALIZE")
        return

    if not _state(runtime, true, 0, 0):
        _fail("INITIAL_STATE")
        return

    if runtime.get_positions().size() != 9:
        _fail("INITIAL_POSITIONS")
        return

    # A paused tick must not run the solver.
    if runtime.tick():
        _fail("PAUSED_TICK")
        return

    if not _state(runtime, true, 0, 0):
        _fail("PAUSED_TICK_STATE")
        return

    # A single step is allowed while paused.
    if not runtime.step():
        _fail("STEP")
        return

    if not _state(runtime, true, 1, 1):
        _fail("STEP_STATE")
        return

    if not _matches_final(runtime, case_data, doc):
        _fail("STEP_RESULT")
        return

    # Resume changes the state but does not solve.
    runtime.resume()

    if not _state(runtime, false, 1, 1):
        _fail("RESUME_STATE")
        return

    # Running tick advances exactly once.
    if not runtime.tick():
        _fail("RUNNING_TICK")
        return

    if not _state(runtime, false, 2, 2):
        _fail("RUNNING_TICK_STATE")
        return

    # Manual step must not advance while running.
    if runtime.step():
        _fail("RUNNING_STEP")
        return

    if not _state(runtime, false, 2, 2):
        _fail("RUNNING_STEP_STATE")
        return

    runtime.pause()

    if not _state(runtime, true, 2, 2):
        _fail("PAUSE_STATE")
        return

    if runtime.tick():
        _fail("PAUSED_TICK_AFTER_RUN")
        return

    if not _state(runtime, true, 2, 2):
        _fail("PAUSED_TICK_AFTER_RUN_STATE")
        return

    # Reset must restore initial positions without solving.
    runtime.reset()

    if not _state(runtime, true, 0, 0):
        _fail("RESET_STATE")
        return

    if not runtime.current_result.is_empty():
        _fail("RESET_RESULT")
        return

    if not _matches_initial(runtime, case_data, doc):
        _fail("RESET_POSITIONS")
        return

    # A new step after reset must reproduce the same result.
    if not runtime.step():
        _fail("RESTEP")
        return

    if not _state(runtime, true, 1, 1):
        _fail("RESTEP_STATE")
        return

    if not _matches_final(runtime, case_data, doc):
        _fail("RESTEP_RESULT")
        return

    print("SANSA_GODOT|GSR-008C|RUNTIME|PAUSED_TICK|PASS")
    print("SANSA_GODOT|GSR-008C|RUNTIME|STEP|PASS")
    print("SANSA_GODOT|GSR-008C|RUNTIME|RUNNING_TICK|PASS")
    print("SANSA_GODOT|GSR-008C|RUNTIME|RUNNING_STEP_BLOCKED|PASS")
    print("SANSA_GODOT|GSR-008C|RUNTIME|RESET|PASS")
    print("SANSA_GODOT|GSR-008C|RUNTIME|RESTEP|PASS")
    print("SANSA_GODOT|GSR-008C|RUNTIME|PASS")

    quit(0)

func _state(
    runtime,
    expected_paused: bool,
    expected_steps: int,
    expected_solves: int
) -> bool:
    return (
        runtime.controller.paused == expected_paused
        and runtime.controller.step_count == expected_steps
        and runtime.solve_count == expected_solves
    )

func _matches_final(
    runtime,
    case_data: Dictionary,
    settings: Dictionary
) -> bool:
    var actual: PackedVector3Array = runtime.get_positions()
    var expected: Array = case_data["points"]
    var epsilon := float(settings["comparison_epsilon"])

    if actual.size() != expected.size():
        return false

    for i in range(actual.size()):
        if actual[i].distance_to(
            _vec(expected[i]["final_position_m"])
        ) > epsilon:
            return false

    return true

func _matches_initial(
    runtime,
    case_data: Dictionary,
    settings: Dictionary
) -> bool:
    var actual: PackedVector3Array = runtime.get_positions()
    var expected: Array = case_data["points"]
    var epsilon := float(settings["comparison_epsilon"])

    if actual.size() != expected.size():
        return false

    for i in range(actual.size()):
        if actual[i].distance_to(
            _vec(expected[i]["initial_position_m"])
        ) > epsilon:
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
        "SANSA_GODOT|GSR-008C|RUNTIME|FAIL|",
        reason
    )
    quit(1)