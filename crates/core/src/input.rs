//! Acciones de jugador independientes de la tecla y remapeo en tiempo de ejecución.
//!
//! Las dimensiones y los kits leen [`PlayerActions`], nunca `KeyCode`. El mapeo
//! vive en [`KeyBindings`] y se aplica en [`KeyboardActionPlugin`]: cuando se
//! integre `bevy_enhanced_input` (ADR 0005) solo cambia este plugin, no los
//! consumidores.

use crate::localization::{Language, StringId, tr};
use bevy::input::ButtonInput;
use bevy::input::gamepad::GamepadButton;
use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::window::Window;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;

/// Acción lógica del jugador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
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

    /// Clave de traducción de la acción (catálogo es/en).
    pub const fn string_id(self) -> StringId {
        match self {
            PlayerAction::MoveForward => StringId::ActionMoveForward,
            PlayerAction::MoveBack => StringId::ActionMoveBack,
            PlayerAction::MoveLeft => StringId::ActionMoveLeft,
            PlayerAction::MoveRight => StringId::ActionMoveRight,
            PlayerAction::TurnLeft => StringId::ActionTurnLeft,
            PlayerAction::TurnRight => StringId::ActionTurnRight,
            PlayerAction::Shoot => StringId::ActionShoot,
            PlayerAction::Interact => StringId::ActionInteract,
            PlayerAction::Boost => StringId::ActionBoost,
            PlayerAction::Pause => StringId::ActionPause,
        }
    }

    /// Etiqueta visible en el idioma indicado.
    pub fn label_in(self, lang: Language) -> &'static str {
        tr(lang, self.string_id())
    }

    /// Etiqueta visible en español para la interfaz de ajustes.
    pub fn label(self) -> &'static str {
        self.label_in(Language::Es)
    }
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

/// Mapeo de teclado, mando y pantalla táctil hacia [`PlayerActions`].
pub struct KeyboardActionPlugin;

impl Plugin for KeyboardActionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KeyBindings>()
            .init_resource::<PlayerActions>()
            .init_resource::<TouchActions>()
            .init_resource::<TouchButtons>()
            .add_systems(
                PreUpdate,
                (update_touch_actions, update_actions, clear_button_pulses).chain(),
            );
    }
}

macro_rules! define_stored_key_code {
    ($($variant:ident),+ $(,)?) => {
        /// Representación serializable de [`KeyCode`] independiente de la feature `bevy/serialize`.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        enum StoredKeyCode {
            $($variant,)+
        }

        impl StoredKeyCode {
            const fn from_key_code(key: KeyCode) -> Option<Self> {
                match key {
                    $(KeyCode::$variant => Some(Self::$variant),)+
                    KeyCode::Unidentified(_) => None,
                }
            }

            const fn to_key_code(self) -> KeyCode {
                match self {
                    $(Self::$variant => KeyCode::$variant,)+
                }
            }

            const fn canonical_name(self) -> &'static str {
                match self {
                    $(Self::$variant => stringify!($variant),)+
                }
            }
        }
    };
}

