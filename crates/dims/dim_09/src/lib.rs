//! Dimension 09: shooter de precisiÃƒÆ’Ã‚Â³n (kit de combate, variante punterÃƒÆ’Ã‚Âa).
//!
//! Contrato de dimensiÃƒÆ’Ã‚Â³n (ver `scar_core::dimension`):
//! - sistemas filtrados por `in_state(CurrentDimension::Dim09)`,
//! - assets en `OnEnter` dentro de `DimensionLifecycle::Load`,
//! - entidades con `DespawnOnExit(InGameState::Dimension)`,
//! - al completar se emite `DimensionCompleted` una sola vez.
//!
//! MecÃƒÆ’Ã‚Â¡nica propia frente a la dimensiÃƒÆ’Ã‚Â³n 1 (arena): aquÃƒÆ’Ã‚Â cada disparo cuenta.
//! La precisiÃƒÆ’Ã‚Â³n es el criterio de victoria: se necesitan `TARGET_HITS` aciertos
//! con una precisiÃƒÆ’Ã‚Â³n mÃƒÆ’Ã‚Ânima de `MIN_ACCURACY`; los fallos penalizan el
//! multiplicador y un impacto de meteoro en la nave termina la partida.

use bevy::prelude::*;
use scar_core::dimension::{Dimension, DimensionLifecycle};
use scar_core::messages::DimensionCompleted;
use scar_core::noise::MultiverseNoise;
use scar_core::plugins::add_shared_plugin;
use scar_core::states::{CurrentDimension, InGameState};
use scar_kit_combat::{
    Bullet, CombatKitPlugin, FireCooldown, Health, Meteor, Player, SHIP_RADIUS, Velocity,
};

/// Aciertos necesarios para completar.
pub const TARGET_HITS: u32 = 12;
/// PrecisiÃƒÆ’Ã‚Â³n mÃƒÆ’Ã‚Ânima (aciertos / disparos) para que los aciertos cuenten.
pub const MIN_ACCURACY: f32 = 0.6;
/// Meteoros simultÃƒÆ’Ã‚Â¡neos.
pub const MAX_METEORS: usize = 5;
/// Tiempo entre apariciones.
pub const SPAWN_INTERVAL: f32 = 0.75;
/// Radio del meteoro en esta dimensiÃƒÆ’Ã‚Â³n (blancos pequeÃƒÆ’Ã‚Â±os = precisiÃƒÆ’Ã‚Â³n).
pub const TARGET_RADIUS: f32 = 0.55;
/// Vida de cada blanco (un impacto exacto basta).
pub const TARGET_HEALTH: i32 = 1;

pub struct Dim09Plugin;

impl Dimension for Dim09Plugin {
    const ID: CurrentDimension = CurrentDimension::Dim09;

    type Assets = Dim09Assets;

    fn build(&self, app: &mut App) {
        add_shared_plugin(app, CombatKitPlugin::for_dimension(CurrentDimension::Dim09))
            .init_resource::<Dim09Run>()
            .add_systems(
                OnEnter(CurrentDimension::Dim09),
                spawn_dim09.in_set(DimensionLifecycle::Load),
            )
            .add_systems(
                Update,
                (
                    dim09_spawn_targets,
                    dim09_score_shots,
                    dim09_ship_hit,
                    dim09_check_completion,
                )
                    .chain()
                    .run_if(in_state(CurrentDimension::Dim09)),
            );
    }
}

/// Handles fuertes de la dimensiÃƒÆ’Ã‚Â³n: el contrato los suelta al salir.
#[derive(Resource, Default)]
pub struct Dim09Assets {
    pub target_mesh: Option<Handle<Mesh>>,
    pub target_material: Option<Handle<StandardMaterial>>,
    pub ship_mesh: Option<Handle<Mesh>>,
    pub ship_material: Option<Handle<StandardMaterial>>,
}

/// EstadÃƒÆ’Ã‚Âsticas de precisiÃƒÆ’Ã‚Â³n de la partida.
#[derive(Resource, Debug, Default)]
pub struct Dim09Run {
    /// Disparos realizados.
    pub shots: u32,
    /// Aciertos.
    pub hits: u32,
    /// Bancos destruidos que contaban (con precisiÃƒÆ’Ã‚Â³n suficiente).
    pub scored_hits: u32,
    /// El jugador chocÃƒÆ’Ã‚Â³ con un blanco.
    pub crashed: bool,
    pub finished: bool,
    pub spawn_timer: f32,
}

