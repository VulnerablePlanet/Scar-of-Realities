//! Dimensión 05: sigilo, patrullas y escalada de alerta (kit de sigilo).
//!
//! Contrato de dimensión (ver `scar_core::dimension`):
//! - sistemas filtrados por `in_state(CurrentDimension::Dim05)`,
//! - assets en `OnEnter` dentro de `DimensionLifecycle::Load`,
//! - entidades con `DespawnOnExit(InGameState::Dimension)`,
//! - al completar se emite `DimensionCompleted` una sola vez.
//!
//! Mecánica: el jugador atraviesa dos zonas cubiertas vigiladas por tres
//! guardias que patrullan rutas cerradas y proyectan conos de visión coloreados
//! según su estado (`Calm`, `Suspicious`, `Alert`). Al ser capturado en `Alert`,
//! la dimensión reinicia el intento dentro de la propia sala e incrementa el
//! contador de intentos sin expulsar al jugador al Hub.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use scar_core::dimension::{Dimension, DimensionLifecycle, DimensionRoot};
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::localization::Language;
use scar_core::messages::{DimensionCompleted, PlayerModifiers};
use scar_core::noise::MultiverseNoise;
use scar_core::plugins::add_shared_plugin;
use scar_core::states::{CurrentDimension, InGameState};
use scar_kit_stealth::{
    AlertState, Cover, Guard, Patrol, StealthKitPlugin, StealthPlayer, StealthState,
    facing_yaw_rotation, reset_guards_and_state, resolve_xz_aabb,
};

/// Posición de inicio del jugador (sur del nivel).
pub const START: Vec3 = Vec3::new(0.0, 0.5, 14.0);
/// Posición de la meta final (norte del nivel).
pub const GOAL: Vec3 = Vec3::new(0.0, 0.5, -14.5);
/// Velocidad base del jugador.
pub const PLAYER_SPEED: f32 = 6.4;
/// Radio horizontal XZ del jugador para colisión contra coberturas.
pub const PLAYER_RADIUS: f32 = 0.4;
/// Distancia a la meta para completar.
pub const GOAL_RADIUS: f32 = 1.3;
/// Límites horizontales de la sala de sigilo `(half_x, half_z)`.
pub const ARENA_HALF_EXTENTS: Vec2 = Vec2::new(13.0, 16.5);
/// Ángulo total del cono de visión de los guardias en la dimensión 5 (grados).
pub const GUARD_FOV_DEGREES: f32 = 74.0;
/// Alcance de visión de los guardias en la dimensión 5.
pub const GUARD_SIGHT_RANGE: f32 = 10.5;
/// Altura sobre el suelo a la que se proyecta el cono visual.
pub const VISION_CONE_Y: f32 = 0.06;
/// Subdivisiones del arco del cono de visión.
pub const VISION_CONE_SEGMENTS: u32 = 24;

pub struct Dim05Plugin;

impl Dimension for Dim05Plugin {
    const ID: CurrentDimension = CurrentDimension::Dim05;

    type Assets = Dim05Assets;

    fn build(&self, app: &mut App) {
        add_shared_plugin(
            app,
            StealthKitPlugin::for_dimension(CurrentDimension::Dim05),
        )
        .init_resource::<Dim05Run>()
        .add_systems(
            OnEnter(CurrentDimension::Dim05),
            spawn_dim05.in_set(DimensionLifecycle::Load),
        )
        .add_systems(
            FixedUpdate,
            dim05_move.run_if(in_state(CurrentDimension::Dim05)),
        )
        .add_systems(
            Update,
            (
                dim05_handle_detection,
                dim05_reach_goal,
                dim05_sync_vision_cones,
                dim05_update_hud,
            )
                .chain()
                .run_if(in_state(CurrentDimension::Dim05)),
        );
    }
}

