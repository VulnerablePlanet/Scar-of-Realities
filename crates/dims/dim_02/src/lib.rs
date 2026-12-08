//! Dimension 02: puzle de placas y puertas (kit de puzle).
//!
//! Contrato de dimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n (ver `scar_core::dimension`):
//! - sistemas filtrados por `in_state(CurrentDimension::Dim02)`,
//! - assets en `OnEnter` dentro de `DimensionLifecycle::Load`,
//! - entidades con `DespawnOnExit(InGameState::Dimension)`,
//! - al completar se emite `DimensionCompleted` una sola vez.
//!
//! MecÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¡nica: el jugador pisa placas para abrir puertas. Una puerta solo se abre
//! cuando todas sus placas estÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¡n activas; la meta final estÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¡ detrÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¡s de la ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Âºltima.

use bevy::prelude::*;
use scar_core::dimension::{Dimension, DimensionLifecycle};
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::messages::DimensionCompleted;
use scar_core::plugins::add_shared_plugin;
use scar_core::states::{CurrentDimension, InGameState};
use scar_kit_puzzle::{ChannelStates, Door, PuzzleKitPlugin, Switch};

/// Canales del nivel y nÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Âºmero de placas por canal.
pub const CHANNELS: [(u32, usize); 2] = [(1, 2), (2, 1)];
/// Radio de activaciÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n de una placa.
pub const SWITCH_RADIUS: f32 = 1.1;
/// Distancia a la meta para completar.
pub const GOAL_RADIUS: f32 = 1.2;
/// Velocidad del jugador, en unidades por segundo.
pub const PLAYER_SPEED: f32 = 8.0;

/// Mueve al jugador con acciones (el kit de puzle no trae movimiento).
fn dim02_move_player(
    actions: Res<PlayerActions>,
    time: Res<Time>,
    mut players: Query<&mut Transform, With<Dim02Player>>,
) {
    let direction = Vec3::new(
        actions.axis(PlayerAction::MoveRight, PlayerAction::MoveLeft),
        0.0,
        -actions.axis(PlayerAction::MoveForward, PlayerAction::MoveBack),
    )
    .clamp_length_max(1.0);
    for mut transform in &mut players {
        transform.translation += direction * PLAYER_SPEED * time.delta_secs();
    }
}
/// PosiciÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n de inicio del jugador.
pub const START: Vec3 = Vec3::new(0.0, 0.5, -6.0);

pub struct Dim02Plugin;

impl Dimension for Dim02Plugin {
    const ID: CurrentDimension = CurrentDimension::Dim02;

    type Assets = Dim02Assets;

    fn build(&self, app: &mut App) {
        // El kit es compartido entre dimensiones: solo se instala una vez.
        if !app.is_plugin_added::<PuzzleKitPlugin>() {
            add_shared_plugin(app, PuzzleKitPlugin::for_dimension(CurrentDimension::Dim02));
        }
        app.init_resource::<Dim02Run>()
            .add_systems(
                OnEnter(CurrentDimension::Dim02),
                spawn_dim02.in_set(DimensionLifecycle::Load),
            )
            .add_systems(
                Update,
                (
                    dim02_move_player,
                    dim02_switch_activation,
                    dim02_doors,
                    dim02_reach_goal,
                )
                    .chain()
                    .run_if(in_state(CurrentDimension::Dim02)),
            );
    }
}

/// Handles fuertes de la dimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n: el contrato los suelta al salir.
#[derive(Resource, Default)]
pub struct Dim02Assets {
    pub player_mesh: Option<Handle<Mesh>>,
    pub player_material: Option<Handle<StandardMaterial>>,
    pub switch_material: Option<Handle<StandardMaterial>>,
    pub door_material: Option<Handle<StandardMaterial>>,
    pub goal_mesh: Option<Handle<Mesh>>,
    pub goal_material: Option<Handle<StandardMaterial>>,
}

/// Progreso de la partida actual.
#[derive(Resource, Debug, Default)]
pub struct Dim02Run {
    pub completed: bool,
    pub doors_opened: u32,
}

/// Meta final de la dimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n.
#[derive(Component, Debug, Default)]
pub struct Dim02Goal;

