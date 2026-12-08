//! Kit reutilizable de puzle: rejilla deslizante, canales de interruptores y puertas.
//!
//! Un kit no conoce dimensiones concretas: expone componentes y sistemas que
//! cada dimensión compone. Depende solo de `scar_core`.
//!
//! Dos mecánicas comparten este kit:
//! - Placas/interruptores que abren puertas (dimensión 2).
//! - Rejilla de puzle deslizante con comprobación de solubilidad (dimensión 7).
//!
//! Contrato: una dimensión no puede dar la victoria sin comprobar que el estado
//! es válido: [`Grid::is_solved`] y [`Grid::is_solvable`] existen para eso.

use bevy::prelude::*;
use scar_core::states::CurrentDimension;
use std::collections::{BTreeSet, HashSet, VecDeque};

// ------------------------- Puertas y placas ---------------------------

/// Una puerta que se abre cuando todas sus placas asociadas están activas.
#[derive(Component, Debug)]
pub struct Door {
    /// Identificador que comparten puerta y placas.
    pub channel: u32,
    /// Si la puerta está abierta.
    pub open: bool,
}

/// Placa o interruptor activable por el jugador.
#[derive(Component, Debug)]
pub struct Switch {
    pub channel: u32,
    pub active: bool,
}

/// Estado agregado de un canal: placas activas de las totales.
#[derive(Resource, Debug, Default)]
pub struct ChannelStates {
    channels: std::collections::BTreeMap<u32, (u32, u32)>, // (activas, totales)
}

impl ChannelStates {
    /// Declara que existe una placa más en el canal.
    pub fn register(&mut self, channel: u32) {
        let entry = self.channels.entry(channel).or_insert((0, 0));
        entry.1 += 1;
    }

    /// Actualiza el estado de una placa del canal y devuelve si el canal quedó completo.
    pub fn set(&mut self, channel: u32, active: bool) -> bool {
        let Some(entry) = self.channels.get_mut(&channel) else {
            return false;
        };
        if active {
            entry.0 = (entry.0 + 1).min(entry.1);
        } else {
            entry.0 = entry.0.saturating_sub(1);
        }
        self.is_complete(channel)
    }

    pub fn is_complete(&self, channel: u32) -> bool {
        self.channels
            .get(&channel)
            .is_some_and(|(active, total)| *total > 0 && active == total)
    }

    pub fn clear(&mut self) {
        self.channels.clear();
    }
}

// ------------------------- Rejilla de puzle ---------------------------

/// Rejilla de puzle deslizante (estilo Sokoban), como datos puros.
///
/// Muros, metas, cajas y jugador son campos separados: así una meta sigue
/// contando aunque tenga una caja encima. Es independiente del ECS para poder
/// testearla y cargar niveles desde RON.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
    walls: BTreeSet<(usize, usize)>,
    goals: BTreeSet<(usize, usize)>,
    crates: BTreeSet<(usize, usize)>,
    pub player: (usize, usize),
}