/// Handles fuertes de la dimensión: el contrato los suelta al salir.
#[derive(Resource, Default)]
pub struct Dim05Assets {
    pub floor_mesh: Option<Handle<Mesh>>,
    pub floor_material: Option<Handle<StandardMaterial>>,
    pub player_mesh: Option<Handle<Mesh>>,
    pub player_material: Option<Handle<StandardMaterial>>,
    pub guard_mesh: Option<Handle<Mesh>>,
    pub guard_calm_material: Option<Handle<StandardMaterial>>,
    pub guard_suspicious_material: Option<Handle<StandardMaterial>>,
    pub guard_alert_material: Option<Handle<StandardMaterial>>,
    pub cone_mesh: Option<Handle<Mesh>>,
    pub cone_calm_material: Option<Handle<StandardMaterial>>,
    pub cone_suspicious_material: Option<Handle<StandardMaterial>>,
    pub cone_alert_material: Option<Handle<StandardMaterial>>,
    pub cover_mesh: Option<Handle<Mesh>>,
    pub cover_material: Option<Handle<StandardMaterial>>,
    pub goal_mesh: Option<Handle<Mesh>>,
    pub goal_material: Option<Handle<StandardMaterial>>,
}

/// Progreso de la partida actual en la dimensión 05.
#[derive(Resource, Debug)]
pub struct Dim05Run {
    pub completed: bool,
    pub attempts: u32,
    pub detections: u32,
    pub elapsed: f32,
    completion_emitted: bool,
}

impl Default for Dim05Run {
    fn default() -> Self {
        Self {
            completed: false,
            attempts: 1,
            detections: 0,
            elapsed: 0.0,
            completion_emitted: false,
        }
    }
}

/// Meta final de la dimensión.
#[derive(Component, Debug, Default)]
pub struct Dim05Goal;

/// Zona de cobertura dentro del nivel (`1` = Patio Sur, `2` = Santuario Norte).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoverZone(pub u8);

/// Malla de cono de visión vinculada a un guardia concreto.
#[derive(Component, Debug, Clone, Copy)]
pub struct GuardVisionCone {
    pub guard: Entity,
}

/// Texto del HUD propio de la dimensión 05 (intentos y alerta).
#[derive(Component, Debug, Default)]
pub struct Dim05HudText;

