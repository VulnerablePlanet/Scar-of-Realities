//! Dimension 10: plataformas con tiempo (kit de plataformas, variante de reloj).
//!
//! Contrato de dimensión (ver `scar_core::dimension`):
//! - sistemas filtrados por `in_state(CurrentDimension::Dim10)`,
//! - assets en `OnEnter` dentro de `DimensionLifecycle::Load`,
//! - entidades con `DespawnOnExit(InGameState::Dimension)`,
//! - al completar se emite `DimensionCompleted` una sola vez.
//!
//! Mecánica propia frente a la dimensií³n 3: el tiempo manda. Hay un límite de
//! `TIME_LIMIT` segundos para llegar a la meta, plataformas que se desvanecen
//! cíclicamente (si estás encima cuando desaparece, caes) y la meta se abre
//! solo tras recoger los `TOTAL_ORBS` orbes, cada uno de ellos sobre una
//! plataforma temporal. El Eco Shield amortigua una caída (te recoloca sin
//! contar como fallo).

use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use scar_core::dimension::{Dimension, DimensionLifecycle};
use scar_core::messages::{DimensionCompleted, PlayerModifiers};
use scar_core::states::{CurrentDimension, InGameState};
use scar_kit_platforming::{
    Goal, JumpState, Platform, PlatformPlayer, PlatformVelocity, PlatformingKitPlugin,
};

/// Segundos disponibles.
pub const TIME_LIMIT: f32 = 45.0;
/// Orbes a recoger para abrir la meta.
pub const TOTAL_ORBS: usize = 3;
/// Distancia para recoger un orbe.
pub const ORB_RADIUS: f32 = 1.3;
/// Distancia a la meta para completar.
pub const GOAL_RADIUS: f32 = 1.3;
/// Posición de inicio.
pub const START: Vec3 = Vec3::new(0.0, 2.0, -6.0);
/// Periodo del ciclo de las plataformas temporales (segundos).
pub const BLINK_PERIOD: f32 = 4.0;
/// Fracción del periodo en la que la plataforma está sólida.
pub const BLINK_SOLID_FRACTION: f32 = 0.65;
/// Altura por debajo de la cual se considera caída.
pub const FALL_LIMIT: f32 = -5.0;
/// Segundos que cuesta una caída sin el Eco Shield.
pub const FALL_PENALTY: f32 = 3.0;

pub struct Dim10Plugin;

impl Dimension for Dim10Plugin {
    const ID: CurrentDimension = CurrentDimension::Dim10;

    type Assets = Dim10Assets;

    fn build(&self, app: &mut App) {
        add_shared_plugin(
            app,
            PlatformingKitPlugin::for_dimension(CurrentDimension::Dim10),
        )
        .init_resource::<Dim10Run>()
        .add_systems(
            OnEnter(CurrentDimension::Dim10),
            spawn_dim10.in_set(DimensionLifecycle::Load),
        )
        .add_systems(
            Update,
            (
                dim10_timer,
                dim10_collect_orbs,
                dim10_blink,
                dim10_reach_goal,
                dim10_update_hud,
            )
                .chain()
                .run_if(in_state(CurrentDimension::Dim10)),
        );
    }
}

use scar_audio::{SfxRequest, sfx as sfx_paths};
use scar_core::plugins::add_shared_plugin;

/// Handles fuertes de la dimensión: el contrato los suelta al salir.
#[derive(Resource, Default)]
pub struct Dim10Assets {
    pub player_mesh: Option<Handle<Mesh>>,
    pub player_material: Option<Handle<StandardMaterial>>,
    pub platform_mesh: Option<Handle<Mesh>>,
    pub platform_material: Option<Handle<StandardMaterial>>,
    pub blink_material: Option<Handle<StandardMaterial>>,
    pub orb_mesh: Option<Handle<Mesh>>,
    pub orb_material: Option<Handle<StandardMaterial>>,
    pub goal_mesh: Option<Handle<Mesh>>,
    pub goal_material: Option<Handle<StandardMaterial>>,
}

