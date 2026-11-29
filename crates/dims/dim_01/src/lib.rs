//! DimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n 01: shooter en arena (kit de combate).
//!
//! Contrato de dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n (ver `scar_core::dimension`):
//! - los sistemas van filtrados por `in_state(CurrentDimension::Dim01)`,
//! - los assets se cargan en `OnEnter` dentro de `DimensionLifecycle::Load`,
//! - las entidades se marcan con `DespawnOnExit(InGameState::Dimension)`,
//! - al completar la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n se emite `DimensionCompleted` y el Hub decide.

use bevy::prelude::*;
use scar_core::dimension::{Dimension, DimensionLifecycle};
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::messages::DimensionCompleted;
use scar_core::plugins::add_shared_plugin;
use scar_core::states::{CurrentDimension, InGameState};
use scar_kit_combat::{
    Bullet, CombatKitPlugin, CombatScore, FireCooldown, Health, METEOR_RADIUS, METEOR_SPEED,
    Meteor, Player, SHIP_RADIUS, Velocity,
};

/// Meteoros que hay que destruir para completar la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n.
pub const TARGET_KILLS: u32 = 10;
/// Tiempo entre spawns de meteoros.
pub const SPAWN_INTERVAL: f32 = 0.9;
/// Tiempo mÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¡ximo de la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n (si expira, se completa igual en el prototipo).
pub const TIME_LIMIT: f32 = 120.0;

pub struct Dim01Plugin;

impl Dimension for Dim01Plugin {
    const ID: CurrentDimension = CurrentDimension::Dim01;

    type Assets = Dim01Assets;

    fn build(&self, app: &mut App) {
        add_shared_plugin(app, CombatKitPlugin::for_dimension(CurrentDimension::Dim01))
            .init_resource::<Dim01Run>()
            .add_systems(
                OnEnter(CurrentDimension::Dim01),
                spawn_dim01.in_set(DimensionLifecycle::Load),
            )
            .add_systems(
                Update,
                (
                    dim01_shoot_sfx,
                    dim01_spawn_meteors,
                    dim01_bullet_hits,
                    dim01_ship_hits,
                    dim01_check_completion,
                )
                    .chain()
                    .run_if(in_state(CurrentDimension::Dim01)),
            );
    }
}

/// Handles fuertes de la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n: el contrato los suelta al salir.
#[derive(Resource, Default)]
pub struct Dim01Assets {
    pub meteor_mesh: Option<Handle<Mesh>>,
    pub meteor_material: Option<Handle<StandardMaterial>>,
    pub bullet_mesh: Option<Handle<Mesh>>,
    pub bullet_material: Option<Handle<StandardMaterial>>,
}

/// Progreso de la partida actual.
#[derive(Resource, Debug)]
pub struct Dim01Run {
    pub elapsed: f32,
    pub spawn_timer: f32,
    pub finished: bool,
}

impl Default for Dim01Run {
    fn default() -> Self {
        Self {
            elapsed: 0.0,
            spawn_timer: 0.0,
            finished: false,
        }
    }
}

fn spawn_dim01(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut assets: ResMut<Dim01Assets>,
    mut run: ResMut<Dim01Run>,
) {
    *run = Dim01Run::default();
    commands.insert_resource(CombatScore::default());
    assets.meteor_mesh = Some(meshes.add(Sphere::new(METEOR_RADIUS)));
    assets.meteor_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.25, 0.30),
        emissive: LinearRgba::new(0.6, 0.1, 0.1, 1.0),
        ..default()
    }));
    assets.bullet_mesh = Some(meshes.add(Sphere::new(0.18)));
    assets.bullet_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.85, 0.2),
        emissive: LinearRgba::new(4.0, 3.0, 0.5, 1.0),
        ..default()
    }));

    commands.spawn((
        Name::new("dim_01_root"),
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_01_camera"),
        Camera3d::default(),
        Transform::from_xyz(0.0, 12.0, 28.0).looking_at(Vec3::ZERO, Vec3::Y),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_01_light"),
        DirectionalLight {
            illuminance: 10_000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.8, 0.4, 0.0)),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_01_player"),
        Player,
        Velocity::default(),
        FireCooldown(Timer::from_seconds(0.12, TimerMode::Repeating)),
        Mesh3d(meshes.add(Cone::new(0.45, 1.1))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.55, 0.22, 0.78),
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, 0.0),
        DespawnOnExit(InGameState::Dimension),
    ));
}

fn dim01_spawn_meteors(
    mut commands: Commands,
    time: Res<Time>,
    mut run: ResMut<Dim01Run>,
    assets: Res<Dim01Assets>,
) {
    if run.finished {
        return;
    }
    run.elapsed += time.delta_secs();
    run.spawn_timer -= time.delta_secs();
    if run.spawn_timer > 0.0 {
        return;
    }
    run.spawn_timer = SPAWN_INTERVAL;
    // PosiciÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n determinista a partir del tiempo: repetible para tests y depuraciÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n.
    let angle = run.elapsed * 1.7;
    let spawn = Vec3::new(angle.cos() * 18.0, (angle * 0.7).sin() * 6.0, -16.0);
    let (Some(mesh), Some(material)) = (assets.meteor_mesh.clone(), assets.meteor_material.clone())
    else {
        return;
    };
    commands.spawn((
        Meteor,
        Health::new(1),
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_translation(spawn),
        Velocity(Vec3::new(-spawn.x, -spawn.y, 0.0).normalize_or_zero() * METEOR_SPEED),
        DespawnOnExit(InGameState::Dimension),
    ));
}

