//! Kit reutilizable de carreras: circuito, vehículo, checkpoints e IA de corredores.
//!
//! Un kit no conoce dimensiones concretas: expone componentes y sistemas que
//! cada dimensión compone. Depende solo de `scar_core`.
//!
//! IA de corredores: máquina de estados simple por corredor (en pista -> pasar
//! checkpoint -> completar vuelta). Se eligió frente a behavior tree porque el
//! comportamiento es lineal y predecible; una BT no aporta nada aquí y cuesta más.
//! El rubber-banding se parametriza con `MultiverseNoise` (nunca hardcodeado).

use bevy::prelude::*;
use scar_core::noise::MultiverseNoise;
use scar_core::states::CurrentDimension;

/// Límite de la pista (radio del circuito circular del prototipo).
pub const TRACK_RADIUS: f32 = 24.0;
/// Número de checkpoints del circuito.
pub const CHECKPOINTS: usize = 8;
/// Radio de un checkpoint.
pub const CHECKPOINT_RADIUS: f32 = 3.5;
/// Vueltas para terminar.
pub const LAPS_TO_FINISH: u32 = 2;

/// Marcador del vehículo del jugador.
#[derive(Component, Debug, Default)]
pub struct Racer;

/// Marcador de un vehículo controlado por IA.
///
/// El checkpoint objetivo NO se duplica aquí: se lee de [`RaceProgress`], que
/// es la única fuente de verdad del avance (duplicarlo dejaba a la IA dando
/// vueltas al mismo checkpoint).
#[derive(Component, Debug)]
pub struct AiRacer {
    /// Velocidad base en unidades por segundo.
    pub base_speed: f32,
    /// Fase de la máquina de estados.
    pub state: AiState,
}

/// Estados de la IA de un corredor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AiState {
    #[default]
    SeekingCheckpoint,
    CompletingLap,
    Finished,
}

/// Checkpoint del circuito.
#[derive(Component, Debug)]
pub struct Checkpoint {
    pub index: usize,
}

/// Progreso de un corredor (jugador o IA).
#[derive(Component, Debug, Default)]
pub struct RaceProgress {
    pub next_checkpoint: usize,
    pub laps: u32,
    pub finished: bool,
    pub place: u32,
}

/// Velocidad controlable.
#[derive(Component, Debug, Default)]
pub struct Speed(pub f32);

/// Recursos del kit de carrera.
#[derive(Resource, Debug, Default)]
pub struct RaceState {
    pub finished_racers: u32,
    pub player_finished: bool,
}

/// Plugin del kit, atado al estado de una dimensión.
pub struct RacingKitPlugin {
    pub state: CurrentDimension,
}

impl RacingKitPlugin {
    pub fn for_dimension(state: CurrentDimension) -> Self {
        Self { state }
    }
}

impl Plugin for RacingKitPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RaceState>();
    }
}

impl scar_core::plugins::SharedKitPlugin for RacingKitPlugin {
    fn register_systems(&self, app: &mut App) {
        let state = self.state;
        app.add_systems(
            FixedUpdate,
            (move_racers, check_checkpoints)
                .chain()
                .run_if(in_state(state)),
        )
        .add_systems(Update, ai_steer.run_if(in_state(state)));
    }
}

/// Avanza todos los corredores según su velocidad y orientación.
pub fn move_racers(
    time: Res<Time<Fixed>>,
    mut query: Query<(&mut Transform, &Speed), With<Racer>>,
) {
    for (mut transform, speed) in &mut query {
        let forward = transform.rotation * Vec3::Z;
        transform.translation += forward * speed.0 * time.delta_secs();
    }
}

/// IA: apunta al siguiente checkpoint con dirección y velocidad.
pub fn ai_steer(
    noise: Res<MultiverseNoise>,
    checkpoints: Query<(&Transform, &Checkpoint), Without<AiRacer>>,
    mut ai: Query<(&mut Transform, &mut AiRacer, &RaceProgress, &mut Speed)>,
) {
    // Rubber-banding: con más ruido, la IA va algo más rápida (más difícil),
    // pero acotado para que sea justo.
    let rubber_band = noise.scaled(0.85, 1.15);
    for (mut transform, mut ai, progress, mut speed) in &mut ai {
        // El estado se deriva del progreso real, no de un campo paralelo.
        ai.state = if progress.finished {
            AiState::Finished
        } else {
            AiState::SeekingCheckpoint
        };
        if ai.state == AiState::Finished {
            speed.0 = 0.0;
            continue;
        }
        let Some((target_transform, _)) = checkpoints
            .iter()
            .find(|(_, checkpoint)| checkpoint.index == progress.next_checkpoint)
        else {
            continue;
        };
        let to_target = target_transform.translation - transform.translation;
        if to_target.length_squared() > 0.01 {
            let direction = to_target.normalize();
            transform.rotation = Quat::from_rotation_arc(Vec3::Z, direction);
        }
        speed.0 = ai.base_speed * rubber_band;
    }
}