/// Genera una malla plana de sector circular unitario en XZ orientado hacia `+Z`.
pub fn vision_cone_mesh(half_fov: f32, segments: u32) -> Mesh {
    let steps = segments.max(3);
    let mut positions = Vec::with_capacity(steps as usize + 2);
    let mut normals = Vec::with_capacity(steps as usize + 2);
    let mut uvs = Vec::with_capacity(steps as usize + 2);

    positions.push([0.0, 0.0, 0.0]);
    normals.push([0.0, 1.0, 0.0]);
    uvs.push([0.5, 0.0]);

    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let angle = -half_fov + t * (2.0 * half_fov);
        positions.push([angle.sin(), 0.0, angle.cos()]);
        normals.push([0.0, 1.0, 0.0]);
        uvs.push([t, 1.0]);
    }

    let mut indices = Vec::with_capacity(steps as usize * 3);
    for step in 0..steps {
        indices.extend_from_slice(&[0, step + 1, step + 2]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn format_hud_text(language: Language, run: &Dim05Run, stealth: &StealthState) -> String {
    let alert_label = match (language, stealth.highest_alert) {
        (Language::En, AlertState::Calm) => "Calm",
        (Language::En, AlertState::Suspicious) => "Suspicious",
        (Language::En, AlertState::Alert) => "ALERT",
        (Language::Es, AlertState::Calm) => "Calma",
        (Language::Es, AlertState::Suspicious) => "Sospecha",
        (Language::Es, AlertState::Alert) => "ALERTA",
    };
    match language {
        Language::En => format!(
            "Attempt: {} | Detections: {} | Status: {}",
            run.attempts, run.detections, alert_label
        ),
        Language::Es => format!(
            "Intento: {} | Descubrimientos: {} | Alerta: {}",
            run.attempts, run.detections, alert_label
        ),
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "sistema Bevy: cada parametro es un recurso o query distinto"
)]
fn spawn_dim05(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut assets: ResMut<Dim05Assets>,
    mut run: ResMut<Dim05Run>,
    noise: Option<Res<MultiverseNoise>>,
    language: Option<Res<Language>>,
) {
    // Arte: textura pictórica del proyecto (opcional si no hay Assets<Image>).
    let painterly =
        scar_art_style::procedural::optional_painterly_texture(images.as_deref_mut(), 55);
    *run = Dim05Run::default();
    commands.insert_resource(StealthState::default());

    let floor_mesh = meshes.add(
        Plane3d::default()
            .mesh()
            .size(ARENA_HALF_EXTENTS.x * 2.0, ARENA_HALF_EXTENTS.y * 2.0),
    );
    let floor_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.13, 0.15, 0.19),
        ..default()
    });
    let player_mesh = meshes.add(Capsule3d::new(0.35, 0.8));
    let player_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.22, 0.78),
        base_color_texture: painterly.clone(),
        ..default()
    });
    let guard_mesh = meshes.add(Cone::new(0.5, 1.4));
    let guard_calm_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.25, 0.75, 0.72),
        ..default()
    });
    let guard_suspicious_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.74, 0.14),
        emissive: LinearRgba::new(0.6, 0.45, 0.05, 1.0),
        ..default()
    });
    let guard_alert_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.2, 0.22),
        emissive: LinearRgba::new(1.4, 0.2, 0.12, 1.0),
        ..default()
    });
    let cone_mesh = meshes.add(vision_cone_mesh(
        (GUARD_FOV_DEGREES * 0.5).to_radians(),
        VISION_CONE_SEGMENTS,
    ));
    let cone_calm_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.18, 0.85, 0.72, 0.28),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let cone_suspicious_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.98, 0.78, 0.16, 0.38),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let cone_alert_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.96, 0.18, 0.22, 0.48),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let cover_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let cover_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.25, 0.3, 0.4),
        ..default()
    });
    let goal_mesh = meshes.add(Sphere::new(1.0));
    let goal_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.9, 0.5),
        emissive: LinearRgba::new(0.2, 2.0, 0.6, 1.0),
        ..default()
    });

    assets.floor_mesh = Some(floor_mesh.clone());
    assets.floor_material = Some(floor_material.clone());
    assets.player_mesh = Some(player_mesh.clone());
    assets.player_material = Some(player_material.clone());
    assets.guard_mesh = Some(guard_mesh.clone());
    assets.guard_calm_material = Some(guard_calm_material.clone());
    assets.guard_suspicious_material = Some(guard_suspicious_material);
    assets.guard_alert_material = Some(guard_alert_material);
    assets.cone_mesh = Some(cone_mesh.clone());
    assets.cone_calm_material = Some(cone_calm_material.clone());
    assets.cone_suspicious_material = Some(cone_suspicious_material);
    assets.cone_alert_material = Some(cone_alert_material);
    assets.cover_mesh = Some(cover_mesh.clone());
    assets.cover_material = Some(cover_material.clone());
    assets.goal_mesh = Some(goal_mesh.clone());
    assets.goal_material = Some(goal_material.clone());

    commands.spawn((
        Name::new("dim_05_root"),
        DimensionRoot,
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_05_camera"),
        Camera3d::default(),
        Transform::from_xyz(0.0, 25.0, 22.0).looking_at(Vec3::new(0.0, 0.0, -1.0), Vec3::Y),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_05_light"),
        DirectionalLight {
            illuminance: 9_000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.8, 0.3, 0.0)),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_05_ground"),
        Mesh3d(floor_mesh),
        MeshMaterial3d(floor_material),
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_05_player"),
        StealthPlayer,
        Mesh3d(player_mesh),
        MeshMaterial3d(player_material),
        Transform::from_translation(START),
        DespawnOnExit(InGameState::Dimension),
    ));

    // Coberturas repartidas en dos zonas (Patio Sur = 1, Santuario Norte = 2).
    let covers = [
        (
            Vec3::new(0.0, 1.5, 10.5),
            Vec3::new(2.2, 1.5, 0.7),
            CoverZone(1),
        ),
        (
            Vec3::new(-5.0, 1.5, 6.0),
            Vec3::new(1.4, 1.5, 1.4),
            CoverZone(1),
        ),
        (
            Vec3::new(5.0, 1.5, 6.0),
            Vec3::new(1.4, 1.5, 1.4),
            CoverZone(1),
        ),
        (
            Vec3::new(0.0, 1.5, 0.0),
            Vec3::new(4.2, 1.5, 0.8),
            CoverZone(1),
        ),
        (
            Vec3::new(-5.5, 1.5, -4.5),
            Vec3::new(1.3, 1.5, 1.3),
            CoverZone(2),
        ),
        (
            Vec3::new(5.5, 1.5, -4.5),
            Vec3::new(1.3, 1.5, 1.3),
            CoverZone(2),
        ),
        (
            Vec3::new(0.0, 1.5, -9.5),
            Vec3::new(2.2, 1.5, 0.7),
            CoverZone(2),
        ),
    ];
    for (index, (position, half_extents, zone)) in covers.iter().enumerate() {
        commands.spawn((
            Name::new(format!("dim_05_cover_{index}")),
            Cover {
                half_extents: *half_extents,
            },
            *zone,
            Mesh3d(cover_mesh.clone()),
            MeshMaterial3d(cover_material.clone()),
            Transform::from_translation(*position).with_scale(*half_extents * 2.0),
            DespawnOnExit(InGameState::Dimension),
        ));
    }

    // Tres guardias patrullando entre ambas zonas, escalados por MultiverseNoise.
    let speed_scale = noise.as_deref().map_or(1.0, |n| n.scaled(0.9, 1.12));
    let guard_specs = [
        (
            vec![Vec3::new(-8.0, 0.7, 3.0), Vec3::new(8.0, 0.7, 3.0)],
            Vec3::X,
            3.1 * speed_scale,
        ),
        (
            vec![
                Vec3::new(-9.0, 0.7, -2.0),
                Vec3::new(-9.0, 0.7, -7.2),
                Vec3::new(-2.0, 0.7, -7.2),
                Vec3::new(-2.0, 0.7, -2.0),
            ],
            Vec3::NEG_Z,
            3.3 * speed_scale,
        ),
        (
            vec![
                Vec3::new(8.5, 0.7, -2.0),
                Vec3::new(8.5, 0.7, -11.8),
                Vec3::new(-6.5, 0.7, -11.8),
                Vec3::new(8.5, 0.7, -11.8),
            ],
            Vec3::NEG_Z,
            3.4 * speed_scale,
        ),
    ];

    for (index, (waypoints, initial_facing, speed)) in guard_specs.into_iter().enumerate() {
        let start = waypoints[0];
        let patrol = match Patrol::new(waypoints, speed) {
            Ok(patrol) => patrol,
            Err(err) => {
                eprintln!("[dim_05] ruta de patrulla inválida (guardia {index}): {err}");
                continue;
            }
        };
        let rotation = facing_yaw_rotation(initial_facing);
        let guard_entity = commands
            .spawn((
                Name::new(format!("dim_05_guard_{index}")),
                Guard::new(initial_facing, GUARD_SIGHT_RANGE, GUARD_FOV_DEGREES)
                    .with_home_position(start),
                patrol,
                Mesh3d(guard_mesh.clone()),
                MeshMaterial3d(guard_calm_material.clone()),
                Transform::from_translation(start).with_rotation(rotation),
                DespawnOnExit(InGameState::Dimension),
            ))
            .id();

        commands.spawn((
            Name::new(format!("dim_05_guard_cone_{index}")),
            GuardVisionCone {
                guard: guard_entity,
            },
            Mesh3d(cone_mesh.clone()),
            MeshMaterial3d(cone_calm_material.clone()),
            Transform::from_xyz(start.x, VISION_CONE_Y, start.z)
                .with_rotation(rotation)
                .with_scale(Vec3::new(GUARD_SIGHT_RANGE, 1.0, GUARD_SIGHT_RANGE)),
            DespawnOnExit(InGameState::Dimension),
        ));
    }

    commands.spawn((
        Name::new("dim_05_goal"),
        Dim05Goal,
        Mesh3d(goal_mesh),
        MeshMaterial3d(goal_material),
        Transform::from_translation(GOAL),
        DespawnOnExit(InGameState::Dimension),
    ));

    let lang = language.as_deref().copied().unwrap_or(Language::Es);
    let initial_hud = format_hud_text(lang, &run, &StealthState::default());
    commands.spawn((
        Name::new("dim_05_hud"),
        Dim05HudText,
        Node {
            position_type: PositionType::Absolute,
            top: px(16),
            right: px(20),
            padding: UiRect::axes(px(12), px(8)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.06, 0.1, 0.78)),
        Text::new(initial_hud),
        TextFont {
            font_size: 18.0.into(),
            ..default()
        },
        TextColor(Color::srgb(0.92, 0.94, 0.98)),
        DespawnOnExit(InGameState::Dimension),
    ));
}

