//! Dimensión 07: puzle deslizante discreto (kit de puzle).
//!
//! Contrato de dimensión (ver `scar_core::dimension`):
//! - sistemas filtrados por `in_state(CurrentDimension::Dim07)`,
//! - assets en `OnEnter` dentro de `DimensionLifecycle::Load`,
//! - entidades con `DespawnOnExit(InGameState::Dimension)`,
//! - al completar se emite `DimensionCompleted` una sola vez.
//!
//! Mecánica: el jugador se desplaza por una rejilla discreta empujando cajas
//! hacia las metas. Las entradas se leen por flanco ascendente sobre
//! [`PlayerActions`] y se encolan para consumir como máximo una orden por tick
//! fijo. Si un empuje deja el puzle sin solución acotada, se avisa una vez con
//! [`Dim07DeadlockDetected`], la acción `Boost` reinicia el tablero y
//! `TurnRight` avanza cíclicamente al siguiente nivel del catálogo.

pub mod level;

use bevy::prelude::*;
use scar_core::dimension::{Dimension, DimensionLifecycle, DimensionRoot};
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::messages::DimensionCompleted;
use scar_core::plugins::add_shared_plugin;
use scar_core::states::{CurrentDimension, InGameState};
use scar_kit_puzzle::{Grid, PuzzleKitPlugin};
use std::collections::VecDeque;

/// Tamaño en unidades de mundo de cada casilla de la rejilla.
pub const TILE_SIZE: f32 = 2.0;

/// Límite de estados explorados para detectar bloqueos irreversibles.
pub const SOLVABILITY_MAX_STATES: usize = 10_000;

const CRATE_HEIGHT_Y: f32 = TILE_SIZE * 0.39;
const PLAYER_HEIGHT_Y: f32 = 0.9;
const GOAL_HEIGHT_Y: f32 = 0.05;
const WALL_HEIGHT_Y: f32 = TILE_SIZE * 0.5;

// Se elige `PlayerAction::TurnRight` (tecla `E` por defecto) para avanzar
// cíclicamente de nivel porque no se usa para desplazar al jugador en la rejilla
// y evita colisiones con `Boost` (reinicio, `ShiftLeft`), `Interact` (`Enter`),
// `Pause` (`Escape` / `P`) y `Shoot` (`Space`).
const DISCRETE_ACTIONS: [(PlayerAction, u8, Dim07Command); 7] = [
    (PlayerAction::MoveForward, 1 << 0, Dim07Command::Move(0, -1)),
    (PlayerAction::MoveBack, 1 << 1, Dim07Command::Move(0, 1)),
    (PlayerAction::MoveLeft, 1 << 2, Dim07Command::Move(-1, 0)),
    (PlayerAction::MoveRight, 1 << 3, Dim07Command::Move(1, 0)),
    (PlayerAction::Boost, 1 << 4, Dim07Command::Reset),
    (PlayerAction::TurnRight, 1 << 5, Dim07Command::NextLevel),
    (PlayerAction::Shoot, 1 << 6, Dim07Command::Undo),
];

/// Convierte coordenadas de rejilla `(x, y)` a posición 3D centrada en `(0.0, height_y, 0.0)`.
pub fn grid_to_world(grid: &Grid, x: usize, y: usize, height_y: f32) -> Vec3 {
    let half_w = grid.width.saturating_sub(1) as f32 * 0.5;
    let half_h = grid.height.saturating_sub(1) as f32 * 0.5;
    let world_x = (x as f32 - half_w) * TILE_SIZE;
    let world_z = (y as f32 - half_h) * TILE_SIZE;
    Vec3::new(world_x, height_y, world_z)
}

/// Plugin principal de la dimensión 07.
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

/// Marcador interno para las entidades del tablero regenerables al cambiar de nivel.
#[derive(Component, Debug, Default)]
struct Dim07BoardEntity;

/// Handles fuertes de la dimensión: el contrato los suelta al salir.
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

/// Estado lógico de la partida actual en la dimensión 07.
#[derive(Resource, Debug, Default)]
pub struct Dim07Run {
    pub level_index: usize,
    pub level_name: String,
    pub initial_grid: Grid,
    pub grid: Grid,
    pub moves: u32,
    pub resets: u32,
    pub completed: bool,
    pub deadlock_warned: bool,
    /// Estados previos para deshacer (acotado a [`MAX_UNDO`]).
    pub history: Vec<Grid>,
    completion_emitted: bool,
}

