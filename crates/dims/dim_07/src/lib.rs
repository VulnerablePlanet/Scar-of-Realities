//! DimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n 07: puzle deslizante discreto (kit de puzle).
//!
//! Contrato de dimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n (ver `scar_core::dimension`):
//! - sistemas filtrados por `in_state(CurrentDimension::Dim07)`,
//! - assets en `OnEnter` dentro de `DimensionLifecycle::Load`,
//! - entidades con `DespawnOnExit(InGameState::Dimension)`,
//! - al completar se emite `DimensionCompleted` una sola vez.
//!
//! MecÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¡nica: el jugador se desplaza por una rejilla discreta empujando cajas
//! hacia las metas. Las entradas se leen por flanco ascendente sobre
//! [`PlayerActions`] y se encolan para consumir como mÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¡ximo una orden por tick
//! fijo. Si un empuje deja el puzle sin soluciÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n acotada, se avisa una vez con
//! [`Dim07DeadlockDetected`], y la acciÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n `Boost` reinicia el tablero.

pub mod level;

use bevy::prelude::*;
use scar_core::dimension::{Dimension, DimensionLifecycle, DimensionRoot};
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::messages::DimensionCompleted;
use scar_core::plugins::add_shared_plugin;
use scar_core::states::{CurrentDimension, InGameState};
use scar_kit_puzzle::{Grid, PuzzleKitPlugin};
use std::collections::VecDeque;

/// TamaÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â±o en unidades de mundo de cada casilla de la rejilla.
pub const TILE_SIZE: f32 = 2.0;

/// LÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Âmite de estados explorados para detectar bloqueos irreversibles.
pub const SOLVABILITY_MAX_STATES: usize = 10_000;

const CRATE_HEIGHT_Y: f32 = TILE_SIZE * 0.39;
const PLAYER_HEIGHT_Y: f32 = 0.9;
const GOAL_HEIGHT_Y: f32 = 0.05;
const WALL_HEIGHT_Y: f32 = TILE_SIZE * 0.5;

const DISCRETE_ACTIONS: [(PlayerAction, u8, Dim07Command); 5] = [
    (PlayerAction::MoveForward, 1 << 0, Dim07Command::Move(0, -1)),
    (PlayerAction::MoveBack, 1 << 1, Dim07Command::Move(0, 1)),
    (PlayerAction::MoveLeft, 1 << 2, Dim07Command::Move(-1, 0)),
    (PlayerAction::MoveRight, 1 << 3, Dim07Command::Move(1, 0)),
    (PlayerAction::Boost, 1 << 4, Dim07Command::Reset),
];

/// Convierte coordenadas de rejilla `(x, y)` a posiciÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n 3D centrada en `(0.0, height_y, 0.0)`.
pub fn grid_to_world(grid: &Grid, x: usize, y: usize, height_y: f32) -> Vec3 {
    let half_w = grid.width.saturating_sub(1) as f32 * 0.5;
    let half_h = grid.height.saturating_sub(1) as f32 * 0.5;
    let world_x = (x as f32 - half_w) * TILE_SIZE;
    let world_z = (y as f32 - half_h) * TILE_SIZE;
    Vec3::new(world_x, height_y, world_z)
}

/// Plugin principal de la dimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n 07.
pub struct Dim07Plugin;

impl Dimension for Dim07Plugin {
    const ID: CurrentDimension = CurrentDimension::Dim07;

    type Assets = Dim07Assets;

    fn build(&self, app: &mut App) {
        // El kit es compartido entre dimensiones: solo se instala una vez.
        if !app.is_plugin_added::<PuzzleKitPlugin>() {
            add_shared_plugin(app, PuzzleKitPlugin::for_dimension(CurrentDimension::Dim07));
        }
        app.init_resource::<Dim07Run>()
            .init_resource::<Dim07InputQueue>()
            .add_message::<Dim07DeadlockDetected>()
            .add_systems(
                OnEnter(CurrentDimension::Dim07),
                spawn_dim07.in_set(DimensionLifecycle::Load),
            )
            .add_systems(
                RunFixedMainLoop,
                dim07_latch_input
                    .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop)
                    .run_if(in_state(CurrentDimension::Dim07)),
            )
            .add_systems(
                FixedUpdate,
                dim07_step_grid.run_if(in_state(CurrentDimension::Dim07)),
            );
    }
}

