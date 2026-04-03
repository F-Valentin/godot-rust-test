extends ColorRect


func _on_player_health_changed(health: int) -> void:
	print((self.size.x / (health + 10)) * health)
	self.size.x = (self.size.x / (health + 10)) * health