define_stored_key_code!(
    Backquote,
    Backslash,
    BracketLeft,
    BracketRight,
    Comma,
    Digit0,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
    Equal,
    IntlBackslash,
    IntlRo,
    IntlYen,
    KeyA,
    KeyB,
    KeyC,
    KeyD,
    KeyE,
    KeyF,
    KeyG,
    KeyH,
    KeyI,
    KeyJ,
    KeyK,
    KeyL,
    KeyM,
    KeyN,
    KeyO,
    KeyP,
    KeyQ,
    KeyR,
    KeyS,
    KeyT,
    KeyU,
    KeyV,
    KeyW,
    KeyX,
    KeyY,
    KeyZ,
    Minus,
    Period,
    Quote,
    Semicolon,
    Slash,
    AltLeft,
    AltRight,
    Backspace,
    CapsLock,
    ContextMenu,
    ControlLeft,
    ControlRight,
    Enter,
    SuperLeft,
    SuperRight,
    ShiftLeft,
    ShiftRight,
    Space,
    Tab,
    Convert,
    KanaMode,
    Lang1,
    Lang2,
    Lang3,
    Lang4,
    Lang5,
    NonConvert,
    Delete,
    End,
    Help,
    Home,
    Insert,
    PageDown,
    PageUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    NumLock,
    Numpad0,
    Numpad1,
    Numpad2,
    Numpad3,
    Numpad4,
    Numpad5,
    Numpad6,
    Numpad7,
    Numpad8,
    Numpad9,
    NumpadAdd,
    NumpadBackspace,
    NumpadClear,
    NumpadClearEntry,
    NumpadComma,
    NumpadDecimal,
    NumpadDivide,
    NumpadEnter,
    NumpadEqual,
    NumpadHash,
    NumpadMemoryAdd,
    NumpadMemoryClear,
    NumpadMemoryRecall,
    NumpadMemoryStore,
    NumpadMemorySubtract,
    NumpadMultiply,
    NumpadParenLeft,
    NumpadParenRight,
    NumpadStar,
    NumpadSubtract,
    Escape,
    Fn,
    FnLock,
    PrintScreen,
    ScrollLock,
    Pause,
    BrowserBack,
    BrowserFavorites,
    BrowserForward,
    BrowserHome,
    BrowserRefresh,
    BrowserSearch,
    BrowserStop,
    Eject,
    LaunchApp1,
    LaunchApp2,
    LaunchMail,
    MediaPlayPause,
    MediaSelect,
    MediaStop,
    MediaTrackNext,
    MediaTrackPrevious,
    Power,
    Sleep,
    AudioVolumeDown,
    AudioVolumeMute,
    AudioVolumeUp,
    WakeUp,
    Meta,
    Hyper,
    Turbo,
    Abort,
    Resume,
    Suspend,
    Again,
    Copy,
    Cut,
    Find,
    Open,
    Paste,
    Props,
    Select,
    Undo,
    Hiragana,
    Katakana,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    F13,
    F14,
    F15,
    F16,
    F17,
    F18,
    F19,
    F20,
    F21,
    F22,
    F23,
    F24,
    F25,
    F26,
    F27,
    F28,
    F29,
    F30,
    F31,
    F32,
    F33,
    F34,
    F35,
);

/// Indica si una tecla física es portable y apta para reasignación.
pub fn is_bindable_key(key: KeyCode) -> bool {
    StoredKeyCode::from_key_code(key).is_some()
}

/// Representación serializable de [`GamepadButton`] independiente de `bevy/serialize`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
enum StoredGamepadButton {
    South,
    East,
    North,
    West,
    C,
    Z,
    LeftTrigger,
    LeftTrigger2,
    RightTrigger,
    RightTrigger2,
    Select,
    Start,
    Mode,
    LeftThumb,
    RightThumb,
    DPadUp,
    DPadDown,
    DPadLeft,
    DPadRight,
    Other(u32),
}

impl From<GamepadButton> for StoredGamepadButton {
    fn from(button: GamepadButton) -> Self {
        match button {
            GamepadButton::South => Self::South,
            GamepadButton::East => Self::East,
            GamepadButton::North => Self::North,
            GamepadButton::West => Self::West,
            GamepadButton::C => Self::C,
            GamepadButton::Z => Self::Z,
            GamepadButton::LeftTrigger => Self::LeftTrigger,
            GamepadButton::LeftTrigger2 => Self::LeftTrigger2,
            GamepadButton::RightTrigger => Self::RightTrigger,
            GamepadButton::RightTrigger2 => Self::RightTrigger2,
            GamepadButton::Select => Self::Select,
            GamepadButton::Start => Self::Start,
            GamepadButton::Mode => Self::Mode,
            GamepadButton::LeftThumb => Self::LeftThumb,
            GamepadButton::RightThumb => Self::RightThumb,
            GamepadButton::DPadUp => Self::DPadUp,
            GamepadButton::DPadDown => Self::DPadDown,
            GamepadButton::DPadLeft => Self::DPadLeft,
            GamepadButton::DPadRight => Self::DPadRight,
            GamepadButton::Other(id) => Self::Other(id),
        }
    }
}

