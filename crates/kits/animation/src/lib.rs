//! Kit reutilizable de animación de personajes por estados.
//!
//! Un kit no conoce dimensiones concretas: expone componentes y sistemas que
//! cada dimensión compone. Depende solo de `scar_core`.
//!
//! Diseño: el gameplay no habla de clips ni de glTF, habla de [`AnimInput`]
//! (velocidad, en suelo, daño, muerto). El kit decide el [`AnimState`] y avisa
//! con [`AnimationChanged`]. La representación visual es intercambiable:
//! - hoy: deformación procedural determinista (bob, estirar, parpadeo),
//! - mañana: el mismo mensaje puede disparar clips de `AnimationPlayer`.
//!
//! La lógica de transición es pura y testeable sin ventana ni assets.

use bevy::prelude::*;
use scar_core::states::CurrentDimension;

/// Estado de animación de un personaje.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AnimState {
    #[default]
    Idle,
    Run,
    Jump,
    Fall,
    Hurt,
    Dead,
}

impl AnimState {
    /// Estados desde los que no se sale.
    pub fn is_final(self) -> bool {
        self == AnimState::Dead
    }

    /// Nombre estable del clip que le correspondería en un glTF.
    pub fn clip_name(self) -> &'static str {
        match self {
            AnimState::Idle => "idle",
            AnimState::Run => "run",
            AnimState::Jump => "jump",
            AnimState::Fall => "fall",
            AnimState::Hurt => "hurt",
            AnimState::Dead => "dead",
        }
    }
}

/// Lo que el gameplay sabe del personaje en este frame.
#[derive(Component, Debug, Clone, Copy)]
pub struct AnimInput {
    /// Velocidad horizontal en unidades/segundo.
    pub speed: f32,
    /// Está sobre una plataforma.
    pub grounded: bool,
    /// Recibió daño en este frame.
    pub hurt: bool,
    /// Sin vida.
    pub dead: bool,
}

impl Default for AnimInput {
    fn default() -> Self {
        Self {
            speed: 0.0,
            grounded: true,
            hurt: false,
            dead: false,
        }
    }
}

/// Animador de un personaje: estado actual y tiempo en él.
#[derive(Component, Debug, Default)]
pub struct CharacterAnimator {
    pub state: AnimState,
    /// Segundos en el estado actual (para la fase de la deformación).
    pub time_in_state: f32,
}

/// Umbral de velocidad para considerar que corre.
pub const RUN_SPEED_THRESHOLD: f32 = 0.5;
/// Duración mínima del estado Hurt antes de poder salir.
pub const HURT_DURATION: f32 = 0.25;

/// Decide el siguiente estado a partir de la entrada y el estado actual.
///
/// Pura: sin ECS ni tiempo global, por eso se puede testear exhaustivamente.
/// Prioridad: muerto > daño > aire (subida/bajada) > suelo (correr/quieto).
pub fn desired_state(input: &AnimInput, current: AnimState, time_in_state: f32) -> AnimState {
    if input.dead {
        return AnimState::Dead;
    }
    if current.is_final() {
        return current;
    }
    // El daño no se corta hasta que pasa su duración mínima.
    if input.hurt || (current == AnimState::Hurt && time_in_state < HURT_DURATION) {
        return AnimState::Hurt;
    }
    if !input.grounded {
        // Sube mientras va hacia arriba (conserva Jump), si no cae.
        return if current == AnimState::Jump {
            AnimState::Jump
        } else {
            AnimState::Fall
        };
    }
    if input.speed > RUN_SPEED_THRESHOLD {
        AnimState::Run
    } else {
        AnimState::Idle
    }
}

/// Aviso de cambio de estado, una vez por transición.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnimationChanged {
    pub entity: Entity,
    pub from: AnimState,
    pub to: AnimState,
}

/// Desfase procedural de un personaje según su estado.
///
/// Determinista (función del tiempo en estado), sin aleatoriedad: sirve como
/// representación provisional hasta tener clips de animación.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ProceduralPose {
    /// Desplazamiento local (bob, salto).
    pub offset: Vec3,
    /// Escala (estirar al saltar, aplanarse al aterrizar).
    pub scale: Vec3,
}

impl ProceduralPose {
    pub const NEUTRAL: Self = Self {
        offset: Vec3::ZERO,
        scale: Vec3::ONE,
    };

    /// Calcula la pose del estado en un instante dado.
    pub fn for_state(state: AnimState, time: f32, speed: f32) -> Self {
        match state {
            AnimState::Idle => Self {
                offset: Vec3::new(0.0, (time * 2.0).sin() * 0.05, 0.0),
                scale: Vec3::ONE,
            },
            AnimState::Run => {
                let bounce = (time * 14.0).sin().abs();
                Self {
                    offset: Vec3::new(0.0, bounce * 0.12, 0.0),
                    scale: Vec3::new(1.0, 1.0 + bounce * 0.06, 1.0),
                }
            }
            AnimState::Jump => Self {
                offset: Vec3::new(0.0, 0.1, 0.0),
                scale: Vec3::new(0.9, 1.15, 0.9),
            },
            AnimState::Fall => Self {
                offset: Vec3::ZERO,
                scale: Vec3::new(0.95, 1.08, 0.95),
            },
            AnimState::Hurt => {
                // Parpadeo rápido e inclinación hacia atrás.
                let flash = ((time * 30.0).sin() * 0.5 + 0.5) * 0.4;
                Self {
                    offset: Vec3::new(0.0, 0.0, -0.15),
                    scale: Vec3::splat(1.0 - flash),
                }
            }
            AnimState::Dead => Self {
                offset: Vec3::new(0.0, -0.4, 0.0),
                scale: Vec3::new(1.2, 0.2, 1.2),
            },
        }
        .with_speed_tilt(speed)
    }

