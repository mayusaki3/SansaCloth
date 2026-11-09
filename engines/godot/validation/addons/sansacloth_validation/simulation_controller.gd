extends RefCounted

const FIXED_DELTA := 1.0 / 60.0

var paused: bool = true
var step_count: int = 0
var simulation_time: float = 0.0

func pause() -> void:
    paused = true

func resume() -> void:
    paused = false

func toggle_pause() -> void:
    paused = not paused

func step() -> bool:
    if not paused:
        return false
    _advance()
    return true

func tick() -> bool:
    if paused:
        return false
    _advance()
    return true

func reset() -> void:
    paused = true
    step_count = 0
    simulation_time = 0.0

func _advance() -> void:
    step_count += 1
    simulation_time = float(step_count) * FIXED_DELTA