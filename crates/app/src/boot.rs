//! Transiciones de arranque: Boot -> Menu (o Loading si hay assets que cargar).
//!
//! Fase 0: arranca directo al Hub para que el binario sea ejecutable de punta a punta.

use bevy::prelude::*;
use scar_core::states::{AppState, InGameState};

pub struct BootPlugin;

impl Plugin for BootPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, start_game);
    }
}

fn start_game(
    mut app_state: ResMut<NextState<AppState>>,
    mut game_state: ResMut<NextState<InGameState>>,
) {
    // Fase 0/Fase 1: sin menús todavía; el Hub es la primera pantalla jugable.
    app_state.set(AppState::InGame);
    game_state.set(InGameState::Hub);
}
