//! Audio del juego: reproducción de música y SFX con reloj alineado al audio.
//!
//! El reloj de la dimensión de ritmo se basa en la posición que reporta el
//! backend de audio (verificado en Bevy 0.20.1: `AudioSink::position`), no en
//! `Time` del frame: `Time` acumula deriva contra el dispositivo de audio
//! (medido: -5 ms tras 3 s, con jitter p95 de 0,011 ms).
//!
//! Regla: ningún sistema de gameplay reproduce audio directamente; se pide por
//! [`MusicRequest`] / [`SfxRequest`] y este crate lo ejecuta. La política de
//! mezcla (prioridades, voces, ducking) vive en [`mix`].
//!
//! Decisión de backend y streaming: ADR 0010.

pub mod mix;

use bevy::audio::{AudioSink, AudioSinkPlayback, PlaybackSettings, Volume};
use bevy::prelude::*;
use bevy::state::state_scoped::DespawnOnExit;
use scar_core::states::{AppState, InGameState};

/// Volumen de música y efectos por separado (persistido en el save).
#[derive(Resource, Debug, Clone)]
pub struct AudioSettings {
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub muted: bool,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            music_volume: 0.6,
            sfx_volume: 0.8,
            muted: false,
        }
    }
}

impl AudioSettings {
    pub fn music(&self) -> Volume {
        if self.muted {
            Volume::SILENT
        } else {
            Volume::Linear(self.music_volume.clamp(0.0, 1.0))
        }
    }

    pub fn sfx(&self) -> Volume {
        if self.muted {
            Volume::SILENT
        } else {
            Volume::Linear(self.sfx_volume.clamp(0.0, 1.0))
        }
    }
}

/// Pide reproducir música en bucle (reemplaza la anterior).
#[derive(Message, Debug, Clone)]
pub struct MusicRequest {
    pub path: String,
}

/// Pide detener la música.
#[derive(Message, Debug, Clone, Default)]
pub struct StopMusic;

/// Pide reproducir un efecto corto.
#[derive(Message, Debug, Clone)]
pub struct SfxRequest {
    pub path: String,
    /// Multiplicador de volumen (1.0 = volumen normal de SFX).
    pub gain: f32,
}

impl SfxRequest {
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            gain: 1.0,
        }
    }

    pub fn with_gain(mut self, gain: f32) -> Self {
        self.gain = gain;
        self
    }
}

/// Rutas de los efectos del prototipo (generados con `tools/make_sfx.py`).
///
/// Son placeholders funcionales: el diseño de sonido final es trabajo de audio
/// y reemplazarlos no debe tocar código de gameplay.
pub mod sfx {
    pub const SHOOT: &str = "audio/sfx/shoot.wav";
    pub const HIT: &str = "audio/sfx/hit.wav";
    pub const EXPLODE: &str = "audio/sfx/explode.wav";
    pub const PICKUP: &str = "audio/sfx/pickup.wav";
    pub const JUMP: &str = "audio/sfx/jump.wav";
    pub const CHECKPOINT: &str = "audio/sfx/checkpoint.wav";
}

/// Entidad que reproduce la música actual.
#[derive(Component, Debug)]
pub struct MusicPlayer;

/// Reloj de la canción actual, leído del sink de audio.
///
/// `running = false` significa "posición no válida" (aún no hay sink, o está
/// parado), NO `0.0`: el primer segundo de reproducción es el peor tramo para
/// asumir sincronía y no debe puntuarse (ADR 0010).
#[derive(Resource, Debug, Default)]
pub struct SongClock {
    /// Posición de la canción en segundos (la da el audio).
    pub position: f32,
    /// Posición del frame anterior (para detectar un frame perdido).
    pub previous: f32,
    /// El backend confirma que la pista avanza.
    pub running: bool,
    /// Cambia con cada canción nueva: invalida estado de la anterior.
    pub epoch: u64,
}

impl SongClock {
    /// Diferencia entre frames: si es mayor que un frame típico, hubo salto.
    pub fn delta(&self) -> f32 {
        (self.position - self.previous).max(0.0)
    }

    /// Posición válida para puntuar (`None` mientras arranca o está parado).
    pub fn playable_position(&self) -> Option<f32> {
        self.running.then_some(self.position)
    }

    /// Arranca una canción nueva: invalida la posición anterior.
    pub fn start(&mut self) {
        self.epoch += 1;
        self.position = 0.0;
        self.previous = 0.0;
        self.running = false;
    }
}

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AudioSettings>()
            .init_resource::<SongClock>()
            .init_resource::<mix::DuckingState>()
            .init_resource::<mix::ActiveVoices>()
            .init_resource::<mix::VoiceBudget>()
            .add_message::<MusicRequest>()
            .add_message::<StopMusic>()
            .add_message::<SfxRequest>()
            .add_message::<scar_core::messages::AudioSettingsChanged>()
            .add_systems(
                Update,
                (
                    handle_music_requests,
                    handle_sfx_requests,
                    update_song_clock,
                )
                    .run_if(in_state(AppState::InGame)),
            )
            // Sin filtro de estado: los ajustes se cambian en el menú, no en partida.
            .add_systems(Update, apply_settings_changes);
    }
}

