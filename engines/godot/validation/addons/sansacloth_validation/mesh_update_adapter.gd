extends RefCounted

# GSR-008C-04: Mesh update adapter.
# Nine-point line-strip validation mesh.

var mesh_instance: MeshInstance3D
var update_count := 0

func initialize(
    target: MeshInstance3D,
    positions: PackedVector3Array
) -> bool:
    if target == null or positions.size() != 9:
        return false

    mesh_instance = target
    update_count = 0

    return _apply_positions(positions)

func update_positions(
    positions: PackedVector3Array
) -> bool:
    if mesh_instance == null:
        return false

    if positions.size() != 9:
        return false

    if not _apply_positions(positions):
        return false

    update_count += 1
    return true

func get_positions() -> PackedVector3Array:
    var positions := PackedVector3Array()

    if mesh_instance == null:
        return positions

    var current_mesh: ArrayMesh = mesh_instance.mesh as ArrayMesh

    if current_mesh == null:
        return positions

    if current_mesh.get_surface_count() != 1:
        return positions

    var arrays: Array = current_mesh.surface_get_arrays(0)

    return arrays[Mesh.ARRAY_VERTEX]

func clear() -> void:
    if mesh_instance != null:
        mesh_instance.mesh = null

    mesh_instance = null
    update_count = 0

func _apply_positions(
    positions: PackedVector3Array
) -> bool:
    if mesh_instance == null:
        return false

    var arrays: Array = []
    arrays.resize(Mesh.ARRAY_MAX)
    arrays[Mesh.ARRAY_VERTEX] = positions

    var new_mesh := ArrayMesh.new()

    new_mesh.add_surface_from_arrays(
        Mesh.PRIMITIVE_LINE_STRIP,
        arrays
    )

    if new_mesh.get_surface_count() != 1:
        return false

    mesh_instance.mesh = new_mesh

    return true