impl Dim09Run {
    /// PrecisiÃƒÆ’Ã‚Â³n 0..1.
    pub fn accuracy(&self) -> f32 {
        if self.shots == 0 {
            return 0.0;
        }
        self.hits as f32 / self.shots as f32
    }
}

/// Marcador del jugador de precisiÃƒÆ’Ã‚Â³n.
#[derive(Component, Debug, Default)]
pub struct PrecisionShip;

fn spawn_dim09(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut assets: ResMut<Dim09Assets>,
    mut run: ResMut<Dim09Run>,
) {
    *run = Dim09Run::default();
    assets.target_mesh = Some(meshes.add(Sphere::new(TARGET_RADIUS)));
    assets.target_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.3, 0.25),
        emissive: LinearRgba::new(0.8, 0.15, 0.1, 1.0),
        ..default()
    }));
    assets.ship_mesh = Some(meshes.add(Cone::new(0.4, 1.0)));
    assets.ship_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.22, 0.78),
        ..default()
    }));

    commands.spawn((
        Name::new("dim_09_root"),
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_09_camera"),
        Camera3d::default(),
        Transform::from_xyz(0.0, 4.0, 16.0).looking_at(Vec3::ZERO, Vec3::Y),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_09_light"),
        DirectionalLight {
            illuminance: 10_000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.7, 0.3, 0.0)),
        DespawnOnExit(InGameState::Dimension),
    ));

    let (Some(ship_mesh), Some(ship_material)) =
        (assets.ship_mesh.clone(), assets.ship_material.clone())
    else {
        return;
    };
    commands.spawn((
        Name::new("dim_09_player"),
        PrecisionShip,
        Player,
        Velocity::default(),
        FireCooldown(Timer::from_seconds(0.18, TimerMode::Repeating)),
        Mesh3d(ship_mesh),
        MeshMaterial3d(ship_material),
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));
}

/// Blancos en movimiento lento; se mantienen como mÃƒÆ’Ã‚Â¡ximo `MAX_METEORS`.
fn dim09_spawn_targets(
    mut commands: Commands,
    time: Res<Time>,
    noise: Res<MultiverseNoise>,
    assets: Res<Dim09Assets>,
    mut run: ResMut<Dim09Run>,
    targets: Query<Entity, With<Meteor>>,
) {
    run.spawn_timer -= time.delta_secs();
    if run.spawn_timer > 0.0 || targets.iter().count() >= MAX_METEORS {
        return;
    }
    run.spawn_timer = SPAWN_INTERVAL;
    let (Some(mesh), Some(material)) = (assets.target_mesh.clone(), assets.target_material.clone())
    else {
        return;
    };
    // PosiciÃƒÆ’Ã‚Â³n determinista por tiempo; dificultad del ruido del multiverso.
    let phase = time.elapsed_secs() * 0.9;
    let radius_x = noise.scaled(6.0, 11.0);
    let position = Vec3::new(phase.cos() * radius_x, phase.sin() * 3.0, -8.0);
    commands.spawn((
        Meteor,
        Health::new(TARGET_HEALTH),
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_translation(position),
        Velocity(Vec3::new(phase.sin() * 2.0, -phase.cos() * 1.5, 1.5)),
        DespawnOnExit(InGameState::Dimension),
    ));
}

/// Cuenta disparos y aciertos: un disparo es una entidad `Bullet` nueva.
#[expect(
    clippy::type_complexity,
    reason = "query de colisiÃƒÆ’Ã‚Â³n con filtros With/Without; un alias con lifetimes no es SystemParam"
)]
fn dim09_score_shots(
    mut commands: Commands,
    mut run: ResMut<Dim09Run>,
    bullets: Query<(Entity, &Transform), With<Bullet>>,
    mut targets: Query<(Entity, &Transform, &mut Health), (With<Meteor>, Without<Bullet>)>,
) {
    for (bullet_entity, bullet_transform) in &bullets {
        commands.entity(bullet_entity).despawn();
        run.shots += 1;
        let mut hit = false;
        for (target_entity, target_transform, mut health) in &mut targets {
            if bullet_transform
                .translation
                .distance(target_transform.translation)
                > TARGET_RADIUS + 0.25
            {
                continue;
            }
            hit = true;
            run.hits += 1;
            if health.damage(1) {
                commands.entity(target_entity).despawn();
                if run.accuracy() >= MIN_ACCURACY {
                    run.scored_hits += 1;
                }
            }
            break;
        }
        // Un disparo sin acierto no da bancos, pero ya cuenta como disparo.
        let _ = hit;
    }
}

