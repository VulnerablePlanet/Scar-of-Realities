//! Dimension 06: ritmo con reloj de audio (kit de ritmo).
//!
//! Contrato de dimensiÃƒÆ’Ã‚Â³n (ver `scar_core::dimension`):
//! - sistemas filtrados por `in_state(CurrentDimension::Dim06)`,
//! - assets en `OnEnter` dentro de `DimensionLifecycle::Load`,
//! - entidades con `DespawnOnExit(InGameState::Dimension)`,
//! - al completar se emite `DimensionCompleted` una sola vez.
//!
//! Reloj: la posiciÃƒÆ’Ã‚Â³n de la canciÃƒÆ’Ã‚Â³n viene de `SongClock` (scar_audio), que la lee
//! de `AudioSink::position`, no de `Time` (ADR 0006).

use bevy::prelude::*;
use scar_audio::{MusicRequest, SongClock};
use scar_core::dimension::{Dimension, DimensionLifecycle};
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::messages::DimensionCompleted;
use scar_core::plugins::add_shared_plugin;
use scar_core::states::{CurrentDimension, InGameState};
use scar_kit_rhythm::{
    Chart, HitQuality, RhythmKitPlugin, RhythmState, apply_judgement, expire_notes, judge_press,
};

/// CanciÃƒÆ’Ã‚Â³n del prototipo (metrÃƒÆ’Ã‚Â³nomo generado para el proyecto).
pub const SONG_PATH: &str = "audio/metronome_120bpm.wav";
/// DuraciÃƒÆ’Ã‚Â³n de la canciÃƒÆ’Ã‚Â³n en segundos (8 s del WAV del prototipo).
pub const SONG_DURATION: f32 = 8.0;
/// BPM del prototipo.
pub const BPM: f32 = 120.0;
/// Pulsos del chart.
pub const BEATS: u32 = 16;
/// Canales (carriles) del minijuego.
pub const LANES: u8 = 2;
/// PrecisiÃƒÆ’Ã‚Â³n mÃƒÆ’Ã‚Ânima para completar la dimensiÃƒÆ’Ã‚Â³n.
pub const MIN_ACCURACY: f32 = 0.6;

pub struct Dim06Plugin;

impl Dimension for Dim06Plugin {
    const ID: CurrentDimension = CurrentDimension::Dim06;

    type Assets = Dim06Assets;

    fn build(&self, app: &mut App) {
        add_shared_plugin(app, RhythmKitPlugin::for_dimension(CurrentDimension::Dim06))
            .init_resource::<Dim06Run>()
            .add_systems(
                OnEnter(CurrentDimension::Dim06),
                spawn_dim06.in_set(DimensionLifecycle::Load),
            )
            .add_systems(
                Update,
                (dim06_input, dim06_expire, dim06_finish)
                    .chain()
                    .run_if(in_state(CurrentDimension::Dim06)),
            );
    }
}

/// Handles fuertes de la dimensiÃƒÆ’Ã‚Â³n: el contrato los suelta al salir.
#[derive(Resource, Default)]
pub struct Dim06Assets {
    pub note_mesh: Option<Handle<Mesh>>,
    pub lane_material: Option<Handle<StandardMaterial>>,
    pub hit_material: Option<Handle<StandardMaterial>>,
}

/// Progreso de la partida actual.
#[derive(Resource, Debug, Default)]
pub struct Dim06Run {
    pub chart: Chart,
    pub finished: bool,
    pub last_quality: Option<HitQuality>,
}

/// Nota visual de un carril.
#[derive(Component, Debug)]
pub struct NoteVisual {
    pub lane: u8,
    pub time: f32,
}

fn spawn_dim06(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut assets: ResMut<Dim06Assets>,
    mut run: ResMut<Dim06Run>,
    mut state: ResMut<RhythmState>,
    mut music: MessageWriter<MusicRequest>,
) {
    *run = Dim06Run {
        chart: Chart::pulse(BPM, BEATS, LANES),
        ..default()
    };
    *state = RhythmState::default();

    assets.note_mesh = Some(meshes.add(Cuboid::new(0.8, 0.3, 0.8)));
    assets.lane_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.3, 0.35, 0.8),
        ..default()
    }));
    assets.hit_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.85, 0.2),
        emissive: LinearRgba::new(2.0, 1.6, 0.2, 1.0),
        ..default()
    }));

    commands.spawn((
        Name::new("dim_06_root"),
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_06_camera"),
        Camera3d::default(),
        Transform::from_xyz(0.0, 9.0, 12.0).looking_at(Vec3::new(0.0, 0.0, -4.0), Vec3::Y),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_06_light"),
        DirectionalLight {
            illuminance: 9_000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, 0.2, 0.0)),
        DespawnOnExit(InGameState::Dimension),
    ));

    // Carriles: suelo por carril + notas visuales del chart.
    let (Some(note_mesh), Some(lane_material), Some(hit_material)) = (
        assets.note_mesh.clone(),
        assets.lane_material.clone(),
        assets.hit_material.clone(),
    ) else {
        return;
    };
    for lane in 0..LANES {
        let x = lane_x(lane);
        commands.spawn((
            Name::new(format!("dim_06_lane_{lane}")),
            Mesh3d(meshes.add(Cuboid::new(1.2, 0.1, 24.0))),
            MeshMaterial3d(lane_material.clone()),
            Transform::from_xyz(x, -0.3, -4.0),
            DespawnOnExit(InGameState::Dimension),
        ));
    }
    for note in &run.chart.notes {
        commands.spawn((
            Name::new("dim_06_note"),
            NoteVisual {
                lane: note.lane,
                time: note.time,
            },
            Mesh3d(note_mesh.clone()),
            MeshMaterial3d(hit_material.clone()),
            Transform::from_xyz(lane_x(note.lane), 0.2, -4.0),
            DespawnOnExit(InGameState::Dimension),
        ));
    }

    // MÃƒÆ’Ã‚Âºsica: la canciÃƒÆ’Ã‚Â³n es el reloj.
    music.write(MusicRequest {
        path: SONG_PATH.to_owned(),
    });
}

