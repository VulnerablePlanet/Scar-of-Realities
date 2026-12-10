//! Pantalla de ajustes de audio, gráficos y remapeo de controles.
//!
//! La UI no conoce los crates de audio ni estilo: edita su copia local y emite
//! mensajes de dominio, mientras modifica directamente el recurso [`KeyBindings`]
//! compartido en `scar_core`.

use bevy::ecs::system::SystemParam;
use bevy::input::ButtonInput;
use bevy::input::gamepad::GamepadButton;
use bevy::prelude::*;
use bevy::state::state_scoped::DespawnOnExit;
use scar_core::input::{CaptureEvent, KeyBindings, PlayerAction, PlayerActions, capture_input};
use scar_core::localization::{Language, StringId, tr};
use scar_core::messages::{AudioSettingsChanged, GraphicsQuality, GraphicsQualityChanged};

use crate::LocalizedText;
use crate::menus::{InputLatch, step_index};

/// Pantalla de ajustes abierta o cerrada (independiente del menú principal).
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SettingsScreen {
    #[default]
    Closed,
    Open,
}

/// Opciones de la pantalla de ajustes.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsOption {
    Music,
    Sfx,
    Mute,
    Graphics,
    Language,
    Rebind(PlayerAction),
    ResetControls,
    Back,
}

impl SettingsOption {
    pub const ALL: [Self; 17] = [
        Self::Music,
        Self::Sfx,
        Self::Mute,
        Self::Graphics,
        Self::Language,
        Self::Rebind(PlayerAction::MoveForward),
        Self::Rebind(PlayerAction::MoveBack),
        Self::Rebind(PlayerAction::MoveLeft),
        Self::Rebind(PlayerAction::MoveRight),
        Self::Rebind(PlayerAction::TurnLeft),
        Self::Rebind(PlayerAction::TurnRight),
        Self::Rebind(PlayerAction::Shoot),
        Self::Rebind(PlayerAction::Interact),
        Self::Rebind(PlayerAction::Boost),
        Self::Rebind(PlayerAction::Pause),
        Self::ResetControls,
        Self::Back,
    ];

    /// Etiqueta visible en el idioma indicado (auditoría #4: la pantalla de
    /// ajustes usa el catálogo de localización, no literales incrustados).
    pub fn label_in(self, lang: Language) -> &'static str {
        match self {
            SettingsOption::Music => tr(lang, StringId::SettingsMusic),
            SettingsOption::Sfx => tr(lang, StringId::SettingsSfx),
            SettingsOption::Mute => tr(lang, StringId::SettingsMute),
            SettingsOption::Graphics => tr(lang, StringId::SettingsGraphics),
            SettingsOption::Language => tr(lang, StringId::SettingsLanguage),
            SettingsOption::Rebind(action) => action.label_in(lang),
            SettingsOption::ResetControls => tr(lang, StringId::ResetControls),
            SettingsOption::Back => tr(lang, StringId::SettingsBack),
        }
    }

    /// Etiqueta visible en español.
    pub fn label(self) -> &'static str {
        self.label_in(Language::Es)
    }
}

/// Copia local de los ajustes que la UI edita antes de emitirlos.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct MenuAudioSettings {
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub muted: bool,
    /// Calidad gráfica elegida (se aplica al entrar en la siguiente dimensión).
    pub graphics: GraphicsQuality,
}

impl Default for MenuAudioSettings {
    fn default() -> Self {
        // Mismos valores por defecto que `scar_audio::AudioSettings`.
        Self {
            music_volume: 0.6,
            sfx_volume: 0.8,
            muted: false,
            graphics: GraphicsQuality::default(),
        }
    }
}

