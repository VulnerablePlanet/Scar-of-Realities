//! Kit reutilizable de sigilo: patrullas, cono de visión, cobertura y escalada de alerta.
//!
//! Un kit no conoce dimensiones concretas: expone componentes y sistemas que
//! cada dimensión compone. Depende solo de `scar_core`.
//!
//! Modelo de detección (determinista y testeable sin ECS):
//! - patrulla cíclica por puntos de ruta (`Patrol`), orientando `facing` hacia el avance,
//! - cono de visión (ángulo + alcance) en el plano XZ bloqueado por cobertura (`Cover`, AABB),
//! - escalada de alerta: `Calm` -> `Suspicious` (`> SUSPICIOUS_THRESHOLD`) -> `Alert` (`>= ALERT_THRESHOLD`),
//! - en `Alert` el guardia persigue al jugador hasta capturarlo (`CAPTURE_RADIUS`) o volver a
//!   `Calm` tras `ALERT_COOLDOWN_SECS` sin línea de visión.
//!
//! El kit no dibuja nada: los conos y medidores son datos para la capa de arte/UI.

use bevy::prelude::*;
use scar_core::states::CurrentDimension;
use std::fmt;

/// Alcance de visión por defecto de un guardia.
pub const DEFAULT_SIGHT_RANGE: f32 = 14.0;
/// Ángulo total del cono de visión por defecto (grados).
pub const DEFAULT_FOV_DEGREES: f32 = 70.0;
/// Velocidad a la que sube el medidor de detección (por segundo visible).
pub const DETECTION_RATE: f32 = 1.6;
/// Velocidad a la que baja cuando no te ve (por segundo).
pub const DETECTION_DECAY: f32 = 0.7;
/// Umbral estricto de detección (`> 0.5`) para pasar de `Calm` a `Suspicious`.
pub const SUSPICIOUS_THRESHOLD: f32 = 0.5;
/// Umbral de detección (`>= 1.0`) para pasar a `Alert` e iniciar la persecución.
pub const ALERT_THRESHOLD: f32 = 1.0;
/// Segundos sin ver al jugador antes de que un guardia en `Alert` vuelva a `Calm`.
pub const ALERT_COOLDOWN_SECS: f32 = 3.0;
/// Velocidad de patrulla por defecto (unidades/segundo).
pub const DEFAULT_PATROL_SPEED: f32 = 3.2;
/// Velocidad de persecución en estado `Alert` (unidades/segundo).
pub const DEFAULT_CHASE_SPEED: f32 = 5.2;
/// Radio horizontal XZ para dar por alcanzado un punto de ruta.
pub const WAYPOINT_EPSILON: f32 = 0.15;
/// Distancia horizontal XZ a la que un guardia en `Alert` descubre/atrapa al jugador.
pub const CAPTURE_RADIUS: f32 = 1.15;
/// Radio horizontal XZ usado para evitar que los guardias atraviesen coberturas.
pub const GUARD_COLLISION_RADIUS: f32 = 0.45;

/// Errores tipados al construir o validar configuraciones de sigilo.
#[derive(Debug, Clone, PartialEq)]
pub enum StealthError {
    /// La ruta de patrulla no contiene ningún punto de ruta.
    EmptyPatrol,
    /// La velocidad indicada no es finita o no es estrictamente positiva.
    InvalidSpeed(f32),
}

impl fmt::Display for StealthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPatrol => write!(f, "la patrulla debe tener al menos un punto de ruta"),
            Self::InvalidSpeed(speed) => {
                write!(
                    f,
                    "la velocidad de patrulla debe ser > 0 y finita (recibido {speed})"
                )
            }
        }
    }
}

impl std::error::Error for StealthError {}

/// Estado de alerta de un guardia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum AlertState {
    /// Patrulla normal sin sospecha.
    #[default]
    Calm,
    /// Sospecha activa (`detection > SUSPICIOUS_THRESHOLD`).
    Suspicious,
    /// Alerta máxima (`detection >= ALERT_THRESHOLD`): persigue al jugador.
    Alert,
}

/// Marcador del jugador sigiloso.
#[derive(Component, Debug, Default)]
pub struct StealthPlayer;