/// Marcador de la entidad del jugador en la rejilla.
#[derive(Component, Debug, Default)]
pub struct Dim07Player;

/// Marcador de muro con su coordenada de rejilla.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dim07Wall {
    pub cell: (usize, usize),
}

/// Marcador de meta con su coordenada de rejilla.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dim07Goal {
    pub cell: (usize, usize),
}

/// Caja desplazable con su coordenada actual en la rejilla.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dim07Crate {
    pub cell: (usize, usize),
}

/// Mensaje emitido cuando un empuje deja el puzle en estado irresoluble.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct Dim07DeadlockDetected {
    pub moves: u32,
    pub player: (usize, usize),
}

/// Handles fuertes de la dimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n: el contrato los suelta al salir.
#[derive(Resource, Default)]
pub struct Dim07Assets {
    pub floor_mesh: Option<Handle<Mesh>>,
    pub wall_mesh: Option<Handle<Mesh>>,
    pub crate_mesh: Option<Handle<Mesh>>,
    pub goal_mesh: Option<Handle<Mesh>>,
    pub player_mesh: Option<Handle<Mesh>>,
    pub floor_material: Option<Handle<StandardMaterial>>,
    pub wall_material: Option<Handle<StandardMaterial>>,
    pub crate_material: Option<Handle<StandardMaterial>>,
    pub crate_on_goal_material: Option<Handle<StandardMaterial>>,
    pub goal_material: Option<Handle<StandardMaterial>>,
    pub player_material: Option<Handle<StandardMaterial>>,
}

/// Estado lÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³gico de la partida actual en la dimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n 07.
#[derive(Resource, Debug, Default)]
pub struct Dim07Run {
    pub level_name: String,
    pub initial_grid: Grid,
    pub grid: Grid,
    pub moves: u32,
    pub resets: u32,
    pub completed: bool,
    pub deadlock_warned: bool,
}

/// Orden discreta encolada para el siguiente tick fijo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dim07Command {
    Move(isize, isize),
    Reset,
}

/// Cola de ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³rdenes discretas con detecciÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n de flanco ascendente por acciÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n.
#[derive(Resource, Debug, Default)]
pub struct Dim07InputQueue {
    pending: VecDeque<Dim07Command>,
    prev_pressed: u8,
}

impl Dim07InputQueue {
    /// Inicializa la mÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¡scara previa con las acciones ya pulsadas al entrar,
    /// evitando pasos fantasma en el primer frame.
    pub fn from_actions(actions: &PlayerActions) -> Self {
        let mut prev_pressed = 0u8;
        for &(action, bit, _) in &DISCRETE_ACTIONS {
            if actions.pressed(action) {
                prev_pressed |= bit;
            }
        }
        Self {
            pending: VecDeque::new(),
            prev_pressed,
        }
    }

    /// Cantidad de ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³rdenes pendientes en cola.
    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }
}

