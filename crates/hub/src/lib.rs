//! Hub espacial: vuelo libre, planetas y entrada a dimensiones.
//!
//! El Hub es el Ãºnico crate (ademÃ¡s de `app`) que conoce todas las dimensiones:
//! las dimensiones nunca dependen del Hub.
//!
//! Flujo del bucle central (Fase 1):
//! Hub (vuelo libre) -> acercarse a un planeta -> Interact -> dimensiÃ³n ->
//! `DimensionCompleted` -> vuelta al Hub con el Eco aplicado.

use bevy::prelude::*;
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::messages::{DimensionCompleted, EchoId, PlayerModifiers};
use scar_core::states::{CurrentDimension, InGameState};
use scar_kit_combat::{Player, Velocity};

/// Radio de la nave en el Hub.
pub const HUB_SHIP_RADIUS: f32 = 1.0;
/// Distancia a la que se puede entrar a un planeta.
pub const DOCK_DISTANCE: f32 = 6.0;
/// LÃ­mite del espacio del Hub.
pub const HUB_LIMIT: f32 = 60.0;
/// Velocidad de la nave en el Hub.
pub const HUB_SPEED: f32 = 18.0;

/// Planeta del Hub que abre una dimensiÃ³n.
#[derive(Component, Debug, Clone, Copy)]
pub struct Planet {
    pub dimension: CurrentDimension,
    pub radius: f32,
}

/// Entrada de cada dimensiÃ³n: planeta + Eco que otorga.
pub const PLANETS: [(CurrentDimension, EchoId, f32); 10] = [
    (CurrentDimension::Dim01, EchoId::Dash, 2.5),
    (CurrentDimension::Dim02, EchoId::Magnet, 2.5),
    (CurrentDimension::Dim03, EchoId::Glide, 2.5),
    (CurrentDimension::Dim04, EchoId::SlowTime, 3.0),
    (CurrentDimension::Dim05, EchoId::Shield, 3.0),
    (CurrentDimension::Dim06, EchoId::Magnet, 3.0),
    (CurrentDimension::Dim07, EchoId::Glide, 3.5),
    (CurrentDimension::Dim08, EchoId::Dash, 3.5),
    (CurrentDimension::Dim09, EchoId::SlowTime, 4.0),
    (CurrentDimension::Dim10, EchoId::Shield, 4.0),
];

/// Planeta mÃ¡s cercano dentro del rango de entrada.
#[derive(Resource, Debug, Default)]
pub struct DockTarget(pub Option<CurrentDimension>);

/// Marcador de la nave del Hub.
#[derive(Component, Debug, Default)]
pub struct HubShip;

pub struct HubPlugin;

impl Plugin for HubPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DockTarget>()
            .add_systems(OnEnter(InGameState::Hub), spawn_hub)
            .add_systems(
                Update,
                // Sale de la dimensiÃ³n al completarla: NO debe ir dentro de
                // `run_if(in_state(InGameState::Hub))` o nunca se ejecutarÃ­a.
                hub_on_dimension_completed.run_if(in_state(InGameState::Dimension)),
            )
            .add_systems(
                Update,
                (
                    hub_flight,
                    hub_clamp_position,
                    hub_update_dock_target,
                    hub_enter_dimension,
                )
                    .chain()
                    .run_if(in_state(InGameState::Hub)),
            )
            .add_systems(OnExit(InGameState::Hub), despawn_hub);
    }
}

fn spawn_hub(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // `DockTarget` se elimina al salir del Hub: se recrea en cada entrada.
    commands.init_resource::<DockTarget>();
    commands.insert_resource(HubState);
    commands.spawn((
        Name::new("hub_root"),
        Transform::default(),
        Visibility::default(),
        DespawnOnExit(InGameState::Hub),
    ));
    commands.spawn((
        Name::new("hub_camera"),
        Camera3d::default(),
        Transform::from_xyz(0.0, 14.0, 34.0).looking_at(Vec3::ZERO, Vec3::Y),
        DespawnOnExit(InGameState::Hub),
    ));
    commands.spawn((
        Name::new("hub_light"),
        DirectionalLight {
            illuminance: 10_000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.8, 0.4, 0.0)),
        DespawnOnExit(InGameState::Hub),
    ));

    // Nave del Hub.
    commands.spawn((
        Name::new("hub_ship"),
        HubShip,
        Player,
        Velocity::default(),
        Mesh3d(meshes.add(Sphere::new(HUB_SHIP_RADIUS))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.9, 0.75, 0.2),
            emissive: LinearRgba::new(1.2, 0.9, 0.2, 1.0),
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, 6.0),
        DespawnOnExit(InGameState::Hub),
    ));

    // Planetas en anillo.
    for (index, (dimension, _echo, radius)) in PLANETS.iter().enumerate() {
        let angle = index as f32 / PLANETS.len() as f32 * std::f32::consts::TAU;
        let distance = 22.0 + (index % 3) as f32 * 6.0;
        let position = Vec3::new(
            angle.cos() * distance,
            (index as f32 - 4.5) * 1.2,
            angle.sin() * distance,
        );
        let color = Color::hsl((index as f32) * 36.0, 0.85, 0.55);
        commands.spawn((
            Name::new(format!("planet_{:?}", dimension)),
            Planet {
                dimension: *dimension,
                radius: *radius,
            },
            Mesh3d(meshes.add(Sphere::new(*radius))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: color,
                emissive: color.to_linear() * 0.35,
                perceptual_roughness: 0.8,
                ..default()
            })),
            Transform::from_translation(position),
            DespawnOnExit(InGameState::Hub),
        ));
    }
}