/// Guardia con cono de visión, medidor de detección y máquina de estados de alerta.
#[derive(Component, Debug, Clone)]
pub struct Guard {
    /// Dirección de mirada en el plano XZ (unitaria).
    pub facing: Vec3,
    /// Dirección inicial de mirada para restaurar en reinicios.
    pub initial_facing: Vec3,
    /// Alcance de la visión.
    pub sight_range: f32,
    /// Mitad del ángulo del cono en radianes.
    pub half_fov: f32,
    /// Medidor 0..1 de detección.
    pub detection: f32,
    /// Está mirando al jugador ahora mismo.
    pub sees_player: bool,
    /// Estado actual de la escalada de alerta.
    pub alert_state: AlertState,
    /// Temporizador restante en `Alert` mientras no ve al jugador.
    pub alert_timer: f32,
    /// Velocidad de persecución durante `Alert`.
    pub chase_speed: f32,
    /// Última posición conocida del jugador.
    pub last_known_player: Option<Vec3>,
    /// Posición inicial registrada para guardias sin componente `Patrol`.
    pub home_position: Option<Vec3>,
}

impl Guard {
    /// Crea un guardia orientado hacia `facing` en el plano XZ.
    pub fn new(facing: Vec3, sight_range: f32, fov_degrees: f32) -> Self {
        let flat_facing = Vec3::new(facing.x, 0.0, facing.z).normalize_or(Vec3::Z);
        Self {
            facing: flat_facing,
            initial_facing: flat_facing,
            sight_range,
            half_fov: (fov_degrees.to_radians() * 0.5).min(std::f32::consts::PI),
            detection: 0.0,
            sees_player: false,
            alert_state: AlertState::Calm,
            alert_timer: 0.0,
            chase_speed: DEFAULT_CHASE_SPEED,
            last_known_player: None,
            home_position: None,
        }
    }

    /// Ajusta la velocidad de persecución en estado `Alert`.
    pub fn with_chase_speed(mut self, chase_speed: f32) -> Self {
        self.chase_speed = chase_speed;
        self
    }

    /// Fija la posición inicial de reposo para reinicios.
    pub fn with_home_position(mut self, position: Vec3) -> Self {
        self.home_position = Some(position);
        self
    }

    /// Restaura el estado interno del guardia a `Calm` manteniendo su posición de reposo.
    pub fn reset(&mut self) {
        self.facing = self.initial_facing;
        self.detection = 0.0;
        self.sees_player = false;
        self.alert_state = AlertState::Calm;
        self.alert_timer = 0.0;
        self.last_known_player = None;
    }
}

impl Default for Guard {
    fn default() -> Self {
        Self::new(Vec3::Z, DEFAULT_SIGHT_RANGE, DEFAULT_FOV_DEGREES)
    }
}

/// Ruta de patrulla cíclica entre puntos de ruta.
#[derive(Component, Debug, Clone)]
pub struct Patrol {
    /// Puntos de ruta recorridos en orden cíclico.
    pub waypoints: Vec<Vec3>,
    /// Velocidad de desplazamiento en patrulla.
    pub speed: f32,
    /// Índice del punto de ruta objetivo actual.
    pub current_waypoint: usize,
    /// Posición inicial para restaurar al reiniciar la partida.
    pub start_position: Vec3,
}

impl Patrol {
    /// Crea una patrulla validando puntos de ruta no vacíos y velocidad positiva.
    pub fn new(waypoints: Vec<Vec3>, speed: f32) -> Result<Self, StealthError> {
        if waypoints.is_empty() {
            return Err(StealthError::EmptyPatrol);
        }
        if !speed.is_finite() || speed <= 0.0 {
            return Err(StealthError::InvalidSpeed(speed));
        }
        let start_position = waypoints[0];
        Ok(Self {
            waypoints,
            speed,
            current_waypoint: 0,
            start_position,
        })
    }

    /// Permite especificar una posición de inicio distinta al primer waypoint.
    pub fn with_start_position(mut self, start_position: Vec3) -> Self {
        self.start_position = start_position;
        self
    }

    /// Reinicia el índice de patrulla y devuelve la posición inicial.
    pub fn reset(&mut self) -> Vec3 {
        self.current_waypoint = 0;
        self.start_position
    }
}

/// Caja de cobertura que bloquea la línea de visión y el paso.
#[derive(Component, Debug)]
pub struct Cover {
    pub half_extents: Vec3,
}