/// Profundidad máxima del historial de deshacer.
pub const MAX_UNDO: usize = 128;

/// Orden discreta encolada para el siguiente tick fijo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dim07Command {
    Move(isize, isize),
    Reset,
    NextLevel,
    Undo,
}

/// Cola de órdenes discretas con detección de flanco ascendente por acción.
#[derive(Resource, Debug, Default)]
pub struct Dim07InputQueue {
    pending: VecDeque<Dim07Command>,
    prev_pressed: u8,
}

impl Dim07InputQueue {
    /// Inicializa la máscara previa con las acciones ya pulsadas al entrar,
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

    /// Cantidad de órdenes pendientes en cola.
    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }
}

fn spawn_board_entities(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    assets: &mut Dim07Assets,
    grid: &Grid,
) {
    let (
        Some(wall_mesh),
        Some(crate_mesh),
        Some(goal_mesh),
        Some(player_mesh),
        Some(floor_material),
        Some(wall_material),
        Some(crate_material),
        Some(crate_on_goal_material),
        Some(goal_material),
        Some(player_material),
    ) = (
        assets.wall_mesh.clone(),
        assets.crate_mesh.clone(),
        assets.goal_mesh.clone(),
        assets.player_mesh.clone(),
        assets.floor_material.clone(),
        assets.wall_material.clone(),
        assets.crate_material.clone(),
        assets.crate_on_goal_material.clone(),
        assets.goal_material.clone(),
        assets.player_material.clone(),
    )
    else {
        tracing::warn!("faltan assets fijos de Dim07 para regenerar el tablero");
        return;
    };

    let floor_width = grid.width.max(1) as f32 * TILE_SIZE;
    let floor_depth = grid.height.max(1) as f32 * TILE_SIZE;
    let floor_mesh = meshes.add(Plane3d::default().mesh().size(floor_width, floor_depth));
    assets.floor_mesh = Some(floor_mesh.clone());

    commands.spawn((
        Name::new("dim_07_floor"),
        Dim07BoardEntity,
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
                    Dim07BoardEntity,
                    Dim07Wall { cell: (x, y) },
                    Mesh3d(wall_mesh.clone()),
                    MeshMaterial3d(wall_material.clone()),
                    Transform::from_translation(grid_to_world(grid, x, y, WALL_HEIGHT_Y)),
                    DespawnOnExit(InGameState::Dimension),
                ));
            }
            if grid.is_goal(x, y) {
                commands.spawn((
                    Name::new(format!("dim_07_goal_{x}_{y}")),
                    Dim07BoardEntity,
                    Dim07Goal { cell: (x, y) },
                    Mesh3d(goal_mesh.clone()),
                    MeshMaterial3d(goal_material.clone()),
                    Transform::from_translation(grid_to_world(grid, x, y, GOAL_HEIGHT_Y)),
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
                    Dim07BoardEntity,
                    Dim07Crate { cell: (x, y) },
                    Mesh3d(crate_mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::from_translation(grid_to_world(grid, x, y, CRATE_HEIGHT_Y)),
                    DespawnOnExit(InGameState::Dimension),
                ));
            }
        }
    }

    let (px, py) = grid.player;
    commands.spawn((
        Name::new("dim_07_player"),
        Dim07BoardEntity,
        Dim07Player,
        Mesh3d(player_mesh),
        MeshMaterial3d(player_material),
        Transform::from_translation(grid_to_world(grid, px, py, PLAYER_HEIGHT_Y)),
        DespawnOnExit(InGameState::Dimension),
    ));
}