/// Progreso de la partida actual.
#[derive(Resource, Debug, Default)]
pub struct Dim10Run {
    pub elapsed: f32,
    pub orbs: usize,
    pub shield_used: bool,
    pub finished: bool,
}

impl Dim10Run {
    pub fn remaining(&self) -> f32 {
        (TIME_LIMIT - self.elapsed).max(0.0)
    }
}

/// Orbe que abre la meta al recogerse.
#[derive(Component, Debug, Default)]
pub struct TimeOrb;

/// Plataforma que se desvanece cíclicamente.
#[derive(Component, Debug)]
pub struct BlinkingPlatform {
    /// Desfase dentro del periodo para que no parpadeen todas a la vez.
    pub phase: f32,
    /// Está sólida en este frame.
    pub solid: bool,
    /// Extensión que recupera su collider al hacerse sólida.
    pub half_extents: Vec3,
}

fn spawn_dim10(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut assets: ResMut<Dim10Assets>,
    asset_server: Option<Res<AssetServer>>,
    // `load` de una escena panickea si el tipo de asset no existe: se comprueba.
    scene_assets: Option<Res<Assets<bevy::world_serialization::WorldAsset>>>,
) {
    commands.insert_resource(Dim10Run::default());
    // Arte: textura pictórica del proyecto (opcional si no hay Assets<Image>).
    let painterly =
        scar_art_style::procedural::optional_painterly_texture(images.as_deref_mut(), 101);

    assets.player_mesh = Some(meshes.add(Capsule3d::new(0.4, 0.9)));
    assets.player_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.22, 0.78),
        base_color_texture: painterly.clone(),
        ..default()
    }));
    assets.platform_mesh = Some(meshes.add(Cuboid::new(3.0, 0.4, 3.0)));
    assets.platform_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.55, 0.35),
        ..default()
    }));
    assets.blink_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.6, 0.2),
        emissive: LinearRgba::new(1.5, 0.9, 0.1, 1.0),
        ..default()
    }));
    assets.orb_mesh = Some(meshes.add(Sphere::new(0.45)));
    assets.orb_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.3, 0.9, 1.0),
        emissive: LinearRgba::new(0.4, 2.0, 2.5, 1.0),
        ..default()
    }));
    assets.goal_mesh = Some(meshes.add(Torus::new(0.4, 1.2)));
    assets.goal_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.9, 0.5),
        emissive: LinearRgba::new(0.2, 2.0, 0.6, 1.0),
        ..default()
    }));

    commands.spawn((
        Name::new("dim_10_root"),
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_10_camera"),
        Camera3d::default(),
        Transform::from_xyz(0.0, 9.0, 18.0).looking_at(Vec3::new(0.0, 3.0, 0.0), Vec3::Y),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_10_light"),
        DirectionalLight {
            illuminance: 10_000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.7, 0.4, 0.0)),
        DespawnOnExit(InGameState::Dimension),
    ));
    // HUD de tiempo y orbes (se rellena en `dim10_update_hud`).
    commands.spawn((
        Name::new("dim_10_hud"),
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
        Dim10HudText,
        DespawnOnExit(InGameState::Dimension),
    ));

    let (Some(platform_mesh), Some(platform_material)) = (
        assets.platform_mesh.clone(),
        assets.platform_material.clone(),
    ) else {
        return;
    };

    // Suelo.
    commands.spawn((
        Name::new("dim_10_ground"),
        Platform {
            half_extents: Vec3::new(10.0, 0.5, 10.0),
        },
        Mesh3d(platform_mesh.clone()),
        MeshMaterial3d(platform_material.clone()),
        Transform::from_xyz(0.0, -0.5, 0.0).with_scale(Vec3::new(6.7, 2.5, 6.7)),
        DespawnOnExit(InGameState::Dimension),
    ));

    // Plataformas fijas de subida.
    for (index, position) in [Vec3::new(4.0, 1.5, 0.0), Vec3::new(-4.0, 3.0, 2.0)]
        .iter()
        .enumerate()
    {
        commands.spawn((
            Name::new(format!("dim_10_platform_{index}")),
            Platform {
                half_extents: Vec3::new(1.5, 0.2, 1.5),
            },
            Mesh3d(platform_mesh.clone()),
            MeshMaterial3d(platform_material.clone()),
            Transform::from_translation(*position).with_scale(Vec3::new(1.0, 0.5, 1.0)),
            DespawnOnExit(InGameState::Dimension),
        ));
    }

    // Plataformas temporales con orbes encima.
    if let Some(blink_material) = assets.blink_material.clone() {
        for index in 0..TOTAL_ORBS {
            let position = Vec3::new(
                (index as f32 - 1.0) * 5.0,
                2.0 + index as f32 * 1.5,
                4.0 + index as f32 * 2.0,
            );
            commands.spawn((
                Name::new(format!("dim_10_blink_{index}")),
                BlinkingPlatform {
                    phase: index as f32 * BLINK_PERIOD / TOTAL_ORBS as f32,
                    solid: true,
                    half_extents: Vec3::new(1.2, 0.2, 1.2),
                },
                Platform {
                    half_extents: Vec3::new(1.2, 0.2, 1.2),
                },
                Mesh3d(platform_mesh.clone()),
                MeshMaterial3d(blink_material.clone()),
                // Explícita: `dim10_blink` la alterna entre visible y oculta.
                Visibility::Inherited,
                Transform::from_translation(position).with_scale(Vec3::new(0.8, 0.5, 0.8)),
                DespawnOnExit(InGameState::Dimension),
            ));
        }
    }

    // Visual de los orbes: modelo GLB de Sculta si se puede cargar, si no esfera.
    let orb_scene = match (asset_server.as_deref(), scene_assets.as_deref()) {
        (Some(server), Some(_)) => Some(WorldAssetRoot(
            server.load(GltfAssetLabel::Scene(0).from_asset("models/pickup_orb.glb")),
        )),
        _ => None,
    };
    for index in 0..TOTAL_ORBS {
        let position = Vec3::new(
            (index as f32 - 1.0) * 5.0,
            2.9 + index as f32 * 1.5,
            4.0 + index as f32 * 2.0,
        );
        let orb = commands
            .spawn((
                Name::new(format!("dim_10_orb_{index}")),
                TimeOrb,
                Transform::from_translation(position),
                DespawnOnExit(InGameState::Dimension),
            ))
            .id();
        if let Some(scene) = orb_scene.clone() {
            commands.spawn((
                Name::new(format!("dim_10_orb_visual_{index}")),
                ChildOf(orb),
                scene,
                Transform::default(),
                DespawnOnExit(InGameState::Dimension),
            ));
        } else if let (Some(orb_mesh), Some(orb_material)) =
            (assets.orb_mesh.clone(), assets.orb_material.clone())
        {
            commands.spawn((
                ChildOf(orb),
                Mesh3d(orb_mesh),
                MeshMaterial3d(orb_material),
                Transform::default(),
                DespawnOnExit(InGameState::Dimension),
            ));
        }
    }

    if let (Some(goal_mesh), Some(goal_material)) =
        (assets.goal_mesh.clone(), assets.goal_material.clone())
    {
        commands.spawn((
            Name::new("dim_10_goal"),
            Goal,
            Mesh3d(goal_mesh),
            MeshMaterial3d(goal_material),
            Transform::from_xyz(0.0, 7.0, 9.0),
            DespawnOnExit(InGameState::Dimension),
        ));
    }

    let (Some(player_mesh), Some(player_material)) =
        (assets.player_mesh.clone(), assets.player_material.clone())
    else {
        return;
    };
    commands.spawn((
        Name::new("dim_10_player"),
        PlatformPlayer,
        PlatformVelocity::default(),
        JumpState::default(),
        Mesh3d(player_mesh),
        MeshMaterial3d(player_material),
        Transform::from_translation(START),
        DespawnOnExit(InGameState::Dimension),
    ));
}