fn spawn_dim07(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut assets: ResMut<Dim07Assets>,
    mut run: ResMut<Dim07Run>,
    mut input_queue: ResMut<Dim07InputQueue>,
    actions: Option<Res<PlayerActions>>,
) {
    *input_queue = actions
        .as_deref()
        .map(Dim07InputQueue::from_actions)
        .unwrap_or_default();

    commands.spawn((
        Name::new("dim_07_root"),
        DimensionRoot,
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_07_camera"),
        Camera3d::default(),
        Transform::from_xyz(0.0, 16.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
        DespawnOnExit(InGameState::Dimension),
    ));
    commands.spawn((
        Name::new("dim_07_light"),
        DirectionalLight {
            illuminance: 10_000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, 0.35, 0.0)),
        DespawnOnExit(InGameState::Dimension),
    ));

    let (loaded_level, grid) = match level::load_default_level() {
        Ok(loaded) => loaded,
        Err(err) => {
            tracing::error!("no se pudo cargar el nivel por defecto de Dim07: {err}");
            *run = Dim07Run::default();
            return;
        }
    };

    *run = Dim07Run {
        level_name: loaded_level.name,
        initial_grid: grid.clone(),
        grid: grid.clone(),
        moves: 0,
        resets: 0,
        completed: false,
        deadlock_warned: false,
    };

    let floor_width = grid.width.max(1) as f32 * TILE_SIZE;
    let floor_depth = grid.height.max(1) as f32 * TILE_SIZE;

    let floor_mesh = meshes.add(Plane3d::default().mesh().size(floor_width, floor_depth));
    let wall_mesh = meshes.add(Cuboid::new(TILE_SIZE, TILE_SIZE, TILE_SIZE));
    let crate_mesh = meshes.add(Cuboid::new(
        TILE_SIZE * 0.78,
        TILE_SIZE * 0.78,
        TILE_SIZE * 0.78,
    ));
    let goal_mesh = meshes.add(Cuboid::new(TILE_SIZE * 0.85, 0.1, TILE_SIZE * 0.85));
    let player_mesh = meshes.add(Capsule3d::new(0.45, 0.9));

    let floor_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.16, 0.20),
        ..default()
    });
    let wall_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.35, 0.42),
        ..default()
    });
    let crate_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.52, 0.24),
        ..default()
    });
    let crate_on_goal_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.25, 0.88, 0.45),
        emissive: LinearRgba::new(0.1, 0.6, 0.2, 1.0),
        ..default()
    });
    let goal_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.75, 0.85),
        emissive: LinearRgba::new(0.1, 0.5, 0.7, 1.0),
        ..default()
    });
    let player_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.22, 0.78),
        ..default()
    });

    assets.floor_mesh = Some(floor_mesh.clone());
    assets.wall_mesh = Some(wall_mesh.clone());
    assets.crate_mesh = Some(crate_mesh.clone());
    assets.goal_mesh = Some(goal_mesh.clone());
    assets.player_mesh = Some(player_mesh.clone());
    assets.floor_material = Some(floor_material.clone());
    assets.wall_material = Some(wall_material.clone());
    assets.crate_material = Some(crate_material.clone());
    assets.crate_on_goal_material = Some(crate_on_goal_material.clone());
    assets.goal_material = Some(goal_material.clone());
    assets.player_material = Some(player_material.clone());

    commands.spawn((
        Name::new("dim_07_floor"),
        Mesh3d(floor_mesh),
        MeshMaterial3d(floor_material),
        Transform::default(),
        DespawnOnExit(InGameState::Dimension),
    ));

    for y in 0..grid.height {
        for x in 0..grid.width {
            if grid.is_wall(x, y) {
                commands.spawn((
                    Name::new(format!("dim_07_wall_{x}_{y}")),
                    Dim07Wall { cell: (x, y) },
                    Mesh3d(wall_mesh.clone()),
                    MeshMaterial3d(wall_material.clone()),
                    Transform::from_translation(grid_to_world(&grid, x, y, WALL_HEIGHT_Y)),
                    DespawnOnExit(InGameState::Dimension),
                ));
            }
            if grid.is_goal(x, y) {
                commands.spawn((
                    Name::new(format!("dim_07_goal_{x}_{y}")),
                    Dim07Goal { cell: (x, y) },
                    Mesh3d(goal_mesh.clone()),
                    MeshMaterial3d(goal_material.clone()),
                    Transform::from_translation(grid_to_world(&grid, x, y, GOAL_HEIGHT_Y)),
                    DespawnOnExit(InGameState::Dimension),
                ));
            }
            if grid.is_crate(x, y) {
                let material = if grid.is_goal(x, y) {
                    crate_on_goal_material.clone()
                } else {
                    crate_material.clone()
                };
                commands.spawn((
                    Name::new(format!("dim_07_crate_{x}_{y}")),
                    Dim07Crate { cell: (x, y) },
                    Mesh3d(crate_mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::from_translation(grid_to_world(&grid, x, y, CRATE_HEIGHT_Y)),
                    DespawnOnExit(InGameState::Dimension),
                ));
            }
        }
    }

    let (px, py) = grid.player;
    commands.spawn((
        Name::new("dim_07_player"),
        Dim07Player,
        Mesh3d(player_mesh),
        MeshMaterial3d(player_material),
        Transform::from_translation(grid_to_world(&grid, px, py, PLAYER_HEIGHT_Y)),
        DespawnOnExit(InGameState::Dimension),
    ));
}

