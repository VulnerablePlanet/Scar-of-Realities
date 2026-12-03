//! Acciones de jugador independientes de la tecla.
//!
//! Las dimensiones y los kits leen [`PlayerActions`], nunca `KeyCode`. El mapeo
//! por defecto vive en [`KeyboardActionPlugin`] y es temporal: cuando se integre
//! `bevy_enhanced_input` (ADR 0005) solo cambia este plugin, no los consumidores.

use bevy::input::ButtonInput;
use bevy::input::gamepad::GamepadButton;
use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::window::Window;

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
            .init_resource::<TouchActions>()
            .add_systems(PreUpdate, (update_touch_actions, update_actions).chain());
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

/// Radio del joystick táctil virtual, en píxeles lógicos.
pub const TOUCH_RADIUS: f32 = 120.0;
/// Zona muerta del joystick táctil (fracción del radio).
pub const TOUCH_DEADZONE: f32 = 18.0;

/// Mitad de la pantalla que ocupa cada control táctil.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchRegion {
    /// Mitad izquierda: joystick de movimiento.
    Movement,
    /// Mitad derecha: botones de acción.
    Action,
}

/// Divide la pantalla en dos: movimiento a la izquierda, acciones a la derecha.
pub fn touch_region(position: Vec2, screen: Vec2) -> TouchRegion {
    if position.x < screen.x * 0.5 {
        TouchRegion::Movement
    } else {
        TouchRegion::Action
    }
}

/// Dirección del joystick táctil: vector de longitud 0..1.
///
/// Dentro de la zona muerta no hay dirección; al llegar al radio la magnitud es
/// 1. Se normaliza el desplazamiento, no la posición del dedo.
pub fn joystick_direction(delta: Vec2, radius: f32, deadzone: f32) -> Vec2 {
    let length = delta.length();
    if radius <= deadzone || length <= deadzone {
        return Vec2::ZERO;
    }
    let magnitude = ((length - deadzone) / (radius - deadzone)).clamp(0.0, 1.0);
    delta.normalize_or_zero() * magnitude
}

/// Acciones originadas por la pantalla táctil (móvil).
///
/// Es una fuente más de [`PlayerActions`]: el gameplay sigue leyendo las mismas
/// acciones sin saber si vienen de teclado, mando o dedo.
#[derive(Resource, Debug, Default)]
pub struct TouchActions {
    held: u16,
}

impl TouchActions {
    fn bit(action: PlayerAction) -> u16 {
        1 << (action as u16)
    }

    pub fn set(&mut self, action: PlayerAction, pressed: bool) {
        let bit = Self::bit(action);
        if pressed {
            self.held |= bit;
        } else {
            self.held &= !bit;
        }
    }

    pub fn pressed(&self, action: PlayerAction) -> bool {
        self.held & Self::bit(action) != 0
    }
}

/// Traduce los toques de la pantalla a acciones de jugador.
fn update_touch_actions(
    touches: Option<Res<Touches>>,
    windows: Query<&Window>,
    mut touch: ResMut<TouchActions>,
) {
    touch.held = 0;
    let Some(touches) = touches else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };
    let screen = Vec2::new(window.width(), window.height());
    for input in touches.iter() {
        match touch_region(input.position(), screen) {
            TouchRegion::Movement => {
                let delta = input.position() - input.start_position();
                let direction = joystick_direction(delta, TOUCH_RADIUS, TOUCH_DEADZONE);
                touch.set(PlayerAction::MoveRight, direction.x > 0.3);
                touch.set(PlayerAction::MoveLeft, direction.x < -0.3);
                touch.set(PlayerAction::MoveForward, direction.y < -0.3);
                touch.set(PlayerAction::MoveBack, direction.y > 0.3);
            }
            TouchRegion::Action => {
                touch.set(PlayerAction::Shoot, true);
            }
        }
    }
}

fn update_actions(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepad: Option<Res<ButtonInput<GamepadButton>>>,
    touch: Res<TouchActions>,
    mut actions: ResMut<PlayerActions>,
) {
    for action in PlayerAction::ALL {
        let pressed =
            is_action_pressed(action, Some(&keyboard), gamepad.as_deref()) || touch.pressed(action);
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

    #[test]
    fn touch_region_splits_the_screen_in_half() {
        let screen = Vec2::new(1000.0, 500.0);
        assert_eq!(
            touch_region(Vec2::new(100.0, 250.0), screen),
            TouchRegion::Movement
        );
        assert_eq!(
            touch_region(Vec2::new(900.0, 250.0), screen),
            TouchRegion::Action
        );
        // Justo en el centro cuenta como acción (mitad derecha).
        assert_eq!(
            touch_region(Vec2::new(500.0, 250.0), screen),
            TouchRegion::Action
        );
    }

    #[test]
    fn joystick_respects_deadzone_and_saturates() {
        let radius = 120.0;
        let deadzone = 20.0;
        // Dentro de la zona muerta no hay dirección.
        assert_eq!(
            joystick_direction(Vec2::new(5.0, 0.0), radius, deadzone),
            Vec2::ZERO
        );
        // En el radio máximo la magnitud es 1 y se conserva la dirección.
        let full = joystick_direction(Vec2::new(0.0, -200.0), radius, deadzone);
        assert!((full.length() - 1.0).abs() < 1.0e-5);
        assert!(full.y < -0.99, "arriba es -y en pantalla: {full:?}");
        // A mitad de recorrido, entre 0 y 1.
        let half = joystick_direction(Vec2::new(70.0, 0.0), radius, deadzone);
        assert!(half.x > 0.3 && half.x < 1.0, "{half:?}");
        assert_eq!(half.y, 0.0);
    }

    #[test]
    fn touch_actions_merge_with_other_sources() {
        let mut touch = TouchActions::default();
        touch.set(PlayerAction::Shoot, true);
        assert!(touch.pressed(PlayerAction::Shoot));
        touch.set(PlayerAction::Shoot, false);
        assert!(!touch.pressed(PlayerAction::Shoot));
        // No interfiere con otras acciones.
        touch.set(PlayerAction::MoveLeft, true);
        assert!(touch.pressed(PlayerAction::MoveLeft));
        assert!(!touch.pressed(PlayerAction::MoveRight));
    }
}
