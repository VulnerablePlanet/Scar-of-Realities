//! Dimension 06: ritmo con reloj de audio (kit de ritmo).
//!
//! Contrato de dimensión (ver `scar_core::dimension`):
//! - sistemas filtrados por `in_state(CurrentDimension::Dim06)`,
//! - assets en `OnEnter` dentro de `DimensionLifecycle::Load`,
//! - entidades con `DespawnOnExit(InGameState::Dimension)`,
//! - al completar se emite `DimensionCompleted` una sola vez.
//!
//! Reloj: la posición de la canción viene de `SongClock` (scar_audio), que la lee
//! de `AudioSink::position`, no de `Time` (ADR 0006). Las notas se colocan a
//! partir de ese reloj, así que un frame perdido no las desincroniza.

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

/// Canción del prototipo (metrónomo generado para el proyecto).
pub const SONG_PATH: &str = "audio/metronome_120bpm.wav";
/// Duración de la canción en segundos (8 s del WAV del prototipo).
pub const SONG_DURATION: f32 = 8.0;
/// BPM del prototipo.
pub const BPM: f32 = 120.0;
/// Pulsos del chart.
pub const BEATS: u32 = 16;
/// Canales (carriles) del minijuego.
pub const LANES: u8 = 2;
/// Precisión mínima para completar la dimensión.
pub const MIN_ACCURACY: f32 = 0.6;
/// Z de la línea de acierto (donde se evalúa la nota).
pub const HIT_LINE_Z: f32 = -4.0;
/// Velocidad de aproximación de las notas, en unidades por segundo.
pub const NOTE_SCROLL_SPEED: f32 = 6.0;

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
                (
                    dim06_input,
                    dim06_expire,
                    dim06_despawn_judged,
                    dim06_move_notes,
                    dim06_finish,
                )
                    .chain()
                    .run_if(in_state(CurrentDimension::Dim06))
                    // En pausa no expiran notas ni se juzga.
                    .run_if(scar_core::time::game_not_paused),
            );
    }
}

/// Handles fuertes de la dimensión: el contrato los suelta al salir.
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
    /// Entidad visual de cada nota del chart (se libera al juzgarse).
    pub note_entities: Vec<Option<Entity>>,
}

/// Nota visual de un carril.
#[derive(Component, Debug)]
pub struct NoteVisual {
    pub lane: u8,
    pub time: f32,
}

#[expect(
    clippy::too_many_arguments,
    reason = "sistema Bevy: cada parametro es un recurso o query distinto"
)]
fn spawn_dim06(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut assets: ResMut<Dim06Assets>,
    mut run: ResMut<Dim06Run>,
    mut state: ResMut<RhythmState>,
    mut music: MessageWriter<MusicRequest>,
    mut clock: ResMut<SongClock>,
) {
    // Invalida la posición de una visita anterior: si el reloj llega a esta
    // dimensión con un valor viejo, `dim06_finish` podría terminar al entrar.
    clock.start();
    // Arte: textura pictórica del proyecto (opcional si no hay Assets<Image>).
    let painterly =
        scar_art_style::procedural::optional_painterly_texture(images.as_deref_mut(), 66);
    *run = Dim06Run {
        chart: Chart::pulse(BPM, BEATS, LANES),
        note_entities: Vec::new(),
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
        base_color_texture: painterly.clone(),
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
            Transform::from_xyz(x, -0.3, HIT_LINE_Z - 6.0),
            DespawnOnExit(InGameState::Dimension),
        ));
    }
    // Línea de acierto visible.
    commands.spawn((
        Name::new("dim_06_hit_line"),
        Mesh3d(meshes.add(Cuboid::new(3.4, 0.2, 0.3))),
        MeshMaterial3d(hit_material.clone()),
        Transform::from_xyz(0.0, 0.1, HIT_LINE_Z),
        DespawnOnExit(InGameState::Dimension),
    ));

    // Copia de los tiempos: `run` se muta al guardar las entidades.
    let note_times: Vec<(u8, f32)> = run
        .chart
        .notes
        .iter()
        .map(|note| (note.lane, note.time))
        .collect();
    for (lane, time) in note_times {
        let entity = commands
            .spawn((
                Name::new("dim_06_note"),
                NoteVisual { lane, time },
                Mesh3d(note_mesh.clone()),
                MeshMaterial3d(hit_material.clone()),
                // Se coloca en el primer frame de `dim06_move_notes`.
                Transform::from_xyz(lane_x(lane), 0.2, HIT_LINE_Z),
                DespawnOnExit(InGameState::Dimension),
            ))
            .id();
        run.note_entities.push(Some(entity));
    }

    // Música: la canción es el reloj.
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