impl MenuAudioSettings {
    /// Valor mostrado de una opción.
    pub fn value_text(&self, option: SettingsOption, lang: Language) -> String {
        match option {
            SettingsOption::Music => format!("{}%", (self.music_volume * 100.0).round()),
            SettingsOption::Sfx => format!("{}%", (self.sfx_volume * 100.0).round()),
            SettingsOption::Mute => {
                if self.muted {
                    tr(lang, StringId::ValueYes).to_string()
                } else {
                    tr(lang, StringId::ValueNo).to_string()
                }
            }
            SettingsOption::Graphics => self.graphics.label_in(lang).to_string(),
            SettingsOption::Language
            | SettingsOption::Rebind(_)
            | SettingsOption::ResetControls
            | SettingsOption::Back => String::new(),
        }
    }

    /// Aplica un cambio de ±`step` a una opción editable.
    ///
    /// Devuelve `true` si el valor cambió (para emitir el mensaje solo entonces).
    pub fn adjust(&mut self, option: SettingsOption, step: f32) -> bool {
        match option {
            SettingsOption::Music => {
                let value = (self.music_volume + step).clamp(0.0, 1.0);
                let changed = (value - self.music_volume).abs() > f32::EPSILON;
                self.music_volume = value;
                changed
            }
            SettingsOption::Sfx => {
                let value = (self.sfx_volume + step).clamp(0.0, 1.0);
                let changed = (value - self.sfx_volume).abs() > f32::EPSILON;
                self.sfx_volume = value;
                changed
            }
            SettingsOption::Mute => {
                self.muted = !self.muted;
                true
            }
            SettingsOption::Graphics => {
                // Ciclo de tres niveles: cualquier paso avanza uno.
                self.graphics = if step < 0.0 {
                    self.graphics.next().next()
                } else {
                    self.graphics.next()
                };
                true
            }
            SettingsOption::Language
            | SettingsOption::Rebind(_)
            | SettingsOption::ResetControls
            | SettingsOption::Back => false,
        }
    }

    /// Mensaje de dominio con el estado actual.
    pub fn to_message(&self) -> AudioSettingsChanged {
        AudioSettingsChanged {
            music_volume: self.music_volume,
            sfx_volume: self.sfx_volume,
            muted: self.muted,
        }
    }
}

/// Estado de captura activa al reasignar un control desde Ajustes.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RebindCaptureState {
    pub target: Option<PlayerAction>,
}

/// Clic pendiente sobre una fila de Ajustes.
#[derive(Resource, Debug, Default, Clone, Copy)]
pub struct PendingSettingsClick(pub Option<SettingsOption>);

/// Fila interactiva de la pantalla de ajustes.
#[derive(Component, Debug, Clone, Copy)]
pub struct SettingsRow {
    pub option: SettingsOption,
}

/// Índice resaltado en la pantalla de ajustes.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SettingsSelection {
    pub index: usize,
}

/// Texto del valor de cada opción (se repinta al cambiar).
#[derive(Component, Debug, Clone, Copy)]
pub struct SettingsValueText {
    pub option: SettingsOption,
}

/// Texto de la etiqueta de cada opción.
#[derive(Component, Debug, Clone, Copy)]
pub struct SettingsLabelText {
    pub option: SettingsOption,
}

#[derive(Resource, Debug, Default)]
pub struct SettingsLatch(pub(crate) InputLatch);

/// Paso de volumen por pulsación.
pub const VOLUME_STEP: f32 = 0.1;

/// Texto mostrado en la columna derecha para cualquier opción de Ajustes.
pub fn setting_value_text(
    option: SettingsOption,
    audio: &MenuAudioSettings,
    bindings: &KeyBindings,
    capture: &RebindCaptureState,
    language: Language,
) -> String {
    match option {
        SettingsOption::Rebind(action) => {
            if capture.target == Some(action) {
                tr(language, StringId::RebindCaptureHint).to_string()
            } else {
                bindings.display_for(action)
            }
        }
        SettingsOption::Language => tr(language, language.name_string_id()).to_string(),
        other => audio.value_text(other, language),
    }
}