/// Detecta el paso por checkpoint y cuenta vueltas.
pub fn check_checkpoints(
    mut racers: Query<(&Transform, &mut RaceProgress), With<Racer>>,
    checkpoints: Query<(&Transform, &Checkpoint), Without<Racer>>,
) {
    for (transform, mut progress) in &mut racers {
        if progress.finished {
            continue;
        }
        let Some((checkpoint_transform, _)) = checkpoints
            .iter()
            .find(|(_, checkpoint)| checkpoint.index == progress.next_checkpoint)
        else {
            continue;
        };
        if transform
            .translation
            .distance(checkpoint_transform.translation)
            > CHECKPOINT_RADIUS
        {
            continue;
        }
        progress.next_checkpoint = (progress.next_checkpoint + 1) % CHECKPOINTS;
        if progress.next_checkpoint == 0 {
            progress.laps += 1;
            if progress.laps >= LAPS_TO_FINISH {
                progress.finished = true;
            }
        }
    }
}

/// Posición en el circuito de un checkpoint.
pub fn checkpoint_position(index: usize) -> Vec3 {
    let angle = index as f32 / CHECKPOINTS as f32 * std::f32::consts::TAU;
    Vec3::new(angle.cos() * TRACK_RADIUS, 0.5, angle.sin() * TRACK_RADIUS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rubber_banding_is_bounded() {
        let easy = MultiverseNoise(0.0).scaled(0.85, 1.15);
        let hard = MultiverseNoise(1.0).scaled(0.85, 1.15);
        assert!(easy >= 0.85 && hard <= 1.15 && easy < hard);
    }

    #[test]
    fn checkpoint_positions_are_on_the_track() {
        for index in 0..CHECKPOINTS {
            let position = checkpoint_position(index);
            let radius = Vec3::new(position.x, 0.0, position.z).length();
            assert!((radius - TRACK_RADIUS).abs() < 0.01);
        }
    }

    #[test]
    fn ai_targets_the_checkpoint_from_race_progress() {
        use bevy::ecs::system::RunSystemOnce;

        let mut app = App::new();
        app.init_resource::<MultiverseNoise>();
        // Checkpoint 3 delante en +X.
        app.world_mut()
            .spawn((Checkpoint { index: 3 }, Transform::from_xyz(10.0, 0.0, 0.0)));
        let ai = app
            .world_mut()
            .spawn((
                AiRacer {
                    base_speed: 10.0,
                    state: AiState::SeekingCheckpoint,
                },
                RaceProgress {
                    next_checkpoint: 3,
                    ..default()
                },
                Speed(0.0),
                Transform::default(),
            ))
            .id();

        app.world_mut().run_system_once(ai_steer).unwrap();

        let transform = app.world().get::<Transform>(ai).unwrap();
        let forward = transform.rotation * Vec3::Z;
        assert!(
            forward.dot(Vec3::X) > 0.99,
            "la IA debe mirar al checkpoint 3 (+X), mira {forward:?}"
        );
    }

    #[test]
    fn finished_ai_stops() {
        use bevy::ecs::system::RunSystemOnce;

        let mut app = App::new();
        app.init_resource::<MultiverseNoise>();
        app.world_mut()
            .spawn((Checkpoint { index: 0 }, Transform::default()));
        let ai = app
            .world_mut()
            .spawn((
                AiRacer {
                    base_speed: 10.0,
                    state: AiState::SeekingCheckpoint,
                },
                RaceProgress {
                    finished: true,
                    ..default()
                },
                Speed(5.0),
                Transform::default(),
            ))
            .id();

        app.world_mut().run_system_once(ai_steer).unwrap();

        assert_eq!(app.world().get::<Speed>(ai).unwrap().0, 0.0);
        assert_eq!(
            app.world().get::<AiRacer>(ai).unwrap().state,
            AiState::Finished
        );
    }
}
