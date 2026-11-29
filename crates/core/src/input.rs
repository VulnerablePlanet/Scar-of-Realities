//! Acciones de jugador independientes de la tecla.
//!
//! Las dimensiones y los kits leen [`PlayerActions`], nunca `KeyCode`. El mapeo
//! por defecto vive en [`KeyboardActionPlugin`] y es temporal: cuando se integre
//! `bevy_enhanced_input` (ADR 0005) solo cambia este plugin, no los consumidores.

use bevy::prelude::*;

/// Acción lógica del jugador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlayerAction {
    MoveForward,
    MoveBack,
    MoveLeft,
    MoveRight,
    TurnLeft,
    TurnRight,
    Shoot,
    Interact,
    Boost,
    /// Abrir/cerrar pausa o menú.
    Pause,
}

impl PlayerAction {
    pub const ALL: [PlayerAction; 10] = [
        PlayerAction::MoveForward,
        PlayerAction::MoveBack,
        PlayerAction::MoveLeft,
        PlayerAction::MoveRight,
        PlayerAction::TurnLeft,
        PlayerAction::TurnRight,
        PlayerAction::Shoot,
        PlayerAction::Interact,
        PlayerAction::Boost,
        PlayerAction::Pause,
    ];
}

/// Estado de las acciones en el frame actual.
#[derive(Resource, Debug, Default)]
pub struct PlayerActions {
    held: u16,
    just_pressed: u16,
}

impl PlayerActions {
    fn bit(action: PlayerAction) -> u16 {
        1 << (action as u16)
    }

    /// Acción mantenida.
    pub fn pressed(&self, action: PlayerAction) -> bool {
        self.held & Self::bit(action) != 0
    }

    /// Acción pulsada en este frame.
    pub fn just_pressed(&self, action: PlayerAction) -> bool {
        self.just_pressed & Self::bit(action) != 0
    }

    /// Valor analógico -1..1 para ejes de movimiento.
    pub fn axis(&self, positive: PlayerAction, negative: PlayerAction) -> f32 {
        f32::from(self.pressed(positive)) - f32::from(self.pressed(negative))
    }

    /// Fija el estado de una acción. Lo usan el mapeo de entrada y los tests.
    pub fn set(&mut self, action: PlayerAction, pressed: bool) {
        let bit = Self::bit(action);
        self.just_pressed &= !bit;
        if pressed {
            if self.held & bit == 0 {
                self.just_pressed |= bit;
            }
            self.held |= bit;
        } else {
            self.held &= !bit;
        }
    }
}

/// Mapeo de teclado por defecto (temporal hasta `bevy_enhanced_input`).
pub struct KeyboardActionPlugin;

impl Plugin for KeyboardActionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerActions>()
            .add_systems(PreUpdate, update_actions_from_keyboard);
    }
}

/// Teclas por acción. Se centraliza aquí para que el remapeo futuro tenga un
/// único punto de cambio.
pub fn default_binding(action: PlayerAction) -> &'static [KeyCode] {
    match action {
        PlayerAction::MoveForward => &[KeyCode::KeyW, KeyCode::ArrowUp],
        PlayerAction::MoveBack => &[KeyCode::KeyS, KeyCode::ArrowDown],
        PlayerAction::MoveLeft => &[KeyCode::KeyA, KeyCode::ArrowLeft],
        PlayerAction::MoveRight => &[KeyCode::KeyD, KeyCode::ArrowRight],
        PlayerAction::TurnLeft => &[KeyCode::KeyQ],
        PlayerAction::TurnRight => &[KeyCode::KeyE],
        PlayerAction::Shoot => &[KeyCode::Space],
        PlayerAction::Interact => &[KeyCode::Enter],
        PlayerAction::Boost => &[KeyCode::ShiftLeft],
        PlayerAction::Pause => &[KeyCode::Escape, KeyCode::KeyP],
    }
}

fn update_actions_from_keyboard(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut actions: ResMut<PlayerActions>,
) {
    for action in PlayerAction::ALL {
        let pressed = default_binding(action)
            .iter()
            .any(|key| keyboard.pressed(*key));
        actions.set(action, pressed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn just_pressed_lasts_one_frame() {
        let mut actions = PlayerActions::default();
        actions.set(PlayerAction::Shoot, true);
        assert!(actions.just_pressed(PlayerAction::Shoot));
        assert!(actions.pressed(PlayerAction::Shoot));
        actions.set(PlayerAction::Shoot, true);
        assert!(!actions.just_pressed(PlayerAction::Shoot));
        assert!(actions.pressed(PlayerAction::Shoot));
    }

    #[test]
    fn axis_combines_opposites() {
        let mut actions = PlayerActions::default();
        actions.set(PlayerAction::MoveRight, true);
        assert_eq!(
            actions.axis(PlayerAction::MoveRight, PlayerAction::MoveLeft),
            1.0
        );
        actions.set(PlayerAction::MoveLeft, true);
        assert_eq!(
            actions.axis(PlayerAction::MoveRight, PlayerAction::MoveLeft),
            0.0
        );
    }
}
