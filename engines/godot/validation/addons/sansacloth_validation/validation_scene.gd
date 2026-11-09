extends Node3D

# GSR-008C-05: Editor visual validation.
# Quasi-static nine-point solver; not incremental cloth simulation.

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

@export var movement_speed_m_per_sec: float = 0.5
@export var initial_cloth_offset_m: float = 0.0

@onready var cloth: MeshInstance3D = $ClothPlaceholder

var _start_position: Vector3

var _runtime = SimulationRuntime.new()
var _mesh_adapter = MeshUpdateAdapter.new()

var _solver_mesh: MeshInstance3D
var _solver_ready := false

# GSR-008C-06: display-only comparison.
# This scale changes visualization, not solver coordinates.
@export var solver_display_scale: float = 4.0
var _initial_shape_mesh: MeshInstance3D

# GSR-008C-07-08-06: Display-only comparison modes.
# True: initial reference above current shape.
# False: initial reference overlaps current shape.
@export var comparison_vertical_offset_m: float = 0.4
var _comparison_separated: bool = true

# Diagnostic markers for the nine solver vertices.
# These markers do not participate in solver calculations.
var _vertex_markers: Array[MeshInstance3D] = []

# GSR-008C-07-06: Marker logging state.
# These values never affect solver or mesh updates.
var _marker_log_epsilon: float = 0.0
var _last_logged_marker_positions := PackedVector3Array()
var _marker_log_initialized: bool = false

var _space_was_down := false
var _n_was_down := false
var _r_was_down := false
var _v_was_down := false

func _ready() -> void:
    _start_position = cloth.position
    cloth.position.y += initial_cloth_offset_m

    if not _initialize_solver():
        push_error("GSR-008C-05: Solver initialization failed.")
        return

    print("SANSA_GODOT|GSR-008C|SCENE|READY")
    print("SANSA_GODOT|GSR-008B|STATE|PAUSED")

func _initialize_solver() -> bool:
    if not FileAccess.file_exists(SNAPSHOT):
        push_error("GSR-008C-05: Snapshot missing.")
        return false

    var doc = JSON.parse_string(
        FileAccess.get_file_as_string(SNAPSHOT)
    )

    if not (doc is Dictionary):
        return false

    if doc.get("schema", "") != "GSR-007L-integrated-v1":
        return false

    var cases: Array = doc.get("cases", [])
    var epsilon := float(doc["comparison_epsilon"])

    if epsilon < 0.0:
        push_error("GSR-008C-07-06: Invalid comparison epsilon.")
        return false

    _marker_log_epsilon = epsilon
    var selected: Dictionary = {}

    for candidate in cases:
        var changed := false

        for point in candidate["points"]:
            var initial := _vec(point["initial_position_m"])
            var final := _vec(point["final_position_m"])

            if initial.distance_to(final) > epsilon:
                changed = true
                break

        if changed:
            selected = candidate
            break

    if selected.is_empty():
        return false

    if not _runtime.initialize(selected, doc):
        return false

    _solver_mesh = MeshInstance3D.new()
    _solver_mesh.name = "SolverClothMesh"

    # Position the validation strip above the placeholder.
    _solver_mesh.position = Vector3(1.4, 0.7, 0.0)
    _solver_mesh.scale = Vector3.ONE * solver_display_scale

    add_child(_solver_mesh)

    if not _mesh_adapter.initialize(
        _solver_mesh,
        _runtime.get_positions()
    ):
        _solver_mesh.queue_free()
        return false

    var material := StandardMaterial3D.new()
    material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
    material.albedo_color = Color(1.0, 0.2, 0.2)
    material.no_depth_test = true

    # Keep the material on MeshInstance3D.
    # ArrayMesh is recreated whenever vertices are updated.
    _solver_mesh.material_override = material

    _create_initial_shape_reference()
    _create_vertex_markers()
    _update_vertex_markers()

    _solver_ready = true

    print(
        "SANSA_GODOT|GSR-008C|SCENE|CASE|",
        selected["case_id"]
    )

    return true

func _physics_process(_delta: float) -> void:
    if not _solver_ready:
        return

    if _runtime.tick():
        _refresh_solver_mesh()

func _process(delta: float) -> void:
    var movement := Input.get_axis("ui_down", "ui_up")
    cloth.position.y += movement * movement_speed_m_per_sec * delta

    if Input.is_action_just_pressed("ui_accept"):
        cloth.position = (
            _start_position
            + Vector3.UP * initial_cloth_offset_m
        )

    if Input.is_key_pressed(KEY_SPACE) and not _space_was_down:
        _runtime.toggle_pause()

        print(
            "SANSA_GODOT|GSR-008B|STATE|",
            "PAUSED" if _runtime.controller.paused else "RUNNING"
        )

    if Input.is_key_pressed(KEY_N) and not _n_was_down:
        if _solver_ready and _runtime.step():
            _refresh_solver_mesh()

            print(
                "SANSA_GODOT|GSR-008B|STEP|",
                _runtime.controller.step_count
            )

    if Input.is_key_pressed(KEY_R) and not _r_was_down:
        _runtime.reset()

        cloth.position = (
            _start_position
            + Vector3.UP * initial_cloth_offset_m
        )

        if _solver_ready:
            _refresh_solver_mesh()

        print("SANSA_GODOT|GSR-008B|RESET")

    if Input.is_key_pressed(KEY_V) and not _v_was_down:
        if _solver_ready:
            _comparison_separated = not _comparison_separated
            _apply_comparison_display_mode()

    _space_was_down = Input.is_key_pressed(KEY_SPACE)
    _n_was_down = Input.is_key_pressed(KEY_N)
    _r_was_down = Input.is_key_pressed(KEY_R)
    _v_was_down = Input.is_key_pressed(KEY_V)