impl From<StoredGamepadButton> for GamepadButton {
    fn from(button: StoredGamepadButton) -> Self {
        match button {
            StoredGamepadButton::South => Self::South,
            StoredGamepadButton::East => Self::East,
            StoredGamepadButton::North => Self::North,
            StoredGamepadButton::West => Self::West,
            StoredGamepadButton::C => Self::C,
            StoredGamepadButton::Z => Self::Z,
            StoredGamepadButton::LeftTrigger => Self::LeftTrigger,
            StoredGamepadButton::LeftTrigger2 => Self::LeftTrigger2,
            StoredGamepadButton::RightTrigger => Self::RightTrigger,
            StoredGamepadButton::RightTrigger2 => Self::RightTrigger2,
            StoredGamepadButton::Select => Self::Select,
            StoredGamepadButton::Start => Self::Start,
            StoredGamepadButton::Mode => Self::Mode,
            StoredGamepadButton::LeftThumb => Self::LeftThumb,
            StoredGamepadButton::RightThumb => Self::RightThumb,
            StoredGamepadButton::DPadUp => Self::DPadUp,
            StoredGamepadButton::DPadDown => Self::DPadDown,
            StoredGamepadButton::DPadLeft => Self::DPadLeft,
            StoredGamepadButton::DPadRight => Self::DPadRight,
            StoredGamepadButton::Other(id) => Self::Other(id),
        }
    }
}

mod serde_key_codes {
    use super::{KeyCode, StoredKeyCode};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(keys: &[KeyCode], serializer: S) -> Result<S::Ok, S::Error> {
        let stored: Vec<StoredKeyCode> = keys
            .iter()
            .copied()
            .filter_map(StoredKeyCode::from_key_code)
            .collect();
        stored.serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<KeyCode>, D::Error> {
        let stored = Vec::<StoredKeyCode>::deserialize(deserializer)?;
        Ok(stored.into_iter().map(StoredKeyCode::to_key_code).collect())
    }
}

mod serde_gamepad_buttons {
    use super::{GamepadButton, StoredGamepadButton};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(
        buttons: &[GamepadButton],
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let stored: Vec<StoredGamepadButton> = buttons
            .iter()
            .copied()
            .map(StoredGamepadButton::from)
            .collect();
        stored.serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<GamepadButton>, D::Error> {
        let stored = Vec::<StoredGamepadButton>::deserialize(deserializer)?;
        Ok(stored.into_iter().map(GamepadButton::from).collect())
    }
}

/// Teclas y botones de mando asociados a una [`PlayerAction`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ActionBinding {
    #[serde(with = "serde_key_codes")]
    pub keys: Vec<KeyCode>,
    #[serde(with = "serde_gamepad_buttons")]
    pub buttons: Vec<GamepadButton>,
}

impl ActionBinding {
    /// Construye la asignación por defecto de una acción concreta.
    pub fn default_for(action: PlayerAction) -> Self {
        Self {
            keys: default_binding(action).to_vec(),
            buttons: default_gamepad_binding(action).to_vec(),
        }
    }
}

/// Resultado de una operación de remapeo sobre [`KeyBindings`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RebindOutcome {
    /// Acción que poseía previamente la tecla o botón reasignado, si existía conflicto.
    pub previous_owner: Option<PlayerAction>,
    /// `true` si la acción previa se habría quedado vacía y recibió en intercambio las entradas desplazadas.
    pub swapped: bool,
}

/// Mapa completo de controles del jugador (acción -> teclas y botones).
///
/// Regla de conflictos al reasignar (`rebind_key` / `rebind_button`):
/// se aplica **desasignación con intercambio de respaldo**. Si la nueva entrada
/// ya pertenece a otra acción, se retira de esa acción; si la otra acción tenía
/// más entradas sigue funcionando con ellas, y si se habría quedado vacía recibe
/// las entradas desplazadas de la acción destino para que ninguna acción quede
/// huérfana ni haya entradas duplicadas.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct KeyBindings {
    bindings: BTreeMap<PlayerAction, ActionBinding>,
}

impl Default for KeyBindings {
    fn default() -> Self {
        let mut bindings = BTreeMap::new();
        for action in PlayerAction::ALL {
            bindings.insert(action, ActionBinding::default_for(action));
        }
        Self { bindings }
    }
}

