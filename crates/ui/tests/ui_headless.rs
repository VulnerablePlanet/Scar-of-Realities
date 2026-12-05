//! Tests de la UI headless: menú principal, HUD y pausa sin ventana ni GPU.

use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::localization::Language;
use scar_core::messages::{DimensionCompleted, DockPrompt, EchoUnlocked, SaveAvailable};
use scar_core::states::{AppState, CurrentDimension, InGameState};
use scar_ui::UiPlugin;
use scar_ui::menus::{MainMenuOption, MainMenuSelection, PauseMenuOption, PauseState};
use scar_ui::settings::{MenuAudioSettings, SettingsOption, SettingsScreen, SettingsSelection};
use std::time::Duration;

fn headless_app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(StatesPlugin)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_secs_f32(1.0 / 60.0),
        ))
        .init_resource::<Time>()
        .init_resource::<PlayerActions>()
        .insert_resource(Language::Es)
        .add_message::<DimensionCompleted>()
        .add_message::<EchoUnlocked>()
        .add_message::<DockPrompt>()
        .add_message::<SaveAvailable>()
        .add_message::<scar_core::messages::AudioSettingsChanged>()
        .add_message::<scar_core::messages::GraphicsQualityChanged>()
        .add_message::<scar_core::messages::GameCompleted>()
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

fn count_named(app: &mut App, expected_name: &str) -> usize {
    app.world_mut()
        .query::<&Name>()
        .iter(app.world())
        .filter(|name| name.as_str() == expected_name)
        .count()
}

fn main_menu_options(app: &mut App) -> Vec<MainMenuOption> {
    app.world_mut()
        .query::<&MainMenuOption>()
        .iter(app.world())
        .copied()
        .collect()
}

#[test]
fn hud_spawns_and_despawns_with_state() {
    let mut app = headless_app();
    goto(&mut app, AppState::InGame);
    assert_eq!(
        count_named(&mut app, "hud"),
        1,
        "el HUD debe crearse al entrar en InGame"
    );

    goto(&mut app, AppState::Menu);
    app.update();
    assert_eq!(
        count_named(&mut app, "hud"),
        0,
        "el HUD debe despawnearse al salir a Menu"
    );
    assert_eq!(
        count_named(&mut app, "main_menu"),
        1,
        "el menú principal debe aparecer en AppState::Menu"
    );
}

#[test]
fn toast_appears_on_echo_unlocked() {
    let mut app = headless_app();
    goto(&mut app, AppState::InGame);
    app.world_mut().write_message(EchoUnlocked {
        echo: scar_core::messages::EchoId::Dash,
    });
    app.update();
    assert_eq!(count_named(&mut app, "toast"), 1);
}

#[test]
fn main_menu_spawns_in_menu_without_continue_by_default() {
    let mut app = headless_app();
    goto(&mut app, AppState::Menu);

    assert_eq!(count_named(&mut app, "main_menu"), 1);
    assert_eq!(count_named(&mut app, "main_menu_title"), 1);

    let options = main_menu_options(&mut app);
    assert_eq!(
        options,
        vec![
            MainMenuOption::Play,
            MainMenuOption::Settings,
            MainMenuOption::Quit
        ]
    );
    assert!(!options.contains(&MainMenuOption::Continue));
}

#[test]
fn main_menu_shows_continue_only_when_save_is_available() {
    let mut app = headless_app();
    goto(&mut app, AppState::Menu);
    assert!(!main_menu_options(&mut app).contains(&MainMenuOption::Continue));

    app.world_mut()
        .write_message(SaveAvailable { available: true });
    app.update();

    let options = main_menu_options(&mut app);
    assert_eq!(
        options,
        vec![
            MainMenuOption::Play,
            MainMenuOption::Continue,
            MainMenuOption::Settings,
            MainMenuOption::Quit
        ]
    );

    // Navegar a "Continuar" (índice 1) y confirmar.
    tap_action(&mut app, PlayerAction::MoveBack);
    assert_eq!(app.world().resource::<MainMenuSelection>().index, 1);
    tap_action(&mut app, PlayerAction::Interact);

    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::InGame
    );
    assert_eq!(
        *app.world().resource::<State<InGameState>>().get(),
        InGameState::Hub
    );
}

