//! Dimension 09: shooter de precisión (kit de combate, variante puntería).
//!
//! Contrato de dimensión (ver `scar_core::dimension`):
//! - sistemas filtrados por `in_state(CurrentDimension::Dim09)`,
//! - assets en `OnEnter` dentro de `DimensionLifecycle::Load`,
//! - entidades con `DespawnOnExit(InGameState::Dimension)`,
//! - al completar se emite `DimensionCompleted` una sola vez.
//!
//! Mecánica propia frente a la dimensión 1 (arena): aquí cada disparo cuenta.
//! La nave se mueve para encarar blancos pequeños y móviles; la victoria exige
//! `TARGET_HITS` aciertos con precisión mínima, y chocar con un blanco pierde.
//!
//! Arte: la nave usa la textura pictórica procedural del proyecto
//! (`scar_art_style`), no un color plano.

use bevy::prelude::*;
use scar_art_style::painterly_brush_texture;
use scar_core::dimension::{Dimension, DimensionLifecycle};
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::messages::DimensionCompleted;
use scar_core::noise::MultiverseNoise;
use scar_core::plugins::add_shared_plugin;
use scar_core::states::{CurrentDimension, InGameState};
use scar_kit_combat::{
    Bullet, CombatKitPlugin, FireCooldown, Health, Meteor, Player, SHIP_RADIUS, Velocity,
};

/// Aciertos necesarios para completar.
pub const TARGET_HITS: u32 = 12;
/// Precisión mínima (aciertos / disparos) para que los aciertos cuenten.
pub const MIN_ACCURACY: f32 = 0.6;
/// Meteoros simultáneos.
pub const MAX_METEORS: usize = 5;
/// Tiempo entre apariciones.
pub const SPAWN_INTERVAL: f32 = 0.75;
/// Radio del meteoro en esta dimensión (blancos pequeños = precisión).
pub const TARGET_RADIUS: f32 = 0.55;
/// Vida de cada blanco (un impacto exacto basta).
pub const TARGET_HEALTH: i32 = 1;
/// Velocidad de la nave, en unidades por segundo.
pub const SHIP_SPEED: f32 = 10.0;
/// Límites del área de juego de la nave.
pub const ARENA_X: f32 = 9.0;
pub const ARENA_Y_MIN: f32 = -2.0;
pub const ARENA_Y_MAX: f32 = 5.0;
/// Duración del destello de impacto.
pub const HIT_FLASH_SECONDS: f32 = 0.15;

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
                    dim09_move_ship,
                    dim09_spawn_targets,
                    dim09_count_shots,
                    dim09_score_shots,
                    dim09_tick_flashes,
                    dim09_ship_hit,
                    dim09_check_completion,
                    dim09_update_hud,
                )
                    .chain()
                    .run_if(in_state(CurrentDimension::Dim09)),
            );
    }
}

/// Handles fuertes de la dimensión: el contrato los suelta al salir.
#[derive(Resource, Default)]
pub struct Dim09Assets {
    pub target_mesh: Option<Handle<Mesh>>,
    pub target_material: Option<Handle<StandardMaterial>>,
    pub ship_mesh: Option<Handle<Mesh>>,
    pub ship_material: Option<Handle<StandardMaterial>>,
    pub flash_material: Option<Handle<StandardMaterial>>,
}

/// Estadísticas de precisión de la partida.
#[derive(Resource, Debug, Default)]
pub struct Dim09Run {
    /// Disparos realizados.
    pub shots: u32,
    /// Aciertos.
    pub hits: u32,
    /// Blancos destruidos que contaban (con precisión suficiente).
    pub scored_hits: u32,
    /// El jugador chocó con un blanco.
    pub crashed: bool,
    pub finished: bool,
    pub spawn_timer: f32,
}

impl Dim09Run {
    /// Precisión 0..1.
    pub fn accuracy(&self) -> f32 {
        if self.shots == 0 {
            return 0.0;
        }
        self.hits as f32 / self.shots as f32
    }
}

/// Marcador del jugador de precisión.
#[derive(Component, Debug, Default)]
pub struct PrecisionShip;

/// Destello breve en el punto de impacto.
#[derive(Component, Debug)]
pub struct HitFlash(pub Timer);

/// Texto del HUD de precisión.
#[derive(Component, Debug, Default)]
pub struct Dim09HudText;

