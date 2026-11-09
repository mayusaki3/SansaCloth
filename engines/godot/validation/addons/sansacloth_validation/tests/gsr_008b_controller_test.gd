extends SceneTree

const Controller = preload(
    "res://addons/sansacloth_validation/simulation_controller.gd"
)

func _initialize() -> void:
    var c = Controller.new()

    if not c.paused or c.step_count != 0:
        _fail("INITIAL_STATE")
        return

    if c.tick():
        _fail("PAUSED_TICK")
        return

    if c.step_count != 0:
        _fail("PAUSED_COUNT")
        return

    if not c.step():
        _fail("MANUAL_STEP")
        return

    if c.step_count != 1:
        _fail("STEP_COUNT")
        return

    c.resume()

    if c.paused:
        _fail("RESUME")
        return

    if c.step():
        _fail("STEP_WHILE_RUNNING")
        return

    if not c.tick():
        _fail("RUNNING_TICK")
        return

    if c.step_count != 2:
        _fail("RUNNING_COUNT")
        return

    c.pause()

    if c.tick():
        _fail("PAUSE")
        return

    c.reset()

    if not c.paused or c.step_count != 0:
        _fail("RESET")
        return

    if absf(c.simulation_time) > 0.000000001:
        _fail("RESET_TIME")
        return

    print("SANSA_GODOT|GSR-008B|PASS")
    quit(0)

func _fail(reason: String) -> void:
    printerr("SANSA_GODOT|GSR-008B|FAIL|", reason)
    quit(1)