/// Retira la nota visual en cuanto se juzga (acierto o fallo).
fn dim06_despawn_judged(mut commands: Commands, mut run: ResMut<Dim06Run>) {
    // Índices juzgados primero: no se puede mutar `run` mientras se itera su chart.
    let judged: Vec<usize> = run
        .chart
        .notes
        .iter()
        .enumerate()
        .filter(|(_, note)| note.judged.is_some())
        .map(|(index, _)| index)
        .collect();
    for index in judged {
        if let Some(entity) = run.note_entities.get_mut(index).and_then(Option::take) {
            commands.entity(entity).despawn();
        }
    }
}

/// Coloca cada nota según el reloj: la que suena ahora está en la línea de acierto.
fn dim06_move_notes(
    clock: Res<SongClock>,
    mut notes: Query<(&NoteVisual, &mut Transform), Without<Camera3d>>,
) {
    for (note, mut transform) in &mut notes {
        // Positiva = aún no ha llegado; negativa = ya pasó.
        let ahead = note.time - clock.position;
        transform.translation.z = HIT_LINE_Z - ahead * NOTE_SCROLL_SPEED;
        transform.translation.x = lane_x(note.lane);
    }
}

/// Termina la dimensión al acabar la canción, con la precisión mínima.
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

/// Punto de entrada para la app y para las pruebas de la dimensión aislada.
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
        assert_eq!(run.note_entities.len(), BEATS as usize);
        assert!(run.chart.bpm > 0.0);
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
    fn notes_approach_the_hit_line_with_the_clock() {
        let mut app = headless_app();
        enter_dim06(&mut app);
        let second_note = app.world().resource::<Dim06Run>().chart.notes[1].time;

        // Con el reloj a la altura de la nota 2, está en la línea de acierto.
        app.world_mut().resource_mut::<SongClock>().position = second_note;
        app.update();
        let z = app
            .world_mut()
            .query::<(&NoteVisual, &Transform)>()
            .iter(app.world())
            .filter(|(note, _)| (note.time - second_note).abs() < f32::EPSILON)
            .map(|(_, transform)| transform.translation.z)
            .next()
            .expect("nota 2 viva");
        assert!((z - HIT_LINE_Z).abs() < 0.01, "z={z}");

        // Antes de su tiempo está más lejos (z menor).
        app.world_mut().resource_mut::<SongClock>().position = 0.0;
        app.update();
        let z_before = app
            .world_mut()
            .query::<(&NoteVisual, &Transform)>()
            .iter(app.world())
            .filter(|(note, _)| (note.time - second_note).abs() < f32::EPSILON)
            .map(|(_, transform)| transform.translation.z)
            .next()
            .expect("nota 2 viva antes de su tiempo");
        assert!(z_before < HIT_LINE_Z, "aún no ha llegado: {z_before}");
    }

    #[test]
    fn judged_note_visual_is_despawned() {
        let mut app = headless_app();
        enter_dim06(&mut app);
        app.world_mut().resource_mut::<SongClock>().position = 0.0;
        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(PlayerAction::MoveLeft, true);
        app.update();
        app.update();
        let run = app.world().resource::<Dim06Run>();
        assert!(run.chart.notes[0].judged.is_some());
        assert_eq!(
            run.note_entities[0], None,
            "la nota juzgada libera su entidad"
        );
        let notes = app
            .world_mut()
            .query_filtered::<Entity, With<NoteVisual>>()
            .iter(app.world())
            .count();
        assert!(notes < BEATS as usize, "quedan menos notas visibles");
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