fn spawn_dim02(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut assets: ResMut<Dim02Assets>,
    mut channels: ResMut<ChannelStates>,
) {
    commands.insert_resource(Dim02Run::default());
    // Arte: textura pictórica del proyecto (opcional si no hay Assets<Image>).
    let painterly =
        scar_art_style::procedural::optional_painterly_texture(images.as_deref_mut(), 22);
    channels.clear();
    for (channel, count) in CHANNELS {
        for _ in 0..count {
            channels.register(channel);
        }
    }

    assets.player_mesh = Some(meshes.add(Capsule3d::new(0.4, 0.9)));
    assets.player_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.22, 0.78),
        base_color_texture: painterly.clone(),
        ..default()
    }));
    assets.switch_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.75, 0.2),
        emissive: LinearRgba::new(1.0, 0.8, 0.1, 1.0),
        ..default()
    }));
    assets.door_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.3, 0.25),
        ..default()
    }));
    assets.goal_mesh = Some(meshes.add(Sphere::new(1.0)));
    assets.goal_material = Some(materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.9, 0.5),
        emissive: LinearRgba::new(0.2, 2.0, 0.6, 1.0),
        ..default()
    }));

    commands.spawn((
        Name::new("dim_02_root"),
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_02_camera"),
        Camera3d::default(),
        Transform::from_xyz(0.0, 10.0, 12.0).looking_at(Vec3::new(0.0, 1.0, 2.0), Vec3::Y),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_02_light"),
        DirectionalLight {
            illuminance: 10_000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.8, 0.3, 0.0)),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_02_ground"),
        Mesh3d(meshes.add(Plane3d::default().mesh().size(40.0, 40.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.22, 0.3),
            ..default()
        })),
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));

    let (Some(player_mesh), Some(player_material)) =
        (assets.player_mesh.clone(), assets.player_material.clone())
    else {
        return;
    };
    commands.spawn((
        Name::new("dim_02_player"),
        Dim02Player,
        Mesh3d(player_mesh),
        MeshMaterial3d(player_material),
        Transform::from_translation(START),
        DespawnOnExit(InGameState::Dimension),
    ));

    // Placas por canal: canal 1 (2 placas) y canal 2 (1 placa).
    let (Some(switch_material), Some(door_material)) =
        (assets.switch_material.clone(), assets.door_material.clone())
    else {
        return;
    };
    let mut switch_positions: Vec<(u32, Vec3)> = Vec::new();
    for (channel, count) in CHANNELS {
        for index in 0..count {
            let position = Vec3::new(
                channel as f32 * 2.5 - 3.0 + index as f32 * 1.6,
                0.3,
                channel as f32 * 3.0 - 1.0,
            );
            switch_positions.push((channel, position));
            commands.spawn((
                Name::new(format!("dim_02_switch_{channel}_{index}")),
                Switch {
                    channel,
                    active: false,
                },
                Mesh3d(meshes.add(Cylinder::new(0.6, 0.2))),
                MeshMaterial3d(switch_material.clone()),
                Transform::from_translation(position),
                DespawnOnExit(InGameState::Dimension),
            ));
        }
        // Puerta del canal, detrÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¡s de sus placas.
        commands.spawn((
            Name::new(format!("dim_02_door_{channel}")),
            Door {
                channel,
                open: false,
            },
            Mesh3d(meshes.add(Cuboid::new(4.0, 3.0, 0.4))),
            MeshMaterial3d(door_material.clone()),
            Transform::from_xyz(0.0, 1.5, channel as f32 * 3.0 + 1.5),
            DespawnOnExit(InGameState::Dimension),
        ));
    }

    if let (Some(goal_mesh), Some(goal_material)) =
        (assets.goal_mesh.clone(), assets.goal_material.clone())
    {
        commands.spawn((
            Name::new("dim_02_goal"),
            Dim02Goal,
            Mesh3d(goal_mesh),
            MeshMaterial3d(goal_material),
            Transform::from_xyz(0.0, 1.0, 9.0),
            DespawnOnExit(InGameState::Dimension),
        ));
    }
}

/// Marcador del jugador de la dimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n.
#[derive(Component, Debug, Default)]
pub struct Dim02Player;

/// Activa las placas cuando el jugador se acerca.
///
/// Las placas se enclavan: una vez pisadas quedan activas (si se desactivaran al
/// alejarse, un canal con 2 placas nunca podrÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Âa completarse caminando).
fn dim02_switch_activation(
    player: Query<&Transform, With<Dim02Player>>,
    mut switches: Query<(&Transform, &mut Switch)>,
    mut channels: ResMut<ChannelStates>,
) {
    let Ok(player) = player.single() else {
        return;
    };
    for (transform, mut switch) in &mut switches {
        if switch.active {
            continue;
        }
        if player.translation.distance(transform.translation) < SWITCH_RADIUS {
            switch.active = true;
            channels.set(switch.channel, true);
        }
    }
}