/// Impacto del blanco contra la nave: termina la partida como fallo.
fn dim09_ship_hit(
    mut run: ResMut<Dim09Run>,
    ships: Query<&Transform, With<PrecisionShip>>,
    targets: Query<&Transform, With<Meteor>>,
) {
    if run.crashed {
        return;
    }
    for ship in &ships {
        for target in &targets {
            if ship.translation.distance(target.translation) <= SHIP_RADIUS + TARGET_RADIUS {
                run.crashed = true;
            }
        }
    }
}

fn dim09_check_completion(
    mut run: ResMut<Dim09Run>,
    mut writer: MessageWriter<DimensionCompleted>,
) {
    if run.finished {
        return;
    }
    if run.scored_hits >= TARGET_HITS || run.crashed {
        run.finished = true;
        writer.write(DimensionCompleted {
            dimension: CurrentDimension::Dim09,
            success: !run.crashed,
        });
    }
}

/// Punto de entrada para la app y para las pruebas de la dimensiÃƒÆ’Ã‚Â³n aislada.
pub fn register(app: &mut App) {
    scar_core::dimension::add_dimension::<Dim09Plugin>(app);
    Dim09Plugin.build(app);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use scar_core::input::PlayerActions;
    use scar_core::messages::PlayerModifiers;
    use scar_core::states::AppState;

    fn headless_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .init_resource::<Time>()
            .init_resource::<PlayerActions>()
            .init_resource::<PlayerModifiers>()
            .init_resource::<MultiverseNoise>()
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

    fn enter_dim09(app: &mut App) {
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
            .set(CurrentDimension::Dim09);
        app.update();
    }

    #[test]
    fn entering_spawns_precision_ship() {
        let mut app = headless_app();
        enter_dim09(&mut app);
        let ships = app
            .world_mut()
            .query_filtered::<Entity, With<PrecisionShip>>()
            .iter(app.world())
            .count();
        assert_eq!(ships, 1);
    }

    #[test]
    fn accuracy_is_ratio_of_hits_to_shots() {
        let run = Dim09Run {
            shots: 10,
            hits: 7,
            ..default()
        };
        assert!((run.accuracy() - 0.7).abs() < 1.0e-6);
        let empty = Dim09Run::default();
        assert_eq!(
            empty.accuracy(),
            0.0,
            "sin disparos no hay divisiÃƒÆ’Ã‚Â³n por cero"
        );
    }

    #[test]
    fn hit_on_target_scores_and_despawns() {
        let mut app = headless_app();
        enter_dim09(&mut app);
        let target = app
            .world_mut()
            .spawn((
                Meteor,
                Health::new(1),
                Transform::from_xyz(0.0, 0.0, 5.0),
                Velocity::default(),
            ))
            .id();
        app.world_mut().spawn((
            Bullet,
            Transform::from_xyz(0.0, 0.0, 5.0),
            Velocity::default(),
        ));
        app.update();
        app.update();
        let run = app.world().resource::<Dim09Run>();
        assert_eq!(run.shots, 1);
        assert_eq!(run.hits, 1);
        assert!(
            app.world().get_entity(target).is_err(),
            "el blanco se destruye"
        );
    }

    #[test]
    fn crash_ends_the_dimension_as_failure() {
        let mut app = headless_app();
        enter_dim09(&mut app);
        let ship_position = app
            .world_mut()
            .query_filtered::<&Transform, With<PrecisionShip>>()
            .single(app.world())
            .unwrap()
            .translation;
        app.world_mut().spawn((
            Meteor,
            Health::new(1),
            Transform::from_translation(ship_position),
            Velocity::default(),
        ));
        app.update();
        assert!(app.world().resource::<Dim09Run>().crashed);
    }

    #[test]
    fn leaving_releases_assets() {
        let mut app = headless_app();
        enter_dim09(&mut app);
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Hub);
        app.update();
        app.update();
        assert!(app.world().get_resource::<Dim09Assets>().is_none());
    }
}