/// Movimiento del jugador con acciones y colisión horizontal contra coberturas.
fn dim05_move(
    actions: Res<PlayerActions>,
    modifiers: Option<Res<PlayerModifiers>>,
    time: Res<Time<Fixed>>,
    mut players: Query<&mut Transform, With<StealthPlayer>>,
    covers: Query<(&Transform, &Cover), Without<StealthPlayer>>,
) {
    let forward = actions.axis(PlayerAction::MoveForward, PlayerAction::MoveBack);
    let right = actions.axis(PlayerAction::MoveRight, PlayerAction::MoveLeft);
    let dash_factor =
        if modifiers.as_deref().is_some_and(|m| m.dash) && actions.pressed(PlayerAction::Boost) {
            1.35
        } else {
            1.0
        };
    let dt = time.delta_secs();
    let max_x = ARENA_HALF_EXTENTS.x - PLAYER_RADIUS;
    let max_z = ARENA_HALF_EXTENTS.y - PLAYER_RADIUS;

    for mut transform in &mut players {
        let direction = Vec3::new(right, 0.0, -forward).clamp_length_max(1.0);
        let mut next = transform.translation + direction * PLAYER_SPEED * dash_factor * dt;
        next.x = next.x.clamp(-max_x, max_x);
        next.z = next.z.clamp(-max_z, max_z);
        for (cover_tf, cover) in &covers {
            next = resolve_xz_aabb(
                next,
                PLAYER_RADIUS,
                cover_tf.translation,
                cover.half_extents,
            );
        }
        transform.translation = next;
    }
}

