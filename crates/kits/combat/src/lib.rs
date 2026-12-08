//! Kit reutilizable de combate: jugador, proyectiles y meteoros.
//!
//! Un kit no conoce dimensiones concretas: expone componentes y sistemas que
//! cada dimensiÃƒÂ³n compone. Depende solo de `scar_core`.
//!
//! Reglas de rendimiento (presupuesto de frame):
//! - Todas las queries van filtradas por marcador (`With<..>`), nunca sobre el mundo entero.
//! - La fÃƒÂ­sica y el movimiento de cuerpos van en `FixedUpdate`; el input y el
//!   spawn/despawn, en `Update`.

use bevy::prelude::*;
use bevy::state::state_scoped::DespawnOnExit;
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::messages::PlayerModifiers;
use scar_core::states::{CurrentDimension, InGameState};

/// Velocidad mÃƒÂ¡xima de la nave en unidades por segundo.
pub const SHIP_SPEED: f32 = 14.0;
/// Velocidad con el Eco de impulso activo.
pub const SHIP_BOOST_SPEED: f32 = 22.0;
/// Velocidad de los meteoros.
pub const METEOR_SPEED: f32 = 9.0;
/// Velocidad de los proyectiles.
pub const BULLET_SPEED: f32 = 60.0;
/// Cadencia mÃƒÂ­nima entre disparos, en segundos.
pub const FIRE_COOLDOWN: f32 = 0.12;
/// Vida del proyectil, en segundos.
pub const BULLET_LIFETIME: f32 = 1.6;
/// Radio de la nave para colisiones.
pub const SHIP_RADIUS: f32 = 0.9;
/// Radio del meteoro.
pub const METEOR_RADIUS: f32 = 1.1;
/// Radio del proyectil.
pub const BULLET_RADIUS: f32 = 0.18;

/// Marcador del jugador (nave).
#[derive(Component, Debug, Default)]
pub struct Player;

/// Marcador de enemigo tipo meteoro.
#[derive(Component, Debug, Default)]
pub struct Meteor;

/// Marcador de proyectil del jugador.
#[derive(Component, Debug, Default)]
pub struct Bullet;

/// Velocidad lineal del cuerpo (se aplica en `FixedUpdate`).
#[derive(Component, Debug, Default)]
pub struct Velocity(pub Vec3);

/// Temporizador de vida restante para entidades efÃƒÂ­meras.
#[derive(Component, Debug)]
pub struct Lifetime(pub Timer);

/// Cadencia de disparo del jugador.
#[derive(Component, Debug)]
pub struct FireCooldown(pub Timer);

/// Salud de una entidad destructible.
#[derive(Component, Debug)]
pub struct Health {
    pub current: i32,
    pub max: i32,
}

impl Health {
    pub fn new(max: i32) -> Self {
        Self { current: max, max }
    }

    /// Aplica daÃƒÂ±o; devuelve true si la entidad quedÃƒÂ³ sin salud.
    pub fn damage(&mut self, amount: i32) -> bool {
        self.current = (self.current - amount).max(0);
        self.current == 0
    }
}

/// Recursos del kit.
#[derive(Resource, Debug, Default)]
pub struct CombatScore {
    pub hits: u32,
    pub meteors_destroyed: u32,
}

/// Plugin del kit: componentes, recursos y sistemas genÃƒÂ©ricos.
///
/// Se registra con el estado de la dimensiÃƒÂ³n que lo usa: todos sus sistemas van
/// filtrados por `in_state(state)`, asÃƒÂ­ que el kit nunca corre fuera de su dimensiÃƒÂ³n.
pub struct CombatKitPlugin {
    pub state: CurrentDimension,
}

impl CombatKitPlugin {
    pub fn for_dimension(state: CurrentDimension) -> Self {
        Self { state }
    }
}

impl Plugin for CombatKitPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CombatScore>()
            .init_resource::<ArenaHalfExtent>();
    }
}

impl scar_core::plugins::SharedKitPlugin for CombatKitPlugin {
    fn register_systems(&self, app: &mut App) {
        let state = self.state;
        app.add_systems(
            FixedUpdate,
            (apply_velocity, move_player, wrap_player_in_arena)
                .chain()
                .run_if(in_state(state)),
        )
        .add_systems(
            Update,
            (
                player_shoot,
                tick_lifetimes,
                despawn_expired,
                cull_far_entities,
            )
                .run_if(in_state(state))
                // En pausa no se dispara ni se consumen vidas.
                .run_if(scar_core::time::game_not_paused),
        );
    }
}

/// Integra la velocidad de todos los cuerpos con `Velocity`.
pub fn apply_velocity(time: Res<Time<Fixed>>, mut query: Query<(&mut Transform, &Velocity)>) {
    for (mut transform, velocity) in &mut query {
        transform.translation += velocity.0 * time.delta_secs();
    }
}