fn handle_music_requests(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    settings: Res<AudioSettings>,
    mut clock: ResMut<SongClock>,
    mut requests: MessageReader<MusicRequest>,
    mut stops: MessageReader<StopMusic>,
    music: Query<Entity, With<MusicPlayer>>,
) -> Result<(), bevy::ecs::error::BevyError> {
    let mut latest: Option<String> = None;
    for request in requests.read() {
        latest = Some(request.path.clone());
    }
    let stop = stops.read().count() > 0;
    if let Some(path) = latest {
        for entity in &music {
            commands.entity(entity).despawn();
        }
        commands.spawn((
            MusicPlayer,
            AudioPlayer::new(asset_server.load(path)),
            PlaybackSettings::LOOP.with_volume(settings.music()),
            // La música de una dimensión no debe seguir en el Hub ni en el menú.
            DespawnOnExit(InGameState::Dimension),
        ));
        // Canción nueva: la posición anterior deja de valer.
        clock.start();
    } else if stop {
        for entity in &music {
            commands.entity(entity).despawn();
        }
        clock.running = false;
    }
    Ok(())
}

fn handle_sfx_requests(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    settings: Res<AudioSettings>,
    mut requests: MessageReader<SfxRequest>,
) {
    for request in requests.read() {
        let volume = settings.sfx();
        let volume = match volume {
            Volume::Linear(value) => Volume::Linear(value * request.gain),
            other => other,
        };
        commands.spawn((
            AudioPlayer::new(asset_server.load(request.path.clone())),
            PlaybackSettings::DESPAWN.with_volume(volume),
        ));
    }
}

/// Lee la posición real del audio para que la lógica de ritmo use ese reloj.
fn update_song_clock(sinks: Query<&AudioSink, With<MusicPlayer>>, mut clock: ResMut<SongClock>) {
    let Ok(sink) = sinks.single() else {
        clock.running = false;
        return;
    };
    clock.previous = clock.position;
    clock.position = sink.position().as_secs_f32();
    // Pausado no avanza: no es una posición válida para puntuar.
    clock.running = !sink.is_paused();
}

/// Aplica los cambios de ajustes que llegan de la UI.
///
/// También actualiza el volumen de la música ya sonando: sin esto el cambio
/// solo se notaría en la siguiente canción.
fn apply_settings_changes(
    mut changed: MessageReader<scar_core::messages::AudioSettingsChanged>,
    mut settings: ResMut<AudioSettings>,
    mut music: Query<&mut AudioSink, With<MusicPlayer>>,
) {
    let Some(latest) = changed.read().last() else {
        return;
    };
    settings.music_volume = latest.music_volume.clamp(0.0, 1.0);
    settings.sfx_volume = latest.sfx_volume.clamp(0.0, 1.0);
    settings.muted = latest.muted;
    let volume = settings.music();
    for mut sink in &mut music {
        sink.set_volume(volume);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn muted_settings_are_silent() {
        let settings = AudioSettings {
            muted: true,
            ..default()
        };
        assert_eq!(settings.music(), Volume::SILENT);
        assert_eq!(settings.sfx(), Volume::SILENT);
    }

    #[test]
    fn clock_delta_never_negative() {
        let mut clock = SongClock {
            position: 2.0,
            previous: 1.5,
            running: true,
            epoch: 0,
        };
        assert!((clock.delta() - 0.5).abs() < 1.0e-6);
        clock.position = 1.0; // reinicio de canción
        assert_eq!(clock.delta(), 0.0);
    }

    #[test]
    fn clock_is_not_playable_until_running() {
        let mut clock = SongClock::default();
        assert_eq!(
            clock.playable_position(),
            None,
            "0.0 no es válido al arrancar"
        );
        clock.running = true;
        clock.position = 1.25;
        assert_eq!(clock.playable_position(), Some(1.25));
    }

    #[test]
    fn starting_a_song_invalidates_the_previous_position() {
        let mut clock = SongClock {
            position: 12.0,
            previous: 11.9,
            running: true,
            epoch: 3,
        };
        clock.start();
        assert_eq!(clock.epoch, 4);
        assert_eq!(clock.position, 0.0);
        assert!(!clock.running, "no puntúa hasta que el audio avance");
        assert_eq!(clock.playable_position(), None);
    }
}