#[derive(SystemParam)]
pub struct SettingsInputParams<'w> {
    actions: Res<'w, PlayerActions>,
    keyboard: Option<Res<'w, ButtonInput<KeyCode>>>,
    gamepad: Option<Res<'w, ButtonInput<GamepadButton>>>,
    latch: ResMut<'w, SettingsLatch>,
    selection: ResMut<'w, SettingsSelection>,
    settings: ResMut<'w, MenuAudioSettings>,
    bindings: ResMut<'w, KeyBindings>,
    capture: ResMut<'w, RebindCaptureState>,
    pending_click: ResMut<'w, PendingSettingsClick>,
    next_screen: ResMut<'w, NextState<SettingsScreen>>,
    changed: MessageWriter<'w, AudioSettingsChanged>,
    graphics: MessageWriter<'w, GraphicsQualityChanged>,
    language: ResMut<'w, Language>,
}

/// Entrada: flechas para navegar/ajustar, Enter para confirmar/capturar, Esc para cancelar o volver.
pub fn handle_settings_input(mut params: SettingsInputParams) {
    if let Some(action) = params.capture.target {
        params.pending_click.0 = None;
        match capture_input(params.keyboard.as_deref(), params.gamepad.as_deref()) {
            CaptureEvent::Cancelled => {
                params.capture.target = None;
                params.latch.0 = InputLatch::from_actions_and_keyboard(
                    &params.actions,
                    params.keyboard.as_deref(),
                );
            }
            CaptureEvent::Key(key) => {
                params.bindings.rebind_key(action, key);
                params.capture.target = None;
                params.latch.0 = InputLatch::from_actions_and_keyboard(
                    &params.actions,
                    params.keyboard.as_deref(),
                );
            }
            CaptureEvent::Button(button) => {
                params.bindings.rebind_button(action, button);
                params.capture.target = None;
                params.latch.0 = InputLatch::from_actions_and_keyboard(
                    &params.actions,
                    params.keyboard.as_deref(),
                );
            }
            CaptureEvent::None => {
                if params.actions.just_pressed(PlayerAction::Pause) {
                    params.capture.target = None;
                    params.latch.0 = InputLatch::from_actions_and_keyboard(
                        &params.actions,
                        params.keyboard.as_deref(),
                    );
                }
            }
        }
        return;
    }

    let nav = params
        .latch
        .0
        .poll_edges_with_keyboard(&params.actions, params.keyboard.as_deref());
    if nav.up {
        step_index(&mut params.selection.index, SettingsOption::ALL.len(), -1);
    }
    if nav.down {
        step_index(&mut params.selection.index, SettingsOption::ALL.len(), 1);
    }
    let option = SettingsOption::ALL[params.selection.index.min(SettingsOption::ALL.len() - 1)];
    let mut dirty = false;
    if nav.left {
        dirty |= params.settings.adjust(option, -VOLUME_STEP);
    }
    if nav.right {
        dirty |= params.settings.adjust(option, VOLUME_STEP);
    }
    // El idioma no vive en MenuAudioSettings: se cambia en su resource y el save
    // lo persiste al detectar el cambio (no hay mensaje intermedio).
    if option == SettingsOption::Language && (nav.left || nav.right) {
        *params.language = match *params.language {
            Language::Es => Language::En,
            Language::En => Language::Es,
        };
    }
    let activated = params
        .pending_click
        .0
        .take()
        .or_else(|| nav.confirm.then_some(option));
    if let Some(chosen) = activated {
        match chosen {
            SettingsOption::Back => params.next_screen.set(SettingsScreen::Closed),
            SettingsOption::Rebind(action) => {
                params.capture.target = Some(action);
                return;
            }
            SettingsOption::ResetControls => {
                params.bindings.reset_to_defaults();
            }
            SettingsOption::Language => {
                *params.language = match *params.language {
                    Language::Es => Language::En,
                    Language::En => Language::Es,
                };
            }
            other => dirty |= params.settings.adjust(other, VOLUME_STEP),
        }
    }
    // Esc cierra: se reutiliza la acción de pausa como "atrás" y Esc físico siempre funciona.
    let escape_pressed = params
        .keyboard
        .as_deref()
        .is_some_and(|keyboard| keyboard.just_pressed(KeyCode::Escape));
    if params.actions.just_pressed(PlayerAction::Pause) || escape_pressed {
        params.next_screen.set(SettingsScreen::Closed);
    }
    if dirty {
        params.changed.write(params.settings.to_message());
        // La calidad gráfica viaja en su propio mensaje: la UI no conoce el estilo.
        params.graphics.write(GraphicsQualityChanged {
            quality: params.settings.graphics,
        });
    }
}

