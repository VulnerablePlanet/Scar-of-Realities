//! Puente entre el guardado y los ajustes de audio (auditoría #3 de producción).
//!
//! `scar_save` no puede depender de `scar_audio` ni de `scar_ui` (misma capa) y
//! estos no dependen entre sí; la sincronización *save <-> recursos vivos* vive
//! por tanto en la capa de composición (`scar_app`), que sí puede ver a todos.
//!
//! Flujo: la UI emite `AudioSettingsChanged` -> `scar_save` lo persiste
//! (schema 4) -> al cargar una partida, `SaveLoaded::Ok` trae los valores y
//! este puente los aplica a `AudioSettings` (volumen real) y a
//! `MenuAudioSettings` (lo que muestra la pantalla de ajustes).

use bevy::prelude::*;
use scar_audio::AudioSettings;
use scar_save::SaveLoaded;
use scar_ui::settings::MenuAudioSettings;

pub struct AudioBridgePlugin;

impl Plugin for AudioBridgePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, apply_save_audio);
    }
}

/// Aplica el audio guardado a los recursos vivos al cargar una partida.
fn apply_save_audio(
    mut loaded: MessageReader<SaveLoaded>,
    mut audio: Option<ResMut<AudioSettings>>,
    mut menu: Option<ResMut<MenuAudioSettings>>,
) {
    for message in loaded.read() {
        let SaveLoaded::Ok(data) = message else {
            continue;
        };
        if let Some(audio) = audio.as_deref_mut() {
            audio.music_volume = data.audio.music_volume;
            audio.sfx_volume = data.audio.sfx_volume;
            audio.muted = data.audio.muted;
        }
        if let Some(menu) = menu.as_deref_mut() {
            menu.music_volume = data.audio.music_volume;
            menu.sfx_volume = data.audio.sfx_volume;
            menu.muted = data.audio.muted;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scar_save::data::AudioSave;

    /// El puente aplica el audio del save a ambos recursos (u Option si el
    /// plugin correspondiente no está compuesto).
    #[test]
    fn apply_save_audio_updates_resources() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<AudioSettings>()
            .add_message::<SaveLoaded>()
            .add_systems(Update, apply_save_audio);

        app.world_mut()
            .write_message(SaveLoaded::Ok(scar_save::SaveData {
                audio: AudioSave {
                    music_volume: 0.2,
                    sfx_volume: 0.9,
                    muted: true,
                },
                ..default()
            }));
        app.update();

        let audio = app.world().resource::<AudioSettings>();
        assert_eq!(audio.music_volume, 0.2);
        assert_eq!(audio.sfx_volume, 0.9);
        assert!(audio.muted);
    }

    /// Sin `MenuAudioSettings` (UI no compuesta) el puente no falla.
    #[test]
    fn apply_save_audio_tolerates_missing_menu_resource() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<SaveLoaded>()
            .add_systems(Update, apply_save_audio);
        app.world_mut().write_message(SaveLoaded::Ok(default()));
        app.update();
    }
}