impl Grid {
    /// Construye una rejilla desde un mapa ASCII:
    /// `#` muro, `.` o espacio suelo, `G` meta, `S` jugador, `C` caja.
    pub fn from_ascii(map: &str) -> Result<Self, GridError> {
        let rows: Vec<&str> = map
            .lines()
            .map(str::trim_end)
            .filter(|line| !line.is_empty())
            .collect();
        if rows.is_empty() {
            return Err(GridError::Empty);
        }
        let width = rows
            .iter()
            .map(|row| row.chars().count())
            .max()
            .unwrap_or(0);
        let height = rows.len();
        let mut grid = Grid {
            width,
            height,
            ..Default::default()
        };
        let mut player = None;
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                match ch {
                    '#' => {
                        grid.walls.insert((x, y));
                    }
                    'G' => {
                        grid.goals.insert((x, y));
                    }
                    'C' => {
                        grid.crates.insert((x, y));
                    }
                    'S' => player = Some((x, y)),
                    '.' | ' ' => {}
                    other => return Err(GridError::UnknownChar(other)),
                }
            }
        }
        grid.player = player.ok_or(GridError::NoPlayer)?;
        if grid.goals.is_empty() {
            return Err(GridError::NoGoal);
        }
        if grid.crates.len() > grid.goals.len() {
            return Err(GridError::MoreCratesThanGoals);
        }
        Ok(grid)
    }

    pub fn is_wall(&self, x: usize, y: usize) -> bool {
        x >= self.width || y >= self.height || self.walls.contains(&(x, y))
    }

    pub fn is_goal(&self, x: usize, y: usize) -> bool {
        self.goals.contains(&(x, y))
    }

    pub fn is_crate(&self, x: usize, y: usize) -> bool {
        self.crates.contains(&(x, y))
    }

    pub fn crate_count(&self) -> usize {
        self.crates.len()
    }

    pub fn goal_count(&self) -> usize {
        self.goals.len()
    }

    /// Todas las cajas están sobre metas.
    pub fn is_solved(&self) -> bool {
        !self.crates.is_empty() && self.crates.iter().all(|pos| self.goals.contains(pos))
    }

    fn can_stand(&self, x: isize, y: isize) -> Option<(usize, usize)> {
        let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        (!self.is_wall(x, y)).then_some((x, y))
    }

    /// Intenta mover al jugador una casilla, empujando una caja si hace falta.
    pub fn try_move(&mut self, dx: isize, dy: isize) -> bool {
        let (px, py) = (self.player.0 as isize, self.player.1 as isize);
        let Some(target) = self.can_stand(px + dx, py + dy) else {
            return false;
        };
        if self.crates.contains(&target) {
            // Empujar: la casilla siguiente a la caja debe estar libre.
            let Some(beyond) = self.can_stand(px + 2 * dx, py + 2 * dy) else {
                return false;
            };
            if self.crates.contains(&beyond) {
                return false;
            }
            self.crates.remove(&target);
            self.crates.insert(beyond);
        }
        self.player = target;
        true
    }

    /// Comprueba que el puzle es resoluble desde el estado actual con una
    /// búsqueda en anchura acotada (determinista y suficiente para puzles pequeños).
    pub fn is_solvable(&self, max_states: usize) -> bool {
        if self.is_solved() {
            return true;
        }
        let mut visited: HashSet<Grid> = HashSet::new();
        let mut frontier: VecDeque<Grid> = VecDeque::new();
        frontier.push_back(self.clone());
        visited.insert(self.clone());
        while let Some(grid) = frontier.pop_front() {
            if visited.len() > max_states {
                return false;
            }
            for (dx, dy) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)] {
                let mut next = grid.clone();
                if next.try_move(dx, dy) && !visited.contains(&next) {
                    if next.is_solved() {
                        return true;
                    }
                    visited.insert(next.clone());
                    frontier.push_back(next);
                }
            }
        }
        false
    }
}

/// Errores al cargar una rejilla.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum GridError {
    #[error("el mapa está vacío")]
    Empty,
    #[error("el mapa no tiene jugador ('S')")]
    NoPlayer,
    #[error("el mapa no tiene meta ('G')")]
    NoGoal,
    #[error("hay más cajas que metas")]
    MoreCratesThanGoals,
    #[error("carácter desconocido en el mapa: {0:?}")]
    UnknownChar(char),
}

// ------------------------------ Plugin --------------------------------

/// Plugin del kit, atado al estado de una dimensión.
///
/// Es idempotente: dos dimensiones pueden usarlo (dim 2 y dim 7) y solo se
/// instala una vez. Sin esto, Bevy panickea con "plugin was already added".
pub struct PuzzleKitPlugin {
    pub state: CurrentDimension,
}

impl PuzzleKitPlugin {
    pub fn for_dimension(state: CurrentDimension) -> Self {
        Self { state }
    }
}