impl Serialize for KeyBindings {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.bindings.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for KeyBindings {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let partial = BTreeMap::<PlayerAction, ActionBinding>::deserialize(deserializer)?;
        let mut resolved = Self::default();
        for (action, binding) in partial {
            resolved.bindings.insert(action, binding);
        }
        Ok(resolved)
    }
}

impl KeyBindings {
    /// Devuelve la configuración actual de una acción.
    pub fn binding(&self, action: PlayerAction) -> Option<&ActionBinding> {
        self.bindings.get(&action)
    }

    /// Teclas asignadas actualmente a una acción.
    pub fn keys_for(&self, action: PlayerAction) -> &[KeyCode] {
        self.bindings
            .get(&action)
            .map_or(&[], |binding| binding.keys.as_slice())
    }

    /// Botones de mando asignados actualmente a una acción.
    pub fn buttons_for(&self, action: PlayerAction) -> &[GamepadButton] {
        self.bindings
            .get(&action)
            .map_or(&[], |binding| binding.buttons.as_slice())
    }

    /// Comprueba si una acción está pulsada según estas asignaciones.
    pub fn is_pressed(
        &self,
        action: PlayerAction,
        keyboard: Option<&ButtonInput<KeyCode>>,
        gamepad: Option<&ButtonInput<GamepadButton>>,
    ) -> bool {
        let by_keyboard = keyboard.is_some_and(|keyboard| {
            self.keys_for(action)
                .iter()
                .any(|key| keyboard.pressed(*key))
        });
        let by_gamepad = gamepad.is_some_and(|gamepad| {
            self.buttons_for(action)
                .iter()
                .any(|button| gamepad.pressed(*button))
        });
        by_keyboard || by_gamepad
    }

    /// Restaura todas las acciones a los controles por defecto.
    pub fn reset_to_defaults(&mut self) {
        *self = Self::default();
    }

    /// Reasigna la tecla principal de `target` resolviendo duplicados con la regla
    /// de desasignación con intercambio de respaldo.
    pub fn rebind_key(&mut self, target: PlayerAction, key: KeyCode) -> RebindOutcome {
        if !is_bindable_key(key) {
            return RebindOutcome {
                previous_owner: None,
                swapped: false,
            };
        }
        rebind_input(
            &mut self.bindings,
            target,
            key,
            |binding| &mut binding.keys,
            |binding| binding.keys.as_slice(),
        )
    }

    /// Reasigna el botón de mando principal de `target` resolviendo duplicados con
    /// la regla de desasignación con intercambio de respaldo.
    pub fn rebind_button(&mut self, target: PlayerAction, button: GamepadButton) -> RebindOutcome {
        rebind_input(
            &mut self.bindings,
            target,
            button,
            |binding| &mut binding.buttons,
            |binding| binding.buttons.as_slice(),
        )
    }

    /// Representación legible de las teclas y botones actuales de una acción.
    pub fn display_for(&self, action: PlayerAction) -> String {
        let keys: Vec<String> = self
            .keys_for(action)
            .iter()
            .copied()
            .map(format_key_code)
            .collect();
        let buttons: Vec<String> = self
            .buttons_for(action)
            .iter()
            .copied()
            .map(format_gamepad_button)
            .collect();

        match (keys.is_empty(), buttons.is_empty()) {
            (false, false) => format!("{} | {}", keys.join(" / "), buttons.join(" / ")),
            (false, true) => keys.join(" / "),
            (true, false) => buttons.join(" / "),
            (true, true) => "Sin asignar".to_string(),
        }
    }
}