/// Resultado de la detección en el frame.
#[derive(Resource, Debug, Default, Clone)]
pub struct StealthState {
    /// Alguien ha descubierto/capturado al jugador.
    pub detected: bool,
    /// Máximo medidor entre guardias (para la UI).
    pub max_detection: f32,
    /// Estado de alerta máximo activo entre los guardias.
    pub highest_alert: AlertState,
}

impl StealthState {
    /// Limpia los indicadores de detección para iniciar un nuevo intento.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Plugin del kit, atado al estado de una dimensión.
pub struct StealthKitPlugin {
    pub state: CurrentDimension,
}

impl StealthKitPlugin {
    pub fn for_dimension(state: CurrentDimension) -> Self {
        Self { state }
    }
}

impl Plugin for StealthKitPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StealthState>();
    }
}

impl scar_core::plugins::SharedKitPlugin for StealthKitPlugin {
    fn register_systems(&self, app: &mut App) {
        let state = self.state;
        app.add_systems(
            FixedUpdate,
            (move_guards, update_guards).chain().run_if(in_state(state)),
        );
    }
}

/// Convierte un vector de mirada en el plano XZ en rotación yaw alrededor de `+Y`.
pub fn facing_yaw_rotation(facing: Vec3) -> Quat {
    let flat = Vec3::new(facing.x, 0.0, facing.z).normalize_or(Vec3::Z);
    Quat::from_rotation_y(flat.x.atan2(flat.z))
}

/// Expulsa una posición circular en el plano XZ fuera de una caja AABB.
pub fn resolve_xz_aabb(position: Vec3, radius: f32, center: Vec3, half_extents: Vec3) -> Vec3 {
    let dx = position.x - center.x;
    let dz = position.z - center.z;
    let overlap_x = (half_extents.x + radius) - dx.abs();
    let overlap_z = (half_extents.z + radius) - dz.abs();
    if overlap_x <= 0.0 || overlap_z <= 0.0 {
        return position;
    }
    let mut resolved = position;
    if overlap_x < overlap_z {
        let sign = if dx >= 0.0 { 1.0 } else { -1.0 };
        resolved.x = center.x + sign * (half_extents.x + radius);
    } else {
        let sign = if dz >= 0.0 { 1.0 } else { -1.0 };
        resolved.z = center.z + sign * (half_extents.z + radius);
    }
    resolved
}

/// Avanza un paso de patrulla y devuelve `(nueva_posicion, direccion_opcional)`.
pub fn step_patrol(position: Vec3, patrol: &mut Patrol, dt: f32) -> (Vec3, Option<Vec3>) {
    if patrol.waypoints.is_empty() || dt <= 0.0 || !patrol.speed.is_finite() || patrol.speed <= 0.0
    {
        return (position, None);
    }
    patrol.current_waypoint %= patrol.waypoints.len();

    let dist_xz = |a: Vec3, b: Vec3| Vec2::new(b.x - a.x, b.z - a.z).length();
    if patrol.waypoints.len() >= 2
        && dist_xz(position, patrol.waypoints[patrol.current_waypoint]) <= WAYPOINT_EPSILON
    {
        patrol.current_waypoint = (patrol.current_waypoint + 1) % patrol.waypoints.len();
    }

    let target = patrol.waypoints[patrol.current_waypoint];
    let delta = Vec3::new(target.x - position.x, 0.0, target.z - position.z);
    let dist = delta.length();
    if dist <= WAYPOINT_EPSILON {
        return (Vec3::new(target.x, position.y, target.z), None);
    }

    let dir = delta / dist;
    let step = patrol.speed * dt;
    if step >= dist {
        patrol.current_waypoint = (patrol.current_waypoint + 1) % patrol.waypoints.len();
        (Vec3::new(target.x, position.y, target.z), Some(dir))
    } else {
        (position + dir * step, Some(dir))
    }
}

