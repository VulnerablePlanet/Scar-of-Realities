//! Kit reutilizable de plataformas: gravedad, salto, coyote time y buffers.
//!
//! Un kit no conoce dimensiones concretas: expone componentes y sistemas que
//! cada dimensión compone. Depende solo de `scar_core`.
//!
//! Reglas de rendimiento:
//! - Movimiento en `FixedUpdate` (timestep fijo, resultados reproducibles).
//! - Queries filtradas por marcador.
//!
//! Contrato de input: lee `PlayerActions` (`MoveLeft`/`MoveRight` para el eje
//! horizontal y `Shoot` como salto), nunca `KeyCode`.

use bevy::prelude::*;
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::states::CurrentDimension;

/// Gravedad en unidades por segundo al cuadrado.
pub const GRAVITY: f32 = -30.0;
/// Velocidad horizontal máxima.
pub const MOVE_SPEED: f32 = 9.0;
/// Impulso del salto.
pub const JUMP_VELOCITY: f32 = 11.5;
/// Margen extra para considerar apoyo (evita saltos "tarde" por frames perdidos).
pub const GROUND_CHECK: f32 = 0.15;
/// Tiempo máximo tras salir de una plataforma en el que aún se puede saltar.
pub const COYOTE_TIME: f32 = 0.12;
/// Tiempo máximo que se recuerda un salto pulsado antes de tocar suelo.
pub const JUMP_BUFFER: f32 = 0.15;
/// Fricción horizontal cuando no hay input (0..1 por segundo).
pub const AIR_CONTROL: f32 = 0.6;
/// Altura máxima de cada escalón que se sube automáticamente.
pub const STEP_HEIGHT: f32 = 0.35;

/// Marcador del jugador de plataformas.
#[derive(Component, Debug, Default)]
pub struct PlatformPlayer;

/// Velocidad del cuerpo de plataformas.
#[derive(Component, Debug, Default)]
pub struct PlatformVelocity {
    pub linear: Vec3,
}

/// Estado de contacto con el suelo y temporizadores del salto.
#[derive(Component, Debug)]
pub struct JumpState {
    /// Segundos desde que dejó el suelo (para coyote time).
    pub air_time: f32,
    /// Segundos desde que se pulsó salto (para jump buffer).
    pub jump_pressed_for: Option<f32>,
    pub grounded: bool,
}

impl Default for JumpState {
    fn default() -> Self {
        Self {
            air_time: f32::MAX,
            jump_pressed_for: None,
            grounded: false,
        }
    }
}

/// Plataforma estática con su extensión en X y Z (caja centrada).
#[derive(Component, Debug)]
pub struct Platform {
    pub half_extents: Vec3,
}

/// Meta de la dimensión de plataformas.
#[derive(Component, Debug, Default)]
pub struct Goal;

/// Plugin del kit, atado al estado de una dimensión.
pub struct PlatformingKitPlugin {
    pub state: CurrentDimension,
}

impl PlatformingKitPlugin {
    pub fn for_dimension(state: CurrentDimension) -> Self {
        Self { state }
    }
}

impl Plugin for PlatformingKitPlugin {
    fn build(&self, _app: &mut App) {}
}

impl scar_core::plugins::SharedKitPlugin for PlatformingKitPlugin {
    fn register_systems(&self, app: &mut App) {
        let state = self.state;
        app.add_systems(
            FixedUpdate,
            (read_jump_input, integrate_platformer)
                .chain()
                .run_if(in_state(state)),
        );
    }
}

/// Guarda el salto pulsado durante unos frames (jump buffer).
pub fn read_jump_input(actions: Res<PlayerActions>, mut query: Query<&mut JumpState>) {
    for mut state in &mut query {
        if actions.just_pressed(PlayerAction::Shoot) {
            state.jump_pressed_for = Some(0.0);
        }
    }
}