    fn with_speed_tilt(self, speed: f32) -> Self {
        // Correr inclina ligeramente hacia delante; el resto no se toca.
        let tilt = (speed / 20.0).clamp(0.0, 0.2);
        Self {
            offset: self.offset,
            scale: Vec3::new(self.scale.x - tilt * 0.1, self.scale.y, self.scale.z + tilt),
        }
    }
}

/// Plugin del kit, atado al estado de una dimensión.
pub struct AnimationKitPlugin {
    pub state: CurrentDimension,
}

impl AnimationKitPlugin {
    pub fn for_dimension(state: CurrentDimension) -> Self {
        Self { state }
    }
}

impl Plugin for AnimationKitPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<AnimationChanged>();
    }
}

impl scar_core::plugins::SharedKitPlugin for AnimationKitPlugin {
    fn register_systems(&self, app: &mut App) {
        let state = self.state;
        app.add_systems(Update, update_animators.run_if(in_state(state)));
    }
}

/// Actualiza animadores, emite cambios y aplica la pose procedural.
pub fn update_animators(
    time: Res<Time>,
    mut animators: Query<(
        Entity,
        &AnimInput,
        &mut CharacterAnimator,
        Option<&mut Transform>,
    )>,
    mut changed: MessageWriter<AnimationChanged>,
) {
    let dt = time.delta_secs();
    for (entity, input, mut animator, transform) in &mut animators {
        animator.time_in_state += dt;
        let next = desired_state(input, animator.state, animator.time_in_state);
        if next != animator.state {
            changed.write(AnimationChanged {
                entity,
                from: animator.state,
                to: next,
            });
            animator.state = next;
            animator.time_in_state = 0.0;
        }
        if let Some(mut transform) = transform {
            let pose =
                ProceduralPose::for_state(animator.state, animator.time_in_state, input.speed);
            transform.translation = pose.offset;
            transform.scale = pose.scale;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_when_still_and_grounded() {
        let input = AnimInput::default();
        assert_eq!(desired_state(&input, AnimState::Idle, 0.0), AnimState::Idle);
    }

    #[test]
    fn run_when_fast() {
        let input = AnimInput {
            speed: 5.0,
            ..default()
        };
        assert_eq!(desired_state(&input, AnimState::Idle, 0.0), AnimState::Run);
        // Umbral: por debajo sigue quieto.
        let slow = AnimInput {
            speed: RUN_SPEED_THRESHOLD * 0.5,
            ..default()
        };
        assert_eq!(desired_state(&slow, AnimState::Run, 0.0), AnimState::Idle);
    }

    #[test]
    fn airborne_goes_to_fall_unless_jumping() {
        let input = AnimInput {
            grounded: false,
            ..default()
        };
        assert_eq!(desired_state(&input, AnimState::Run, 0.0), AnimState::Fall);
        // Conserva Jump mientras está en el aire tras saltar.
        assert_eq!(desired_state(&input, AnimState::Jump, 0.0), AnimState::Jump);
    }

    #[test]
    fn hurt_has_minimum_duration() {
        let input = AnimInput {
            hurt: false,
            ..default()
        };
        // Recién entrado en Hurt no se sale hasta cumplir la duración.
        assert_eq!(
            desired_state(&input, AnimState::Hurt, HURT_DURATION * 0.5),
            AnimState::Hurt
        );
        assert_eq!(
            desired_state(&input, AnimState::Hurt, HURT_DURATION + 0.01),
            AnimState::Idle
        );
    }

    #[test]
    fn dead_is_final() {
        let input = AnimInput {
            dead: true,
            ..default()
        };
        assert_eq!(desired_state(&input, AnimState::Run, 0.0), AnimState::Dead);
        // Una vez muerto, nada lo saca.
        let alive = AnimInput::default();
        assert_eq!(desired_state(&alive, AnimState::Dead, 0.0), AnimState::Dead);
    }

    #[test]
    fn pose_is_deterministic_and_state_dependent() {
        let a = ProceduralPose::for_state(AnimState::Run, 0.3, 5.0);
        let b = ProceduralPose::for_state(AnimState::Run, 0.3, 5.0);
        assert_eq!(a, b, "determinista");
        let idle = ProceduralPose::for_state(AnimState::Idle, 0.3, 0.0);
        assert_ne!(a, idle);
        assert!(a.offset.y >= 0.0);
    }

    #[test]
    fn everything_has_a_clip_name() {
        for state in [
            AnimState::Idle,
            AnimState::Run,
            AnimState::Jump,
            AnimState::Fall,
            AnimState::Hurt,
            AnimState::Dead,
        ] {
            assert!(!state.clip_name().is_empty());
        }
    }
}
