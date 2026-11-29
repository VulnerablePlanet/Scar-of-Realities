//! Dimension 05: sigilo y visiÃƒÆ’Ã‚Â³n (kit de sigilo).
//!
//! Contrato de dimensiÃƒÆ’Ã‚Â³n (ver `scar_core::dimension`):
//! - sistemas filtrados por `in_state(CurrentDimension::Dim05)`,
//! - assets en `OnEnter` dentro de `DimensionLifecycle::Load`,
//! - entidades con `DespawnOnExit(InGameState::Dimension)`,
//! - al completar se emite `DimensionCompleted` una sola vez.
//!
//! MecÃƒÆ’Ã‚Â¡nica: el jugador cruza una sala patrullada por guardias con conos de
//! visiÃƒÆ’Ã‚Â³n. Usa coberturas para romper la lÃƒÆ’Ã‚Ânea de visiÃƒÆ’Ã‚Â³n. Si un guardia lo
//! descubre (medidor a 1.0) se falla; si llega a la meta sin ser visto, se completa.

use bevy::prelude::*;
use scar_core::dimension::{Dimension, DimensionLifecycle};
use scar_core::messages::DimensionCompleted;
use scar_core::plugins::add_shared_plugin;
use scar_core::states::{CurrentDimension, InGameState};
use scar_kit_stealth::{Cover, Guard, StealthKitPlugin, StealthPlayer, StealthState};

/// PosiciÃƒÆ’Ã‚Â³n de inicio del jugador.
pub const START: Vec3 = Vec3::new(0.0, 0.5, -10.0);
/// Velocidad del jugador.
pub const PLAYER_SPEED: f32 = 6.0;
/// Distancia a la meta para completar.
pub const GOAL_RADIUS: f32 = 1.2;
/// PosiciÃƒÆ’Ã‚Â³n de la meta.
pub const GOAL: Vec3 = Vec3::new(0.0, 0.5, 10.0);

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
            (dim05_check_seen, dim05_reach_goal)
                .chain()
                .run_if(in_state(CurrentDimension::Dim05)),
        );
    }
}

/// Handles fuertes de la dimensiÃƒÆ’Ã‚Â³n: el contrato los suelta al salir.
#[derive(Resource, Default)]
pub struct Dim05Assets {
    pub player_mesh: Option<Handle<Mesh>>,
    pub player_material: Option<Handle<StandardMaterial>>,
    pub guard_mesh: Option<Handle<Mesh>>,
    pub guard_material: Option<Handle<StandardMaterial>>,
    pub cover_material: Option<Handle<StandardMaterial>>,
    pub goal_mesh: Option<Handle<Mesh>>,
    pub goal_material: Option<Handle<StandardMaterial>>,
}

/// Progreso de la partida actual.
#[derive(Resource, Debug, Default)]
pub struct Dim05Run {
    pub completed: bool,
    pub failed: bool,
    pub elapsed: f32,
}

/// Meta final de la dimensiÃƒÆ’Ã‚Â³n.
#[derive(Component, Debug, Default)]
pub struct Dim05Goal;

fn spawn_dim05(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut assets: ResMut<Dim05Assets>,
) {
    commands.insert_resource(Dim05Run::default());

    assets.player_mesh = Some(meshes.add(Capsule3d::new(0.35, 0.8)));
    assets.player_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.22, 0.78),
        ..default()
    }));
    assets.guard_mesh = Some(meshes.add(Cone::new(0.5, 1.4)));
    assets.guard_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.25, 0.2),
        emissive: LinearRgba::new(1.2, 0.2, 0.1, 1.0),
        ..default()
    }));
    assets.cover_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.25, 0.3, 0.4),
        ..default()
    }));
    assets.goal_mesh = Some(meshes.add(Sphere::new(1.0)));
    assets.goal_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.9, 0.5),
        emissive: LinearRgba::new(0.2, 2.0, 0.6, 1.0),
        ..default()
    }));

    commands.spawn((
        Name::new("dim_05_root"),
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_05_camera"),
        Camera3d::default(),
        Transform::from_xyz(0.0, 14.0, 16.0).looking_at(Vec3::ZERO, Vec3::Y),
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
        Mesh3d(meshes.add(Plane3d::default().mesh().size(40.0, 40.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.15, 0.17, 0.2),
            ..default()
        })),
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));

    let (Some(player_mesh), Some(player_material)) =
        (assets.player_mesh.clone(), assets.player_material.clone())
    else {
        return;
    };
    commands.spawn((
        Name::new("dim_05_player"),
        StealthPlayer,
        Mesh3d(player_mesh),
        MeshMaterial3d(player_material),
        Transform::from_translation(START),
        DespawnOnExit(InGameState::Dimension),
    ));

    // Coberturas: tres pilares que rompen la lÃƒÆ’Ã‚Ânea de visiÃƒÆ’Ã‚Â³n.
    if let Some(cover_material) = assets.cover_material.clone() {
        for (index, position) in [
            Vec3::new(-3.0, 1.5, -2.0),
            Vec3::new(3.0, 1.5, 2.0),
            Vec3::new(-2.5, 1.5, 6.0),
        ]
        .iter()
        .enumerate()
        {
            commands.spawn((
                Name::new(format!("dim_05_cover_{index}")),
                Cover {
                    half_extents: Vec3::new(1.2, 1.5, 1.2),
                },
                Mesh3d(meshes.add(Cuboid::new(2.4, 3.0, 2.4))),
                MeshMaterial3d(cover_material.clone()),
                Transform::from_translation(*position),
                DespawnOnExit(InGameState::Dimension),
            ));
        }
    }

    // Guardias mirando hacia direcciones distintas.
    if let (Some(guard_mesh), Some(guard_material)) =
        (assets.guard_mesh.clone(), assets.guard_material.clone())
    {
        for (index, (position, facing)) in [
            (Vec3::new(0.0, 0.7, 0.0), Vec3::NEG_X),
            (Vec3::new(0.0, 0.7, 5.0), Vec3::X),
        ]
        .iter()
        .enumerate()
        {
            commands.spawn((
                Name::new(format!("dim_05_guard_{index}")),
                Guard::new(*facing, 12.0, 80.0),
                Mesh3d(guard_mesh.clone()),
                MeshMaterial3d(guard_material.clone()),
                Transform::from_translation(*position),
                DespawnOnExit(InGameState::Dimension),
            ));
        }
    }

    if let (Some(goal_mesh), Some(goal_material)) =
        (assets.goal_mesh.clone(), assets.goal_material.clone())
    {
        commands.spawn((
            Name::new("dim_05_goal"),
            Dim05Goal,
            Mesh3d(goal_mesh),
            MeshMaterial3d(goal_material),
            Transform::from_translation(GOAL),
            DespawnOnExit(InGameState::Dimension),
        ));
    }
}

