extends Button


func _on_pressed() -> void:
	if has_node("../Player"):
		var player = $"../Player"
		player.emit_signal(&"damage_taken", 10)
