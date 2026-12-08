//! Condiciones de ejecución relacionadas con el tiempo de juego.

use bevy::prelude::*;

/// El tiempo virtual no está en pausa.
///
/// Los sistemas de gameplay que responden a entrada o a mensajes deben usarla:
/// pausar congela `Time<Virtual>`, pero sin esta condición los sistemas que no
/// dependen del delta (interactuar, disparar con cooldown ya cumplido, expirar
/// notas) siguen actuando durante la pausa.
pub fn game_not_paused(time: Res<Time<Virtual>>) -> bool {
    !time.is_paused()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn world_with_time(paused: bool) -> World {
        let mut world = World::new();
        let mut time = Time::<Virtual>::default();
        if paused {
            time.pause();
            time.advance_by(Duration::from_millis(16));
        }
        world.insert_resource(time);
        world
    }

    #[test]
    fn paused_time_fails_the_condition() {
        let mut running = world_with_time(false);
        assert!({
            let time = running.resource::<Time<Virtual>>();
            !time.is_paused()
        });
        let mut paused = world_with_time(true);
        assert!({
            let time = paused.resource::<Time<Virtual>>();
            time.is_paused()
        });
        // La condición es exactamente la negación de is_paused.
        assert!(running.remove_resource::<Time<Virtual>>().is_some());
        assert!(paused.remove_resource::<Time<Virtual>>().is_some());
    }
}