/// Movimiento del jugador con acciones (no con teclas).
fn dim05_move(
    actions: Res<scar_core::input::PlayerActions>,
    time: Res<Time<Fixed>>,
    mut query: Query<&mut Transform, With<StealthPlayer>>,
) {
    use scar_core::input::PlayerAction;
    let forward = actions.axis(PlayerAction::MoveForward, PlayerAction::MoveBack);
    let right = actions.axis(PlayerAction::MoveRight, PlayerAction::MoveLeft);
    for mut transform in &mut query {
        let direction = Vec3::new(right, 0.0, -forward).clamp_length_max(1.0);
        transform.translation += direction * PLAYER_SPEED * time.delta_secs();
    }
}

/// Si un guardia descubre al jugador, la dimensiÃƒÆ’Ã‚Â³n falla.
fn dim05_check_seen(
    stealth: Res<StealthState>,
    mut run: ResMut<Dim05Run>,
    mut writer: MessageWriter<DimensionCompleted>,
) {
    if run.completed || run.failed {
        return;
    }
    if stealth.detected {
        run.failed = true;
        writer.write(DimensionCompleted {
            dimension: CurrentDimension::Dim05,
            success: false,
        });
    }
}

/// Llega a la meta sin haber sido descubierto.
fn dim05_reach_goal(
    player: Query<&Transform, With<StealthPlayer>>,
    goal: Query<&Transform, With<Dim05Goal>>,
    mut run: ResMut<Dim05Run>,
    mut writer: MessageWriter<DimensionCompleted>,
) {
    if run.completed || run.failed {
        return;
    }
    let (Ok(player), Ok(goal)) = (player.single(), goal.single()) else {
        return;
    };
    if player.translation.distance(goal.translation) > GOAL_RADIUS {
        return;
    }
    run.completed = true;
    writer.write(DimensionCompleted {
        dimension: CurrentDimension::Dim05,
        success: true,
    });
}

/// Punto de entrada para la app y para las pruebas de la dimensiÃƒÆ’Ã‚Â³n aislada.
pub fn register(app: &mut App) {
    scar_core::dimension::add_dimension::<Dim05Plugin>(app);
    Dim05Plugin.build(app);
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
            .init_resource::<Time<Fixed>>()
            .init_resource::<scar_core::input::PlayerActions>()
            .add_message::<DimensionCompleted>()
            .add_plugins(AssetPlugin::default())
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_state::<AppState>()
            .add_sub_state::<InGameState>()
            .add_sub_state::<CurrentDimension>();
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
    fn entering_spawns_guards_covers_and_goal() {
        let mut app = headless_app();
        enter_dim05(&mut app);
        let guards = app
            .world_mut()
            .query_filtered::<Entity, With<Guard>>()
            .iter(app.world())
            .count();
        assert_eq!(guards, 2);
        let covers = app
            .world_mut()
            .query_filtered::<Entity, With<Cover>>()
            .iter(app.world())
            .count();
        assert_eq!(covers, 3);
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<Dim05Goal>>()
                .iter(app.world())
                .count(),
            1
        );
    }

    #[test]
    fn being_detected_fails_the_dimension() {
        let mut app = headless_app();
        enter_dim05(&mut app);
        app.world_mut().resource_mut::<StealthState>().detected = true;
        app.update();
        assert!(app.world().resource::<Dim05Run>().failed);
        let messages = app.world().resource::<Messages<DimensionCompleted>>();
        assert!(!messages.is_empty());
    }

    #[test]
    fn reaching_goal_completes() {
        let mut app = headless_app();
        enter_dim05(&mut app);
        let mut player = app
            .world_mut()
            .query_filtered::<&mut Transform, With<StealthPlayer>>()
            .single_mut(app.world_mut())
            .unwrap();
        player.translation = GOAL;
        app.update();
        assert!(app.world().resource::<Dim05Run>().completed);
    }

    #[test]
    fn leaving_releases_assets() {
        let mut app = headless_app();
        enter_dim05(&mut app);
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Hub);
        app.update();
        app.update();
        assert!(app.world().get_resource::<Dim05Assets>().is_none());
    }
}
