use godot::classes::Sprite2D;
use godot::prelude::*;

struct MyExtension;

#[gdextension]
unsafe impl ExtensionLibrary for MyExtension {}

#[derive(GodotClass)]
#[class(base=Sprite2D)]
struct Player {
    health: i32,
    base: Base<Sprite2D>,
}

use godot::classes::ISprite2D;

#[godot_api]
impl ISprite2D for Player {
    fn init(base: Base<Sprite2D>) -> Self {
        godot_print!("Hello, world!"); // Prints to the Godot console

        Self { health: 100, base }
    }

    fn ready(&mut self) {
        self.signals()
            .damage_taken()
            .connect_self(Self::on_damage_taken);
    }

    // fn physics_process(&mut self, delta: f64) {
    //     // In GDScript, this would be:
    //     // rotation += angular_speed * delta

    //     // The 'rotate' method requires a f32,
    //     // therefore we convert 'self.angular_speed * delta' which is a f64 to a f32
    // }
}

#[godot_api]
impl Player {
    #[signal]
    fn damage_taken(amount: i32);

    #[signal]
    fn health_changed(health: i32);

    fn on_damage_taken(&mut self, amount: i32) {
        godot_print!("player has taken damage");
        self.health -= amount;

        let health = self.health;

        if health <= 0 {
            self.signals().health_changed().emit(health);
            self.base_mut().queue_free();
        } else {
            godot_print!("player health: {}", self.health);
            self.signals().health_changed().emit(health);
        }
    }
}
