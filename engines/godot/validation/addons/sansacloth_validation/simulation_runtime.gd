extends RefCounted

# GSR-008C-03: Controller-to-Solver runtime.
# The current solver is quasi-static and returns a complete result per call.
# This runtime does not implement incremental cloth simulation.

const SimulationController = preload(
    "res://addons/sansacloth_validation/simulation_controller.gd"
)

const SolverAdapter = preload(
    "res://addons/sansacloth_validation/solver_adapter.gd"
)

var controller = SimulationController.new()
var solver = SolverAdapter.new()

var case_data: Dictionary = {}
var settings: Dictionary = {}

var current_result: Dictionary = {}
var solve_count := 0
var initialized := false

func initialize(
    input_case: Dictionary,
    input_settings: Dictionary
) -> bool:
    if not _valid_input(input_case, input_settings):
        return false

    case_data = input_case.duplicate(true)
    settings = input_settings.duplicate(true)

    controller.reset()
    current_result = {}
    solve_count = 0
    initialized = true

    return true

func pause() -> void:
    controller.pause()

func resume() -> void:
    controller.resume()

func toggle_pause() -> void:
    controller.toggle_pause()

func step() -> bool:
    if not initialized:
        return false

    var previous_step: int = controller.step_count
    controller.step()

    return _solve_if_advanced(previous_step)

func tick() -> bool:
    if not initialized:
        return false

    var previous_step: int = controller.step_count
    controller.tick()

    return _solve_if_advanced(previous_step)

func reset() -> void:
    controller.reset()
    current_result = {}
    solve_count = 0

func get_positions() -> PackedVector3Array:
    var positions := PackedVector3Array()

    if not initialized:
        return positions

    if current_result.is_empty():
        for point in case_data["points"]:
            var value: Array = point["initial_position_m"]
            positions.append(Vector3(
                float(value[0]),
                float(value[1]),
                float(value[2])
            ))
        return positions

    for point in current_result["points"]:
        positions.append(point["final_position_m"])

    return positions

func _solve_if_advanced(previous_step: int) -> bool:
    if controller.step_count == previous_step:
        return false

    var result: Dictionary = solver.solve_case(
        case_data,
        settings
    )

    if result.is_empty():
        push_error("GSR-008C-03: Solver returned empty result.")
        return false

    current_result = result
    solve_count += 1

    return true

func _valid_input(
    input_case: Dictionary,
    input_settings: Dictionary
) -> bool:
    if input_case.get("points", []).size() != 9:
        return false

    var required_settings := [
        "conformity_reach_m",
        "collision_tolerance_m",
        "contact_epsilon_m",
        "quasi_static_gravity_scale",
        "characteristic_length_m"
    ]

    for key in required_settings:
        if not input_settings.has(key):
            return false

    return true