fn rebind_input<T: Copy + Eq>(
    bindings: &mut BTreeMap<PlayerAction, ActionBinding>,
    target: PlayerAction,
    input: T,
    select_mut: fn(&mut ActionBinding) -> &mut Vec<T>,
    select_ref: fn(&ActionBinding) -> &[T],
) -> RebindOutcome {
    let displaced: Vec<T> = bindings
        .get(&target)
        .map(select_ref)
        .unwrap_or(&[])
        .iter()
        .copied()
        .filter(|candidate| *candidate != input)
        .collect();

    let mut previous_owner = None;
    let mut swapped = false;

    for other in PlayerAction::ALL {
        if other == target {
            continue;
        }
        let has_conflict = bindings
            .get(&other)
            .is_some_and(|binding| select_ref(binding).contains(&input));
        if !has_conflict {
            continue;
        }
        previous_owner = Some(other);
        if let Some(other_binding) = bindings.get_mut(&other) {
            select_mut(other_binding).retain(|candidate| *candidate != input);
        }
        let is_empty_now = bindings
            .get(&other)
            .is_none_or(|binding| select_ref(binding).is_empty());
        if is_empty_now {
            let fallback: Vec<T> = displaced
                .iter()
                .copied()
                .filter(|candidate| {
                    *candidate != input
                        && !PlayerAction::ALL.iter().any(|action| {
                            *action != target
                                && *action != other
                                && bindings
                                    .get(action)
                                    .is_some_and(|b| select_ref(b).contains(candidate))
                        })
                })
                .collect();
            if !fallback.is_empty() {
                let entry = bindings
                    .entry(other)
                    .or_insert_with(|| ActionBinding::default_for(other));
                *select_mut(entry) = fallback;
                swapped = true;
            }
        }
    }

    let entry = bindings
        .entry(target)
        .or_insert_with(|| ActionBinding::default_for(target));
    *select_mut(entry) = vec![input];

    RebindOutcome {
        previous_owner,
        swapped,
    }
}

/// Evento devuelto al escuchar la siguiente pulsación para remapeo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureEvent {
    None,
    Cancelled,
    Key(KeyCode),
    Button(GamepadButton),
}

/// Captura de forma determinista la siguiente tecla o botón recién pulsado.
///
/// `Esc` cancela la captura; si no hay tecla nueva, revisa los botones de mando
/// en un orden fijo independiente del orden interno de `HashSet`.
pub fn capture_input(
    keyboard: Option<&ButtonInput<KeyCode>>,
    gamepad: Option<&ButtonInput<GamepadButton>>,
) -> CaptureEvent {
    if let Some(keyboard) = keyboard {
        if keyboard.just_pressed(KeyCode::Escape) {
            return CaptureEvent::Cancelled;
        }
        let mut pressed: Vec<StoredKeyCode> = keyboard
            .get_just_pressed()
            .copied()
            .filter_map(StoredKeyCode::from_key_code)
            .collect();
        pressed.sort_by_key(|key| key.canonical_name());
        if let Some(first) = pressed.first() {
            return CaptureEvent::Key(first.to_key_code());
        }
    }

    if let Some(gamepad) = gamepad {
        for button in GamepadButton::all() {
            if gamepad.just_pressed(button) {
                return CaptureEvent::Button(button);
            }
        }
        let mut others: Vec<u32> = gamepad
            .get_just_pressed()
            .filter_map(|button| match button {
                GamepadButton::Other(id) => Some(*id),
                _ => None,
            })
            .collect();
        others.sort_unstable();
        if let Some(id) = others.first() {
            return CaptureEvent::Button(GamepadButton::Other(*id));
        }
    }

    CaptureEvent::None
}

/// Nombre legible de una tecla para mostrar en menús.
pub fn format_key_code(key: KeyCode) -> String {
    match key {
        KeyCode::ArrowUp => "Arriba".to_string(),
        KeyCode::ArrowDown => "Abajo".to_string(),
        KeyCode::ArrowLeft => "Izquierda".to_string(),
        KeyCode::ArrowRight => "Derecha".to_string(),
        KeyCode::Space => "Espacio".to_string(),
        KeyCode::Enter | KeyCode::NumpadEnter => "Enter".to_string(),
        KeyCode::Escape => "Esc".to_string(),
        KeyCode::ShiftLeft => "Shift Izq".to_string(),
        KeyCode::ShiftRight => "Shift Der".to_string(),
        KeyCode::ControlLeft => "Ctrl Izq".to_string(),
        KeyCode::ControlRight => "Ctrl Der".to_string(),
        KeyCode::AltLeft => "Alt Izq".to_string(),
        KeyCode::AltRight => "Alt Der".to_string(),
        KeyCode::Tab => "Tab".to_string(),
        KeyCode::Backspace => "Retroceso".to_string(),
        other => match StoredKeyCode::from_key_code(other) {
            Some(stored) => {
                let name = stored.canonical_name();
                if let Some(letter) = name.strip_prefix("Key") {
                    letter.to_string()
                } else if let Some(digit) = name.strip_prefix("Digit") {
                    digit.to_string()
                } else {
                    name.to_string()
                }
            }
            None => "Desconocida".to_string(),
        },
    }
}