/// Estado propio del Hub (se elimina al salir).
#[derive(Resource, Debug, Default)]
pub struct HubState;

/// Controla la nave con acciones, no con teclas.
fn hub_flight(
    actions: Res<PlayerActions>,
    // El eje vertical tiene acciones propias: reutilizar Interact/Boost hacía
    // que pulsar Enter para entrar a una dimensión también moviera la nave.
    mut query: Query<&mut Velocity, With<HubShip>>,
) {
    let forward = actions.axis(PlayerAction::MoveForward, PlayerAction::MoveBack);
    let right = actions.axis(PlayerAction::MoveRight, PlayerAction::MoveLeft);
    let up = actions.axis(PlayerAction::TurnRight, PlayerAction::TurnLeft);
    for mut velocity in &mut query {
        velocity.0 = Vec3::new(right, up, -forward).clamp_length_max(1.0) * HUB_SPEED;
    }
}

/// Integra la posiciÃ³n de la nave dentro del Hub.
fn hub_clamp_position(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &Velocity), With<HubShip>>,
) {
    for (mut transform, velocity) in &mut query {
        transform.translation = (transform.translation + velocity.0 * time.delta_secs())
            .clamp(-Vec3::splat(HUB_LIMIT), Vec3::splat(HUB_LIMIT));
        if velocity.0.length_squared() > 0.0001 {
            transform.rotation = Quat::from_rotation_arc(Vec3::NEG_Z, velocity.0.normalize());
        }
    }
}

/// Calcula el planeta mÃ¡s cercano dentro de `DOCK_DISTANCE`.
fn hub_update_dock_target(
    ship: Query<&Transform, With<HubShip>>,
    planets: Query<(&Transform, &Planet), Without<HubShip>>,
    mut target: ResMut<DockTarget>,
) {
    let Ok(ship) = ship.single() else {
        return;
    };
    let mut best: Option<(f32, CurrentDimension)> = None;
    for (transform, planet) in &planets {
        let distance = ship.translation.distance(transform.translation) - planet.radius;
        if distance <= DOCK_DISTANCE && best.is_none_or(|(current, _)| distance < current) {
            best = Some((distance, planet.dimension));
        }
    }
    target.0 = best.map(|(_, dimension)| dimension);
}

/// Entra a la dimensiÃ³n del planeta mÃ¡s cercano al pulsar Interact.
fn hub_enter_dimension(
    target: Res<DockTarget>,
    actions: Res<PlayerActions>,
    mut next: ResMut<NextState<InGameState>>,
    mut dimension: ResMut<NextState<CurrentDimension>>,
) {
    if let Some(dimension_id) = target.0
        && actions.just_pressed(PlayerAction::Interact)
    {
        dimension.set(dimension_id);
        next.set(InGameState::Dimension);
    }
}

/// Vuelve al Hub al completar una dimensiÃ³n y aplica su Eco.
fn hub_on_dimension_completed(
    mut completed: MessageReader<DimensionCompleted>,
    mut unlocked: MessageWriter<scar_core::messages::EchoUnlocked>,
    mut modifiers: ResMut<PlayerModifiers>,
    mut next: ResMut<NextState<InGameState>>,
) {
    for message in completed.read() {
        if !message.success {
            continue;
        }
        let echo = PLANETS
            .iter()
            .find(|(dimension, _, _)| *dimension == message.dimension)
            .map(|(_, echo, _)| *echo);
        if let Some(echo) = echo {
            unlocked.write(scar_core::messages::EchoUnlocked { echo });
            modifiers.apply(echo);
        }
        next.set(InGameState::Hub);
    }
}

fn despawn_hub(mut commands: Commands) {
    // DespawnOnExit(InGameState::Hub) cubre las entidades; aquÃ­ se liberan resources.
    commands.remove_resource::<HubState>();
    commands.remove_resource::<DockTarget>();
}