/// ¿El guardia ve al jugador? Cono + alcance + línea de visión.
pub fn can_see(
    guard_position: Vec3,
    facing: Vec3,
    half_fov: f32,
    sight_range: f32,
    player_position: Vec3,
    covers: &[(Vec3, Vec3)],
) -> bool {
    let to_player = player_position - guard_position;
    let distance = to_player.length();
    if distance > sight_range || distance < 0.0001 {
        return false;
    }
    // Visión en el plano XZ (los guardias del juego no miran arriba/abajo).
    let flat_to_player = Vec3::new(to_player.x, 0.0, to_player.z).normalize_or(Vec3::Z);
    let flat_facing = Vec3::new(facing.x, 0.0, facing.z).normalize_or(Vec3::Z);
    let angle = flat_facing.angle_between(flat_to_player);
    if angle > half_fov {
        return false;
    }
    // Línea de visión: ningún segmento contra una caja de cobertura.
    !covers.iter().any(|(center, half_extents)| {
        segment_hits_aabb(guard_position, player_position, *center, *half_extents)
    })
}

/// Intersección segmento-AABB (slab method) en 3D.
pub fn segment_hits_aabb(start: Vec3, end: Vec3, center: Vec3, half_extents: Vec3) -> bool {
    let direction = end - start;
    let min = center - half_extents;
    let max = center + half_extents;
    let mut t_min = 0.0f32;
    let mut t_max = 1.0f32;
    for axis in 0..3 {
        let origin = start[axis];
        let dir = direction[axis];
        if dir.abs() < 1.0e-8 {
            if origin < min[axis] || origin > max[axis] {
                return false;
            }
            continue;
        }
        let inv = 1.0 / dir;
        let mut t1 = (min[axis] - origin) * inv;
        let mut t2 = (max[axis] - origin) * inv;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
        }
        t_min = t_min.max(t1);
        t_max = t_max.min(t2);
        if t_min > t_max {
            return false;
        }
    }
    true
}

/// Mueve a los guardias según su patrulla o persecución en estado `Alert`.
#[expect(
    clippy::type_complexity,
    reason = "queries disjuntas de jugador, coberturas y guardias para evitar conflictos ECS"
)]
pub fn move_guards(
    time: Res<Time<Fixed>>,
    players: Query<&Transform, (With<StealthPlayer>, Without<Guard>)>,
    covers: Query<(&Transform, &Cover), (Without<Guard>, Without<StealthPlayer>)>,
    mut guards: Query<
        (&mut Transform, &mut Guard, Option<&mut Patrol>),
        (Without<StealthPlayer>, Without<Cover>),
    >,
) {
    let dt = time.delta_secs();
    let cover_data: Vec<(Vec3, Vec3)> = covers
        .iter()
        .map(|(transform, cover)| (transform.translation, cover.half_extents))
        .collect();
    let player_position = players.iter().next().map(|transform| transform.translation);

    for (mut transform, mut guard, patrol) in &mut guards {
        guard.home_position.get_or_insert(transform.translation);
        if guard.alert_state == AlertState::Alert {
            let target = if guard.sees_player {
                player_position
            } else {
                guard.last_known_player.or(player_position)
            };
            if let Some(target) = target {
                let delta = Vec3::new(
                    target.x - transform.translation.x,
                    0.0,
                    target.z - transform.translation.z,
                );
                let dist = delta.length();
                if dist > 1.0e-4 {
                    let dir = delta / dist;
                    guard.facing = dir;
                    let step = (guard.chase_speed * dt).min(dist);
                    transform.translation += dir * step;
                }
            }
        } else if let Some(mut patrol) = patrol {
            let (next_pos, dir) = step_patrol(transform.translation, &mut patrol, dt);
            transform.translation = next_pos;
            if let Some(dir) = dir {
                guard.facing = dir;
            }
        }

        for &(center, half_extents) in &cover_data {
            transform.translation = resolve_xz_aabb(
                transform.translation,
                GUARD_COLLISION_RADIUS,
                center,
                half_extents,
            );
        }
        transform.rotation = facing_yaw_rotation(guard.facing);
    }
}

