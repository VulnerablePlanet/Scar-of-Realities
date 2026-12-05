//! Pantalla de ajustes de audio, gráficos e idioma del menú principal.
//!
//! La UI no conoce el crate de audio: edita su copia local y emite
//! [`AudioSettingsChanged`], que `scar_audio` aplica a sus canales.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::state::state_scoped::DespawnOnExit;
use scar_core::input::{PlayerAction, PlayerActions};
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
    Back,
}

impl SettingsOption {
    pub const ALL: [Self; 6] = [
        Self::Music,
        Self::Sfx,
        Self::Mute,
        Self::Graphics,
        Self::Language,
        Self::Back,
    ];

    /// Clave de traducción de la opción.
    pub const fn string_id(self) -> StringId {
        match self {
            SettingsOption::Music => StringId::SettingsMusic,
            SettingsOption::Sfx => StringId::SettingsSfx,
            SettingsOption::Mute => StringId::SettingsMute,
            SettingsOption::Graphics => StringId::SettingsGraphics,
            SettingsOption::Language => StringId::SettingsLanguage,
            SettingsOption::Back => StringId::SettingsBack,
        }
    }

    /// Etiqueta visible en el idioma indicado.
    pub fn label_in(self, lang: Language) -> &'static str {
        tr(lang, self.string_id())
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
    /// Valor mostrado de una opción en el idioma indicado.
    pub fn value_text_in(&self, option: SettingsOption, lang: Language) -> String {
        match option {
            SettingsOption::Music => format!("{}%", (self.music_volume * 100.0).round()),
            SettingsOption::Sfx => format!("{}%", (self.sfx_volume * 100.0).round()),
            SettingsOption::Mute => {
                let id = if self.muted {
                    StringId::ValueYes
                } else {
                    StringId::ValueNo
                };
                tr(lang, id).to_string()
            }
            SettingsOption::Graphics => self.graphics.label_in(lang).to_string(),
            SettingsOption::Language | SettingsOption::Back => String::new(),
        }
    }