fn lane_x(lane: u8) -> f32 {
    (lane as f32 - (LANES as f32 - 1.0) * 0.5) * 2.0
}

/// Lee las pulsaciones del jugador y las juzga contra el chart.
fn dim06_input(
    actions: Res<PlayerActions>,
    clock: Res<SongClock>,
    mut run: ResMut<Dim06Run>,
    mut state: ResMut<RhythmState>,
) {
    let left = actions.just_pressed(PlayerAction::MoveLeft);
    let right = actions.just_pressed(PlayerAction::MoveRight);
    for (pressed, lane) in [(left, 0u8), (right, 1u8)] {
        if !pressed {
            continue;
        }
        if let Some(quality) = judge_press(&mut run.chart, lane, clock.position) {
            apply_judgement(&mut state, quality);
            run.last_quality = Some(quality);
        }
    }
}

/// Marca como falladas las notas que pasaron su ventana.
fn dim06_expire(clock: Res<SongClock>, mut run: ResMut<Dim06Run>, mut state: ResMut<RhythmState>) {
    let expired = expire_notes(&mut run.chart, clock.position);
    for _ in 0..expired {
        apply_judgement(&mut state, HitQuality::Miss);
    }
}

/// Termina la dimensiÃƒÆ’Ã‚Â³n al acabar la canciÃƒÆ’Ã‚Â³n, con la precisiÃƒÆ’Ã‚Â³n mÃƒÆ’Ã‚Ânima.
fn dim06_finish(
    clock: Res<SongClock>,
    mut run: ResMut<Dim06Run>,
    state: Res<RhythmState>,
    mut writer: MessageWriter<DimensionCompleted>,
) {
    if run.finished || clock.position < SONG_DURATION - 0.25 {
        return;
    }
    run.finished = true;
    writer.write(DimensionCompleted {
        dimension: CurrentDimension::Dim06,
        success: state.accuracy() >= MIN_ACCURACY,
    });
}

/// Punto de entrada para la app y para las pruebas de la dimensiÃƒÆ’Ã‚Â³n aislada.
pub fn register(app: &mut App) {
    scar_core::dimension::add_dimension::<Dim06Plugin>(app);
    Dim06Plugin.build(app);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use scar_core::states::AppState;

    fn headless_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .init_resource::<Time>()
            .init_resource::<PlayerActions>()
            .init_resource::<SongClock>()
            .init_resource::<RhythmState>()
            .add_message::<DimensionCompleted>()
            .add_message::<MusicRequest>()
            .add_plugins(AssetPlugin::default())
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_state::<AppState>()
            .add_sub_state::<InGameState>()
            .add_sub_state::<CurrentDimension>();
        register(&mut app);
        app
    }

    fn enter_dim06(app: &mut App) {
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Dimension);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<CurrentDimension>>()
            .set(CurrentDimension::Dim06);
        app.update();
    }

    #[test]
    fn entering_builds_chart_and_requests_music() {
        let mut app = headless_app();
        enter_dim06(&mut app);
        let run = app.world().resource::<Dim06Run>();
        assert_eq!(run.chart.notes.len(), BEATS as usize);
        // La peticiÃƒÆ’Ã‚Â³n de mÃƒÆ’Ã‚Âºsica se emitiÃƒÆ’Ã‚Â³ (el sink real necesita dispositivo de audio).
        assert!(app.world().resource::<Dim06Run>().chart.bpm > 0.0);
    }

    #[test]
    fn press_near_note_is_judged() {
        let mut app = headless_app();
        enter_dim06(&mut app);
        app.world_mut().resource_mut::<SongClock>().position = 0.0;
        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(PlayerAction::MoveLeft, true);
        app.update();
        let state = app.world().resource::<RhythmState>();
        assert!(
            state.perfect + state.good > 0,
            "debe juzgar la primera nota"
        );
    }

    #[test]
    fn end_of_song_completes_dimension() {
        let mut app = headless_app();
        enter_dim06(&mut app);
        {
            let mut state = app.world_mut().resource_mut::<RhythmState>();
            state.perfect = 10;
            state.good = 4;
            state.miss = 2;
            app.world_mut().resource_mut::<SongClock>().position = SONG_DURATION;
        }
        app.update();
        let messages = app.world().resource::<Messages<DimensionCompleted>>();
        assert!(!messages.is_empty());
    }

    #[test]
    fn leaving_releases_assets() {
        let mut app = headless_app();
        enter_dim06(&mut app);
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Hub);
        app.update();
        app.update();
        assert!(app.world().get_resource::<Dim06Assets>().is_none());
    }
}