#[expect(
    clippy::type_complexity,
    reason = "query de colisiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n con filtros With/Without; un alias con lifetimes no es SystemParam"
)]
fn dim01_bullet_hits(
    mut commands: Commands,
    mut score: ResMut<CombatScore>,
    mut sfx: MessageWriter<scar_audio::SfxRequest>,
    bullets: Query<(Entity, &Transform), With<Bullet>>,
    mut meteors: Query<(Entity, &Transform, &mut Health), (With<Meteor>, Without<Bullet>)>,
) {
    for (bullet_entity, bullet_transform) in &bullets {
        for (meteor_entity, meteor_transform, mut health) in &mut meteors {
            if bullet_transform
                .translation
                .distance(meteor_transform.translation)
                > METEOR_RADIUS + 0.3
            {
                continue;
            }
            if health.damage(1) {
                commands.entity(meteor_entity).despawn();
                score.meteors_destroyed += 1;
                sfx.write(scar_audio::SfxRequest::new(scar_audio::sfx::EXPLODE));
            } else {
                score.hits += 1;
                sfx.write(scar_audio::SfxRequest::new(scar_audio::sfx::HIT).with_gain(0.6));
            }
            commands.entity(bullet_entity).despawn();
            break;
        }
    }
}

fn dim01_ship_hits(
    mut commands: Commands,
    ships: Query<(Entity, &Transform), With<Player>>,
    meteors: Query<(Entity, &Transform), With<Meteor>>,
) {
    for (ship_entity, ship_transform) in &ships {
        for (meteor_entity, meteor_transform) in &meteors {
            if ship_transform
                .translation
                .distance(meteor_transform.translation)
                > SHIP_RADIUS + METEOR_RADIUS
            {
                continue;
            }
            commands.entity(meteor_entity).despawn();
            // Fase 1: el impacto no termina la partida, solo se registra.
            let _ = ship_entity;
        }
    }
}

fn dim01_check_completion(
    run: ResMut<Dim01Run>,
    score: Res<CombatScore>,
    mut writer: MessageWriter<DimensionCompleted>,
) {
    if run.finished {
        return;
    }
    if score.meteors_destroyed >= TARGET_KILLS || run.elapsed >= TIME_LIMIT {
        // Sin esto se emitirÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€ša un mensaje por frame hasta salir de la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n.
        run.into_inner().finished = true;
        writer.write(DimensionCompleted {
            dimension: CurrentDimension::Dim01,
            success: true,
        });
    }
}

/// Punto de entrada para la app y para las pruebas de la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n aislada.
pub fn register(app: &mut App) {
    scar_core::dimension::add_dimension::<Dim01Plugin>(app);
    Dim01Plugin.build(app);
}

/// Aviso sonoro del disparo: la dimensión conoce el audio, el kit no.
fn dim01_shoot_sfx(actions: Res<PlayerActions>, mut sfx: MessageWriter<scar_audio::SfxRequest>) {
    if actions.just_pressed(PlayerAction::Shoot) {
        sfx.write(scar_audio::SfxRequest::new(scar_audio::sfx::SHOOT).with_gain(0.5));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use scar_core::input::PlayerActions;
    use scar_core::messages::PlayerModifiers;
    use scar_core::states::AppState;
    use scar_kit_combat::Bullet;

    fn headless_app() -> App {
        let mut app = App::new();
        let mut fixed = Time::<Fixed>::default();
        fixed.set_timestep_hz(60.0);
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            // Recursos que en la app real aportan `TimePlugin` y `CorePlugin`.
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .init_resource::<Time>()
            // Assets que en la app real aporta el render; necesarios para el spawn.
            .add_plugins(AssetPlugin::default())
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<PlayerActions>()
            .init_resource::<PlayerModifiers>()
            .add_message::<DimensionCompleted>()
            .add_message::<scar_audio::SfxRequest>()
            .init_state::<AppState>()
            .add_sub_state::<InGameState>()
            .add_sub_state::<CurrentDimension>();
        register(&mut app);
        app
    }

    fn enter_dim01(app: &mut App) {
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Dimension);
        app.update();
    }

    #[test]
    fn entering_and_leaving_dimension_cleans_up() {
        let mut app = headless_app();
        enter_dim01(&mut app);
        assert!(app.world().get_resource::<Dim01Assets>().is_some());
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Hub);
        app.update();
        app.update();
        assert!(app.world().get_resource::<Dim01Assets>().is_none());
        let roots = app
            .world_mut()
            .query_filtered::<Entity, With<DespawnOnExit<InGameState>>>()
            .iter(app.world())
            .count();
        assert_eq!(
            roots, 0,
            "la raÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šz de la dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n debe despawnearse"
        );
    }

    #[test]
    fn hits_destroy_meteors_and_update_score() {
        let mut app = headless_app();
        enter_dim01(&mut app);
        let meteor = app
            .world_mut()
            .spawn((
                Meteor,
                Health::new(1),
                Transform::default(),
                Velocity::default(),
            ))
            .id();
        app.world_mut()
            .spawn((Bullet, Transform::default(), Velocity::default()));
        app.update();
        app.update();
        let score = app.world().resource::<CombatScore>();
        assert_eq!(score.meteors_destroyed, 1);
        // La dimensiÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â³n genera meteoros nuevos, asÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€š que se comprueba la entidad concreta.
        assert!(
            app.world().get_entity(meteor).is_err(),
            "el meteoro golpeado debe despawnearse"
        );
    }
}
