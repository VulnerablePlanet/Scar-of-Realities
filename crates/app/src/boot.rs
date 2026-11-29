//! Transiciones de arranque: `Boot -> Menu -> InGame(Hub)` (o `Loading` si hay assets previos).

use bevy::prelude::*;
use scar_core::states::AppState;

/// Gestiona la transición inicial desde `AppState::Boot` hacia el menú principal.
pub struct BootPlugin;

impl Plugin for BootPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, enter_main_menu);
    }
}

fn enter_main_menu(mut app_state: ResMut<NextState<AppState>>) {
    app_state.set(AppState::Menu);
}