fn spawn_dim09(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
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
    // Arte propio: pinceladas procedurales del proyecto en vez de color plano.
    assets.ship_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.75, 0.45, 0.95),
        base_color_texture: Some(images.add(painterly_brush_texture(64, 7))),
        perceptual_roughness: 0.6,
        ..default()
    }));
    assets.flash_material = Some(materials.add(StandardMaterial {
        base_color: Color::WHITE,
        emissive: LinearRgba::new(4.0, 4.0, 2.0, 1.0),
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
    // HUD de precisión (se rellena en `dim09_update_hud`).
    commands.spawn((
        Name::new("dim_09_hud"),
        Node {
            position_type: PositionType::Absolute,
            top: px(16),
            left: px(16),
            ..default()
        },
        Text::new(""),
        TextFont {
            font_size: 22.0.into(),
            ..default()
        },
        TextColor(Color::WHITE),
        Dim09HudText,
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
        // El kit dispara en +Z local y los blancos están en -Z: la nave mira
        // hacia ellos (sin esto disparaba de espaldas a la cámara).
        Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
        DespawnOnExit(InGameState::Dimension),
    ));
}

/// Mueve la nave por la arena con acciones (no con teclas).
fn dim09_move_ship(
    actions: Res<PlayerActions>,
    time: Res<Time>,
    mut ships: Query<&mut Transform, With<PrecisionShip>>,
) {
    let horizontal = actions.axis(PlayerAction::MoveRight, PlayerAction::MoveLeft);
    let vertical = actions.axis(PlayerAction::MoveForward, PlayerAction::MoveBack);
    let direction = Vec3::new(horizontal, vertical, 0.0).clamp_length_max(1.0);
    for mut transform in &mut ships {
        transform.translation += direction * SHIP_SPEED * time.delta_secs();
        transform.translation.x = transform.translation.x.clamp(-ARENA_X, ARENA_X);
        transform.translation.y = transform.translation.y.clamp(ARENA_Y_MIN, ARENA_Y_MAX);
    }
}

/// Blancos en movimiento lento; se mantienen como máximo `MAX_METEORS`.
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
    // Posición determinista por tiempo; dificultad del ruido del multiverso.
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

/// Cuenta los disparos nuevos (una vez por bala, no por frame).
fn dim09_count_shots(mut run: ResMut<Dim09Run>, new_bullets: Query<Entity, Added<Bullet>>) {
    run.shots += new_bullets.iter().count() as u32;
}

/// Colisiones bala-blanco: la bala se destruye SOLO si impacta.
///
/// Antes se despawnaba toda bala en el frame en que nacía, así que nunca
/// podía recorrer distancia ni acertar.
#[expect(
    clippy::type_complexity,
    reason = "query de colisión con filtros With/Without; un alias con lifetimes no es SystemParam"
)]
fn dim09_score_shots(
    mut commands: Commands,
    assets: Res<Dim09Assets>,
    mut run: ResMut<Dim09Run>,
    bullets: Query<(Entity, &Transform), With<Bullet>>,
    mut targets: Query<(Entity, &Transform, &mut Health), (With<Meteor>, Without<Bullet>)>,
) {
    for (bullet_entity, bullet_transform) in &bullets {
        for (target_entity, target_transform, mut health) in &mut targets {
            // Ya destruido por otra bala del mismo frame (despawn diferido).
            if health.current <= 0 {
                continue;
            }
            if bullet_transform
                .translation
                .distance(target_transform.translation)
                > TARGET_RADIUS + 0.25
            {
                continue;
            }
            run.hits += 1;
            // Destello de impacto en el punto del blanco.
            if let (Some(mesh), Some(material)) =
                (assets.target_mesh.clone(), assets.flash_material.clone())
            {
                commands.spawn((
                    HitFlash(Timer::from_seconds(HIT_FLASH_SECONDS, TimerMode::Once)),
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                    Transform::from_translation(target_transform.translation)
                        .with_scale(Vec3::splat(0.5)),
                    DespawnOnExit(InGameState::Dimension),
                ));
            }
            if health.damage(1) {
                commands.entity(target_entity).despawn();
                if run.accuracy() >= MIN_ACCURACY {
                    run.scored_hits += 1;
                }
            }
            // La bala muere con el impacto; las que fallan las limpia su Lifetime.
            commands.entity(bullet_entity).despawn();
            break;
        }
    }
}