impl Plugin for PuzzleKitPlugin {
    fn build(&self, app: &mut App) {
        let _state = self.state;
        if app.world().contains_resource::<ChannelStates>() {
            // Un segundo registro no aporta nada: el estado del kit es global
            // y cada dimensión limpia lo suyo al entrar y salir.
            return;
        }
        app.init_resource::<ChannelStates>();
    }
}

impl scar_core::plugins::SharedKitPlugin for PuzzleKitPlugin {
    fn register_systems(&self, _app: &mut App) {
        // El kit de puzle no tiene sistemas de ECS: son datos puros.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nivel resoluble: el jugador (2,1) empuja la caja (2,2) hacia la meta (2,3).
    const LEVEL: &str = "\
######
#.S..#
#.C..#
#.G..#
######
";

    #[test]
    fn parses_ascii_map() {
        let grid = Grid::from_ascii(LEVEL).unwrap();
        assert_eq!(grid.width, 6);
        assert_eq!(grid.height, 5);
        assert_eq!(grid.player, (2, 1));
        assert!(grid.is_crate(2, 2));
        assert!(grid.is_goal(2, 3));
    }

    #[test]
    fn rejects_invalid_maps() {
        assert_eq!(Grid::from_ascii(""), Err(GridError::Empty));
        assert_eq!(
            Grid::from_ascii("#####\n#.G.#\n#####"),
            Err(GridError::NoPlayer)
        );
        assert_eq!(
            Grid::from_ascii("#####\n#.S.#\n#####"),
            Err(GridError::NoGoal)
        );
        assert_eq!(
            Grid::from_ascii("#####\n#SCC#\n#.G.#\n#####"),
            Err(GridError::MoreCratesThanGoals)
        );
        assert_eq!(
            Grid::from_ascii("#####\n#SX.#\n#.G.#\n#####"),
            Err(GridError::UnknownChar('X'))
        );
    }

    #[test]
    fn player_cannot_walk_through_walls() {
        let mut grid = Grid::from_ascii(LEVEL).unwrap();
        // En el nivel, la columna 0 es muro en todas las filas jugables.
        grid.player = (1, 1);
        assert!(!grid.try_move(-1, 0), "a la izquierda hay muro");
        assert_eq!(grid.player, (1, 1));
    }

    #[test]
    fn pushing_crate_into_goal_solves() {
        let mut grid = Grid::from_ascii(LEVEL).unwrap();
        assert!(!grid.is_solved());
        assert!(grid.try_move(0, 1), "empuja la caja hacia abajo");
        assert!(grid.is_solved());
    }

    #[test]
    fn crate_cannot_be_pushed_into_wall() {
        let map = "\
######
#SC.##
#G####
######
";
        let mut grid = Grid::from_ascii(map).unwrap();
        // Caja en (2,1); a su derecha hay suelo (3,1), así que se empuja.
        assert!(grid.try_move(1, 0));
        // Ahora la caja está en (3,1) y a su derecha (4,1) es muro.
        assert!(!grid.try_move(1, 0), "a la derecha de la caja hay muro");
    }

    #[test]
    fn solvability_detects_unsolvable_level() {
        // La caja está pegada a la pared y solo se puede empujar lejos de la meta.
        let map = "\
#####
#CS.#
#.G##
#####
";
        let grid = Grid::from_ascii(map).unwrap();
        assert!(!grid.is_solvable(50_000));
    }

    #[test]
    fn solvability_accepts_solvable_level() {
        let grid = Grid::from_ascii(LEVEL).unwrap();
        assert!(grid.is_solvable(50_000));
    }

    #[test]
    fn channel_opens_door_only_when_all_switches_are_active() {
        let mut channels = ChannelStates::default();
        channels.register(1);
        channels.register(1);
        assert!(!channels.set(1, true));
        assert!(channels.set(1, true), "con las dos placas activas");
        assert!(!channels.set(1, false));
        assert!(!channels.is_complete(1));
    }

    #[test]
    fn unknown_channel_never_completes() {
        let mut channels = ChannelStates::default();
        assert!(!channels.set(9, true));
        assert!(!channels.is_complete(9));
    }
}