/// Captura flancos ascendentes de [`PlayerActions`] antes del bucle fijo.
fn dim07_latch_input(actions: Option<Res<PlayerActions>>, mut queue: ResMut<Dim07InputQueue>) {
    let Some(actions) = actions else {
        return;
    };
    let mut current_pressed = 0u8;
    for &(action, bit, command) in &DISCRETE_ACTIONS {
        if actions.pressed(action) {
            current_pressed |= bit;
            if queue.prev_pressed & bit == 0 {
                queue.pending.push_back(command);
            }
        }
    }
    queue.prev_pressed = current_pressed;
}

/// Consume como mÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¡ximo una orden discreta por tick fijo y sincroniza la escena.
fn dim07_step_grid(
    mut queue: ResMut<Dim07InputQueue>,
    mut run: ResMut<Dim07Run>,
    assets: Option<Res<Dim07Assets>>,
    mut player_query: Query<&mut Transform, (With<Dim07Player>, Without<Dim07Crate>)>,
    mut crate_query: Query<
        (
            &mut Dim07Crate,
            &mut Transform,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        Without<Dim07Player>,
    >,
    mut completed_writer: MessageWriter<DimensionCompleted>,
    mut deadlock_writer: MessageWriter<Dim07DeadlockDetected>,
) {
    if run.completed {
        queue.pending.clear();
        return;
    }

    let Some(command) = queue.pending.pop_front() else {
        return;
    };

    match command {
        Dim07Command::Reset => {
            run.grid = run.initial_grid.clone();
            run.moves = 0;
            run.resets = run.resets.saturating_add(1);
            run.deadlock_warned = false;

            let (px, py) = run.grid.player;
            if let Ok(mut player_tf) = player_query.single_mut() {
                player_tf.translation = grid_to_world(&run.grid, px, py, PLAYER_HEIGHT_Y);
            }

            let mut crate_cells = Vec::with_capacity(run.grid.crate_count());
            for y in 0..run.grid.height {
                for x in 0..run.grid.width {
                    if run.grid.is_crate(x, y) {
                        crate_cells.push((x, y));
                    }
                }
            }

            for ((mut crate_comp, mut crate_tf, mut crate_mat), (cx, cy)) in
                crate_query.iter_mut().zip(crate_cells)
            {
                crate_comp.cell = (cx, cy);
                crate_tf.translation = grid_to_world(&run.grid, cx, cy, CRATE_HEIGHT_Y);
                if let Some(assets_ref) = assets.as_deref() {
                    update_crate_material(&run.grid, cx, cy, assets_ref, &mut crate_mat);
                }
            }

            tracing::info!(
                resets = run.resets,
                "Tablero de Dim07 reiniciado por el jugador"
            );
        }
        Dim07Command::Move(dx, dy) => {
            if !run.grid.try_move(dx, dy) {
                return;
            }

            run.moves = run.moves.saturating_add(1);
            let new_player = run.grid.player;
            if let Ok(mut player_tf) = player_query.single_mut() {
                player_tf.translation =
                    grid_to_world(&run.grid, new_player.0, new_player.1, PLAYER_HEIGHT_Y);
            }

            let mut crate_moved = false;
            for (mut crate_comp, mut crate_tf, mut crate_mat) in &mut crate_query {
                if crate_comp.cell == new_player {
                    if let (Ok(bx), Ok(by)) = (
                        usize::try_from(new_player.0 as isize + dx),
                        usize::try_from(new_player.1 as isize + dy),
                    ) && run.grid.is_crate(bx, by)
                    {
                        crate_comp.cell = (bx, by);
                        crate_tf.translation = grid_to_world(&run.grid, bx, by, CRATE_HEIGHT_Y);
                        if let Some(assets_ref) = assets.as_deref() {
                            update_crate_material(&run.grid, bx, by, assets_ref, &mut crate_mat);
                        }
                        crate_moved = true;
                    }
                    break;
                }
            }

            if !run.completed && run.grid.is_solved() {
                run.completed = true;
                run.deadlock_warned = false;
                completed_writer.write(DimensionCompleted {
                    dimension: CurrentDimension::Dim07,
                    success: true,
                });
            } else if crate_moved
                && !run.deadlock_warned
                && !run.grid.is_solvable(SOLVABILITY_MAX_STATES)
            {
                run.deadlock_warned = true;
                tracing::warn!(
                    moves = run.moves,
                    player = ?run.grid.player,
                    "bloqueo irreversible detectado en Dim07"
                );
                deadlock_writer.write(Dim07DeadlockDetected {
                    moves: run.moves,
                    player: run.grid.player,
                });
            }
        }
    }
}

fn update_crate_material(
    grid: &Grid,
    x: usize,
    y: usize,
    assets: &Dim07Assets,
    crate_mat: &mut MeshMaterial3d<StandardMaterial>,
) {
    let handle = if grid.is_goal(x, y) {
        assets.crate_on_goal_material.as_ref()
    } else {
        assets.crate_material.as_ref()
    };
    if let Some(mat) = handle {
        crate_mat.0 = mat.clone();
    }
}

/// Punto de entrada para la app y para las pruebas de la dimensiÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â³n aislada.
pub fn register(app: &mut App) {
    scar_core::dimension::add_dimension::<Dim07Plugin>(app);
    Dim07Plugin.build(app);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use scar_core::states::AppState;
    use std::collections::HashSet;
    use std::time::Duration;

    #[derive(Resource, Default)]
    struct RecordedCompletions(Vec<DimensionCompleted>);

    fn record_completions(
        mut reader: MessageReader<DimensionCompleted>,
        mut recorded: ResMut<RecordedCompletions>,
    ) {
        for msg in reader.read() {
            recorded.0.push(msg.clone());
        }
    }

    fn headless_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .add_plugins(AssetPlugin::default())
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_secs_f32(1.0 / 60.0),
            ))
            .init_resource::<PlayerActions>()
            .init_resource::<RecordedCompletions>()
            .add_message::<DimensionCompleted>()
            .init_state::<AppState>()
            .add_sub_state::<InGameState>()
            .add_sub_state::<CurrentDimension>()
            .add_systems(Last, record_completions);
        register(&mut app);
        app
    }

    fn enter_dim07(app: &mut App) {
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
            .set(CurrentDimension::Dim07);
        app.update();
    }

    fn tap_action(app: &mut App, action: PlayerAction) {
        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(action, true);
        app.update();
        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(action, false);
        app.update();
    }

    fn find_winning_actions(initial: &Grid) -> Vec<PlayerAction> {
        const MOVES: [(isize, isize, PlayerAction); 4] = [
            (0, -1, PlayerAction::MoveForward),
            (0, 1, PlayerAction::MoveBack),
            (-1, 0, PlayerAction::MoveLeft),
            (1, 0, PlayerAction::MoveRight),
        ];
        let mut visited = HashSet::new();
        let mut frontier = VecDeque::new();
        visited.insert(initial.clone());
        frontier.push_back((initial.clone(), Vec::new()));

        while let Some((grid, path)) = frontier.pop_front() {
            if grid.is_solved() {
                return path;
            }
            if visited.len() >= SOLVABILITY_MAX_STATES {
                break;
            }
            for &(dx, dy, action) in &MOVES {
                let mut next = grid.clone();
                if next.try_move(dx, dy) && visited.insert(next.clone()) {
                    let mut next_path = path.clone();
                    next_path.push(action);
                    if next.is_solved() {
                        return next_path;
                    }
                    frontier.push_back((next, next_path));
                }
            }
        }
        Vec::new()
    }

    #[test]
    fn entering_spawns_player_crates_walls_goals_and_camera() {
        let mut app = headless_app();
        enter_dim07(&mut app);

        let (crate_count, goal_count, level_name) = {
            let run = app.world().resource::<Dim07Run>();
            (
                run.grid.crate_count(),
                run.grid.goal_count(),
                run.level_name.clone(),
            )
        };
        assert!(!level_name.is_empty());
        assert!(crate_count > 0);
        assert!(goal_count > 0);

        let players = app
            .world_mut()
            .query_filtered::<Entity, With<Dim07Player>>()
            .iter(app.world())
            .count();
        assert_eq!(players, 1);

        let crates = app
            .world_mut()
            .query_filtered::<Entity, With<Dim07Crate>>()
            .iter(app.world())
            .count();
        assert_eq!(crates, crate_count);

        let goals = app
            .world_mut()
            .query_filtered::<Entity, With<Dim07Goal>>()
            .iter(app.world())
            .count();
        assert_eq!(goals, goal_count);

        let walls = app
            .world_mut()
            .query_filtered::<Entity, With<Dim07Wall>>()
            .iter(app.world())
            .count();
        assert!(walls > 0);

        let cameras = app
            .world_mut()
            .query_filtered::<Entity, With<Camera3d>>()
            .iter(app.world())
            .count();
        assert_eq!(cameras, 1);
    }

    #[test]
    fn holding_action_across_frames_moves_only_one_tile() {
        let mut app = headless_app();
        enter_dim07(&mut app);

        let start = app.world().resource::<Dim07Run>().grid.player;

        for _ in 0..3 {
            app.world_mut()
                .resource_mut::<PlayerActions>()
                .set(PlayerAction::MoveRight, true);
            app.update();
        }

        {
            let run = app.world().resource::<Dim07Run>();
            assert_eq!(run.moves, 1);
            assert_eq!(run.grid.player, (start.0 + 1, start.1));
        }

        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(PlayerAction::MoveRight, false);
        app.update();

        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(PlayerAction::MoveRight, true);
        app.update();

        let run = app.world().resource::<Dim07Run>();
        assert_eq!(run.moves, 2);
        assert_eq!(run.grid.player, (start.0 + 2, start.1));
    }

    #[test]
    fn solving_grid_emits_dimension_completed_once() {
        let mut app = headless_app();
        enter_dim07(&mut app);

        let initial_grid = app.world().resource::<Dim07Run>().initial_grid.clone();
        let winning_moves = find_winning_actions(&initial_grid);
        assert!(!winning_moves.is_empty());

        for (idx, action) in winning_moves.iter().copied().enumerate() {
            app.world_mut()
                .resource_mut::<PlayerActions>()
                .set(action, true);
            app.update();

            if idx + 1 == winning_moves.len() {
                assert!(app.world().resource::<Dim07Run>().completed);
                assert_eq!(
                    app.world().resource::<Messages<DimensionCompleted>>().len(),
                    1
                );
            }

            app.world_mut()
                .resource_mut::<PlayerActions>()
                .set(action, false);
            app.update();
        }

        assert!(app.world().resource::<Dim07Run>().completed);
        assert_eq!(app.world().resource::<RecordedCompletions>().0.len(), 1);

        for extra in [
            PlayerAction::MoveLeft,
            PlayerAction::MoveRight,
            PlayerAction::Boost,
        ] {
            tap_action(&mut app, extra);
        }
        app.update();
        app.update();
        app.update();

        assert_eq!(app.world().resource::<RecordedCompletions>().0.len(), 1);
    }

    #[test]
    fn deadlock_push_emits_warning_and_boost_resets_level() {
        let mut app = headless_app();
        enter_dim07(&mut app);

        tap_action(&mut app, PlayerAction::MoveForward);
        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(PlayerAction::MoveRight, true);
        app.update();

        {
            let run = app.world().resource::<Dim07Run>();
            assert!(run.grid.is_crate(5, 2));
            assert!(run.deadlock_warned);
        }
        assert_eq!(
            app.world()
                .resource::<Messages<Dim07DeadlockDetected>>()
                .len(),
            1
        );

        app.world_mut()
            .resource_mut::<PlayerActions>()
            .set(PlayerAction::MoveRight, false);
        app.update();

        tap_action(&mut app, PlayerAction::Boost);

        let run = app.world().resource::<Dim07Run>();
        assert_eq!(run.grid, run.initial_grid);
        assert_eq!(run.moves, 0);
        assert_eq!(run.resets, 1);
        assert!(!run.deadlock_warned);
    }

    #[test]
    fn leaving_dimension_releases_assets_and_despawns_entities() {
        let mut app = headless_app();
        enter_dim07(&mut app);

        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Hub);
        app.update();
        app.update();

        assert!(app.world().get_resource::<Dim07Assets>().is_none());
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<DespawnOnExit<InGameState>>>()
                .iter(app.world())
                .count(),
            0
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<Dim07Player>>()
                .iter(app.world())
                .count(),
            0
        );
        assert_eq!(
            app.world_mut()
                .query_filtered::<Entity, With<Dim07Crate>>()
                .iter(app.world())
                .count(),
            0
        );
    }
}