/// Nombre legible de un botón de mando para mostrar en menús.
pub fn format_gamepad_button(button: GamepadButton) -> String {
    match button {
        GamepadButton::South => "Sur (A)".to_string(),
        GamepadButton::East => "Este (B)".to_string(),
        GamepadButton::West => "Oeste (X)".to_string(),
        GamepadButton::North => "Norte (Y)".to_string(),
        GamepadButton::DPadUp => "D-Pad Arriba".to_string(),
        GamepadButton::DPadDown => "D-Pad Abajo".to_string(),
        GamepadButton::DPadLeft => "D-Pad Izq".to_string(),
        GamepadButton::DPadRight => "D-Pad Der".to_string(),
        GamepadButton::LeftTrigger => "LB".to_string(),
        GamepadButton::LeftTrigger2 => "LT".to_string(),
        GamepadButton::RightTrigger => "RB".to_string(),
        GamepadButton::RightTrigger2 => "RT".to_string(),
        GamepadButton::Start => "Start".to_string(),
        GamepadButton::Select => "Select".to_string(),
        GamepadButton::LeftThumb => "L3".to_string(),
        GamepadButton::RightThumb => "R3".to_string(),
        GamepadButton::Mode => "Modo".to_string(),
        GamepadButton::C => "C".to_string(),
        GamepadButton::Z => "Z".to_string(),
        GamepadButton::Other(id) => format!("Botón {id}"),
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

/// Calcula si una acción está pulsada combinando teclado y mando con los valores por defecto.
///
/// Se fusiona en un único sistema: dos sistemas separados se sobrescribirían
/// entre sí y el último en ejecutarse ganaría.
pub fn is_action_pressed(
    action: PlayerAction,
    keyboard: Option<&ButtonInput<KeyCode>>,
    gamepad: Option<&ButtonInput<GamepadButton>>,
) -> bool {
    is_action_pressed_with(action, &KeyBindings::default(), keyboard, gamepad)
}

/// Calcula si una acción está pulsada usando una tabla [`KeyBindings`] dada.
pub fn is_action_pressed_with(
    action: PlayerAction,
    bindings: &KeyBindings,
    keyboard: Option<&ButtonInput<KeyCode>>,
    gamepad: Option<&ButtonInput<GamepadButton>>,
) -> bool {
    bindings.is_pressed(action, keyboard, gamepad)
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

/// Acciones originadas por los botones táctiles de la UI (móvil).
///
/// A diferencia de [`TouchActions`] (se recalcula cada frame desde los toques),
/// un botón táctil emite un **pulso de un frame**: [`clear_button_pulses`] lo
/// limpia justo después de que [`update_actions`] lo consuma, de modo que
/// `just_pressed` ve siempre un flanco por pulsación y una segunda pulsación
/// vuelve a generarlo.
#[derive(Resource, Debug, Default)]
pub struct TouchButtons {
    pulse: u16,
}

impl TouchButtons {
    fn bit(action: PlayerAction) -> u16 {
        1 << (action as u16)
    }

    /// Registra la pulsación de un botón táctil (la consume el próximo frame).
    pub fn press(&mut self, action: PlayerAction) {
        self.pulse |= Self::bit(action);
    }

    /// ¿El botón táctil está pulsado en el frame actual?
    pub fn pressed(&self, action: PlayerAction) -> bool {
        self.pulse & Self::bit(action) != 0
    }
}

/// Limpia los pulsos después de calcular [`PlayerActions`]: el pulso dura
/// exactamente un frame.
fn clear_button_pulses(mut buttons: ResMut<TouchButtons>) {
    buttons.pulse = 0;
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
    bindings: Res<KeyBindings>,
    keyboard: Option<Res<ButtonInput<KeyCode>>>,
    gamepad: Option<Res<ButtonInput<GamepadButton>>>,
    touch: Res<TouchActions>,
    buttons: Res<TouchButtons>,
    mut actions: ResMut<PlayerActions>,
) {
    for action in PlayerAction::ALL {
        let pressed = bindings.is_pressed(action, keyboard.as_deref(), gamepad.as_deref())
            || touch.pressed(action)
            || buttons.pressed(action);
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

    #[test]
    fn touch_button_pulse_lasts_one_frame() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .add_plugins(KeyboardActionPlugin);
        app.update();

        // Un pulso de botón táctil produce exactamente un flanco `just_pressed`.
        app.world_mut()
            .resource_mut::<TouchButtons>()
            .press(PlayerAction::Interact);
        app.update();
        let actions = app.world().resource::<PlayerActions>();
        assert!(actions.pressed(PlayerAction::Interact));
        assert!(actions.just_pressed(PlayerAction::Interact));

        // El pulso se limpió: al frame siguiente la acción ya no está pulsada.
        app.update();
        let actions = app.world().resource::<PlayerActions>();
        assert!(!actions.pressed(PlayerAction::Interact));
        assert!(!actions.just_pressed(PlayerAction::Interact));

        // Una segunda pulsación vuelve a generar flanco (no queda "pegada").
        app.world_mut()
            .resource_mut::<TouchButtons>()
            .press(PlayerAction::Pause);
        app.update();
        assert!(
            app.world()
                .resource::<PlayerActions>()
                .just_pressed(PlayerAction::Pause)
        );
    }

    #[test]
    fn action_labels_are_localized() {
        assert_eq!(PlayerAction::Shoot.label_in(Language::Es), "Disparar");
        assert_eq!(PlayerAction::Shoot.label_in(Language::En), "Shoot");
        assert_eq!(PlayerAction::Pause.label_in(Language::En), "Pause");
        // El helper en español delega en el catálogo.
        assert_eq!(PlayerAction::Boost.label(), "Impulso");
    }

    #[test]
    fn default_key_bindings_match_default_functions() {
        let bindings = KeyBindings::default();
        for action in PlayerAction::ALL {
            assert_eq!(bindings.keys_for(action), default_binding(action));
            assert_eq!(
                bindings.buttons_for(action),
                default_gamepad_binding(action)
            );
        }
    }

    #[test]
    fn rebind_key_changes_action_press_in_ecs() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .add_plugins(KeyboardActionPlugin);

        app.update();

        // Con la configuración por defecto, Space dispara.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Space);
        app.update();
        assert!(
            app.world()
                .resource::<PlayerActions>()
                .pressed(PlayerAction::Shoot)
        );
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::Space);
        app.update();

        // Tras reasignar Shoot -> KeyK, Space deja de disparar y KeyK dispara.
        let outcome = app
            .world_mut()
            .resource_mut::<KeyBindings>()
            .rebind_key(PlayerAction::Shoot, KeyCode::KeyK);
        assert_eq!(
            outcome,
            RebindOutcome {
                previous_owner: None,
                swapped: false,
            }
        );

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Space);
        app.update();
        assert!(
            !app.world()
                .resource::<PlayerActions>()
                .pressed(PlayerAction::Shoot)
        );
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::Space);

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyK);
        app.update();
        assert!(
            app.world()
                .resource::<PlayerActions>()
                .pressed(PlayerAction::Shoot)
        );
    }

    #[test]
    fn rebind_button_changes_gamepad_action_press() {
        let mut bindings = KeyBindings::default();
        let outcome = bindings.rebind_button(PlayerAction::Boost, GamepadButton::North);
        assert_eq!(
            outcome,
            RebindOutcome {
                previous_owner: None,
                swapped: false,
            }
        );

        let mut gamepad = ButtonInput::<GamepadButton>::default();
        gamepad.press(GamepadButton::East);
        assert!(!bindings.is_pressed(PlayerAction::Boost, None, Some(&gamepad)));

        gamepad.release(GamepadButton::East);
        gamepad.press(GamepadButton::North);
        assert!(bindings.is_pressed(PlayerAction::Boost, None, Some(&gamepad)));
    }

    #[test]
    fn duplicate_key_conflict_steals_when_other_has_multiple_keys() {
        let mut bindings = KeyBindings::default();
        // MoveForward tiene [KeyW, ArrowUp]; Shoot toma KeyW sin dejar vacía MoveForward.
        let outcome = bindings.rebind_key(PlayerAction::Shoot, KeyCode::KeyW);
        assert_eq!(
            outcome,
            RebindOutcome {
                previous_owner: Some(PlayerAction::MoveForward),
                swapped: false,
            }
        );
        assert_eq!(bindings.keys_for(PlayerAction::Shoot), &[KeyCode::KeyW]);
        assert_eq!(
            bindings.keys_for(PlayerAction::MoveForward),
            &[KeyCode::ArrowUp]
        );
    }

    #[test]
    fn duplicate_key_conflict_swaps_when_other_had_single_key() {
        let mut bindings = KeyBindings::default();
        // Interact solo tiene [Enter]; al darle Enter a Shoot, Interact hereda [Space].
        let outcome = bindings.rebind_key(PlayerAction::Shoot, KeyCode::Enter);
        assert_eq!(
            outcome,
            RebindOutcome {
                previous_owner: Some(PlayerAction::Interact),
                swapped: true,
            }
        );
        assert_eq!(bindings.keys_for(PlayerAction::Shoot), &[KeyCode::Enter]);
        assert_eq!(bindings.keys_for(PlayerAction::Interact), &[KeyCode::Space]);

        // Misma regla simétrica para botones de mando.
        let button_outcome = bindings.rebind_button(PlayerAction::Shoot, GamepadButton::South);
        assert_eq!(
            button_outcome,
            RebindOutcome {
                previous_owner: Some(PlayerAction::Interact),
                swapped: true,
            }
        );
        assert_eq!(
            bindings.buttons_for(PlayerAction::Shoot),
            &[GamepadButton::South]
        );
        assert_eq!(
            bindings.buttons_for(PlayerAction::Interact),
            &[GamepadButton::West]
        );
    }

    #[test]
    fn reset_to_defaults_restores_all_bindings() {
        let mut bindings = KeyBindings::default();
        bindings.rebind_key(PlayerAction::Shoot, KeyCode::KeyK);
        bindings.rebind_button(PlayerAction::Boost, GamepadButton::North);
        assert_ne!(bindings, KeyBindings::default());

        bindings.reset_to_defaults();
        assert_eq!(bindings, KeyBindings::default());
    }

    #[test]
    fn key_bindings_ron_roundtrip_preserves_custom_keys_and_buttons() {
        let mut bindings = KeyBindings::default();
        bindings.rebind_key(PlayerAction::Shoot, KeyCode::KeyK);
        bindings.rebind_button(PlayerAction::Boost, GamepadButton::North);

        let serialized = ron::to_string(&bindings).expect("serialización RON de KeyBindings");
        let parsed: KeyBindings =
            ron::from_str(&serialized).expect("deserialización RON de KeyBindings");
        assert_eq!(parsed, bindings);
    }

    #[test]
    fn capture_input_detects_key_button_and_escape_cancel() {
        let mut keyboard = ButtonInput::<KeyCode>::default();
        let mut gamepad = ButtonInput::<GamepadButton>::default();

        assert_eq!(
            capture_input(Some(&keyboard), Some(&gamepad)),
            CaptureEvent::None
        );

        keyboard.press(KeyCode::Escape);
        assert_eq!(
            capture_input(Some(&keyboard), Some(&gamepad)),
            CaptureEvent::Cancelled
        );
        keyboard.clear();

        keyboard.press(KeyCode::KeyJ);
        assert_eq!(
            capture_input(Some(&keyboard), Some(&gamepad)),
            CaptureEvent::Key(KeyCode::KeyJ)
        );
        keyboard.clear();

        gamepad.press(GamepadButton::RightTrigger2);
        assert_eq!(
            capture_input(Some(&keyboard), Some(&gamepad)),
            CaptureEvent::Button(GamepadButton::RightTrigger2)
        );
    }
}