#[test]
fn main_menu_play_enters_in_game_hub() {
    let mut app = headless_app();
    goto(&mut app, AppState::Menu);

    tap_action(&mut app, PlayerAction::Interact);

    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::InGame
    );
    assert_eq!(
        *app.world().resource::<State<InGameState>>().get(),
        InGameState::Hub
    );
    assert_eq!(count_named(&mut app, "main_menu"), 0);
}

#[test]
fn main_menu_settings_opens_settings_screen() {
    let mut app = headless_app();
    goto(&mut app, AppState::Menu);

    // Sin save: índice 1 es "Ajustes".
    tap_action(&mut app, PlayerAction::MoveBack);
    tap_action(&mut app, PlayerAction::Interact);

    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Menu,
        "los ajustes son un overlay del menú"
    );
    assert_eq!(
        *app.world().resource::<State<SettingsScreen>>().get(),
        SettingsScreen::Open
    );
    assert_eq!(count_named(&mut app, "settings_screen"), 1);

    // Esc cierra y el menú principal sigue ahí.
    tap_action(&mut app, PlayerAction::Pause);
    assert_eq!(
        *app.world().resource::<State<SettingsScreen>>().get(),
        SettingsScreen::Closed
    );
    assert_eq!(count_named(&mut app, "settings_screen"), 0);
    assert_eq!(count_named(&mut app, "main_menu"), 1);
}

#[test]
fn settings_right_arrow_emits_audio_change() {
    let mut app = headless_app();
    goto(&mut app, AppState::Menu);
    tap_action(&mut app, PlayerAction::MoveBack);
    tap_action(&mut app, PlayerAction::Interact);
    assert_eq!(
        *app.world().resource::<State<SettingsScreen>>().get(),
        SettingsScreen::Open
    );

    let before = app.world().resource::<MenuAudioSettings>().music_volume;
    tap_action(&mut app, PlayerAction::MoveRight);
    let after = app.world().resource::<MenuAudioSettings>().music_volume;
    assert!(after > before, "la flecha derecha sube el volumen");

    let messages = app
        .world()
        .resource::<Messages<scar_core::messages::AudioSettingsChanged>>();
    assert!(!messages.is_empty(), "la UI avisa al audio por mensaje");
}

#[test]
fn main_menu_quit_emits_app_exit_success() {
    let mut app = headless_app();
    goto(&mut app, AppState::Menu);

    // Con MoveForward desde índice 0 hace wrap hasta "Salir".
    tap_action(&mut app, PlayerAction::MoveForward);
    app.world_mut()
        .resource_mut::<PlayerActions>()
        .set(PlayerAction::Interact, true);
    app.update();

    let exits: Vec<AppExit> = app
        .world_mut()
        .resource_mut::<Messages<AppExit>>()
        .drain()
        .collect();
    assert_eq!(exits, vec![AppExit::Success]);
}

#[test]
fn pause_toggles_and_freezes_time() {
    let mut app = headless_app();
    goto(&mut app, AppState::InGame);
    assert_eq!(
        *app.world().resource::<State<PauseState>>().get(),
        PauseState::Running
    );

    tap_action(&mut app, PlayerAction::Pause);
    assert_eq!(
        *app.world().resource::<State<PauseState>>().get(),
        PauseState::Paused,
        "Esc debe pausar"
    );
    let before = app.world().resource::<Time<Virtual>>().elapsed_secs();
    app.update();
    let after = app.world().resource::<Time<Virtual>>().elapsed_secs();
    assert_eq!(before, after, "con pausa el tiempo virtual no avanza");

    tap_action(&mut app, PlayerAction::Pause);
    assert_eq!(
        *app.world().resource::<State<PauseState>>().get(),
        PauseState::Running
    );
}