/// Si el jugador es descubierto, reinicia la sala sin salir de la dimensión.
fn dim05_handle_detection(
    mut stealth: ResMut<StealthState>,
    mut run: ResMut<Dim05Run>,
    mut players: Query<&mut Transform, With<StealthPlayer>>,
    mut guards: Query<(&mut Transform, &mut Guard, Option<&mut Patrol>), Without<StealthPlayer>>,
) {
    if run.completed || !stealth.detected {
        return;
    }
    run.detections = run.detections.saturating_add(1);
    run.attempts = run.attempts.saturating_add(1);
    for mut player_tf in &mut players {
        player_tf.translation = START;
    }
    reset_guards_and_state(
        &mut stealth,
        guards.iter_mut().map(|(tf, guard, patrol)| {
            (
                tf.into_inner(),
                guard.into_inner(),
                patrol.map(Mut::into_inner),
            )
        }),
    );
}

/// Llega a la meta sin haber sido descubierto y emite `DimensionCompleted` una vez.
fn dim05_reach_goal(
    player: Query<&Transform, With<StealthPlayer>>,
    goal: Query<&Transform, With<Dim05Goal>>,
    stealth: Res<StealthState>,
    mut run: ResMut<Dim05Run>,
    mut writer: MessageWriter<DimensionCompleted>,
) {
    if run.completed || stealth.detected {
        return;
    }
    let (Ok(player), Ok(goal)) = (player.single(), goal.single()) else {
        return;
    };
    if player.translation.distance(goal.translation) > GOAL_RADIUS {
        return;
    }
    run.completed = true;
    if !run.completion_emitted {
        run.completion_emitted = true;
        writer.write(DimensionCompleted {
            dimension: CurrentDimension::Dim05,
            success: true,
        });
    }
}