#[expect(
    clippy::too_many_arguments,
    reason = "sistema Bevy: cada parametro es un recurso o query distinto"
)]
fn spawn_dim07(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut assets: ResMut<Dim07Assets>,
    mut run: ResMut<Dim07Run>,
    mut input_queue: ResMut<Dim07InputQueue>,
    actions: Option<Res<PlayerActions>>,
) {
    // Arte: textura pictórica del proyecto (opcional si no hay Assets<Image>).
    let painterly =
        scar_art_style::procedural::optional_painterly_texture(images.as_deref_mut(), 77);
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
        base_color_texture: painterly.clone(),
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

    assets.wall_mesh = Some(wall_mesh);
    assets.crate_mesh = Some(crate_mesh);
    assets.goal_mesh = Some(goal_mesh);
    assets.player_mesh = Some(player_mesh);
    assets.floor_material = Some(floor_material);
    assets.wall_material = Some(wall_material);
    assets.crate_material = Some(crate_material);
    assets.crate_on_goal_material = Some(crate_on_goal_material);
    assets.goal_material = Some(goal_material);
    assets.player_material = Some(player_material);

    let (loaded_level, grid) = match level::load_level_by_index(0) {
        Ok(loaded) => loaded,
        Err(err) => {
            tracing::error!("no se pudo cargar el nivel inicial de Dim07: {err}");
            *run = Dim07Run::default();
            return;
        }
    };

    *run = Dim07Run {
        level_index: 0,
        level_name: loaded_level.name,
        initial_grid: grid.clone(),
        grid: grid.clone(),
        moves: 0,
        resets: 0,
        completed: false,
        deadlock_warned: false,
        history: Vec::new(),
        completion_emitted: false,
    };

    spawn_board_entities(&mut commands, &mut meshes, &mut assets, &grid);
}

/// Captura flancos ascendentes de [`PlayerActions`] antes del bucle fijo.
fn dim07_latch_input(
    actions: Option<Res<PlayerActions>>,
    time: Option<Res<Time<Virtual>>>,
    mut queue: ResMut<Dim07InputQueue>,
) {
    let Some(actions) = actions else {
        return;
    };
    let paused = time.as_deref().is_some_and(Time::<Virtual>::is_paused);
    let mut current_pressed = 0u8;
    for &(action, bit, command) in &DISCRETE_ACTIONS {
        if actions.pressed(action) {
            current_pressed |= bit;
            if !paused && queue.prev_pressed & bit == 0 {
                queue.pending.push_back(command);
            }
        }
    }
    queue.prev_pressed = current_pressed;
}

#[derive(bevy::ecs::system::SystemParam)]
struct Dim07StepParams<'w, 's> {
    commands: Commands<'w, 's>,
    queue: ResMut<'w, Dim07InputQueue>,
    run: ResMut<'w, Dim07Run>,
    meshes: Option<ResMut<'w, Assets<Mesh>>>,
    assets: Option<ResMut<'w, Dim07Assets>>,
    board_entities: Query<'w, 's, Entity, With<Dim07BoardEntity>>,
    player_query: Query<'w, 's, &'static mut Transform, (With<Dim07Player>, Without<Dim07Crate>)>,
    crate_query: Query<
        'w,
        's,
        (
            &'static mut Dim07Crate,
            &'static mut Transform,
            &'static mut MeshMaterial3d<StandardMaterial>,
        ),
        Without<Dim07Player>,
    >,
    completed_writer: MessageWriter<'w, DimensionCompleted>,
    deadlock_writer: MessageWriter<'w, Dim07DeadlockDetected>,
}

