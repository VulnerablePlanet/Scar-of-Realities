//! Dimension 08: carrera sin gravedad (deriva) sobre el kit de carreras.
//!
//! Contrato de dimensiÃƒÆ’Ã‚Â³n (ver `scar_core::dimension`):
//! - sistemas filtrados por `in_state(CurrentDimension::Dim08)`,
//! - assets en `OnEnter` dentro de `DimensionLifecycle::Load`,
//! - entidades con `DespawnOnExit(InGameState::Dimension)`,
//! - al completar se emite `DimensionCompleted` una sola vez.
//!
//! MecÃƒÆ’Ã‚Â¡nica propia: la nave deriva (conserva parte del impulso al girar) y hay
//! impulsos de "corriente" que empujan hacia fuera del circuito. Es la variante
//! de carrera que premia frenar y corregir el rumbo antes que girar a fondo.

use bevy::prelude::*;
use scar_core::dimension::{Dimension, DimensionLifecycle};
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::messages::DimensionCompleted;
use scar_core::noise::MultiverseNoise;
use scar_core::plugins::add_shared_plugin;
use scar_core::states::{CurrentDimension, InGameState};
use scar_kit_racing::{
    AiRacer, Checkpoint, RaceProgress, Racer, RacingKitPlugin, Speed, checkpoint_position,
};

/// Velocidad mÃƒÆ’Ã‚Â¡xima del jugador.
pub const DRIFT_SPEED: f32 = 20.0;
/// Factor de deriva: cuÃƒÆ’Ã‚Â¡nto del impulso se conserva al girar (0 = agarre total).
pub const DRIFT_FACTOR: f32 = 0.92;
/// Giro por segundo en radianes.
pub const TURN_SPEED: f32 = 1.9;
/// Empuje de la corriente hacia fuera del circuito.
pub const CURRENT_PUSH: f32 = 1.6;

pub struct Dim08Plugin;

impl Dimension for Dim08Plugin {
    const ID: CurrentDimension = CurrentDimension::Dim08;

    type Assets = Dim08Assets;

    fn build(&self, app: &mut App) {
        add_shared_plugin(app, RacingKitPlugin::for_dimension(CurrentDimension::Dim08))
            .init_resource::<Dim08Run>()
            .add_systems(
                OnEnter(CurrentDimension::Dim08),
                spawn_dim08.in_set(DimensionLifecycle::Load),
            )
            .add_systems(
                Update,
                dim08_check_finish.run_if(in_state(CurrentDimension::Dim08)),
            );
    }
}

/// Handles fuertes de la dimensiÃƒÆ’Ã‚Â³n: el contrato los suelta al salir.
#[derive(Resource, Default)]
pub struct Dim08Assets {
    pub racer_mesh: Option<Handle<Mesh>>,
    pub player_material: Option<Handle<StandardMaterial>>,
    pub ai_material: Option<Handle<StandardMaterial>>,
    pub checkpoint_mesh: Option<Handle<Mesh>>,
    pub checkpoint_material: Option<Handle<StandardMaterial>>,
}

/// Progreso de la partida actual.
#[derive(Resource, Debug, Default)]
pub struct Dim08Run {
    pub finished: bool,
}

/// Marcador del corredor del jugador en esta dimensiÃƒÆ’Ã‚Â³n.
#[derive(Component, Debug, Default)]
pub struct Dim08Player;

/// Impulso de deriva del jugador (se conserva al girar).
#[derive(Component, Debug, Default)]
pub struct DriftImpulse(pub Vec3);

fn spawn_dim08(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut assets: ResMut<Dim08Assets>,
    noise: Res<MultiverseNoise>,
) {
    commands.insert_resource(Dim08Run::default());
    // Arte: textura pictórica del proyecto (opcional si no hay Assets<Image>).
    let painterly =
        scar_art_style::procedural::optional_painterly_texture(images.as_deref_mut(), 88);

    assets.racer_mesh = Some(meshes.add(Cuboid::new(1.6, 0.4, 2.6)));
    assets.player_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.22, 0.78),
        base_color_texture: painterly.clone(),
        ..default()
    }));
    assets.ai_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.35, 0.2),
        ..default()
    }));
    assets.checkpoint_mesh = Some(meshes.add(Torus::new(0.3, 3.5)));
    assets.checkpoint_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.8, 0.9),
        emissive: LinearRgba::new(0.2, 1.5, 2.0, 1.0),
        ..default()
    }));

    commands.spawn((
        Name::new("dim_08_root"),
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));

    if let (Some(checkpoint_mesh), Some(checkpoint_material)) = (
        assets.checkpoint_mesh.clone(),
        assets.checkpoint_material.clone(),
    ) {
        for index in 0..scar_kit_racing::CHECKPOINTS {
            commands.spawn((
                Checkpoint { index },
                Mesh3d(checkpoint_mesh.clone()),
                MeshMaterial3d(checkpoint_material.clone()),
                Transform::from_translation(checkpoint_position(index))
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                DespawnOnExit(InGameState::Dimension),
            ));
        }
    }

    let (Some(racer_mesh), Some(player_material)) =
        (assets.racer_mesh.clone(), assets.player_material.clone())
    else {
        return;
    };
    commands.spawn((
        Name::new("dim_08_player"),
        Dim08Player,
        Racer,
        RaceProgress::default(),
        Speed(DRIFT_SPEED),
        DriftImpulse::default(),
        Mesh3d(racer_mesh.clone()),
        MeshMaterial3d(player_material),
        Transform::from_translation(checkpoint_position(0) + Vec3::new(0.0, 0.0, -2.0)),
        DespawnOnExit(InGameState::Dimension),
    ));

    // IAs: en modo deriva la dificultad viene del ruido del multiverso.
    let ai_speed = noise.scaled(12.0, 17.0);
    for index in 0..3 {
        let Some(ai_material) = assets.ai_material.clone() else {
            return;
        };
        commands.spawn((
            Name::new(format!("dim_08_ai_{index}")),
            AiRacer {
                base_speed: ai_speed,
                state: Default::default(),
            },
            Racer,
            RaceProgress {
                next_checkpoint: (index + 1) % scar_kit_racing::CHECKPOINTS,
                ..default()
            },
            Speed(ai_speed),
            Mesh3d(racer_mesh.clone()),
            MeshMaterial3d(ai_material),
            Transform::from_translation(checkpoint_position(
                (index + 1) % scar_kit_racing::CHECKPOINTS,
            )),
            DespawnOnExit(InGameState::Dimension),
        ));
    }
}