/// Acumula el tiempo y termina en fallo si se agota.
fn dim10_timer(
    time: Res<Time>,
    mut run: ResMut<Dim10Run>,
    mut writer: MessageWriter<DimensionCompleted>,
) {
    if run.finished {
        return;
    }
    run.elapsed += time.delta_secs();
    if run.elapsed >= TIME_LIMIT {
        run.finished = true;
        writer.write(DimensionCompleted {
            dimension: CurrentDimension::Dim10,
            success: false,
        });
    }
}

/// Recoge los orbes al pasar cerca.
fn dim10_collect_orbs(
    mut commands: Commands,
    player: Query<&Transform, With<PlatformPlayer>>,
    orbs: Query<(Entity, &Transform), With<TimeOrb>>,
    mut run: ResMut<Dim10Run>,
    mut sfx: MessageWriter<SfxRequest>,
) {
    let Ok(player) = player.single() else {
        return;
    };
    for (entity, transform) in &orbs {
        if player.translation.distance(transform.translation) <= ORB_RADIUS {
            commands.entity(entity).despawn();
            run.orbs += 1;
            sfx.write(SfxRequest::new(sfx_paths::PICKUP));
        }
    }
}

/// Las plataformas temporales alternan sólida/hueca: cuando son huecas se les
/// quita el componente `Platform` y se ocultan, así que el jugador ve que no
/// puede pisarlas.
fn dim10_blink(
    mut commands: Commands,
    time: Res<Time>,
    mut platforms: Query<(Entity, &mut BlinkingPlatform, &mut Visibility)>,
) {
    let elapsed = time.elapsed_secs();
    for (entity, mut blink, mut visibility) in &mut platforms {
        let cycle = (elapsed + blink.phase) % BLINK_PERIOD;
        let solid = cycle < BLINK_PERIOD * BLINK_SOLID_FRACTION;
        if solid == blink.solid {
            continue;
        }
        blink.solid = solid;
        *visibility = if solid {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if solid {
            commands.entity(entity).insert(Platform {
                half_extents: blink.half_extents,
            });
        } else {
            commands.entity(entity).remove::<Platform>();
        }
    }
}

/// Texto del HUD de la dimensión (tiempo y orbes).
#[derive(Component, Debug, Default)]
pub struct Dim10HudText;

/// Actualiza el HUD: sin esto el jugador no sabe cuánto tiempo le queda.
fn dim10_update_hud(run: Res<Dim10Run>, mut hud: Query<&mut Text, With<Dim10HudText>>) {
    let Ok(mut text) = hud.single_mut() else {
        return;
    };
    let goal = if run.orbs >= TOTAL_ORBS {
        "meta abierta"
    } else {
        "meta cerrada"
    };
    **text = format!(
        "Tiempo: {:.1} s · Orbes: {}/{} · {}",
        run.remaining(),
        run.orbs,
        TOTAL_ORBS,
        goal
    );
}

/// Completa la dimensión al llegar a la meta con todos los orbes.
fn dim10_reach_goal(
    player: Query<&Transform, With<PlatformPlayer>>,
    goal: Query<&Transform, With<Goal>>,
    mut run: ResMut<Dim10Run>,
    mut writer: MessageWriter<DimensionCompleted>,
) {
    if run.finished || run.orbs < TOTAL_ORBS {
        return;
    }
    let (Ok(player), Ok(goal)) = (player.single(), goal.single()) else {
        return;
    };
    if player.translation.distance(goal.translation) > GOAL_RADIUS {
        return;
    }
    // Marcar ANTES de emitir: sin esto el mensaje salía cada frame en la meta.
    run.finished = true;
    writer.write(DimensionCompleted {
        dimension: CurrentDimension::Dim10,
        success: true,
    });
}

/// Recupera al jugador si cae al vacío.
///
/// Sin esto, caerse de una plataforma dejaba al jugador cayendo para siempre.
/// El Eco Shield evita la penalización de tiempo una vez; después, como
/// cualquier caída, cuesta `FALL_PENALTY` segundos.
fn dim10_fall_reset(
    modifiers: Res<PlayerModifiers>,
    mut run: ResMut<Dim10Run>,
    mut player: Query<(&mut Transform, &mut PlatformVelocity), With<PlatformPlayer>>,
) {
    for (mut transform, mut velocity) in &mut player {
        if transform.translation.y >= FALL_LIMIT {
            continue;
        }
        transform.translation = START;
        // Sin esto el jugador reaparecía conservando la velocidad de caída.
        velocity.linear = Vec3::ZERO;
        if modifiers.shield && !run.shield_used {
            run.shield_used = true;
        } else {
            run.elapsed += FALL_PENALTY;
        }
    }
}

/// Punto de entrada para la app y para las pruebas de la dimensión aislada.
pub fn register(app: &mut App) {
    scar_core::dimension::add_dimension::<Dim10Plugin>(app);
    Dim10Plugin.build(app);
    app.add_systems(
        Update,
        dim10_fall_reset.run_if(in_state(CurrentDimension::Dim10)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use scar_core::input::PlayerActions;
    use scar_core::states::AppState;

    fn headless_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .init_resource::<Time>()
            .init_resource::<PlayerActions>()
            .init_resource::<PlayerModifiers>()
            .add_message::<DimensionCompleted>()
            .add_message::<scar_audio::SfxRequest>()
            .add_plugins(AssetPlugin::default())
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_state::<AppState>()
            .add_sub_state::<InGameState>()
            .add_sub_state::<CurrentDimension>();
        register(&mut app);
        app
    }

    fn enter_dim10(app: &mut App) {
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
            .set(CurrentDimension::Dim10);
        app.update();
    }

    #[test]
    fn entering_spawns_orbs_platforms_goal_and_player() {
        let mut app = headless_app();
        enter_dim10(&mut app);
        let orbs = app
            .world_mut()
            .query_filtered::<Entity, With<TimeOrb>>()
            .iter(app.world())
            .count();
        assert_eq!(orbs, TOTAL_ORBS);
        let blink = app
            .world_mut()
            .query_filtered::<Entity, With<BlinkingPlatform>>()
            .iter(app.world())
            .count();
        assert_eq!(blink, TOTAL_ORBS);
        let players = app
            .world_mut()
            .query_filtered::<Entity, With<PlatformPlayer>>()
            .iter(app.world())
            .count();
        assert_eq!(players, 1);
    }

    #[test]
    fn collecting_orbs_counts_them() {
        let mut app = headless_app();
        enter_dim10(&mut app);
        let orb_position = app
            .world_mut()
            .query_filtered::<&Transform, With<TimeOrb>>()
            .iter(app.world())
            .next()
            .unwrap()
            .translation;
        app.world_mut()
            .query_filtered::<&mut Transform, With<PlatformPlayer>>()
            .single_mut(app.world_mut())
            .unwrap()
            .translation = orb_position;
        app.update();
        assert_eq!(app.world().resource::<Dim10Run>().orbs, 1);
    }

    #[test]
    fn time_running_out_fails_the_dimension() {
        let mut app = headless_app();
        enter_dim10(&mut app);
        app.world_mut().resource_mut::<Dim10Run>().elapsed = TIME_LIMIT;
        app.update();
        assert!(app.world().resource::<Dim10Run>().finished);
        let messages = app.world().resource::<Messages<DimensionCompleted>>();
        assert!(!messages.is_empty());
    }

    #[test]
    fn goal_requires_all_orbs() {
        let mut app = headless_app();
        enter_dim10(&mut app);
        let goal = app
            .world_mut()
            .query_filtered::<&Transform, With<Goal>>()
            .single(app.world())
            .unwrap()
            .translation;
        app.world_mut()
            .query_filtered::<&mut Transform, With<PlatformPlayer>>()
            .single_mut(app.world_mut())
            .unwrap()
            .translation = goal;
        app.update();
        let messages = app.world().resource::<Messages<DimensionCompleted>>();
        assert!(messages.is_empty(), "sin orbes la meta no cuenta");
    }

    #[test]
    fn falling_resets_to_start_and_costs_time() {
        let mut app = headless_app();
        enter_dim10(&mut app);
        app.world_mut()
            .query_filtered::<&mut Transform, With<PlatformPlayer>>()
            .single_mut(app.world_mut())
            .unwrap()
            .translation = Vec3::new(0.0, FALL_LIMIT - 1.0, 0.0);
        app.update();
        let run = app.world().resource::<Dim10Run>();
        // El temporizador suma también el delta del frame: comparar con tolerancia.
        assert!(
            (run.elapsed - FALL_PENALTY).abs() < 0.1,
            "sin escudo la caída cuesta tiempo: {}",
            run.elapsed
        );
        let position = app
            .world_mut()
            .query_filtered::<&Transform, With<PlatformPlayer>>()
            .single(app.world())
            .unwrap()
            .translation;
        assert_eq!(position, START, "vuelve al inicio");
    }

    #[test]
    fn shield_absorbs_one_fall() {
        let mut app = headless_app();
        enter_dim10(&mut app);
        app.world_mut().resource_mut::<PlayerModifiers>().shield = true;
        for _ in 0..2 {
            app.world_mut()
                .query_filtered::<&mut Transform, With<PlatformPlayer>>()
                .single_mut(app.world_mut())
                .unwrap()
                .translation = Vec3::new(0.0, FALL_LIMIT - 1.0, 0.0);
            app.update();
        }
        let run = app.world().resource::<Dim10Run>();
        assert!(run.shield_used);
        assert!(
            (run.elapsed - FALL_PENALTY).abs() < 0.1,
            "el escudo absorbe la primera caída, no la segunda: {}",
            run.elapsed
        );
    }

    #[test]
    fn hud_shows_time_and_orb_progress() {
        let mut app = headless_app();
        enter_dim10(&mut app);
        app.update();
        let text = app
            .world_mut()
            .query_filtered::<&Text, With<Dim10HudText>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        assert!(text.contains("Orbes: 0/3"), "{text}");
        assert!(text.contains("meta cerrada"), "{text}");

        app.world_mut().resource_mut::<Dim10Run>().orbs = TOTAL_ORBS;
        app.update();
        let text = app
            .world_mut()
            .query_filtered::<&Text, With<Dim10HudText>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        assert!(text.contains("meta abierta"), "{text}");
    }

    #[test]
    fn blinking_platform_hides_when_not_solid() {
        let mut app = headless_app();
        enter_dim10(&mut app);
        // TimePlugin sobrescribe Time cada frame: se controla con la estrategia manual.
        // Ojo: Time<Virtual> recorta cada frame a `max_delta` (0,25 s por defecto),
        // así que hacen falta varios frames para llegar a la fase hueca (2,6 s).
        app.insert_resource(TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs(1),
        ));
        for _ in 0..12 {
            app.update();
        }
        let mut query = app
            .world_mut()
            .query_filtered::<&Visibility, With<BlinkingPlatform>>();
        let visibilities: Vec<String> = query
            .iter(app.world())
            .map(|visibility| format!("{visibility:?}"))
            .collect();
        let hidden = visibilities
            .iter()
            .filter(|visibility| *visibility == "Hidden")
            .count();
        let elapsed = app.world().resource::<Time>().elapsed_secs();
        assert!(
            hidden > 0,
            "alguna plataforma debe ocultarse en su fase hueca (elapsed={elapsed}, vis={visibilities:?})"
        );
    }

    #[test]
    fn leaving_releases_assets() {
        let mut app = headless_app();
        enter_dim10(&mut app);
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Hub);
        app.update();
        app.update();
        assert!(app.world().get_resource::<Dim10Assets>().is_none());
    }
}
