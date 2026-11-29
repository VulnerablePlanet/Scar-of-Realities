//! Árbol de estados de la aplicaciÃ³n.
//!
//! ```text
//! AppState (Boot -> Loading -> Menu -> InGame)
//!   â””â”€ InGameState (Hub | Dimension)          [SubStates de AppState]
//!        â””â”€ CurrentDimension (Dim01..Dim10)   [SubStates de InGameState::Dimension]
//! ```
//!
//! Reglas verificadas contra Bevy 0.20.1 (ver tests de `scar_core`):
//! - `OnEnter(variante)` / `OnExit(variante)` son fiables.
//! - `run_if(in_state(..))` adjunto a `OnExit` del estado padre NO es fiable:
//!   la condición se evalúa cuando el estado ya cambió. No usarlo.
//! - Al salir del estado padre, `OnExit` del SubState NO se ejecuta.
//!   Por eso cada dimensión limpia sus recursos en `OnExit(InGameState::Dimension)`
//!   (limpieza) y usa `DespawnOnExit(InGameState::Dimension)` para entidades.

use bevy::prelude::*;

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Boot,
    Loading,
    Menu,
    InGame,
}

#[derive(SubStates, Default, Debug, Clone, PartialEq, Eq, Hash)]
#[source(AppState = AppState::InGame)]
pub enum InGameState {
    #[default]
    Hub,
    Dimension,
}

/// Dimensión activa: existe solo dentro de `InGameState::Dimension`.
///
/// `Ord` es parte del contrato: el progreso guardado usa conjuntos ordenados.
#[derive(SubStates, Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
#[source(InGameState = InGameState::Dimension)]
pub enum CurrentDimension {
    #[default]
    Dim01,
    Dim02,
    Dim03,
    Dim04,
    Dim05,
    Dim06,
    Dim07,
    Dim08,
    Dim09,
    Dim10,
}

impl CurrentDimension {
    pub const ALL: [CurrentDimension; 10] = [
        CurrentDimension::Dim01,
        CurrentDimension::Dim02,
        CurrentDimension::Dim03,
        CurrentDimension::Dim04,
        CurrentDimension::Dim05,
        CurrentDimension::Dim06,
        CurrentDimension::Dim07,
        CurrentDimension::Dim08,
        CurrentDimension::Dim09,
        CurrentDimension::Dim10,
    ];

    pub fn id(self) -> DimensionId {
        match self {
            CurrentDimension::Dim01 => DimensionId::Dim01,
            CurrentDimension::Dim02 => DimensionId::Dim02,
            CurrentDimension::Dim03 => DimensionId::Dim03,
            CurrentDimension::Dim04 => DimensionId::Dim04,
            CurrentDimension::Dim05 => DimensionId::Dim05,
            CurrentDimension::Dim06 => DimensionId::Dim06,
            CurrentDimension::Dim07 => DimensionId::Dim07,
            CurrentDimension::Dim08 => DimensionId::Dim08,
            CurrentDimension::Dim09 => DimensionId::Dim09,
            CurrentDimension::Dim10 => DimensionId::Dim10,
        }
    }
}

/// Identificador estable de dimensión usado en datos (RON), save y UI.
///
/// `serde` es parte de la estabilidad del save: renombrar variantes rompe saves
/// antiguos (se resuelve con una migración, no renombrando).
#[derive(
    Resource, Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub enum DimensionId {
    #[default]
    None,
    Dim01,
    Dim02,
    Dim03,
    Dim04,
    Dim05,
    Dim06,
    Dim07,
    Dim08,
    Dim09,
    Dim10,
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;

    fn headless_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(StatesPlugin)
            .init_state::<AppState>()
            .add_sub_state::<InGameState>()
            .add_sub_state::<CurrentDimension>();
        app
    }

    #[test]
    fn substates_only_exist_inside_parent() {
        let mut app = headless_app();
        app.update();
        assert!(app.world().get_resource::<State<InGameState>>().is_none());
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();
        assert!(app.world().get_resource::<State<InGameState>>().is_some());
        assert!(
            app.world()
                .get_resource::<State<CurrentDimension>>()
                .is_none()
        );
        app.world_mut()
            .resource_mut::<NextState<InGameState>>()
            .set(InGameState::Dimension);
        app.update();
        assert!(
            app.world()
                .get_resource::<State<CurrentDimension>>()
                .is_some()
        );
    }

    #[test]
    fn current_dimension_maps_to_stable_id() {
        for dimension in CurrentDimension::ALL {
            assert_ne!(dimension.id(), DimensionId::None);
        }
    }
}