/// Actualiza medidores de detección, estados de alerta y captura de todos los guardias.
pub fn update_guards(
    time: Res<Time<Fixed>>,
    mut stealth: ResMut<StealthState>,
    players: Query<&Transform, With<StealthPlayer>>,
    covers: Query<(&Transform, &Cover), Without<Guard>>,
    mut guards: Query<(&Transform, &mut Guard)>,
) {
    let dt = time.delta_secs();
    let cover_data: Vec<(Vec3, Vec3)> = covers
        .iter()
        .map(|(transform, cover)| (transform.translation, cover.half_extents))
        .collect();
    let player_position = players.iter().next().map(|transform| transform.translation);

    let mut detected_now = false;
    let mut max_detection: f32 = 0.0;
    let mut highest_alert = AlertState::Calm;

    for (transform, mut guard) in &mut guards {
        let sees = player_position.is_some_and(|player| {
            can_see(
                transform.translation,
                guard.facing,
                guard.half_fov,
                guard.sight_range,
                player,
                &cover_data,
            )
        });
        guard.sees_player = sees;

        match guard.alert_state {
            AlertState::Calm | AlertState::Suspicious => {
                if sees {
                    guard.detection = (guard.detection + DETECTION_RATE * dt).min(ALERT_THRESHOLD);
                    guard.last_known_player = player_position;
                } else {
                    guard.detection = (guard.detection - DETECTION_DECAY * dt).max(0.0);
                }

                if guard.detection >= ALERT_THRESHOLD {
                    guard.alert_state = AlertState::Alert;
                    guard.alert_timer = ALERT_COOLDOWN_SECS;
                    guard.last_known_player = player_position.or(guard.last_known_player);
                } else if guard.detection > SUSPICIOUS_THRESHOLD {
                    guard.alert_state = AlertState::Suspicious;
                } else {
                    guard.alert_state = AlertState::Calm;
                    if !sees {
                        guard.last_known_player = None;
                    }
                }
            }
            AlertState::Alert => {
                if sees {
                    guard.detection = ALERT_THRESHOLD;
                    guard.alert_timer = ALERT_COOLDOWN_SECS;
                    guard.last_known_player = player_position;
                } else {
                    guard.alert_timer = (guard.alert_timer - dt).max(0.0);
                    if guard.alert_timer <= 0.0 {
                        guard.alert_state = AlertState::Calm;
                        guard.detection = 0.0;
                        guard.last_known_player = None;
                    } else {
                        guard.detection = ALERT_THRESHOLD;
                    }
                }
            }
        }

        if guard.alert_state == AlertState::Alert
            && player_position.is_some_and(|player| {
                Vec2::new(
                    player.x - transform.translation.x,
                    player.z - transform.translation.z,
                )
                .length()
                    <= CAPTURE_RADIUS
            })
        {
            detected_now = true;
        }

        max_detection = max_detection.max(guard.detection);
        highest_alert = highest_alert.max(guard.alert_state);
    }

    stealth.detected |= detected_now;
    stealth.max_detection = max_detection;
    stealth.highest_alert = highest_alert;
}

/// Reinicia guardias, patrullas y recurso `StealthState` para comenzar un nuevo intento.
pub fn reset_guards_and_state<'a>(
    stealth: &mut StealthState,
    guards: impl IntoIterator<Item = (&'a mut Transform, &'a mut Guard, Option<&'a mut Patrol>)>,
) {
    stealth.reset();
    for (transform, guard, patrol) in guards {
        let start_position = match patrol {
            Some(patrol) => patrol.reset(),
            None => guard.home_position.unwrap_or(transform.translation),
        };
        transform.translation = start_position;
        guard.reset();
        transform.rotation = facing_yaw_rotation(guard.facing);
    }
}

