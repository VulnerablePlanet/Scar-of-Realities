//! Tests de la UI headless: el HUD reacciona a estados y mensajes, sin GPU.

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use scar_core::input::PlayerActions;
use scar_core::messages::{DimensionCompleted, DockPrompt, EchoUnlocked};
use scar_core::states::{AppState, CurrentDimension, InGameState};
use scar_ui::UiPlugin;
use scar_ui::menus::PauseState;

fn headless_app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(StatesPlugin)
        .init_resource::<Time>()
        .init_resource::<PlayerActions>()
        .add_message::<DimensionCompleted>()
        .add_message::<EchoUnlocked>()
        .add_message::<DockPrompt>()
        .init_state::<AppState>()
        .add_sub_state::<InGameState>()
        .add_sub_state::<CurrentDimension>()
        .add_plugins(UiPlugin);
    app
}

fn goto(app: &mut App, state: AppState) {
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(state);
    app.update();
}

#[test]
fn hud_spawns_and_despawns_with_state() {
    let mut app = headless_app();
    goto(&mut app, AppState::InGame);
    // Un solo nodo con texto de HUD.
    let hud = app
        .world_mut()
        .query_filtered::<Entity, With<Text>>()
        .iter(app.world())
        .count();
    assert!(hud >= 1, "el HUD debe crearse al entrar en InGame");

    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Menu);
    app.update();
    app.update();
    let hud = app
        .world_mut()
        .query_filtered::<Entity, With<Text>>()
        .iter(app.world())
        .count();
    assert_eq!(hud, 0, "el HUD debe despawnearse al salir de InGame");
}

#[test]
fn toast_appears_on_echo_unlocked() {
    let mut app = headless_app();
    goto(&mut app, AppState::InGame);
    app.world_mut().write_message(EchoUnlocked {
        echo: scar_core::messages::EchoId::Dash,
    });
    app.update();
    let toasts = app
        .world_mut()
        .query_filtered::<Entity, With<Text>>()
        .iter(app.world())
        .count();
    assert!(toasts >= 2, "HUD + toast: {toasts}");
}

#[test]
fn pause_toggles_and_freezes_time() {
    use scar_core::input::PlayerAction;

    let mut app = headless_app();
    goto(&mut app, AppState::InGame);
    assert_eq!(
        *app.world().resource::<State<PauseState>>().get(),
        PauseState::Running
    );

    app.world_mut()
        .resource_mut::<PlayerActions>()
        .set(PlayerAction::Pause, true);
    app.update();
    app.world_mut()
        .resource_mut::<PlayerActions>()
        .set(PlayerAction::Pause, false);
    app.update();

    assert_eq!(
        *app.world().resource::<State<PauseState>>().get(),
        PauseState::Paused,
        "Esc debe pausar"
    );
    // El tiempo virtual queda congelado.
    let before = app.world().resource::<Time<Virtual>>().elapsed_secs();
    app.update();
    let after = app.world().resource::<Time<Virtual>>().elapsed_secs();
    assert_eq!(before, after, "con pausa el tiempo virtual no avanza");

    // Y se reanuda.
    app.world_mut()
        .resource_mut::<PlayerActions>()
        .set(PlayerAction::Pause, true);
    app.update();
    app.world_mut()
        .resource_mut::<PlayerActions>()
        .set(PlayerAction::Pause, false);
    app.update();
    assert_eq!(
        *app.world().resource::<State<PauseState>>().get(),
        PauseState::Running
    );
}

#[test]
fn pause_does_not_trigger_outside_in_game() {
    use scar_core::input::PlayerAction;

    let mut app = headless_app();
    goto(&mut app, AppState::Menu);
    app.world_mut()
        .resource_mut::<PlayerActions>()
        .set(PlayerAction::Pause, true);
    app.update();
    assert_eq!(
        *app.world().resource::<State<PauseState>>().get(),
        PauseState::Running,
        "en el menú no se pausa"
    );
}
