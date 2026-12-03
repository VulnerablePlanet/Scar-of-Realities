//! Acciones de jugador independientes de la tecla.
//!
//! Las dimensiones y los kits leen [`PlayerActions`], nunca `KeyCode`. El mapeo
//! por defecto vive en [`KeyboardActionPlugin`] y es temporal: cuando se integre
//! `bevy_enhanced_input` (ADR 0005) solo cambia este plugin, no los consumidores.

use bevy::input::ButtonInput;
use bevy::input::gamepad::GamepadButton;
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

/// Mapeo de teclado y mando por defecto (temporal hasta `bevy_enhanced_input`).
pub struct KeyboardActionPlugin;

impl Plugin for KeyboardActionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerActions>()
            .add_systems(PreUpdate, update_actions);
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

/// Botones de mando por acción (Xbox: A/B/X/Y; D-pad para movimiento).
pub fn default_gamepad_binding(action: PlayerAction) -> &'static [GamepadButton] {
    match action {
        PlayerAction::MoveForward => &[GamepadButton::DPadUp],
        PlayerAction::MoveBack => &[GamepadButton::DPadDown],
        PlayerAction::MoveLeft => &[GamepadButton::DPadLeft],
        PlayerAction::MoveRight => &[GamepadButton::DPadRight],
        PlayerAction::TurnLeft => &[GamepadButton::LeftTrigger],
        PlayerAction::TurnRight => &[GamepadButton::RightTrigger],
        PlayerAction::Shoot => &[GamepadButton::West],
        PlayerAction::Interact => &[GamepadButton::South],
        PlayerAction::Boost => &[GamepadButton::East],
        PlayerAction::Pause => &[GamepadButton::Start],
    }
}

/// Calcula si una acción está pulsada combinando teclado y mando.
///
/// Se fusiona en un único sistema: dos sistemas separados se sobrescribirían
/// entre sí y el último en ejecutarse ganaría.
pub fn is_action_pressed(
    action: PlayerAction,
    keyboard: Option<&ButtonInput<KeyCode>>,
    gamepad: Option<&ButtonInput<GamepadButton>>,
) -> bool {
    let by_keyboard = keyboard.is_some_and(|keyboard| {
        default_binding(action)
            .iter()
            .any(|key| keyboard.pressed(*key))
    });
    let by_gamepad = gamepad.is_some_and(|gamepad| {
        default_gamepad_binding(action)
            .iter()
            .any(|button| gamepad.pressed(*button))
    });
    by_keyboard || by_gamepad
}

fn update_actions(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepad: Option<Res<ButtonInput<GamepadButton>>>,
    mut actions: ResMut<PlayerActions>,
) {
    for action in PlayerAction::ALL {
        let pressed = is_action_pressed(action, Some(&keyboard), gamepad.as_deref());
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

    #[test]
    fn gamepad_button_presses_action() {
        let mut gamepad = ButtonInput::<GamepadButton>::default();
        gamepad.press(GamepadButton::South);
        assert!(is_action_pressed(
            PlayerAction::Interact,
            None,
            Some(&gamepad)
        ));
        assert!(!is_action_pressed(
            PlayerAction::Shoot,
            None,
            Some(&gamepad)
        ));
    }

    #[test]
    fn keyboard_and_gamepad_are_merged() {
        let mut keyboard = ButtonInput::<KeyCode>::default();
        keyboard.press(KeyCode::Space);
        let mut gamepad = ButtonInput::<GamepadButton>::default();
        gamepad.press(GamepadButton::South);

        // El mando no anula al teclado: cada acción mira ambos.
        assert!(is_action_pressed(
            PlayerAction::Shoot,
            Some(&keyboard),
            Some(&gamepad)
        ));
        assert!(is_action_pressed(
            PlayerAction::Interact,
            Some(&keyboard),
            Some(&gamepad)
        ));
    }

    #[test]
    fn works_without_gamepad_resource() {
        let mut keyboard = ButtonInput::<KeyCode>::default();
        keyboard.press(KeyCode::KeyW);
        assert!(is_action_pressed(
            PlayerAction::MoveForward,
            Some(&keyboard),
            None
        ));
    }
}
