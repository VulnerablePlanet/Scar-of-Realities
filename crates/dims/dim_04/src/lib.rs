//! DimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n 04: carrera contra IAs (vertical slice de Fase 2).
//!
//! Contrato de dimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n (ver `scar_core::dimension`):
//! - sistemas filtrados por `in_state(CurrentDimension::Dim04)`,
//! - assets en `OnEnter` dentro de `DimensionLifecycle::Load`,
//! - entidades con `DespawnOnExit(InGameState::Dimension)`,
//! - al completar se emite `DimensionCompleted` una sola vez.
//!
//! Render del vertical slice:
//! - todos los materiales usan `StyleMaterial` (`scar_art_style`), nunca `StandardMaterial` suelto,
//! - pista en anillo compuesta por segmentos instanciados que comparten un ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Âºnico `Handle<Mesh>`
//!   y `Handle<StyleMaterial>` (batching automÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¡tico + frustum culling),
//! - monolitos procedurales con `LOD0` y `LOD1` mediante `VisibilityRange`,
//! - cÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¡mara con `Msaa::Off` y contorno de pantalla (`OutlineSettings`) en perfiles Medio/Alto.

use bevy::camera::visibility::VisibilityRange;
use bevy::prelude::*;
use scar_art_style::{
    ArtisticIntensity, DimensionStyleProfile, GameplayVisualRole, OutlineSettings, StyleMaterial,
    StyleParams, StyleQuality, effective_params, enable_outline_on_camera, painterly_brush_texture,
    style_material, surreal_pillar_mesh,
};
use scar_core::dimension::{Dimension, DimensionLifecycle};
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::messages::{DimensionCompleted, PlayerModifiers};
use scar_core::noise::MultiverseNoise;
use scar_core::plugins::add_shared_plugin;
use scar_core::states::{CurrentDimension, InGameState};
use scar_kit_racing::{
    AiRacer, AiState, CHECKPOINT_RADIUS, CHECKPOINTS, Checkpoint, RaceProgress, Racer,
    RacingKitPlugin, Speed, TRACK_RADIUS, checkpoint_position,
};

/// Velocidad base del jugador en unidades por segundo.
pub const PLAYER_SPEED: f32 = 16.0;
/// Multiplicador de velocidad al usar Boost con el Eco Dash desbloqueado.
pub const DASH_BOOST_MULTIPLIER: f32 = 1.35;
/// Factor sobre la velocidad de la IA cuando el jugador tiene el Eco SlowTime.
pub const SLOW_TIME_AI_FACTOR: f32 = 0.90;
/// Velocidad de giro del jugador en radianes por segundo.
pub const TURN_SPEED: f32 = 2.2;
/// NÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Âºmero de corredores IA.
pub const AI_COUNT: usize = 3;
/// NÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Âºmero de segmentos instanciados de la pista.
pub const TRACK_SEGMENTS: usize = 32;
/// NÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Âºmero de monolitos surrealistas alrededor del circuito.
pub const SURREAL_LANDMARKS: usize = 16;

pub struct Dim04Plugin;

impl Dimension for Dim04Plugin {
    const ID: CurrentDimension = CurrentDimension::Dim04;

    type Assets = Dim04Assets;

    fn build(&self, app: &mut App) {
        add_shared_plugin(app, RacingKitPlugin::for_dimension(CurrentDimension::Dim04))
            .init_resource::<Dim04Run>()
            .add_systems(
                OnEnter(CurrentDimension::Dim04),
                spawn_dim04.in_set(DimensionLifecycle::Load),
            )
            .add_systems(
                FixedUpdate,
                player_steer.run_if(in_state(CurrentDimension::Dim04)),
            )
            .add_systems(
                Update,
                (
                    position_racers,
                    dim04_timer,
                    follow_player_camera,
                    dim04_update_hud,
                )
                    .chain()
                    .run_if(in_state(CurrentDimension::Dim04)),
            );
    }
}