/// Integra gravedad, movimiento horizontal y salto con colisión AABB contra plataformas.
pub fn integrate_platformer(
    time: Res<Time<Fixed>>,
    actions: Res<PlayerActions>,
    mut players: Query<
        (&mut Transform, &mut PlatformVelocity, &mut JumpState),
        With<PlatformPlayer>,
    >,
    platforms: Query<(&Transform, &Platform), Without<PlatformPlayer>>,
) {
    let dt = time.delta_secs();
    let horizontal = actions.axis(PlayerAction::MoveRight, PlayerAction::MoveLeft);

    for (mut transform, mut velocity, mut state) in &mut players {
        // Temporizadores.
        state.air_time += dt;
        if let Some(pressed) = &mut state.jump_pressed_for {
            *pressed += dt;
            if *pressed > JUMP_BUFFER {
                state.jump_pressed_for = None;
            }
        }

        // Aceleración horizontal con algo de inercia.
        let target = horizontal * MOVE_SPEED;
        let control = if state.grounded { 1.0 } else { AIR_CONTROL };
        velocity.linear.x = velocity
            .linear
            .x
            .lerp(target, (control * 12.0 * dt).min(1.0));

        // Gravedad.
        velocity.linear.y += GRAVITY * dt;

        // Salto: buffer + coyote time.
        let can_jump = state.grounded || state.air_time <= COYOTE_TIME;
        if can_jump && state.jump_pressed_for.is_some() {
            velocity.linear.y = JUMP_VELOCITY;
            state.jump_pressed_for = None;
            state.air_time = f32::MAX;
        }

        // Integración por ejes con resolución simple de colisiones (AABB).
        let mut position = transform.translation;
        let desired = position + velocity.linear * dt;

        // Eje X.
        position.x = desired.x;
        for (platform_transform, platform) in &platforms {
            if overlaps(
                position,
                platform_transform.translation,
                platform.half_extents,
            ) {
                let side = (position.x - platform_transform.translation.x).signum();
                position.x = platform_transform.translation.x
                    + side * (platform.half_extents.x + PLAYER_HALF_EXTENT);
                velocity.linear.x = 0.0;
            }
        }

        // Eje Y.
        let previous_y = position.y;
        position.y = desired.y;
        state.grounded = false;
        for (platform_transform, platform) in &platforms {
            if overlaps(
                position,
                platform_transform.translation,
                platform.half_extents,
            ) {
                let top = platform_transform.translation.y + platform.half_extents.y;
                if velocity.linear.y <= 0.0 && previous_y >= top - GROUND_CHECK {
                    position.y = top + PLAYER_HALF_EXTENT;
                    state.grounded = true;
                    state.air_time = 0.0;
                } else {
                    let bottom = platform_transform.translation.y - platform.half_extents.y;
                    position.y = bottom - PLAYER_HALF_EXTENT;
                }
                velocity.linear.y = 0.0;
            }
        }
        if !state.grounded {
            state.air_time += 0.0;
        }

        // Eje Z (el prototipo es 2D de desplazamiento lateral; se mantiene el valor).
        position.z = transform.translation.z;

        transform.translation = position;
    }
}

/// Media extensión del jugador (cápsula aproximada por AABB).
pub const PLAYER_HALF_EXTENT: f32 = 0.45;

fn overlaps(position: Vec3, center: Vec3, half_extents: Vec3) -> bool {
    (position.x - center.x).abs() < half_extents.x + PLAYER_HALF_EXTENT
        && (position.y - center.y).abs() < half_extents.y + PLAYER_HALF_EXTENT
        && (position.z - center.z).abs() < half_extents.z + PLAYER_HALF_EXTENT
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    fn app_with_player_and_ground() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .init_resource::<PlayerActions>();
        app.world_mut().spawn((
            PlatformPlayer,
            Transform::from_xyz(0.0, 1.0, 0.0),
            PlatformVelocity::default(),
            JumpState::default(),
        ));
        app.world_mut().spawn((
            Platform {
                half_extents: Vec3::new(10.0, 0.5, 10.0),
            },
            Transform::from_xyz(0.0, 0.0, 0.0),
        ));
        let player = app
            .world_mut()
            .query_filtered::<Entity, With<PlatformPlayer>>()
            .single(app.world_mut())
            .unwrap();
        (app, player)
    }

    fn step(app: &mut App, frames: usize) {
        for _ in 0..frames {
            // En headless no hay bucle principal: el reloj fijo se avanza a mano
            // para simular exactamente un paso de FixedUpdate.
            app.world_mut()
                .resource_mut::<Time<Fixed>>()
                .advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
            app.world_mut()
                .run_system_once(integrate_platformer)
                .unwrap();
        }
    }

    #[test]
    fn player_falls_and_lands_on_platform() {
        let (mut app, player) = app_with_player_and_ground();
        step(&mut app, 120);
        let transform = app.world().get::<Transform>(player).unwrap();
        // Superficie de la plataforma: y = 0.5, más la mitad del jugador.
        assert!(
            (transform.translation.y - (0.5 + PLAYER_HALF_EXTENT)).abs() < 0.05,
            "debe quedar apoyado, y = {}",
            transform.translation.y
        );
        assert!(app.world().get::<JumpState>(player).unwrap().grounded);
    }

    #[test]
    fn player_jumps_from_ground() {
        let (mut app, player) = app_with_player_and_ground();
        step(&mut app, 120);
        let ground_y = app.world().get::<Transform>(player).unwrap().translation.y;
        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(PlayerAction::Shoot, true);
        app.world_mut().run_system_once(read_jump_input).unwrap();
        step(&mut app, 10);
        let peak = app.world().get::<Transform>(player).unwrap().translation.y;
        assert!(
            peak > ground_y + 0.5,
            "debe subir al saltar: {peak} vs {ground_y}"
        );
    }

    #[test]
    fn jump_buffer_allows_jump_just_before_landing() {
        let (mut app, player) = app_with_player_and_ground();
        // Cae desde el aire y pulsa salto justo antes de aterrizar.
        step(&mut app, 2);
        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(PlayerAction::Shoot, true);
        app.world_mut().run_system_once(read_jump_input).unwrap();
        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(PlayerAction::Shoot, false);
        step(&mut app, 30);
        assert!(
            app.world()
                .get::<PlatformVelocity>(player)
                .unwrap()
                .linear
                .y
                > 0.0
                || app.world().get::<Transform>(player).unwrap().translation.y > 1.0,
            "el salto pulsado antes de aterrizar debe ejecutarse"
        );
    }
}