/// Consume como máximo una orden discreta por tick fijo y sincroniza la escena.
fn dim07_step_grid(mut params: Dim07StepParams) {
    let Some(command) = params.queue.pending.pop_front() else {
        return;
    };

    match command {
        Dim07Command::NextLevel => {
            let next_index = (params.run.level_index + 1) % level::LEVEL_COUNT;
            let (loaded_level, grid) = match level::load_level_by_index(next_index) {
                Ok(loaded) => loaded,
                Err(err) => {
                    tracing::error!(
                        level_index = next_index,
                        error = %err,
                        "no se pudo cargar el siguiente nivel de Dim07"
                    );
                    return;
                }
            };

            for entity in &params.board_entities {
                params.commands.entity(entity).despawn();
            }

            params
                .queue
                .pending
                .retain(|cmd| matches!(cmd, Dim07Command::NextLevel));

            params.run.level_index = next_index;
            params.run.level_name = loaded_level.name;
            params.run.initial_grid = grid.clone();
            params.run.grid = grid;
            params.run.moves = 0;
            params.run.resets = 0;
            params.run.completed = false;
            params.run.deadlock_warned = false;
            params.run.history.clear();

            if let (Some(meshes), Some(assets)) =
                (params.meshes.as_deref_mut(), params.assets.as_deref_mut())
            {
                spawn_board_entities(&mut params.commands, meshes, assets, &params.run.grid);
            }

            tracing::info!(
                level_index = params.run.level_index,
                level_name = %params.run.level_name,
                "Nivel de Dim07 cambiado cíclicamente"
            );
        }
        Dim07Command::Undo => {
            let Some(previous) = params.run.history.pop() else {
                return;
            };
            params.run.grid = previous;
            params.run.moves = params.run.moves.saturating_sub(1);
            params.run.completed = false;
            params.run.deadlock_warned = false;
            sync_board_to_grid(&mut params);
        }
        Dim07Command::Reset | Dim07Command::Move(_, _) if params.run.completed => {
            params.queue.pending.clear();
        }
        Dim07Command::Reset => {
            params.run.grid = params.run.initial_grid.clone();
            params.run.moves = 0;
            params.run.resets = params.run.resets.saturating_add(1);
            params.run.deadlock_warned = false;
            params.run.history.clear();
            sync_board_to_grid(&mut params);
            tracing::info!(
                resets = params.run.resets,
                "Tablero de Dim07 reiniciado por el jugador"
            );
        }
        Dim07Command::Move(dx, dy) => {
            let before = params.run.grid.clone();
            if !params.run.grid.try_move(dx, dy) {
                return;
            }
            // Historial acotado: el más antiguo se descarta.
            params.run.history.push(before);
            if params.run.history.len() > MAX_UNDO {
                params.run.history.remove(0);
            }

            params.run.moves = params.run.moves.saturating_add(1);
            let new_player = params.run.grid.player;
            if let Ok(mut player_tf) = params.player_query.single_mut() {
                player_tf.translation = grid_to_world(
                    &params.run.grid,
                    new_player.0,
                    new_player.1,
                    PLAYER_HEIGHT_Y,
                );
            }

            let mut crate_moved = false;
            for (mut crate_comp, mut crate_tf, mut crate_mat) in &mut params.crate_query {
                if crate_comp.cell == new_player {
                    if let (Ok(bx), Ok(by)) = (
                        usize::try_from(new_player.0 as isize + dx),
                        usize::try_from(new_player.1 as isize + dy),
                    ) && params.run.grid.is_crate(bx, by)
                    {
                        crate_comp.cell = (bx, by);
                        crate_tf.translation =
                            grid_to_world(&params.run.grid, bx, by, CRATE_HEIGHT_Y);
                        if let Some(assets_ref) = params.assets.as_deref() {
                            update_crate_material(
                                &params.run.grid,
                                bx,
                                by,
                                assets_ref,
                                &mut crate_mat,
                            );
                        }
                        crate_moved = true;
                    }
                    break;
                }
            }

            if params.run.grid.is_solved() {
                params.run.completed = true;
                params.run.deadlock_warned = false;
                if !params.run.completion_emitted {
                    params.run.completion_emitted = true;
                    params.completed_writer.write(DimensionCompleted {
                        dimension: CurrentDimension::Dim07,
                        success: true,
                    });
                }
            } else if crate_moved
                && !params.run.deadlock_warned
                && !params.run.grid.is_solvable(SOLVABILITY_MAX_STATES)
            {
                params.run.deadlock_warned = true;
                tracing::warn!(
                    moves = params.run.moves,
                    player = ?params.run.grid.player,
                    "bloqueo irreversible detectado en Dim07"
                );
                params.deadlock_writer.write(Dim07DeadlockDetected {
                    moves: params.run.moves,
                    player: params.run.grid.player,
                });
            }
        }
    }
}