/// Handles fuertes de la dimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n: el contrato los suelta al salir.
#[derive(Resource, Default)]
pub struct Dim04Assets {
    pub brush_texture: Option<Handle<Image>>,
    pub racer_mesh: Option<Handle<Mesh>>,
    pub checkpoint_mesh: Option<Handle<Mesh>>,
    pub track_segment_mesh: Option<Handle<Mesh>>,
    pub pillar_lod0_mesh: Option<Handle<Mesh>>,
    pub pillar_lod1_mesh: Option<Handle<Mesh>>,
    pub player_material: Option<Handle<StyleMaterial>>,
    pub ai_material: Option<Handle<StyleMaterial>>,
    pub checkpoint_material: Option<Handle<StyleMaterial>>,
    pub track_material: Option<Handle<StyleMaterial>>,
    pub scenery_material: Option<Handle<StyleMaterial>>,
}

/// Progreso de la partida actual.
#[derive(Resource, Debug, Default)]
pub struct Dim04Run {
    pub elapsed: f32,
    pub finished: bool,
    pub player_place: u32,
}

/// Marcador del corredor controlado por el jugador.
#[derive(Component, Debug, Default)]
pub struct PlayerRacer;

/// Texto del HUD de la carrera.
#[derive(Component, Debug, Default)]
pub struct Dim04HudText;

/// Marcador de la cÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¡mara de la dimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n.
#[derive(Component, Debug, Default)]
pub struct Dim04Camera;

/// Segmento instanciado de la pista.
#[derive(Component, Debug, Default)]
pub struct TrackSegment;

/// Monolito surrealista con LODs hijos.
#[derive(Component, Debug, Default)]
pub struct SurrealLandmark;

fn role_style_material(
    role: GameplayVisualRole,
    brush_texture: &Handle<Image>,
    params: &StyleParams,
    emissive: LinearRgba,
    materials: &mut Assets<StyleMaterial>,
) -> Handle<StyleMaterial> {
    let mut role_params = params.clone();
    role_params.seed = match role {
        GameplayVisualRole::Player => 1.0,
        GameplayVisualRole::Enemy => 2.0,
        GameplayVisualRole::Traversable => 3.0,
        GameplayVisualRole::Interaction => 4.0,
        GameplayVisualRole::Hazard => 5.0,
        GameplayVisualRole::Background => 6.0,
    };
    materials.add(style_material(
        StandardMaterial {
            base_color: role.default_color(),
            base_color_texture: Some(brush_texture.clone()),
            emissive,
            perceptual_roughness: 0.65,
            ..default()
        },
        &role_params,
    ))
}

