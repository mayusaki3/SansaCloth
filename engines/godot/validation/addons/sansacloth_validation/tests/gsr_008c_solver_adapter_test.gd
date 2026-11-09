extends SceneTree

const SolverAdapter = preload(
    "res://addons/sansacloth_validation/solver_adapter.gd"
)

const SNAPSHOT := (
    "res://addons/sansacloth_validation/"
    + "reference-results/GSR-007L-integrated.json"
)

const VECTOR_FIELDS := [
    "bridge_position_m",
    "gravity_position_m",
    "conformity_position_m",
    "collision_position_m",
    "final_position_m",
    "surface_position_m",
    "surface_normal"
]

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

    var epsilon := float(doc["comparison_epsilon"])
    var solver = SolverAdapter.new()

    var checked_cases := 0
    var checked_points := 0
    var mismatches := 0
    var max_error := 0.0

    for case_data in cases:
        var result: Dictionary = solver.solve_case(
            case_data,
            doc
        )

        if result.is_empty():
            _fail("EMPTY_RESULT")
            return

        var actual_points: Array = result.get("points", [])
        var expected_points: Array = case_data.get("points", [])

        if actual_points.size() != expected_points.size():
            _fail("POINT_COUNT")
            return

        for i in range(expected_points.size()):
            var actual: Dictionary = actual_points[i]
            var expected: Dictionary = expected_points[i]

            if int(actual["stable_id"]) != int(expected["stable_id"]):
                mismatches += 1

            for field in VECTOR_FIELDS:
                var actual_vector: Vector3 = actual[field]
                var expected_vector := _vec(expected[field])

                var error := actual_vector.distance_to(
                    expected_vector
                )

                max_error = maxf(max_error, error)

                if error > epsilon:
                    mismatches += 1

                    if mismatches <= 10:
                        printerr(
                            "SANSA_GODOT|GSR-008C|VECTOR_MISMATCH|",
                            case_data["case_id"],
                            "|",
                            i,
                            "|",
                            field,
                            "|",
                            error
                        )

            var separation_error := absf(
                float(actual["separation_m"])
                - float(expected["separation_m"])
            )

            max_error = maxf(
                max_error,
                separation_error
            )

            if separation_error > epsilon:
                mismatches += 1

            if bool(actual["contact"]) != bool(expected["contact"]):
                mismatches += 1

            checked_points += 1

        checked_cases += 1

    print(
        "SANSA_GODOT|GSR-008C|SOLVER_CASES|",
        checked_cases
    )

    print(
        "SANSA_GODOT|GSR-008C|SOLVER_POINTS|",
        checked_points
    )

    print(
        "SANSA_GODOT|GSR-008C|MAX_ERROR|",
        max_error
    )

    print(
        "SANSA_GODOT|GSR-008C|MISMATCHES|",
        mismatches
    )

    if checked_cases != 36 or checked_points != 324:
        _fail("COVERAGE")
        return

    if mismatches != 0:
        _fail("NUMERIC_PARITY")
        return

    print("SANSA_GODOT|GSR-008C|SOLVER_ADAPTER|PASS")
    quit(0)

func _vec(value: Array) -> Vector3:
    return Vector3(
        float(value[0]),
        float(value[1]),
        float(value[2])
    )

func _fail(reason: String) -> void:
    printerr(
        "SANSA_GODOT|GSR-008C|SOLVER_ADAPTER|FAIL|",
        reason
    )
    quit(1)