#[test]
fn pause_does_not_trigger_outside_in_game() {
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

#[test]
fn pause_return_to_menu_unpauses_virtual_time() {
    let mut app = headless_app();
    goto(&mut app, AppState::InGame);
    tap_action(&mut app, PlayerAction::Pause);

    assert_eq!(
        *app.world().resource::<State<PauseState>>().get(),
        PauseState::Paused
    );
    assert!(app.world().resource::<Time<Virtual>>().is_paused());

    let pause_options: Vec<PauseMenuOption> = app
        .world_mut()
        .query::<&PauseMenuOption>()
        .iter(app.world())
        .copied()
        .collect();
    assert_eq!(
        pause_options,
        vec![PauseMenuOption::Resume, PauseMenuOption::ReturnToMenu]
    );

    // Bajar a "Volver al menú" y confirmar.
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

    let before = app.world().resource::<Time<Virtual>>().elapsed_secs();
    app.update();
    let after = app.world().resource::<Time<Virtual>>().elapsed_secs();
    assert!(
        after > before,
        "el tiempo virtual debe avanzar tras volver al menú ({before} -> {after})"
    );
}

#[test]
fn dock_prompt_shows_lock_reason() {
    let mut app = headless_app();
    goto(&mut app, AppState::InGame);
    app.world_mut().write_message(DockPrompt {
        dimension: Some(CurrentDimension::Dim08),
        locked: true,
    });
    app.update();
    let texts: Vec<String> = app
        .world_mut()
        .query::<&Text>()
        .iter(app.world())
        .map(|text| text.0.clone())
        .collect();
    assert!(
        texts.iter().any(|text| text.contains("anillo cerrado")),
        "{texts:?}"
    );

    // Al desbloquearse muestra la invitación a entrar.
    app.world_mut().write_message(DockPrompt {
        dimension: Some(CurrentDimension::Dim08),
        locked: false,
    });
    app.update();
    let texts: Vec<String> = app
        .world_mut()
        .query::<&Text>()
        .iter(app.world())
        .map(|text| text.0.clone())
        .collect();
    assert!(
        texts.iter().any(|text| text.contains("Enter para entrar")),
        "{texts:?}"
    );
}

#[test]
fn ending_screen_appears_once_and_returns_to_menu() {
    let mut app = headless_app();
    goto(&mut app, AppState::InGame);

    app.world_mut()
        .write_message(scar_core::messages::GameCompleted);
    app.update();

    let mut texts = app.world_mut().query::<&Text>();
    let shown: Vec<String> = texts.iter(app.world()).map(|text| text.0.clone()).collect();
    assert!(
        shown.iter().any(|text| text.contains("diez realidades")),
        "{shown:?}"
    );
    assert!(app.world().resource::<scar_ui::EndingState>().visible);

    // Enter vuelve al menú principal.
    tap_action(&mut app, PlayerAction::Interact);
    assert_eq!(
        *app.world().resource::<State<AppState>>().get(),
        AppState::Menu
    );
}

fn all_texts(app: &mut App) -> Vec<String> {
    app.world_mut()
        .query::<&Text>()
        .iter(app.world())
        .map(|text| text.0.clone())
        .collect()
}

#[test]
fn hot_language_switch_in_settings_updates_settings_and_main_menu_immediately() {
    let mut app = headless_app();
    goto(&mut app, AppState::Menu);

    let initial_menu = all_texts(&mut app);
    assert!(initial_menu.iter().any(|t| t.contains("Jugar")));
    assert!(initial_menu.iter().any(|t| t.contains("Ajustes")));
    assert!(initial_menu.iter().any(|t| t.contains("Salir")));

    // Abrir Ajustes (índice 1 sin save).
    tap_action(&mut app, PlayerAction::MoveBack);
    tap_action(&mut app, PlayerAction::Interact);
    assert_eq!(
        *app.world().resource::<State<SettingsScreen>>().get(),
        SettingsScreen::Open
    );

    let settings_es = all_texts(&mut app);
    assert!(settings_es.iter().any(|t| t == "AJUSTES"));
    assert!(settings_es.iter().any(|t| t == "Idioma"));
    assert!(settings_es.iter().any(|t| t == "Español"));

    // Navegar hasta SettingsOption::Language.
    let lang_index = SettingsOption::ALL
        .iter()
        .position(|opt| *opt == SettingsOption::Language)
        .expect("opción Idioma");
    for _ in 0..lang_index {
        tap_action(&mut app, PlayerAction::MoveBack);
    }
    assert_eq!(
        app.world().resource::<SettingsSelection>().index,
        lang_index
    );

    // Cambiar a inglés en caliente.
    tap_action(&mut app, PlayerAction::MoveRight);
    assert_eq!(*app.world().resource::<Language>(), Language::En);

    let texts_en = all_texts(&mut app);
    assert!(texts_en.iter().any(|t| t == "SETTINGS"), "{texts_en:?}");
    assert!(texts_en.iter().any(|t| t == "Music"), "{texts_en:?}");
    assert!(texts_en.iter().any(|t| t == "Language"), "{texts_en:?}");
    assert!(texts_en.iter().any(|t| t == "English"), "{texts_en:?}");
    assert!(texts_en.iter().any(|t| t == "Back"), "{texts_en:?}");
    assert!(texts_en.iter().any(|t| t.contains("Play")), "{texts_en:?}");
    assert!(texts_en.iter().any(|t| t.contains("Quit")), "{texts_en:?}");

    // Cambiar de nuevo a español en caliente.
    tap_action(&mut app, PlayerAction::MoveRight);
    assert_eq!(*app.world().resource::<Language>(), Language::Es);
    let texts_es_again = all_texts(&mut app);
    assert!(texts_es_again.iter().any(|t| t == "AJUSTES"));
    assert!(texts_es_again.iter().any(|t| t == "Español"));
    assert!(texts_es_again.iter().any(|t| t.contains("Jugar")));
}

#[test]
fn hot_language_switch_updates_hud_prompts_toasts_and_pause_menu() {
    let mut app = headless_app();
    goto(&mut app, AppState::InGame);

    app.world_mut().write_message(DockPrompt {
        dimension: Some(CurrentDimension::Dim08),
        locked: true,
    });
    app.world_mut().write_message(EchoUnlocked {
        echo: scar_core::messages::EchoId::Dash,
    });
    app.update();

    tap_action(&mut app, PlayerAction::Pause);
    assert_eq!(
        *app.world().resource::<State<PauseState>>().get(),
        PauseState::Paused
    );

    let texts_es = all_texts(&mut app);
    assert!(texts_es.iter().any(|t| t == "PAUSA"));
    assert!(texts_es.iter().any(|t| t.contains("Reanudar")));
    assert!(texts_es.iter().any(|t| t.contains("anillo cerrado")));
    assert!(
        texts_es
            .iter()
            .any(|t| t.contains("Eco desbloqueado: Dash"))
    );

    *app.world_mut().resource_mut::<Language>() = Language::En;
    app.update();

    let texts_en = all_texts(&mut app);
    assert!(texts_en.iter().any(|t| t == "PAUSED"), "{texts_en:?}");
    assert!(
        texts_en.iter().any(|t| t.contains("Resume")),
        "{texts_en:?}"
    );
    assert!(
        texts_en.iter().any(|t| t.contains("Return to menu")),
        "{texts_en:?}"
    );
    assert!(
        texts_en.iter().any(|t| t.contains("locked ring")),
        "{texts_en:?}"
    );
    assert!(
        texts_en.iter().any(|t| t.contains("Echo unlocked: Dash")),
        "{texts_en:?}"
    );
    assert!(
        texts_en.iter().any(|t| t.contains("WASD move")),
        "{texts_en:?}"
    );
}