#[expect(
    clippy::too_many_arguments,
    reason = "sistema de carga de escena con assets NPR, ruido de dificultad y modificadores de Eco"
)]
fn spawn_dim04(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StyleMaterial>>,
    mut assets: ResMut<Dim04Assets>,
    noise: Res<MultiverseNoise>,
    modifiers: Res<PlayerModifiers>,
    quality: Option<Res<StyleQuality>>,
    intensity: Option<Res<ArtisticIntensity>>,
) {
    commands.insert_resource(Dim04Run::default());

    let quality_setting = quality.map(|q| *q).unwrap_or_default();
    let intensity_setting = intensity.map(|i| *i).unwrap_or_default();
    let profile = DimensionStyleProfile::vortex_dim04();
    let profile_params = profile.params.apply_to(&StyleParams::default());
    let style_params = effective_params(&profile_params, quality_setting, intensity_setting);

    let brush_handle = images.add(painterly_brush_texture(64, 404));
    let racer_mesh = meshes.add(Cone::new(0.6, 1.6));
    let checkpoint_mesh = meshes.add(Torus::new(0.4, CHECKPOINT_RADIUS));
    let segment_arc = std::f32::consts::TAU * TRACK_RADIUS / TRACK_SEGMENTS as f32;
    let track_segment_mesh = meshes.add(Cuboid::new(9.0, 0.35, segment_arc * 1.06));
    let pillar_lod0_mesh = meshes.add(surreal_pillar_mesh(404, 24, 16, 1.4, 9.0));
    let pillar_lod1_mesh = meshes.add(surreal_pillar_mesh(404, 8, 6, 1.4, 9.0));

    let player_material = role_style_material(
        GameplayVisualRole::Player,
        &brush_handle,
        &style_params,
        LinearRgba::new(0.05, 0.25, 0.30, 1.0),
        &mut materials,
    );
    let ai_material = role_style_material(
        GameplayVisualRole::Enemy,
        &brush_handle,
        &style_params,
        LinearRgba::BLACK,
        &mut materials,
    );
    let checkpoint_material = role_style_material(
        GameplayVisualRole::Interaction,
        &brush_handle,
        &style_params,
        LinearRgba::new(0.55, 0.45, 0.08, 1.0),
        &mut materials,
    );
    let track_material = role_style_material(
        GameplayVisualRole::Traversable,
        &brush_handle,
        &style_params,
        LinearRgba::BLACK,
        &mut materials,
    );
    let scenery_material = role_style_material(
        GameplayVisualRole::Background,
        &brush_handle,
        &style_params,
        LinearRgba::BLACK,
        &mut materials,
    );

    assets.brush_texture = Some(brush_handle);
    assets.racer_mesh = Some(racer_mesh.clone());
    assets.checkpoint_mesh = Some(checkpoint_mesh.clone());
    assets.track_segment_mesh = Some(track_segment_mesh.clone());
    assets.pillar_lod0_mesh = Some(pillar_lod0_mesh.clone());
    assets.pillar_lod1_mesh = Some(pillar_lod1_mesh.clone());
    assets.player_material = Some(player_material.clone());
    assets.ai_material = Some(ai_material.clone());
    assets.checkpoint_material = Some(checkpoint_material.clone());
    assets.track_material = Some(track_material.clone());
    assets.scenery_material = Some(scenery_material.clone());

    commands.spawn((
        Name::new("dim_04_root"),
        Transform::default(),
        Visibility::default(),
        DespawnOnExit(InGameState::Dimension),
    ));
    // HUD de carrera (se rellena en `dim04_update_hud`).
    commands.spawn((
        Name::new("dim_04_hud"),
        Node {
            position_type: PositionType::Absolute,
            top: px(16),
            left: px(16),
            ..default()
        },
        Text::new(""),
        TextFont {
            font_size: 24.0.into(),
            ..default()
        },
        TextColor(Color::WHITE),
        Dim04HudText,
        DespawnOnExit(InGameState::Dimension),
    ));

    // CÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¡mara dedicada con MSAA off para compatibilidad con prepass de contornos (S1B-05).
    let start_pos = checkpoint_position(0) + Vec3::new(0.0, 0.0, -2.0);
    let camera_entity = commands
        .spawn((
            Name::new("dim_04_camera"),
            Dim04Camera,
            Camera3d::default(),
            Msaa::Off,
            Transform::from_translation(start_pos + Vec3::new(0.0, 6.0, -14.0))
                .looking_at(start_pos, Vec3::Y),
            DespawnOnExit(InGameState::Dimension),
        ))
        .id();
    if quality_setting != StyleQuality::Low {
        enable_outline_on_camera(&mut commands, camera_entity, OutlineSettings::enabled());
    }

    commands.spawn((
        Name::new("dim_04_light"),
        DirectionalLight {
            illuminance: 12_000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.75, 0.45, 0.0)),
        DespawnOnExit(InGameState::Dimension),
    ));

    // Pista instanciada: todos los segmentos comparten malla y material.
    for seg in 0..TRACK_SEGMENTS {
        let angle = seg as f32 / TRACK_SEGMENTS as f32 * std::f32::consts::TAU;
        let position = Vec3::new(angle.cos() * TRACK_RADIUS, -0.4, angle.sin() * TRACK_RADIUS);
        let tangent = Vec3::new(-angle.sin(), 0.0, angle.cos()).normalize();
        let rotation = Quat::from_rotation_arc(Vec3::Z, tangent);
        commands.spawn((
            Name::new(format!("dim_04_track_{seg}")),
            TrackSegment,
            GameplayVisualRole::Traversable,
            Mesh3d(track_segment_mesh.clone()),
            MeshMaterial3d(track_material.clone()),
            Transform::from_translation(position).with_rotation(rotation),
            DespawnOnExit(InGameState::Dimension),
        ));
    }

    // Monolitos surrealistas alrededor del circuito con LODs por rango de visibilidad.
    for index in 0..SURREAL_LANDMARKS {
        let angle = index as f32 / SURREAL_LANDMARKS as f32 * std::f32::consts::TAU;
        let radial_offset = if index % 2 == 0 { 9.5 } else { -9.5 };
        let radius = TRACK_RADIUS + radial_offset;
        let pos = Vec3::new(angle.cos() * radius, -0.5, angle.sin() * radius);
        commands
            .spawn((
                Name::new(format!("dim_04_landmark_{index}")),
                SurrealLandmark,
                GameplayVisualRole::Background,
                Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(angle)),
                Visibility::default(),
                DespawnOnExit(InGameState::Dimension),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Name::new("lod0"),
                    Mesh3d(pillar_lod0_mesh.clone()),
                    MeshMaterial3d(scenery_material.clone()),
                    VisibilityRange::abrupt(0.0, 45.0),
                ));
                parent.spawn((
                    Name::new("lod1"),
                    Mesh3d(pillar_lod1_mesh.clone()),
                    MeshMaterial3d(scenery_material.clone()),
                    VisibilityRange::abrupt(45.0, 140.0),
                ));
            });
    }

    // Checkpoints del circuito.
    for index in 0..CHECKPOINTS {
        commands.spawn((
            Checkpoint { index },
            GameplayVisualRole::Interaction,
            Mesh3d(checkpoint_mesh.clone()),
            MeshMaterial3d(checkpoint_material.clone()),
            Transform::from_translation(checkpoint_position(index))
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            DespawnOnExit(InGameState::Dimension),
        ));
    }

    // Jugador.
    commands.spawn((
        Name::new("dim_04_player"),
        PlayerRacer,
        Racer,
        GameplayVisualRole::Player,
        RaceProgress::default(),
        Speed(PLAYER_SPEED),
        Mesh3d(racer_mesh.clone()),
        MeshMaterial3d(player_material),
        Transform::from_translation(start_pos),
        DespawnOnExit(InGameState::Dimension),
    ));

    // IAs: velocidad base escalada con MultiverseNoise y modulada por Eco SlowTime.
    let echo_factor = if modifiers.slow_time {
        SLOW_TIME_AI_FACTOR
    } else {
        1.0
    };
    let ai_speed = noise.scaled(13.0, 18.0) * echo_factor;
    for index in 0..AI_COUNT {
        commands.spawn((
            Name::new(format!("dim_04_ai_{index}")),
            AiRacer {
                base_speed: ai_speed * (0.95 + index as f32 * 0.03),
                state: AiState::SeekingCheckpoint,
            },
            Racer,
            GameplayVisualRole::Enemy,
            RaceProgress {
                next_checkpoint: (index + 1) % CHECKPOINTS,
                ..default()
            },
            Speed(ai_speed),
            Mesh3d(racer_mesh.clone()),
            MeshMaterial3d(ai_material.clone()),
            Transform::from_translation(checkpoint_position((index + 1) % CHECKPOINTS)),
            DespawnOnExit(InGameState::Dimension),
        ));
    }
}