/// Sistema ECS que reinicia todos los guardias y el estado de sigilo.
pub fn reset_stealth(
    mut stealth: ResMut<StealthState>,
    mut guards: Query<(&mut Transform, &mut Guard, Option<&mut Patrol>)>,
) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::state::app::StatesPlugin;
    use scar_core::states::{AppState, InGameState};
    use std::time::Duration;

    fn stealth_test_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_secs_f32(1.0 / 60.0),
            ))
            .init_resource::<Time>()
            .init_state::<AppState>()
            .add_sub_state::<InGameState>()
            .add_sub_state::<CurrentDimension>();
        // Mismo camino que la app: registra sistemas y recursos.
        scar_core::plugins::add_shared_plugin(
            &mut app,
            StealthKitPlugin::for_dimension(CurrentDimension::Dim05),
        );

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
        app
    }

    #[test]
    fn guard_sees_player_in_front() {
        assert!(can_see(
            Vec3::ZERO,
            Vec3::Z,
            0.6,
            10.0,
            Vec3::new(0.0, 0.0, 5.0),
            &[],
        ));
    }

    #[test]
    fn guard_does_not_see_player_behind() {
        assert!(!can_see(
            Vec3::ZERO,
            Vec3::Z,
            0.6,
            10.0,
            Vec3::new(0.0, 0.0, -5.0),
            &[],
        ));
    }

    #[test]
    fn guard_does_not_see_beyond_range() {
        assert!(!can_see(
            Vec3::ZERO,
            Vec3::Z,
            0.6,
            10.0,
            Vec3::new(0.0, 0.0, 20.0),
            &[],
        ));
    }

    #[test]
    fn cover_blocks_line_of_sight() {
        let cover = (Vec3::new(0.0, 1.0, 2.5), Vec3::new(1.0, 1.0, 0.5));
        // Detrás de la cobertura (el segmento cruza la caja).
        assert!(!can_see(
            Vec3::ZERO,
            Vec3::Z,
            0.6,
            10.0,
            Vec3::new(0.0, 1.0, 5.0),
            &[cover],
        ));
        // Lateralmente fuera de la cobertura y dentro del cono (31 grados < 34,4).
        assert!(can_see(
            Vec3::ZERO,
            Vec3::Z,
            0.6,
            10.0,
            Vec3::new(3.0, 1.0, 5.0),
            &[cover],
        ));
    }

    #[test]
    fn segment_aabb_edge_cases() {
        let center = Vec3::ZERO;
        let half = Vec3::splat(1.0);
        assert!(segment_hits_aabb(
            Vec3::new(0.0, 0.0, -5.0),
            Vec3::new(0.0, 0.0, 5.0),
            center,
            half
        ));
        assert!(!segment_hits_aabb(
            Vec3::new(0.0, 5.0, -5.0),
            Vec3::new(0.0, 5.0, 5.0),
            center,
            half
        ));
        assert!(!segment_hits_aabb(
            Vec3::new(0.0, 0.0, 2.0),
            Vec3::new(0.0, 0.0, 5.0),
            center,
            half
        ));
    }

    #[test]
    fn detection_rises_when_seen_and_decays_when_hidden() {
        let mut guard = Guard::new(Vec3::Z, 10.0, 70.0);
        // Un segundo a la vista (60 fps).
        for _ in 0..60 {
            guard.detection = (guard.detection + DETECTION_RATE / 60.0).min(1.0);
        }
        assert!(guard.detection > 0.9);
        // Un segundo escondido: decae claramente.
        for _ in 0..60 {
            guard.detection = (guard.detection - DETECTION_DECAY / 60.0).max(0.0);
        }
        assert!(guard.detection < 0.4, "debe decaer: {}", guard.detection);
    }

    #[test]
    fn patrol_validation_rejects_empty_waypoints_or_invalid_speed() {
        assert_eq!(
            Patrol::new(vec![], 3.0).unwrap_err(),
            StealthError::EmptyPatrol
        );
        assert!(matches!(
            Patrol::new(vec![Vec3::ZERO], 0.0),
            Err(StealthError::InvalidSpeed(_))
        ));
        assert!(matches!(
            Patrol::new(vec![Vec3::ZERO], f32::NAN),
            Err(StealthError::InvalidSpeed(_))
        ));
        assert!(Patrol::new(vec![Vec3::ZERO, Vec3::X * 4.0], 3.0).is_ok());
    }

    #[test]
    fn patrol_advances_updates_facing_and_loops_waypoints() {
        let mut app = stealth_test_app();
        // Verifica que los cuatro rumbos cardinales conservan el eje +Y hacia arriba.
        for dir in [Vec3::Z, Vec3::NEG_Z, Vec3::X, Vec3::NEG_X] {
            let rot = facing_yaw_rotation(dir);
            let rotated_forward = rot * Vec3::Z;
            let rotated_up = rot * Vec3::Y;
            assert!(
                rotated_forward.dot(dir) > 0.99,
                "rumbo {dir:?} vs {rotated_forward:?}"
            );
            assert!(rotated_up.dot(Vec3::Y) > 0.99, "up invertido para {dir:?}");
        }

        let waypoints = vec![
            Vec3::new(0.0, 0.7, 0.0),
            Vec3::new(4.0, 0.7, 0.0),
            Vec3::new(4.0, 0.7, -4.0),
        ];
        let patrol = Patrol::new(waypoints.clone(), 4.0).expect("patrulla válida");
        let guard_entity = app
            .world_mut()
            .spawn((
                Guard::new(Vec3::Z, 10.0, 70.0),
                patrol,
                Transform::from_translation(waypoints[0]),
            ))
            .id();

        // Avanza medio segundo hacia +X (waypoint 1).
        for _ in 0..30 {
            app.update();
        }
        let guard = app.world().get::<Guard>(guard_entity).unwrap();
        let tf = app.world().get::<Transform>(guard_entity).unwrap();
        let patrol = app.world().get::<Patrol>(guard_entity).unwrap();
        assert!(
            tf.translation.x > 1.5,
            "debe avanzar hacia +X: {:?}",
            tf.translation
        );
        assert!(
            guard.facing.dot(Vec3::X) > 0.95,
            "debe mirar a +X: {:?}",
            guard.facing
        );
        assert!(
            (tf.rotation * Vec3::Z).dot(Vec3::X) > 0.95,
            "Transform.rotation debe mirar a +X"
        );
        assert_eq!(patrol.current_waypoint, 1);

        // Avanza otro segundo para alcanzar el waypoint 1 y girar hacia -Z (waypoint 2).
        for _ in 0..60 {
            app.update();
        }
        let guard = app.world().get::<Guard>(guard_entity).unwrap();
        let tf = app.world().get::<Transform>(guard_entity).unwrap();
        let patrol = app.world().get::<Patrol>(guard_entity).unwrap();
        assert!(
            tf.translation.z < -0.5,
            "debe girar hacia -Z: {:?}",
            tf.translation
        );
        assert!(
            guard.facing.dot(Vec3::NEG_Z) > 0.95,
            "debe mirar a -Z: {:?}",
            guard.facing
        );
        assert_eq!(patrol.current_waypoint, 2);
    }

    #[test]
    fn alert_state_escalates_chases_player_and_returns_to_calm_after_cooldown() {
        let mut app = stealth_test_app();
        let guard_entity = app
            .world_mut()
            .spawn((
                Guard::new(Vec3::Z, 16.0, 80.0).with_chase_speed(6.0),
                Patrol::new(
                    vec![Vec3::new(0.0, 0.7, 0.0), Vec3::new(0.0, 0.7, 2.0)],
                    1.0,
                )
                .expect("patrulla válida"),
                Transform::from_xyz(0.0, 0.7, 0.0),
            ))
            .id();
        let player_entity = app
            .world_mut()
            .spawn((StealthPlayer, Transform::from_xyz(0.0, 0.5, 9.0)))
            .id();

        // Al principio está Calm.
        assert_eq!(
            app.world().get::<Guard>(guard_entity).unwrap().alert_state,
            AlertState::Calm
        );

        // Avanza hasta entrar en Suspicious (medidor > 0.5 y < 1.0).
        let mut saw_suspicious = false;
        for _ in 0..45 {
            app.update();
            let guard = app.world().get::<Guard>(guard_entity).unwrap();
            if guard.alert_state == AlertState::Suspicious {
                assert!(guard.detection > SUSPICIOUS_THRESHOLD);
                assert!(guard.detection < ALERT_THRESHOLD);
                saw_suspicious = true;
                break;
            }
        }
        assert!(saw_suspicious, "debe pasar por Suspicious al superar 0.5");

        // Continúa viendo al jugador hasta entrar en Alert.
        let mut saw_alert = false;
        for _ in 0..45 {
            app.update();
            let guard = app.world().get::<Guard>(guard_entity).unwrap();
            if guard.alert_state == AlertState::Alert {
                assert!(guard.detection >= ALERT_THRESHOLD);
                saw_alert = true;
                break;
            }
        }
        assert!(saw_alert, "debe escalar a Alert al llegar a 1.0");

        // En Alert persigue al jugador reduciendo la distancia XZ.
        let dist_before = {
            let g = app
                .world()
                .get::<Transform>(guard_entity)
                .unwrap()
                .translation;
            let p = app
                .world()
                .get::<Transform>(player_entity)
                .unwrap()
                .translation;
            Vec2::new(p.x - g.x, p.z - g.z).length()
        };
        for _ in 0..20 {
            app.update();
        }
        let dist_after = {
            let g = app
                .world()
                .get::<Transform>(guard_entity)
                .unwrap()
                .translation;
            let p = app
                .world()
                .get::<Transform>(player_entity)
                .unwrap()
                .translation;
            Vec2::new(p.x - g.x, p.z - g.z).length()
        };
        assert!(
            dist_after < dist_before - 1.0,
            "en Alert debe perseguir al jugador: antes={dist_before}, después={dist_after}"
        );
        assert!(!app.world().resource::<StealthState>().detected);

        // El jugador desaparece tras una cobertura y pierde la línea de visión.
        app.world_mut().spawn((
            Cover {
                half_extents: Vec3::new(4.0, 2.0, 0.5),
            },
            Transform::from_xyz(0.0, 1.0, 10.0),
        ));
        app.world_mut()
            .get_mut::<Transform>(player_entity)
            .unwrap()
            .translation = Vec3::new(0.0, 0.5, 13.0);

        // Sigue en Alert durante parte del enfriamiento y vuelve a Calm al completarse.
        for _ in 0..30 {
            app.update();
        }
        assert_eq!(
            app.world().get::<Guard>(guard_entity).unwrap().alert_state,
            AlertState::Alert
        );

        let cooldown_frames = ((ALERT_COOLDOWN_SECS + 0.5) * 60.0) as usize;
        for _ in 0..cooldown_frames {
            app.update();
        }
        let guard = app.world().get::<Guard>(guard_entity).unwrap();
        assert_eq!(guard.alert_state, AlertState::Calm);
        assert_eq!(guard.detection, 0.0);

        // Si en Alert alcanza CAPTURE_RADIUS, activa `StealthState.detected`.
        {
            let mut guard = app.world_mut().get_mut::<Guard>(guard_entity).unwrap();
            guard.alert_state = AlertState::Alert;
            guard.detection = ALERT_THRESHOLD;
            guard.alert_timer = ALERT_COOLDOWN_SECS;
        }
        let guard_pos = app
            .world()
            .get::<Transform>(guard_entity)
            .unwrap()
            .translation;
        app.world_mut()
            .get_mut::<Transform>(player_entity)
            .unwrap()
            .translation = Vec3::new(guard_pos.x, 0.5, guard_pos.z + 0.5);
        app.update();
        assert!(app.world().resource::<StealthState>().detected);
    }

    #[test]
    fn reset_stealth_restores_guards_patrols_and_state() {
        let mut app = stealth_test_app();
        let start_pos = Vec3::new(-4.0, 0.7, 2.0);
        let patrol =
            Patrol::new(vec![start_pos, Vec3::new(4.0, 0.7, 2.0)], 3.0).expect("patrulla válida");
        let guard_entity = app
            .world_mut()
            .spawn((
                Guard::new(Vec3::NEG_Z, 12.0, 70.0),
                patrol,
                Transform::from_translation(start_pos),
            ))
            .id();

        {
            let mut guard = app.world_mut().get_mut::<Guard>(guard_entity).unwrap();
            guard.facing = Vec3::X;
            guard.detection = 1.0;
            guard.sees_player = true;
            guard.alert_state = AlertState::Alert;
            guard.alert_timer = 2.5;
            guard.last_known_player = Some(Vec3::new(2.0, 0.5, 2.0));
        }
        app.world_mut()
            .get_mut::<Patrol>(guard_entity)
            .unwrap()
            .current_waypoint = 1;
        app.world_mut()
            .get_mut::<Transform>(guard_entity)
            .unwrap()
            .translation = Vec3::new(2.0, 0.7, 2.0);
        {
            let mut stealth = app.world_mut().resource_mut::<StealthState>();
            stealth.detected = true;
            stealth.max_detection = 1.0;
            stealth.highest_alert = AlertState::Alert;
        }

        app.world_mut().run_system_once(reset_stealth).unwrap();

        let guard = app.world().get::<Guard>(guard_entity).unwrap();
        let patrol = app.world().get::<Patrol>(guard_entity).unwrap();
        let tf = app.world().get::<Transform>(guard_entity).unwrap();
        let stealth = app.world().resource::<StealthState>();

        assert_eq!(tf.translation, start_pos);
        assert_eq!(patrol.current_waypoint, 0);
        assert_eq!(guard.facing, Vec3::NEG_Z);
        assert_eq!(guard.alert_state, AlertState::Calm);
        assert_eq!(guard.detection, 0.0);
        assert!(!guard.sees_player);
        assert!(!stealth.detected);
        assert_eq!(stealth.max_detection, 0.0);
        assert_eq!(stealth.highest_alert, AlertState::Calm);
    }
}
