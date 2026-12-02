//! Tests de integración headless del flujo Boot -> Menu -> InGame(Hub) y pausa.

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use scar_app::boot::BootPlugin;
use scar_core::CorePlugin;
use scar_core::input::{PlayerAction, default_binding};
use scar_core::messages::DimensionCompleted;
use scar_core::states::{AppState, CurrentDimension, DimensionId, InGameState};
use scar_save::{SaveData, SavePlugin, SaveSettings, write_save};
use scar_ui::UiPlugin;
use scar_ui::menus::{MainMenuOption, PauseState};
use std::time::Duration;

fn temp_save_dir(suffix: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "scar_menu_boot_test_{}_{}_{}",
        std::process::id(),
        suffix,
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ))
}

fn boot_test_app(save_dir: std::path::PathBuf) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(StatesPlugin)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_secs_f32(1.0 / 60.0),
        ))
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(SaveSettings {
            directory: save_dir,
            ..Default::default()
        })
        .add_plugins(CorePlugin)
        .add_plugins(SavePlugin)
        .add_plugins(UiPlugin)
        .add_plugins(BootPlugin);
    app
}

fn tap_action(app: &mut App, action: PlayerAction) {
    let key = default_binding(action)[0];
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .release(key);
    app.update();
}

#[test]
fn boot_starts_in_menu_without_continue_and_play_enters_hub() {
    let dir = temp_save_dir("fresh");
    let mut app = boot_test_app(dir.clone());
    app.update();

    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Menu
    );

    let options: Vec<MainMenuOption> = app
        .world_mut()
        .query::<&MainMenuOption>()
        .iter(app.world())
        .copied()
        .collect();
    assert_eq!(
        options,
        vec![
            MainMenuOption::Play,
            MainMenuOption::Settings,
            MainMenuOption::Quit
        ]
    );

    tap_action(&mut app, PlayerAction::Interact);

    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::InGame
    );
    assert_eq!(
        *app.world().resource::<State<InGameState>>().get(),
        InGameState::Hub
    );

    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn boot_with_existing_current_save_displays_continue() {
    let dir = temp_save_dir("with_save");
    let settings = SaveSettings {
        directory: dir.clone(),
        ..Default::default()
    };
    let mut save = SaveData::default();
    save.dimension_mut(DimensionId::Dim01).completed = true;
    write_save(&settings, &save).expect("escritura de save de prueba");

    let mut app = boot_test_app(dir.clone());
    app.update();
    app.update();

    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Menu
    );
    let options: Vec<MainMenuOption> = app
        .world_mut()
        .query::<&MainMenuOption>()
        .iter(app.world())
        .copied()
        .collect();
    assert!(
        options.contains(&MainMenuOption::Continue),
        "con save cargado debe mostrarse Continuar: {options:?}"
    );

    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn completing_dimension_then_returning_to_menu_from_pause_unpauses_and_shows_continue() {
    let dir = temp_save_dir("pause_return_with_save");
    let mut app = boot_test_app(dir.clone());
    app.update();

    // Jugar -> Hub.
    tap_action(&mut app, PlayerAction::Interact);
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::InGame
    );

    // Completar una dimensión genera CurrentSave.
    app.world_mut().write_message(DimensionCompleted {
        dimension: CurrentDimension::Dim01,
        success: true,
    });
    app.update();
    app.update();

    // Pausar, bajar a "Volver al menú" y confirmar.
    tap_action(&mut app, PlayerAction::Pause);
    assert_eq!(
        *app.world().resource::<State<PauseState>>().get(),
        PauseState::Paused
    );
    tap_action(&mut app, PlayerAction::MoveBack);
    tap_action(&mut app, PlayerAction::Interact);

    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Menu
    );
    assert_eq!(
        *app.world().resource::<State<PauseState>>().get(),
        PauseState::Running
    );
    assert!(!app.world().resource::<Time<Virtual>>().is_paused());

    app.update();
    let options: Vec<MainMenuOption> = app
        .world_mut()
        .query::<&MainMenuOption>()
        .iter(app.world())
        .copied()
        .collect();
    assert!(
        options.contains(&MainMenuOption::Continue),
        "tras guardar progreso, volver al menú debe mostrar Continuar: {options:?}"
    );

    std::fs::remove_dir_all(dir).ok();
}