/// Giro y avance del jugador con acciones y modificadores de Eco.
fn player_steer(
    actions: Res<PlayerActions>,
    modifiers: Res<PlayerModifiers>,
    time: Res<Time<Fixed>>,
    mut query: Query<(&mut Transform, &mut Speed), With<PlayerRacer>>,
) {
    let turn = actions.axis(PlayerAction::TurnRight, PlayerAction::TurnLeft);
    let throttle = if actions.pressed(PlayerAction::MoveForward) {
        1.0
    } else if actions.pressed(PlayerAction::MoveBack) {
        -0.4
    } else {
        0.0
    };
    let boost = if modifiers.dash && actions.pressed(PlayerAction::Boost) {
        DASH_BOOST_MULTIPLIER
    } else {
        1.0
    };
    for (mut transform, mut speed) in &mut query {
        transform.rotate_y(-turn * TURN_SPEED * time.delta_secs());
        speed.0 = PLAYER_SPEED * throttle * boost;
    }
}

/// CÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¡mara tercera persona detrÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¡s del jugador.
fn follow_player_camera(
    player: Query<&Transform, With<PlayerRacer>>,
    mut camera: Query<&mut Transform, (With<Dim04Camera>, Without<PlayerRacer>)>,
) {
    let Ok(player_transform) = player.single() else {
        return;
    };
    let Ok(mut camera_transform) = camera.single_mut() else {
        return;
    };
    let forward = player_transform.rotation * Vec3::Z;
    let desired = player_transform.translation - forward * 14.0 + Vec3::Y * 6.5;
    camera_transform.translation = camera_transform.translation.lerp(desired, 0.15);
    camera_transform.look_at(player_transform.translation + forward * 4.0, Vec3::Y);
}