#[derive(SystemParam)]
pub struct SpawnSettingsParams<'w> {
    settings: Res<'w, MenuAudioSettings>,
    bindings: Res<'w, KeyBindings>,
    actions: Res<'w, PlayerActions>,
    keyboard: Option<Res<'w, ButtonInput<KeyCode>>>,
    selection: ResMut<'w, SettingsSelection>,
    capture: ResMut<'w, RebindCaptureState>,
    pending_click: ResMut<'w, PendingSettingsClick>,
    latch: ResMut<'w, SettingsLatch>,
    language: Res<'w, Language>,
}

/// Construye el árbol de la pantalla de ajustes (función aparte para testearla
/// sin ventana).
pub fn spawn_settings_screen(mut commands: Commands, mut params: SpawnSettingsParams) {
    params.selection.index = 0;
    params.capture.target = None;
    params.pending_click.0 = None;
    params.latch.0 =
        InputLatch::from_actions_and_keyboard(&params.actions, params.keyboard.as_deref());

    commands
        .spawn((
            Name::new("settings_screen"),
            Node {
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.0, 0.05, 0.92)),
            DespawnOnExit(SettingsScreen::Open),
        ))
        .with_children(|parent| {
            parent.spawn((
                LocalizedText(StringId::SettingsTitle),
                Text::new(tr(*params.language, StringId::SettingsTitle)),
                TextFont {
                    font_size: 34.0.into(),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            for option in SettingsOption::ALL {
                let value = setting_value_text(
                    option,
                    &params.settings,
                    &params.bindings,
                    &params.capture,
                    *params.language,
                );
                parent
                    .spawn((
                        SettingsRow { option },
                        Node {
                            min_width: px(560),
                            padding: UiRect::axes(px(12), px(3)),
                            justify_content: JustifyContent::SpaceBetween,
                            column_gap: px(24),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                    ))
                    .observe(
                        move |_: On<PointerOver>,
                              capture: Res<RebindCaptureState>,
                              mut selection: ResMut<SettingsSelection>| {
                            if capture.target.is_some() {
                                return;
                            }
                            if let Some(pos) = SettingsOption::ALL
                                .iter()
                                .position(|candidate| *candidate == option)
                            {
                                selection.index = pos;
                            }
                        },
                    )
                    .observe(
                        move |mut click: On<PointerClick>,
                              capture: Res<RebindCaptureState>,
                              mut selection: ResMut<SettingsSelection>,
                              mut pending: ResMut<PendingSettingsClick>| {
                            if click.button != PointerButton::Primary || capture.target.is_some() {
                                return;
                            }
                            click.propagate(false);
                            if let Some(pos) = SettingsOption::ALL
                                .iter()
                                .position(|candidate| *candidate == option)
                            {
                                selection.index = pos;
                            }
                            pending.0 = Some(option);
                        },
                    )
                    .with_children(|row| {
                        row.spawn((
                            SettingsLabelText { option },
                            Text::new(option.label_in(*params.language)),
                            TextFont {
                                font_size: 20.0.into(),
                                ..default()
                            },
                            TextColor(Color::srgb(0.85, 0.85, 0.95)),
                        ));
                        row.spawn((
                            SettingsValueText { option },
                            Text::new(value),
                            TextFont {
                                font_size: 20.0.into(),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.9, 0.4)),
                        ));
                    });
            }
            parent.spawn((
                LocalizedText(StringId::SettingsFooterHint),
                Text::new(tr(*params.language, StringId::SettingsFooterHint)),
                TextFont {
                    font_size: 16.0.into(),
                    ..default()
                },
                TextColor(Color::srgb(0.6, 0.6, 0.7)),
            ));
        });
}

/// Recursos de solo lectura que necesita el repintado (agrupados para no
/// superar el límite de argumentos de clippy).
#[derive(SystemParam)]
pub struct SettingsRenderContext<'w> {
    selection: Res<'w, SettingsSelection>,
    settings: Res<'w, MenuAudioSettings>,
    bindings: Res<'w, KeyBindings>,
    capture: Res<'w, RebindCaptureState>,
    language: Res<'w, Language>,
}

/// Repinta selección, valores y (al cambiar el idioma) las etiquetas.
pub fn render_settings(
    context: SettingsRenderContext,
    mut labels: Query<(&SettingsLabelText, &mut Text, &mut TextColor)>,
    mut values: Query<(&SettingsValueText, &mut Text), Without<SettingsLabelText>>,
    mut rows: Query<(&SettingsRow, &mut BackgroundColor)>,
) {
    let selected = SettingsOption::ALL[context.selection.index.min(SettingsOption::ALL.len() - 1)];
    let language = *context.language;
    for (label, mut text, mut color) in &mut labels {
        let is_selected = label.option == selected;
        *color = if is_selected {
            TextColor(Color::WHITE)
        } else {
            TextColor(Color::srgb(0.7, 0.7, 0.8))
        };
        // Auditoría #4: las etiquetas se re-traducen en caliente.
        if context.language.is_changed() {
            **text = label.option.label_in(language).to_string();
        }
    }
    for (value, mut text) in &mut values {
        let next = setting_value_text(
            value.option,
            &context.settings,
            &context.bindings,
            &context.capture,
            language,
        );
        // PER-02: sólo reescribe si cambió.
        if **text != next {
            **text = next;
        }
    }
    for (row, mut background) in &mut rows {
        *background = if row.option == selected {
            BackgroundColor(Color::srgba(0.3, 0.2, 0.45, 0.6))
        } else {
            BackgroundColor(Color::NONE)
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjust_clamps_and_reports_change() {
        let mut settings = MenuAudioSettings::default();
        assert!(settings.adjust(SettingsOption::Music, -1.0));
        assert_eq!(settings.music_volume, 0.0);
        assert!(
            !settings.adjust(SettingsOption::Music, -1.0),
            "ya en el mínimo"
        );
        assert!(settings.adjust(SettingsOption::Sfx, 1.0));
        assert_eq!(settings.sfx_volume, 1.0);
    }

    #[test]
    fn mute_toggles_and_value_text_reflects_state() {
        let mut settings = MenuAudioSettings::default();
        assert_eq!(
            settings.value_text(SettingsOption::Mute, Language::Es),
            "No"
        );
        assert!(settings.adjust(SettingsOption::Mute, 0.0));
        assert_eq!(
            settings.value_text(SettingsOption::Mute, Language::Es),
            "Sí"
        );
        assert!(settings.muted);
    }

    #[test]
    fn message_matches_local_state() {
        let settings = MenuAudioSettings {
            music_volume: 0.3,
            sfx_volume: 0.9,
            muted: true,
            ..default()
        };
        let message = settings.to_message();
        assert_eq!(message.music_volume, 0.3);
        assert_eq!(message.sfx_volume, 0.9);
        assert!(message.muted);
    }

    #[test]
    fn back_option_is_not_editable() {
        let mut settings = MenuAudioSettings::default();
        let before = settings.clone();
        assert!(!settings.adjust(SettingsOption::Back, 1.0));
        assert_eq!(settings, before);
    }
}