    /// Valor mostrado de una opción en español.
    pub fn value_text(&self, option: SettingsOption) -> String {
        self.value_text_in(option, Language::Es)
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
            SettingsOption::Language | SettingsOption::Back => false,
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

/// Texto de valor mostrado en Ajustes teniendo en cuenta el idioma activo.
pub fn setting_value_text(
    option: SettingsOption,
    audio: &MenuAudioSettings,
    lang: Language,
) -> String {
    match option {
        SettingsOption::Language => tr(lang, lang.name_string_id()).to_string(),
        other => audio.value_text_in(other, lang),
    }
}

/// Fila de una opción de ajustes.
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
pub struct SettingsLatch(InputLatch);

/// Paso de volumen por pulsación.
pub const VOLUME_STEP: f32 = 0.1;

#[derive(SystemParam)]
pub struct SettingsInputParams<'w> {
    actions: Res<'w, PlayerActions>,
    latch: ResMut<'w, SettingsLatch>,
    selection: ResMut<'w, SettingsSelection>,
    settings: ResMut<'w, MenuAudioSettings>,
    language: ResMut<'w, Language>,
    next_screen: ResMut<'w, NextState<SettingsScreen>>,
    changed: MessageWriter<'w, AudioSettingsChanged>,
    graphics: MessageWriter<'w, GraphicsQualityChanged>,
}

/// Entrada: flechas para navegar/ajustar, Enter para confirmar, Esc para cerrar.
pub fn handle_settings_input(mut params: SettingsInputParams) {
    let nav = params.latch.0.poll_edges(&params.actions);
    if nav.up {
        step_index(&mut params.selection.index, SettingsOption::ALL.len(), -1);
    }
    if nav.down {
        step_index(&mut params.selection.index, SettingsOption::ALL.len(), 1);
    }
    let option = SettingsOption::ALL[params.selection.index.min(SettingsOption::ALL.len() - 1)];
    let mut dirty = false;
    if nav.left {
        if option == SettingsOption::Language {
            *params.language = params.language.next();
        } else {
            dirty |= params.settings.adjust(option, -VOLUME_STEP);
        }
    }
    if nav.right {
        if option == SettingsOption::Language {
            *params.language = params.language.next();
        } else {
            dirty |= params.settings.adjust(option, VOLUME_STEP);
        }
    }
    if nav.confirm {
        match option {
            SettingsOption::Back => params.next_screen.set(SettingsScreen::Closed),
            SettingsOption::Language => *params.language = params.language.next(),
            other => dirty |= params.settings.adjust(other, VOLUME_STEP),
        }
    }
    // Esc cierra: se reutiliza la acción de pausa como "atrás".
    if params.actions.just_pressed(PlayerAction::Pause) {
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

/// Construye el árbol de la pantalla de ajustes (función aparte para testearla
/// sin ventana).
pub fn spawn_settings_screen(
    mut commands: Commands,
    settings: Res<MenuAudioSettings>,
    language: Res<Language>,
    actions: Res<PlayerActions>,
    mut selection: ResMut<SettingsSelection>,
    mut latch: ResMut<SettingsLatch>,
) {
    selection.index = 0;
    latch.0 = InputLatch::from_actions(&actions);

    commands
        .spawn((
            Name::new("settings_screen"),
            Node {
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: px(14),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.0, 0.05, 0.92)),
            DespawnOnExit(SettingsScreen::Open),
        ))
        .with_children(|parent| {
            parent.spawn((
                LocalizedText(StringId::SettingsTitle),
                Text::new(tr(*language, StringId::SettingsTitle)),
                TextFont {
                    font_size: 40.0.into(),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            for option in SettingsOption::ALL {
                parent
                    .spawn((
                        SettingsRow { option },
                        Node {
                            min_width: px(360),
                            justify_content: JustifyContent::SpaceBetween,
                            column_gap: px(24),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                    ))
                    .with_children(|row| {
                        row.spawn((
                            SettingsLabelText { option },
                            Text::new(option.label_in(*language)),
                            TextFont {
                                font_size: 26.0.into(),
                                ..default()
                            },
                            TextColor(Color::srgb(0.85, 0.85, 0.95)),
                        ));
                        row.spawn((
                            SettingsValueText { option },
                            Text::new(setting_value_text(option, &settings, *language)),
                            TextFont {
                                font_size: 26.0.into(),
                                ..default()
                            },
                            TextColor(Color::srgb(1.0, 0.9, 0.4)),
                        ));
                    });
            }
            parent.spawn((
                LocalizedText(StringId::SettingsFooterHint),
                Text::new(tr(*language, StringId::SettingsFooterHint)),
                TextFont {
                    font_size: 18.0.into(),
                    ..default()
                },
                TextColor(Color::srgb(0.6, 0.6, 0.7)),
            ));
        });
}

/// Repinta selección, etiquetas traducidas y valores.
pub fn render_settings(
    selection: Res<SettingsSelection>,
    settings: Res<MenuAudioSettings>,
    language: Res<Language>,
    mut labels: Query<(&SettingsLabelText, &mut Text, &mut TextColor)>,
    mut values: Query<(&SettingsValueText, &mut Text), Without<SettingsLabelText>>,
    mut rows: Query<(&SettingsRow, &mut BackgroundColor)>,
) {
    let selected = SettingsOption::ALL[selection.index.min(SettingsOption::ALL.len() - 1)];
    for (label, mut text, mut color) in &mut labels {
        let is_selected = label.option == selected;
        let expected = label.option.label_in(*language);
        if **text != expected {
            **text = expected.to_string();
        }
        *color = if is_selected {
            TextColor(Color::WHITE)
        } else {
            TextColor(Color::srgb(0.7, 0.7, 0.8))
        };
    }
    for (value, mut text) in &mut values {
        **text = setting_value_text(value.option, &settings, *language);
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
        assert_eq!(settings.value_text(SettingsOption::Mute), "No");
        assert!(settings.adjust(SettingsOption::Mute, 0.0));
        assert_eq!(settings.value_text(SettingsOption::Mute), "Sí");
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

    #[test]
    fn setting_value_text_translates_values_and_language() {
        let mut settings = MenuAudioSettings::default();
        assert_eq!(
            setting_value_text(SettingsOption::Mute, &settings, Language::Es),
            "No"
        );
        settings.muted = true;
        assert_eq!(
            setting_value_text(SettingsOption::Mute, &settings, Language::Es),
            "Sí"
        );
        assert_eq!(
            setting_value_text(SettingsOption::Mute, &settings, Language::En),
            "Yes"
        );
        assert_eq!(
            setting_value_text(SettingsOption::Graphics, &settings, Language::Es),
            "Media"
        );
        assert_eq!(
            setting_value_text(SettingsOption::Graphics, &settings, Language::En),
            "Medium"
        );
        assert_eq!(
            setting_value_text(SettingsOption::Language, &settings, Language::Es),
            "Español"
        );
        assert_eq!(
            setting_value_text(SettingsOption::Language, &settings, Language::En),
            "English"
        );
    }
}