/// Sincroniza el progreso del jugador con la IA para calcular la posiciÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n.
fn position_racers(
    mut players: Query<&mut RaceProgress, With<PlayerRacer>>,
    ai: Query<&RaceProgress, (With<AiRacer>, Without<PlayerRacer>)>,
    mut run: ResMut<Dim04Run>,
    mut writer: MessageWriter<DimensionCompleted>,
) {
    let Ok(mut progress) = players.single_mut() else {
        return;
    };
    // Clasificación comparable: terminado primero, luego vueltas y checkpoint.
    // Se calcula también sin haber terminado, para que el HUD no mienta.
    let rank = |p: &RaceProgress| (p.finished, p.laps, p.next_checkpoint);
    let ahead = ai
        .iter()
        .filter(|other| rank(other) > rank(&progress))
        .count() as u32;
    progress.place = ahead + 1;

    if progress.finished && !run.finished {
        run.finished = true;
        run.player_place = progress.place;
        writer.write(DimensionCompleted {
            dimension: CurrentDimension::Dim04,
            success: true,
        });
    }
}

fn dim04_timer(time: Res<Time>, mut run: ResMut<Dim04Run>) {
    if !run.finished {
        run.elapsed += time.delta_secs();
    }
}

/// HUD de carrera: vuelta, tiempo y puesto final.
fn dim04_update_hud(
    run: Res<Dim04Run>,
    player: Query<&RaceProgress, With<PlayerRacer>>,
    mut hud: Query<&mut Text, With<Dim04HudText>>,
) {
    let Ok(mut text) = hud.single_mut() else {
        return;
    };
    let (lap, place) = player
        .single()
        .map(|progress| (progress.laps + 1, progress.place))
        .unwrap_or((1, 0));
    **text = if run.finished {
        format!(
            "Â¡Meta! Puesto {} Â· Tiempo {:.1} s",
            run.player_place, run.elapsed
        )
    } else {
        format!(
            "Vuelta {}/{} Â· Tiempo {:.1} s Â· Puesto {}",
            lap.min(scar_kit_racing::LAPS_TO_FINISH),
            scar_kit_racing::LAPS_TO_FINISH,
            run.elapsed,
            place.max(1)
        )
    };
}

