extends RefCounted

# GSR-007L reference-compatible solver.
# Fixed nine-point validation model; not a general cloth solver.

const WIDTH := 0.20
const DEPTH := 0.10
const FEATURE_WIDTH := 0.10

func solve_case(
    case_data: Dictionary,
    settings: Dictionary
) -> Dictionary:
    var points: Array = case_data.get("points", [])

    if points.size() != 9:
        return {}

    var kind := str(case_data.get("fixture_kind", ""))
    var layout := str(case_data.get("support_layout", ""))

    if layout != "BothEdges" and layout != "OneEdge":
        return {}

    if (
        kind != "convex"
        and kind != "concave_shallow"
        and kind != "concave_deep"
    ):
        return {}

    var gravity := _vec(case_data["gravity_m_per_s2"])
    var conformity := float(case_data["conformity"])

    var reach := float(settings["conformity_reach_m"])
    var tolerance := float(settings["collision_tolerance_m"])
    var gravity_scale := float(settings["quasi_static_gravity_scale"])
    var length_m := float(settings["characteristic_length_m"])

    var initial: Array[Vector3] = []
    var anchors: Array[bool] = []

    for i in range(9):
        var point: Dictionary = points[i]

        if int(point.get("stable_id", -1)) != i:
            return {}

        initial.append(_vec(point["initial_position_m"]))
        anchors.append(bool(point["anchor"]))

    var bridge: Array[Vector3] = initial.duplicate()

    if anchors[0] and anchors[8]:
        for i in range(1, 8):
            bridge[i] = initial[0].lerp(
                initial[8],
                float(i) / 8.0
            )

    var gravity_positions: Array[Vector3] = bridge.duplicate()

    if gravity.length_squared() > 0.0:
        var direction := gravity.normalized()

        for i in range(9):
            if anchors[i]:
                continue

            var t := float(i) / 8.0
            var weight := (
                4.0 * t * (1.0 - t)
                if layout == "BothEdges"
                else t
            )

            gravity_positions[i] += (
                direction
                * length_m
                * gravity_scale
                * weight
            )

    var output: Array[Dictionary] = []

    for i in range(9):
        var point: Dictionary = points[i]
        var u := float(point["u"])
        var v := float(point["v"])

        var qg := _query(
            kind,
            u,
            v,
            gravity_positions[i]
        )

        var conform := gravity_positions[i]
        var separation := float(qg["separation"])

        if (
            not anchors[i]
            and bool(point["supported_strip"])
            and conformity > 0.0
            and reach > 0.0
            and separation >= 0.0
            and separation < reach
        ):
            var weight := clampf(
                1.0 - separation / reach,
                0.0,
                1.0
            )

            conform = gravity_positions[i].lerp(
                qg["surface"],
                conformity * weight
            )

        var qc := _query(kind, u, v, conform)
        var collision := conform

        if float(qc["separation"]) < tolerance:
            collision += (
                qc["normal"]
                * (tolerance - float(qc["separation"]))
            )

        var qf := _query(kind, u, v, collision)

        output.append({
            "stable_id": i,
            "bridge_position_m": bridge[i],
            "gravity_position_m": gravity_positions[i],
            "conformity_position_m": conform,
            "collision_position_m": collision,
            "final_position_m": collision,
            "surface_position_m": qf["surface"],
            "surface_normal": qf["normal"],
            "separation_m": qf["separation"],
            "contact": (
                float(qf["separation"])
                <= tolerance + float(settings["contact_epsilon_m"])
            )
        })

    return {
        "points": output
    }

func _query(
    kind: String,
    u: float,
    v: float,
    current: Vector3
) -> Dictionary:
    var amplitude := 0.0

    match kind:
        "convex":
            amplitude = 0.03
        "concave_shallow":
            amplitude = -0.02
        "concave_deep":
            amplitude = -0.05
        _:
            return {}

    var x := (u - 0.5) * WIDTH
    var z := (v - 0.5) * DEPTH
    var y := 0.0
    var dydx := 0.0

    if absf(x) <= FEATURE_WIDTH * 0.5:
        var phase := 2.0 * PI * x / FEATURE_WIDTH

        y = amplitude * 0.5 * (1.0 + cos(phase))
        dydx = (
            -(amplitude * PI / FEATURE_WIDTH)
            * sin(phase)
        )

    var surface := Vector3(x, y, z)
    var normal := Vector3(
        -dydx,
        1.0,
        0.0
    ).normalized()

    return {
        "surface": surface,
        "normal": normal,
        "separation": (current - surface).dot(normal)
    }

func _vec(value: Array) -> Vector3:
    return Vector3(
        float(value[0]),
        float(value[1]),
        float(value[2])
    )