/// Aplica la deriva: el impulso se conserva y la corriente empuja hacia fuera.
fn apply_drift(
    time: Res<Time<Fixed>>,
    actions: Res<PlayerActions>,
    mut query: Query<(&mut Transform, &mut Speed, &mut DriftImpulse), With<Dim08Player>>,
) {
    let turn = actions.axis(PlayerAction::TurnRight, PlayerAction::TurnLeft);
    let throttle = if actions.pressed(PlayerAction::MoveForward) {
        1.0
    } else if actions.pressed(PlayerAction::MoveBack) {
        0.0
    } else {
        0.5
    };
    for (mut transform, mut speed, mut impulse) in &mut query {
        transform.rotate_y(-turn * TURN_SPEED * time.delta_secs());
        // Deriva: el impulso previo se conserva y decae lentamente.
        impulse.0 = impulse
            .0
            .lerp(transform.rotation * Vec3::Z, 1.0 - DRIFT_FACTOR * 0.1);
        // Corriente hacia fuera del circuito (el jugador debe corregir).
        let outward =
            Vec3::new(transform.translation.x, 0.0, transform.translation.z).normalize_or_zero();
        impulse.0 += outward * CURRENT_PUSH * time.delta_secs();
        transform.translation += impulse.0 * speed.0 * time.delta_secs();
        speed.0 = DRIFT_SPEED * throttle;
    }
}

/// Termina la dimensiÃƒÆ’Ã‚Â³n cuando el jugador completa sus vueltas.
fn dim08_check_finish(
    player: Query<&RaceProgress, With<Dim08Player>>,
    mut run: ResMut<Dim08Run>,
    mut writer: MessageWriter<DimensionCompleted>,
) {
    if run.finished {
        return;
    }
    let Ok(progress) = player.single() else {
        return;
    };
    if progress.finished {
        run.finished = true;
        writer.write(DimensionCompleted {
            dimension: CurrentDimension::Dim08,
            success: true,
        });
    }
}

/// Punto de entrada para la app y para las pruebas de la dimensiÃƒÆ’Ã‚Â³n aislada.
pub fn register(app: &mut App) {
    scar_core::dimension::add_dimension::<Dim08Plugin>(app);
    Dim08Plugin.build(app);
    // La deriva se aÃƒÆ’Ã‚Â±ade despuÃƒÆ’Ã‚Â©s para que el kit tenga ya sus estados.
    app.add_systems(
        FixedUpdate,
        apply_drift.run_if(in_state(CurrentDimension::Dim08)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use scar_core::input::PlayerActions;
    use scar_core::messages::PlayerModifiers;
    use scar_core::states::AppState;
    use scar_kit_racing::LAPS_TO_FINISH;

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

    fn enter_dim08(app: &mut App) {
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
            .set(CurrentDimension::Dim08);
        app.update();
    }

    #[test]
    fn entering_spawns_checkpoints_and_racers() {
        let mut app = headless_app();
        enter_dim08(&mut app);
        let checkpoints = app
            .world_mut()
            .query_filtered::<Entity, With<Checkpoint>>()
            .iter(app.world())
            .count();
        assert_eq!(checkpoints, scar_kit_racing::CHECKPOINTS);
        let racers = app
            .world_mut()
            .query_filtered::<Entity, With<Racer>>()
            .iter(app.world())
            .count();
        assert_eq!(racers, 4, "jugador + 3 IAs");
    }

    #[test]
    fn finishing_laps_completes_once() {
        let mut app = headless_app();
        enter_dim08(&mut app);
        {
            let mut progress = app
                .world_mut()
                .query_filtered::<&mut RaceProgress, With<Dim08Player>>()
                .single_mut(app.world_mut())
                .unwrap();
            progress.laps = LAPS_TO_FINISH;
            progress.finished = true;
        }
        app.update();
        app.update();
        assert!(app.world().resource::<Dim08Run>().finished);
        let messages = app.world().resource::<Messages<DimensionCompleted>>();
        assert_eq!(messages.len(), 1, "una sola vez");
    }

    #[test]
    fn leaving_releases_assets() {
        let mut app = headless_app();
        enter_dim08(&mut app);
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Hub);
        app.update();
        app.update();
        assert!(app.world().get_resource::<Dim08Assets>().is_none());
    }
}