/// Retira los destellos de impacto al agotarse su temporizador.
fn dim09_tick_flashes(
    mut commands: Commands,
    time: Res<Time>,
    mut flashes: Query<(Entity, &mut HitFlash)>,
) {
    for (entity, mut flash) in &mut flashes {
        flash.0.tick(time.delta());
        if flash.0.is_finished() {
            commands.entity(entity).despawn();
        }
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

/// HUD: disparos, aciertos y precisión (sin esto el jugador no sabe cómo va).
fn dim09_update_hud(run: Res<Dim09Run>, mut hud: Query<&mut Text, With<Dim09HudText>>) {
    let Ok(mut text) = hud.single_mut() else {
        return;
    };
    **text = format!(
        "Disparos: {} · Aciertos: {} · Precisión: {:.0}% · Blancos: {}/{}",
        run.shots,
        run.hits,
        run.accuracy() * 100.0,
        run.scored_hits,
        TARGET_HITS
    );
}

/// Punto de entrada para la app y para las pruebas de la dimensión aislada.
pub fn register(app: &mut App) {
    scar_core::dimension::add_dimension::<Dim09Plugin>(app);
    Dim09Plugin.build(app);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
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
            .init_asset::<Image>()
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
    fn ship_moves_with_actions_and_stays_in_arena() {
        let mut app = headless_app();
        enter_dim09(&mut app);
        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(PlayerAction::MoveRight, true);
        app.update();
        let x = app
            .world_mut()
            .query_filtered::<&Transform, With<PrecisionShip>>()
            .single(app.world())
            .unwrap()
            .translation
            .x;
        assert!(x > 0.0, "la nave se mueve a la derecha: {x}");

        // No puede salirse de la arena.
        app.world_mut()
            .query_filtered::<&mut Transform, With<PrecisionShip>>()
            .single_mut(app.world_mut())
            .unwrap()
            .translation = Vec3::new(ARENA_X, 0.0, 0.0);
        for _ in 0..10 {
            app.update();
        }
        let x = app
            .world_mut()
            .query_filtered::<&Transform, With<PrecisionShip>>()
            .single(app.world())
            .unwrap()
            .translation
            .x;
        assert!(x <= ARENA_X + f32::EPSILON, "acotada: {x}");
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
            "sin disparos no hay división por cero"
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
    fn hit_spawns_a_flash_that_disappears() {
        let mut app = headless_app();
        enter_dim09(&mut app);
        app.world_mut().spawn((
            Meteor,
            Health::new(1),
            Transform::from_xyz(0.0, 0.0, 5.0),
            Velocity::default(),
        ));
        app.world_mut().spawn((
            Bullet,
            Transform::from_xyz(0.0, 0.0, 5.0),
            Velocity::default(),
        ));
        app.update();
        let flashes = app
            .world_mut()
            .query_filtered::<Entity, With<HitFlash>>()
            .iter(app.world())
            .count();
        assert_eq!(flashes, 1, "un destello por impacto");
        // Tras el tiempo del destello se limpia (time manual para no depender del reloj real).
        app.world_mut()
            .query_filtered::<&mut HitFlash, ()>()
            .single_mut(app.world_mut())
            .unwrap()
            .0
            .tick(std::time::Duration::from_secs_f32(HIT_FLASH_SECONDS));
        app.update();
        let flashes = app
            .world_mut()
            .query_filtered::<Entity, With<HitFlash>>()
            .iter(app.world())
            .count();
        assert_eq!(flashes, 0);
    }

    #[test]
    fn hud_shows_accuracy() {
        let mut app = headless_app();
        enter_dim09(&mut app);
        app.world_mut().resource_mut::<Dim09Run>().shots = 4;
        app.world_mut().resource_mut::<Dim09Run>().hits = 1;
        app.update();
        let text = app
            .world_mut()
            .query_filtered::<&Text, With<Dim09HudText>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        assert!(text.contains("25%"), "{text}");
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

    /// TST-02 de la auditoría: dim_09 comprueba la emisión única de
    /// `DimensionCompleted`, simétrico al resto de dimensiones.
    #[test]
    fn reaching_target_hits_emits_completion_once() {
        let mut app = headless_app();
        enter_dim09(&mut app);
        app.world_mut().resource_mut::<Dim09Run>().scored_hits = TARGET_HITS;
        app.update();
        let first: Vec<DimensionCompleted> = app
            .world_mut()
            .resource_mut::<Messages<DimensionCompleted>>()
            .drain()
            .collect();
        assert_eq!(first.len(), 1, "emite una sola vez");
        assert!(first[0].success, "los blancos necesarios son éxito");
        // Frames posteriores no re-emiten.
        for _ in 0..5 {
            app.update();
        }
        let again: Vec<DimensionCompleted> = app
            .world_mut()
            .resource_mut::<Messages<DimensionCompleted>>()
            .drain()
            .collect();
        assert!(again.is_empty(), "no se re-emite tras terminar");
    }

    /// TST-02: el choque contra un blanco emite fracaso una sola vez.
    #[test]
    fn crash_emits_failure_completion() {
        let mut app = headless_app();
        enter_dim09(&mut app);
        app.world_mut().resource_mut::<Dim09Run>().crashed = true;
        app.update();
        let messages: Vec<DimensionCompleted> = app
            .world_mut()
            .resource_mut::<Messages<DimensionCompleted>>()
            .drain()
            .collect();
        assert_eq!(messages.len(), 1, "emite una sola vez");
        assert!(!messages[0].success, "chocar es fracaso");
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