func _refresh_solver_mesh() -> void:
    if not _mesh_adapter.update_positions(
        _runtime.get_positions()
    ):
        push_error("GSR-008C-05: Mesh update failed.")
        return

    _update_vertex_markers()


# Create visible diagnostic markers at each solver vertex.
# The markers are children of SolverClothMesh and use local coordinates.
# Create a fixed initial-shape reference for visual comparison.
# The reference is not connected to the simulation runtime.
func _create_initial_shape_reference() -> void:
    var initial_positions: PackedVector3Array = _runtime.get_positions()

    if initial_positions.size() != 9:
        push_error("GSR-008C-06: Invalid initial vertex count.")
        return

    var arrays: Array = []
    arrays.resize(Mesh.ARRAY_MAX)
    arrays[Mesh.ARRAY_VERTEX] = initial_positions

    var reference_mesh := ArrayMesh.new()
    reference_mesh.add_surface_from_arrays(
        Mesh.PRIMITIVE_LINE_STRIP,
        arrays
    )

    _initial_shape_mesh = MeshInstance3D.new()
    _initial_shape_mesh.name = "InitialShapeReference"
    _initial_shape_mesh.mesh = reference_mesh

    var reference_material := StandardMaterial3D.new()
    reference_material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
    reference_material.albedo_color = Color(0.65, 0.65, 0.65)
    reference_material.no_depth_test = true

    _initial_shape_mesh.material_override = reference_material
    _solver_mesh.add_child(_initial_shape_mesh)
    _apply_comparison_display_mode()

    print(
        "SANSA_GODOT|GSR-008C|REFERENCE|CREATED|",
        initial_positions.size()
    )

# Change only the reference mesh's visual offset.
# Solver positions, current mesh and vertex markers are unchanged.
func _apply_comparison_display_mode() -> void:
    if _initial_shape_mesh == null:
        return

    if _comparison_separated:
        var scale_value: float = absf(solver_display_scale)

        if scale_value <= 0.0:
            push_error("GSR-008C-07-08-06: Invalid display scale.")
            return

        _initial_shape_mesh.position = Vector3(
            0.0,
            comparison_vertical_offset_m / scale_value,
            0.0
        )
    else:
        _initial_shape_mesh.position = Vector3.ZERO

    print(
        "SANSA_GODOT|GSR-008C|DISPLAY|",
        "SEPARATED" if _comparison_separated else "OVERLAY"
    )


func _create_vertex_markers() -> void:
    var marker_mesh := SphereMesh.new()
    marker_mesh.radius = 0.01
    marker_mesh.height = 0.02
    marker_mesh.radial_segments = 12
    marker_mesh.rings = 6

    var marker_material := StandardMaterial3D.new()
    marker_material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
    marker_material.albedo_color = Color(1.0, 0.95, 0.0)
    marker_material.no_depth_test = true

    for i in range(9):
        var marker := MeshInstance3D.new()
        marker.name = "SolverVertex_%02d" % i
        marker.mesh = marker_mesh
        marker.material_override = marker_material

        _solver_mesh.add_child(marker)
        _vertex_markers.append(marker)

    print(
        "SANSA_GODOT|GSR-008C|MARKERS|CREATED|",
        _vertex_markers.size()
    )


# Move diagnostic markers to the current solver positions.
# No solver state is modified.
# Update every marker regardless of whether a log is needed.
# Log only the first update or a meaningful position change.
func _update_vertex_markers() -> void:
    var positions: PackedVector3Array = _runtime.get_positions()

    if positions.size() != _vertex_markers.size():
        push_error("GSR-008C-05: Marker count mismatch.")
        return

    for i in range(positions.size()):
        _vertex_markers[i].position = positions[i]

    var should_log: bool = not _marker_log_initialized

    if not should_log:
        if positions.size() != _last_logged_marker_positions.size():
            should_log = true
        else:
            for i in range(positions.size()):
                if positions[i].distance_to(
                    _last_logged_marker_positions[i]
                ) > _marker_log_epsilon:
                    should_log = true
                    break

    if should_log:
        _last_logged_marker_positions = positions.duplicate()
        _marker_log_initialized = true

        print(
            "SANSA_GODOT|GSR-008C|MARKERS|UPDATED|",
            positions.size()
        )

func _vec(value: Array) -> Vector3:
    return Vector3(
        float(value[0]),
        float(value[1]),
        float(value[2])
    )