/// Recoloca jugador y cajas para que coincidan con la rejilla actual.
///
/// Lo usan reinicio y deshacer: duplicar la lógica dejaría los dos caminos
/// desincronizados en cuanto cambie el render del tablero.
fn sync_board_to_grid(params: &mut Dim07StepParams) {
    let (px, py) = params.run.grid.player;
    if let Ok(mut player_tf) = params.player_query.single_mut() {
        player_tf.translation = grid_to_world(&params.run.grid, px, py, PLAYER_HEIGHT_Y);
    }

    let mut crate_cells = Vec::with_capacity(params.run.grid.crate_count());
    for y in 0..params.run.grid.height {
        for x in 0..params.run.grid.width {
            if params.run.grid.is_crate(x, y) {
                crate_cells.push((x, y));
            }
        }
    }

    for ((mut crate_comp, mut crate_tf, mut crate_mat), (cx, cy)) in
        params.crate_query.iter_mut().zip(crate_cells)
    {
        crate_comp.cell = (cx, cy);
        crate_tf.translation = grid_to_world(&params.run.grid, cx, cy, CRATE_HEIGHT_Y);
        if let Some(assets_ref) = params.assets.as_deref() {
            update_crate_material(&params.run.grid, cx, cy, assets_ref, &mut crate_mat);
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

/// Punto de entrada para la app y para las pruebas de la dimensión aislada.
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

    #[test]
    fn turn_right_cycles_all_levels_and_resets_board() {
        let mut app = headless_app();
        enter_dim07(&mut app);

        {
            let run = app.world().resource::<Dim07Run>();
            assert_eq!(run.level_index, 0);
            assert_eq!(run.level_name, level::DEFAULT_LEVEL_NAME);
            assert_eq!(run.grid.crate_count(), 2);
            assert_eq!(run.grid.goal_count(), 2);
        }

        tap_action(&mut app, PlayerAction::MoveRight);
        assert_eq!(app.world().resource::<Dim07Run>().moves, 1);

        let expected_cycle = [
            (1usize, "Sendero del Lienzo", 1usize, 1usize),
            (2, "Pasillos de Tinta", 2, 2),
            (3, "Cámara de Tres Trazos", 3, 3),
            (0, level::DEFAULT_LEVEL_NAME, 2, 2),
        ];

        for (expected_index, expected_name, expected_crates, expected_goals) in expected_cycle {
            tap_action(&mut app, PlayerAction::TurnRight);

            {
                let run = app.world().resource::<Dim07Run>();
                assert_eq!(run.level_index, expected_index);
                assert_eq!(run.level_name, expected_name);
                assert_eq!(run.moves, 0);
                assert_eq!(run.resets, 0);
                assert!(!run.deadlock_warned);
                assert!(!run.completed);
                assert_eq!(run.grid.crate_count(), expected_crates);
                assert_eq!(run.grid.goal_count(), expected_goals);
            }

            let crate_entities = app
                .world_mut()
                .query_filtered::<Entity, With<Dim07Crate>>()
                .iter(app.world())
                .count();
            assert_eq!(crate_entities, expected_crates);

            let goal_entities = app
                .world_mut()
                .query_filtered::<Entity, With<Dim07Goal>>()
                .iter(app.world())
                .count();
            assert_eq!(goal_entities, expected_goals);

            let player_entities = app
                .world_mut()
                .query_filtered::<Entity, With<Dim07Player>>()
                .iter(app.world())
                .count();
            assert_eq!(player_entities, 1);
        }
    }

    #[test]
    fn cycled_level_can_be_solved_and_emits_single_completion() {
        let mut app = headless_app();
        enter_dim07(&mut app);

        tap_action(&mut app, PlayerAction::TurnRight);

        let initial_grid = {
            let run = app.world().resource::<Dim07Run>();
            assert_eq!(run.level_index, 1);
            run.initial_grid.clone()
        };

        let winning_moves = find_winning_actions(&initial_grid);
        assert!(
            !winning_moves.is_empty(),
            "el nivel 2 debe tener una secuencia ganadora"
        );

        for action in winning_moves {
            tap_action(&mut app, action);
        }

        assert!(app.world().resource::<Dim07Run>().completed);
        assert_eq!(app.world().resource::<RecordedCompletions>().0.len(), 1);
    }

    #[test]
    fn undo_restores_previous_state_and_stops_at_initial() {
        let mut app = headless_app();
        enter_dim07(&mut app);

        let initial = app.world().resource::<Dim07Run>().grid.clone();
        tap_action(&mut app, PlayerAction::MoveRight);
        {
            let run = app.world().resource::<Dim07Run>();
            assert_eq!(run.moves, 1);
            assert_ne!(run.grid, initial, "el movimiento cambió la rejilla");
            assert_eq!(run.history.len(), 1);
        }

        tap_action(&mut app, PlayerAction::Shoot);
        {
            let run = app.world().resource::<Dim07Run>();
            assert_eq!(run.grid, initial, "deshacer vuelve al estado inicial");
            assert_eq!(run.moves, 0, "el contador de movimientos también");
            assert!(run.history.is_empty());
        }

        // Deshacer sin historial no rompe nada.
        tap_action(&mut app, PlayerAction::Shoot);
        assert_eq!(app.world().resource::<Dim07Run>().grid, initial);
    }

    #[test]
    fn reset_clears_undo_history() {
        let mut app = headless_app();
        enter_dim07(&mut app);
        tap_action(&mut app, PlayerAction::MoveRight);
        assert_eq!(app.world().resource::<Dim07Run>().history.len(), 1);
        tap_action(&mut app, PlayerAction::Boost);
        assert!(app.world().resource::<Dim07Run>().history.is_empty());
    }
}