/// Punto de entrada para la app y para las pruebas de la dimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n aislada.
pub fn register(app: &mut App) {
    scar_core::dimension::add_dimension::<Dim04Plugin>(app);
    Dim04Plugin.build(app);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use scar_art_style::ArtStyle;
    use scar_core::input::PlayerActions;
    use scar_core::messages::PlayerModifiers;
    use scar_core::states::AppState;
    use scar_kit_racing::LAPS_TO_FINISH;

    fn headless_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .init_resource::<Time>()
            .init_resource::<PlayerActions>()
            .init_resource::<PlayerModifiers>()
            .init_resource::<MultiverseNoise>()
            .init_resource::<ArtStyle>()
            .init_resource::<StyleQuality>()
            .init_resource::<ArtisticIntensity>()
            .add_message::<DimensionCompleted>()
            .add_plugins(AssetPlugin::default())
            .init_asset::<Mesh>()
            .init_asset::<Image>()
            .init_asset::<StyleMaterial>()
            .init_state::<AppState>()
            .add_sub_state::<InGameState>()
            .add_sub_state::<CurrentDimension>();
        register(&mut app);
        app
    }

    fn enter_dim04(app: &mut App) {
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
            .set(CurrentDimension::Dim04);
        app.update();
    }

    #[test]
    fn entering_spawns_track_lods_camera_and_shared_handles() {
        let mut app = headless_app();
        enter_dim04(&mut app);

        let checkpoints = app
            .world_mut()
            .query_filtered::<Entity, With<Checkpoint>>()
            .iter(app.world())
            .count();
        assert_eq!(checkpoints, CHECKPOINTS);

        let racers = app
            .world_mut()
            .query_filtered::<Entity, With<Racer>>()
            .iter(app.world())
            .count();
        assert_eq!(racers, AI_COUNT + 1);

        let cameras = app
            .world_mut()
            .query_filtered::<Entity, With<Dim04Camera>>()
            .iter(app.world())
            .count();
        assert_eq!(cameras, 1);

        let track_segments = app
            .world_mut()
            .query_filtered::<Entity, With<TrackSegment>>()
            .iter(app.world())
            .count();
        assert_eq!(track_segments, TRACK_SEGMENTS);

        let lod_meshes = app
            .world_mut()
            .query_filtered::<Entity, With<VisibilityRange>>()
            .iter(app.world())
            .count();
        assert_eq!(lod_meshes, SURREAL_LANDMARKS * 2);

        // Instancing real: 5 mallas y 5 StyleMaterial compartidos para >70 entidades.
        assert_eq!(app.world().resource::<Assets<Mesh>>().len(), 5);
        assert_eq!(app.world().resource::<Assets<StyleMaterial>>().len(), 5);
    }

    #[test]
    fn leaving_releases_assets_and_entities() {
        let mut app = headless_app();
        enter_dim04(&mut app);
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Hub);
        app.update();
        app.update();

        assert!(app.world().get_resource::<Dim04Assets>().is_none());
        let racers = app
            .world_mut()
            .query_filtered::<Entity, With<Racer>>()
            .iter(app.world())
            .count();
        assert_eq!(racers, 0);
        let segments = app
            .world_mut()
            .query_filtered::<Entity, With<TrackSegment>>()
            .iter(app.world())
            .count();
        assert_eq!(segments, 0);
        let lod_meshes = app
            .world_mut()
            .query_filtered::<Entity, With<VisibilityRange>>()
            .iter(app.world())
            .count();
        assert_eq!(lod_meshes, 0);
    }

    #[test]
    fn finishing_race_emits_completion_once() {
        let mut app = headless_app();
        enter_dim04(&mut app);
        {
            let mut progress = app
                .world_mut()
                .query_filtered::<&mut RaceProgress, With<PlayerRacer>>()
                .single_mut(app.world_mut())
                .unwrap();
            progress.laps = LAPS_TO_FINISH;
            progress.finished = true;
        }
        app.update();
        app.update();
        assert!(app.world().resource::<Dim04Run>().finished);
        let messages = app.world().resource::<Messages<DimensionCompleted>>();
        assert_eq!(messages.len(), 1, "debe emitirse una sola vez");
    }

    #[test]
    fn hud_shows_lap_and_final_result() {
        let mut app = headless_app();
        enter_dim04(&mut app);
        app.update();
        let hud_text = |app: &mut App| -> String {
            app.world_mut()
                .query_filtered::<&Text, With<Dim04HudText>>()
                .single(app.world())
                .unwrap()
                .0
                .clone()
        };
        let during = hud_text(&mut app);
        assert!(during.contains("Vuelta 1/"), "{during}");

        {
            let mut run = app.world_mut().resource_mut::<Dim04Run>();
            run.finished = true;
            run.player_place = 2;
            run.elapsed = 42.5;
        }
        app.update();
        let after = hud_text(&mut app);
        assert!(after.contains("Puesto 2"), "{after}");
        assert!(after.contains("42.5"), "{after}");
    }

    #[test]
    fn dash_echo_boosts_player_speed() {
        use bevy::ecs::system::RunSystemOnce;

        let mut app = headless_app();
        enter_dim04(&mut app);
        app.world_mut().resource_mut::<PlayerModifiers>().dash = true;
        {
            let mut actions = app.world_mut().resource_mut::<PlayerActions>();
            actions.set(PlayerAction::MoveForward, true);
            actions.set(PlayerAction::Boost, true);
        }
        app.world_mut().run_system_once(player_steer).unwrap();
        let speed = app
            .world_mut()
            .query_filtered::<&Speed, With<PlayerRacer>>()
            .single(app.world())
            .unwrap();
        assert!((speed.0 - PLAYER_SPEED * DASH_BOOST_MULTIPLIER).abs() < 0.01);
    }
}