/// Sincroniza posición, rotación, escala y material del cono de visión con su guardia.
fn dim05_sync_vision_cones(
    assets: Res<Dim05Assets>,
    mut guards: Query<
        (&Transform, &Guard, &mut MeshMaterial3d<StandardMaterial>),
        Without<GuardVisionCone>,
    >,
    mut cones: Query<
        (
            &GuardVisionCone,
            &mut Transform,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        Without<Guard>,
    >,
) {
    for (cone, mut cone_tf, mut cone_mat) in &mut cones {
        let Ok((guard_tf, guard, _)) = guards.get(cone.guard) else {
            continue;
        };
        cone_tf.translation = Vec3::new(
            guard_tf.translation.x,
            VISION_CONE_Y,
            guard_tf.translation.z,
        );
        cone_tf.rotation = facing_yaw_rotation(guard.facing);
        cone_tf.scale = Vec3::new(guard.sight_range, 1.0, guard.sight_range);
        let cone_handle = match guard.alert_state {
            AlertState::Calm => assets.cone_calm_material.as_ref(),
            AlertState::Suspicious => assets.cone_suspicious_material.as_ref(),
            AlertState::Alert => assets.cone_alert_material.as_ref(),
        };
        if let Some(handle) = cone_handle {
            cone_mat.0 = handle.clone();
        }
    }

    for (_, guard, mut guard_mat) in &mut guards {
        let guard_handle = match guard.alert_state {
            AlertState::Calm => assets.guard_calm_material.as_ref(),
            AlertState::Suspicious => assets.guard_suspicious_material.as_ref(),
            AlertState::Alert => assets.guard_alert_material.as_ref(),
        };
        if let Some(handle) = guard_handle {
            guard_mat.0 = handle.clone();
        }
    }
}

/// Actualiza el texto en pantalla con el contador de intentos y estado de alerta.
fn dim05_update_hud(
    time: Res<Time>,
    mut run: ResMut<Dim05Run>,
    stealth: Res<StealthState>,
    language: Option<Res<Language>>,
    mut hud: Query<&mut Text, With<Dim05HudText>>,
) {
    if !run.completed {
        run.elapsed += time.delta_secs();
    }
    let lang = language.as_deref().copied().unwrap_or(Language::Es);
    let label = format_hud_text(lang, &run, &stealth);
    for mut text in &mut hud {
        if **text != label {
            **text = label.clone();
        }
    }
}

/// Punto de entrada para la app y para las pruebas de la dimensión aislada.
pub fn register(app: &mut App) {
    scar_core::dimension::add_dimension::<Dim05Plugin>(app);
    Dim05Plugin.build(app);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use scar_core::states::AppState;
    use std::collections::HashSet;
    use std::time::Duration;

    #[derive(Resource, Default)]
    struct RecordedCompletions(Vec<DimensionCompleted>);

    fn record_completions(
        mut reader: MessageReader<DimensionCompleted>,
        mut recorded: ResMut<RecordedCompletions>,
    ) {
        for msg in reader.read() {
            recorded.0.push(msg.clone());
        }
    }

    fn headless_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_secs_f32(1.0 / 60.0),
            ))
            .init_resource::<Time>()
            .init_resource::<PlayerActions>()
            .init_resource::<PlayerModifiers>()
            .init_resource::<MultiverseNoise>()
            .init_resource::<RecordedCompletions>()
            .add_message::<DimensionCompleted>()
            .add_plugins(AssetPlugin::default())
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_state::<AppState>()
            .add_sub_state::<InGameState>()
            .add_sub_state::<CurrentDimension>()
            .add_systems(Last, record_completions);
        register(&mut app);
        app
    }

    fn enter_dim05(app: &mut App) {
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
            .set(CurrentDimension::Dim05);
        app.update();
    }

    #[test]
    fn entering_spawns_three_patrolling_guards_two_cover_zones_cones_and_goal() {
        let mut app = headless_app();
        enter_dim05(&mut app);

        let guard_count = app
            .world_mut()
            .query_filtered::<(&Guard, &Patrol), With<Guard>>()
            .iter(app.world())
            .count();
        assert!(
            guard_count >= 3,
            "deben generarse al menos 3 guardias con patrulla, encontrados {guard_count}"
        );

        let cone_count = app
            .world_mut()
            .query_filtered::<Entity, With<GuardVisionCone>>()
            .iter(app.world())
            .count();
        assert_eq!(cone_count, guard_count, "cada guardia tiene su cono visual");

        let cover_zones: HashSet<u8> = app
            .world_mut()
            .query_filtered::<&CoverZone, With<Cover>>()
            .iter(app.world())
            .map(|zone| zone.0)
            .collect();
        assert!(
            cover_zones.len() >= 2,
            "debe haber al menos 2 zonas con cobertura: {cover_zones:?}"
        );

        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<StealthPlayer>>()
                .iter(app.world())
                .count(),
            1
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<Dim05Goal>>()
                .iter(app.world())
                .count(),
            1
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<Dim05HudText>>()
                .iter(app.world())
                .count(),
            1
        );
        assert_eq!(app.world().resource::<Dim05Run>().attempts, 1);
        assert!(!app.world().resource::<StealthState>().detected);
        for guard in app.world_mut().query::<&Guard>().iter(app.world()) {
            assert!(
                !guard.sees_player,
                "el jugador en START no debe estar a la vista inicial"
            );
        }
    }

    #[test]
    fn vision_cone_material_changes_with_alert_state() {
        let mut app = headless_app();
        enter_dim05(&mut app);

        let (calm_mat, susp_mat, alert_mat) = {
            let assets = app.world().resource::<Dim05Assets>();
            (
                assets.cone_calm_material.clone().expect("material calm"),
                assets
                    .cone_suspicious_material
                    .clone()
                    .expect("material suspicious"),
                assets.cone_alert_material.clone().expect("material alert"),
            )
        };
        assert_ne!(calm_mat, susp_mat);
        assert_ne!(susp_mat, alert_mat);
        assert_ne!(calm_mat, alert_mat);

        let (cone_entity, guard_entity) = app
            .world_mut()
            .query::<(Entity, &GuardVisionCone)>()
            .iter(app.world())
            .map(|(entity, cone)| (entity, cone.guard))
            .next()
            .expect("debe existir al menos un cono");

        assert_eq!(
            app.world()
                .get::<MeshMaterial3d<StandardMaterial>>(cone_entity)
                .unwrap()
                .0,
            calm_mat
        );

        {
            let mut guard = app.world_mut().get_mut::<Guard>(guard_entity).unwrap();
            guard.detection = 0.75;
            guard.alert_state = AlertState::Suspicious;
        }
        app.update();
        assert_eq!(
            app.world()
                .get::<MeshMaterial3d<StandardMaterial>>(cone_entity)
                .unwrap()
                .0,
            susp_mat
        );

        {
            let mut guard = app.world_mut().get_mut::<Guard>(guard_entity).unwrap();
            guard.detection = scar_kit_stealth::ALERT_THRESHOLD;
            guard.alert_timer = scar_kit_stealth::ALERT_COOLDOWN_SECS;
            guard.alert_state = AlertState::Alert;
        }
        app.update();
        assert_eq!(
            app.world()
                .get::<MeshMaterial3d<StandardMaterial>>(cone_entity)
                .unwrap()
                .0,
            alert_mat
        );
    }

    #[test]
    fn detection_escalates_and_resets_attempt_without_leaving_dimension() {
        let mut app = headless_app();
        enter_dim05(&mut app);

        // Coloca al jugador delante del primer guardia en su línea de patrulla.
        let (guard_pos, guard_facing) = {
            let mut query = app.world_mut().query::<(&Transform, &Guard)>();
            let (tf, guard) = query.iter(app.world()).next().unwrap();
            (tf.translation, guard.facing)
        };
        app.world_mut()
            .query_filtered::<&mut Transform, With<StealthPlayer>>()
            .single_mut(app.world_mut())
            .unwrap()
            .translation = Vec3::new(
            guard_pos.x + guard_facing.x * 3.0,
            START.y,
            guard_pos.z + guard_facing.z * 3.0,
        );

        let mut reset_occurred = false;
        for _ in 0..180 {
            app.update();
            if app.world().resource::<Dim05Run>().attempts >= 2 {
                reset_occurred = true;
                break;
            }
        }
        assert!(
            reset_occurred,
            "al ser descubierto debe reiniciarse e incrementar attempts"
        );

        let run = app.world().resource::<Dim05Run>();
        assert_eq!(run.attempts, 2);
        assert_eq!(run.detections, 1);
        assert!(!run.completed);

        let player_pos = app
            .world_mut()
            .query_filtered::<&Transform, With<StealthPlayer>>()
            .single(app.world())
            .unwrap()
            .translation;
        assert_eq!(player_pos, START);

        for (guard, patrol) in app
            .world_mut()
            .query::<(&Guard, &Patrol)>()
            .iter(app.world())
        {
            assert_eq!(guard.alert_state, AlertState::Calm);
            assert_eq!(guard.detection, 0.0);
            assert_eq!(patrol.current_waypoint, 0);
        }

        assert_eq!(
            *app.world().resource::<State<InGameState>>().get(),
            InGameState::Dimension
        );
        assert_eq!(
            *app.world().resource::<State<CurrentDimension>>().get(),
            CurrentDimension::Dim05
        );
        assert!(app.world().resource::<RecordedCompletions>().0.is_empty());

        // Inyectar detección directa también dispara el reinicio sin salir.
        app.world_mut().resource_mut::<StealthState>().detected = true;
        app.update();
        assert_eq!(app.world().resource::<Dim05Run>().attempts, 3);
        assert_eq!(app.world().resource::<Dim05Run>().detections, 2);
        assert!(!app.world().resource::<StealthState>().detected);
    }

    #[test]
    fn reaching_goal_emits_dimension_completed_once() {
        let mut app = headless_app();
        enter_dim05(&mut app);

        app.world_mut()
            .query_filtered::<&mut Transform, With<StealthPlayer>>()
            .single_mut(app.world_mut())
            .unwrap()
            .translation = GOAL;

        for _ in 0..5 {
            app.update();
        }

        assert!(app.world().resource::<Dim05Run>().completed);
        let completions = &app.world().resource::<RecordedCompletions>().0;
        assert_eq!(completions.len(), 1, "debe emitirse exactamente una vez");
        assert_eq!(completions[0].dimension, CurrentDimension::Dim05);
        assert!(completions[0].success);
    }

    #[test]
    fn leaving_releases_assets_and_despawns_entities() {
        let mut app = headless_app();
        enter_dim05(&mut app);

        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Hub);
        app.update();
        app.update();

        assert!(app.world().get_resource::<Dim05Assets>().is_none());
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<StealthPlayer>>()
                .iter(app.world())
                .count(),
            0
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<Guard>>()
                .iter(app.world())
                .count(),
            0
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<GuardVisionCone>>()
                .iter(app.world())
                .count(),
            0
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<Cover>>()
                .iter(app.world())
                .count(),
            0
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<Dim05Goal>>()
                .iter(app.world())
                .count(),
            0
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<Dim05HudText>>()
                .iter(app.world())
                .count(),
            0
        );
    }
}