/// Movimiento del jugador a partir de acciones (no de teclas).
pub fn move_player(
    actions: Res<PlayerActions>,
    modifiers: Res<PlayerModifiers>,
    mut query: Query<(&mut Transform, &mut Velocity), With<Player>>,
) {
    let forward = actions.axis(PlayerAction::MoveForward, PlayerAction::MoveBack);
    let right = actions.axis(PlayerAction::MoveRight, PlayerAction::MoveLeft);
    let speed = if modifiers.dash && actions.pressed(PlayerAction::Boost) {
        SHIP_BOOST_SPEED
    } else {
        SHIP_SPEED
    };
    for (mut transform, mut velocity) in &mut query {
        let direction = Vec3::new(right, 0.0, -forward).clamp_length_max(1.0);
        velocity.0 = direction * speed;
        // La nave mira hacia donde se mueve (solo si hay movimiento).
        if direction.length_squared() > 0.0001 {
            let target = direction.normalize();
            transform.rotation = Quat::from_rotation_arc(Vec3::Z, -target);
        }
    }
}

/// LÃƒÂ­mite de la arena en X, Y, Z.
#[derive(Resource, Debug, Clone, Copy)]
pub struct ArenaHalfExtent(pub Vec3);

impl Default for ArenaHalfExtent {
    fn default() -> Self {
        Self(Vec3::new(22.0, 12.0, 18.0))
    }
}

/// Mantiene al jugador dentro de la arena (rebota en los lÃƒÂ­mites).
pub fn wrap_player_in_arena(
    arena: Res<ArenaHalfExtent>,
    mut query: Query<(&mut Transform, &mut Velocity), With<Player>>,
) {
    for (mut transform, mut velocity) in &mut query {
        for axis in 0..3 {
            let limit = arena.0[axis];
            let value = transform.translation[axis];
            if value.abs() > limit {
                transform.translation[axis] = value.clamp(-limit, limit);
                velocity.0[axis] = -velocity.0[axis] * 0.5;
            }
        }
    }
}

/// Dispara un proyectil si el jugador lo pide y la cadencia lo permite.
pub fn player_shoot(
    mut commands: Commands,
    actions: Res<PlayerActions>,
    time: Res<Time>,
    mut query: Query<(&Transform, &mut FireCooldown), With<Player>>,
) {
    let Ok((transform, mut cooldown)) = query.single_mut() else {
        return;
    };
    cooldown.0.tick(time.delta());
    if !(actions.pressed(PlayerAction::Shoot) && cooldown.0.is_finished()) {
        return;
    }
    cooldown.0.reset();
    let forward = transform.rotation * Vec3::Z;
    // El kit crea la entidad lÃƒÂ³gica; la capa de arte le pone la malla.
    commands.spawn((
        Bullet,
        Transform::from_translation(transform.translation + forward * 1.2),
        Velocity(forward * BULLET_SPEED),
        Lifetime(Timer::from_seconds(BULLET_LIFETIME, TimerMode::Once)),
        // Sin esto las balas en vuelo sobrevivían al salir de la dimensión.
        DespawnOnExit(InGameState::Dimension),
    ));
}

/// Avanza los temporizadores de vida.
pub fn tick_lifetimes(time: Res<Time>, mut query: Query<&mut Lifetime>) {
    for mut lifetime in &mut query {
        lifetime.0.tick(time.delta());
    }
}

/// Elimina entidades con vida agotada.
pub fn despawn_expired(mut commands: Commands, query: Query<(Entity, &Lifetime)>) {
    for (entity, lifetime) in &query {
        if lifetime.0.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

/// Elimina proyectiles y meteoros que se alejan de la arena (cinturÃƒÂ³n de
/// seguridad ademÃƒÂ¡s del `Lifetime`).
#[expect(
    clippy::type_complexity,
    reason = "query filtrada por dos marcadores; un alias con lifetimes no es SystemParam"
)]
pub fn cull_far_entities(
    mut commands: Commands,
    arena: Option<Res<ArenaHalfExtent>>,
    query: Query<(Entity, &Transform), Or<(With<Bullet>, With<Meteor>)>>,
) {
    let limit = arena.map(|a| a.0.length() * 2.0).unwrap_or(120.0);
    for (entity, transform) in &query {
        if transform.translation.length() > limit {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_damage_reaches_zero() {
        let mut health = Health::new(3);
        assert!(!health.damage(2));
        assert_eq!(health.current, 1);
        assert!(health.damage(5));
        assert_eq!(health.current, 0);
    }

    #[test]
    fn player_moves_from_actions_not_keys() {
        use bevy::ecs::system::RunSystemOnce;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<PlayerActions>()
            .init_resource::<PlayerModifiers>();
        let player = app
            .world_mut()
            .spawn((Player, Transform::default(), Velocity::default()))
            .id();
        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(PlayerAction::MoveRight, true);
        app.world_mut().run_system_once(move_player).unwrap();
        let velocity = app.world().get::<Velocity>(player).unwrap();
        assert!(
            velocity.0.x > 0.0,
            "debe moverse a la derecha: {:?}",
            velocity.0
        );
    }
}