/// Abre (y oculta) las puertas cuyo canal estÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¡ completo.
fn dim02_doors(
    mut commands: Commands,
    channels: Res<ChannelStates>,
    mut doors: Query<(Entity, &mut Door)>,
    mut run: ResMut<Dim02Run>,
) {
    for (entity, mut door) in &mut doors {
        let complete = channels.is_complete(door.channel);
        if complete && !door.open {
            door.open = true;
            run.doors_opened += 1;
            commands.entity(entity).despawn();
        }
    }
}

/// Completa la dimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n al llegar a la meta con las puertas abiertas.
fn dim02_reach_goal(
    player: Query<&Transform, With<Dim02Player>>,
    goal: Query<&Transform, With<Dim02Goal>>,
    mut run: ResMut<Dim02Run>,
    mut writer: MessageWriter<DimensionCompleted>,
) {
    if run.completed || run.doors_opened < CHANNELS.len() as u32 {
        return;
    }
    let (Ok(player), Ok(goal)) = (player.single(), goal.single()) else {
        return;
    };
    if player.translation.distance(goal.translation) > GOAL_RADIUS {
        return;
    }
    // Marcar ANTES de emitir: sin esto el mensaje salía cada frame en la meta.
    run.completed = true;
    writer.write(DimensionCompleted {
        dimension: CurrentDimension::Dim02,
        success: true,
    });
}

/// Punto de entrada para la app y para las pruebas de la dimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n aislada.
pub fn register(app: &mut App) {
    scar_core::dimension::add_dimension::<Dim02Plugin>(app);
    Dim02Plugin.build(app);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use scar_core::states::AppState;

    fn headless_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .init_resource::<Time>()
            .init_resource::<PlayerActions>()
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

    fn enter_dim02(app: &mut App) {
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
            .set(CurrentDimension::Dim02);
        app.update();
    }

    fn place_player(app: &mut App, position: Vec3) {
        let mut player = app
            .world_mut()
            .query_filtered::<&mut Transform, With<Dim02Player>>()
            .single_mut(app.world_mut())
            .unwrap();
        player.translation = position;
    }

    #[test]
    fn entering_spawns_switches_doors_and_goal() {
        let mut app = headless_app();
        enter_dim02(&mut app);
        let switches = app
            .world_mut()
            .query_filtered::<Entity, With<Switch>>()
            .iter(app.world())
            .count();
        assert_eq!(switches, 3);
        let doors = app
            .world_mut()
            .query_filtered::<Entity, With<Door>>()
            .iter(app.world())
            .count();
        assert_eq!(doors, 2);
        let goals = app
            .world_mut()
            .query_filtered::<Entity, With<Dim02Goal>>()
            .iter(app.world())
            .count();
        assert_eq!(goals, 1);
    }

    #[test]
    fn door_needs_all_switches_of_its_channel() {
        let mut app = headless_app();
        enter_dim02(&mut app);
        let first_switch = app
            .world_mut()
            .query_filtered::<&Transform, (With<Switch>, Without<Dim02Player>)>()
            .iter(app.world())
            .next()
            .unwrap()
            .translation;
        place_player(&mut app, first_switch);
        app.update();
        // Canal 1 tiene 2 placas: una sola no abre la puerta.
        let open_doors = app
            .world_mut()
            .query_filtered::<&Door, ()>()
            .iter(app.world())
            .filter(|door| door.open)
            .count();
        assert_eq!(open_doors, 0);
    }

    #[test]
    fn completing_all_channels_opens_doors_and_goal_completes() {
        let mut app = headless_app();
        enter_dim02(&mut app);
        let switch_positions: Vec<Vec3> = app
            .world_mut()
            .query_filtered::<&Transform, (With<Switch>, Without<Dim02Player>)>()
            .iter(app.world())
            .map(|transform| transform.translation)
            .collect();
        for position in switch_positions {
            place_player(&mut app, position);
            app.update();
        }
        assert_eq!(app.world().resource::<Dim02Run>().doors_opened, 2);
        let goal = app
            .world_mut()
            .query_filtered::<&Transform, With<Dim02Goal>>()
            .single(app.world())
            .unwrap()
            .translation;
        place_player(&mut app, goal);
        app.update();
        let messages = app.world().resource::<Messages<DimensionCompleted>>();
        assert!(!messages.is_empty());
    }

    #[test]
    fn leaving_releases_assets() {
        let mut app = headless_app();
        enter_dim02(&mut app);
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Hub);
        app.update();
        app.update();
        assert!(app.world().get_resource::<Dim02Assets>().is_none());
    }
}
