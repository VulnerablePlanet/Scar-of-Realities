//! Kit reutilizable de sigilo: visiÃ³n de enemigos, cobertura y detecciÃ³n.
//!
//! Un kit no conoce dimensiones concretas: expone componentes y sistemas que
//! cada dimensiÃ³n compone. Depende solo de `scar_core`.
//!
//! Modelo de detecciÃ³n (determinista y testeable sin ECS):
//! - cono de visiÃ³n (Ã¡ngulo + alcance) por guardia,
//! - lÃ­nea de visiÃ³n bloqueada por cobertura (AABB),
//! - medidor de detecciÃ³n por guardia: sube si te ve, baja si no,
//! - al llegar a 1.0 el guardia alerta; el jugador queda "descubierto".
//!
//! El kit no dibuja nada: los conos y medidores son datos para la capa de arte/UI.

use bevy::prelude::*;
use scar_core::states::CurrentDimension;

/// Alcance de visiÃ³n por defecto de un guardia.
pub const DEFAULT_SIGHT_RANGE: f32 = 14.0;
/// Ãngulo total del cono de visiÃ³n por defecto (grados).
pub const DEFAULT_FOV_DEGREES: f32 = 70.0;
/// Velocidad a la que sube el medidor de detecciÃ³n (por segundo visible).
pub const DETECTION_RATE: f32 = 1.6;
/// Velocidad a la que baja cuando no te ve (por segundo).
pub const DETECTION_DECAY: f32 = 0.7;

/// Marcador del jugador sigiloso.
#[derive(Component, Debug, Default)]
pub struct StealthPlayer;

/// Guardia con cono de visiÃ³n y medidor de detecciÃ³n.
#[derive(Component, Debug)]
pub struct Guard {
    /// DirecciÃ³n de mirada en el plano XZ (unitaria).
    pub facing: Vec3,
    /// Alcance de la visiÃ³n.
    pub sight_range: f32,
    /// Mitad del Ã¡ngulo del cono en radianes.
    pub half_fov: f32,
    /// Medidor 0..1 de detecciÃ³n.
    pub detection: f32,
    /// EstÃ¡ mirando al jugador ahora mismo.
    pub sees_player: bool,
}

impl Guard {
    pub fn new(facing: Vec3, sight_range: f32, fov_degrees: f32) -> Self {
        Self {
            facing: facing.normalize_or(Vec3::Z),
            sight_range,
            half_fov: (fov_degrees.to_radians() * 0.5).min(std::f32::consts::PI),
            detection: 0.0,
            sees_player: false,
        }
    }
}

impl Default for Guard {
    fn default() -> Self {
        Self::new(Vec3::Z, DEFAULT_SIGHT_RANGE, DEFAULT_FOV_DEGREES)
    }
}

/// Caja de cobertura que bloquea la lÃ­nea de visiÃ³n.
#[derive(Component, Debug)]
pub struct Cover {
    pub half_extents: Vec3,
}

/// Resultado de la detecciÃ³n en el frame.
#[derive(Resource, Debug, Default)]
pub struct StealthState {
    /// Alguien ha descubierto al jugador.
    pub detected: bool,
    /// MÃ¡ximo medidor entre guardias (para la UI).
    pub max_detection: f32,
}

/// Plugin del kit, atado al estado de una dimensiÃ³n.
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
        let state = self.state;
        app.init_resource::<StealthState>()
            .add_systems(FixedUpdate, update_guards.run_if(in_state(state)));
    }
}

/// Â¿El guardia ve al jugador? Cono + alcance + lÃ­nea de visiÃ³n.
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
    // VisiÃ³n en el plano XZ (los guardias del juego no miran arriba/abajo).
    let flat_to_player = Vec3::new(to_player.x, 0.0, to_player.z).normalize_or(Vec3::Z);
    let flat_facing = Vec3::new(facing.x, 0.0, facing.z).normalize_or(Vec3::Z);
    let angle = flat_facing.angle_between(flat_to_player);
    if angle > half_fov {
        return false;
    }
    // LÃ­nea de visiÃ³n: ningÃºn segmento contra una caja de cobertura.
    !covers.iter().any(|(center, half_extents)| {
        segment_hits_aabb(guard_position, player_position, *center, *half_extents)
    })
}

/// IntersecciÃ³n segmento-AABB (slab method) en 3D.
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

/// Actualiza medidores de detecciÃ³n de todos los guardias.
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

    let mut detected = false;
    let mut max_detection: f32 = 0.0;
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
        if sees {
            guard.detection = (guard.detection + DETECTION_RATE * dt).min(1.0);
        } else {
            guard.detection = (guard.detection - DETECTION_DECAY * dt).max(0.0);
        }
        if guard.detection >= 1.0 {
            detected = true;
        }
        max_detection = max_detection.max(guard.detection);
    }
    stealth.detected = detected;
    stealth.max_detection = max_detection;
}

#[cfg(test)]
mod tests {
    use super::*;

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
        // Un segundo escondido: decae a 0 (1.0 - 0.7 > 0, así que hace falta más de 1 s
        // para borrarlo por completo; aquí basta con que baje claramente).
        for _ in 0..60 {
            guard.detection = (guard.detection - DETECTION_DECAY / 60.0).max(0.0);
        }
        assert!(guard.detection < 0.4, "debe decaer: {}", guard.detection);
    }
}
