//! Menú principal, flujo de arranque visual y menú de pausa.
//!
//! Reglas:
//! - La UI no lee resources de otros dominios: reacciona a `PlayerActions` y
//!   a mensajes del dominio (`SaveAvailable`).
//! - Todo nodo vive dentro del estado correspondiente con `DespawnOnExit`.
//! - La pausa congela el tiempo virtual (`Time<Virtual>`); volver al menú
//!   lo despausa explícitamente y restablece `PauseState::Running`.

use crate::LocalizedText;
use crate::settings::{MenuAudioSettings, SettingsLatch, SettingsScreen, SettingsSelection};
use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::state::state_scoped::DespawnOnExit;
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::localization::{Language, StringId, tr};
use scar_core::messages::SaveAvailable;
use scar_core::states::{AppState, InGameState};

const BIT_UP: u8 = 1 << 0;
const BIT_DOWN: u8 = 1 << 1;
const BIT_CONFIRM: u8 = 1 << 2;
const BIT_LEFT: u8 = 1 << 3;
const BIT_RIGHT: u8 = 1 << 4;

const COLOR_TITLE: Color = Color::srgb(0.95, 0.90, 0.72);
const COLOR_TEXT_SELECTED: Color = Color::srgb(1.0, 0.92, 0.45);
const COLOR_TEXT_NORMAL: Color = Color::srgb(0.84, 0.85, 0.92);
const COLOR_BG_SELECTED: Color = Color::srgba(0.26, 0.20, 0.42, 0.95);
const COLOR_BG_NORMAL: Color = Color::srgba(0.10, 0.09, 0.16, 0.80);
const COLOR_MENU_BACKDROP: Color = Color::srgb(0.04, 0.03, 0.08);
const COLOR_PAUSE_BACKDROP: Color = Color::srgba(0.02, 0.0, 0.05, 0.78);

/// Estado de pausa, independiente del estado de juego: pausar no desmonta la
/// escena, solo congela la simulación.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PauseState {
    #[default]
    Running,
    Paused,
}

/// Opciones disponibles en el menú principal (`AppState::Menu`).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainMenuOption {
    Play,
    Continue,
    Settings,
    Quit,
}

impl MainMenuOption {
    /// Clave de traducción de la opción.
    pub const fn string_id(self) -> StringId {
        match self {
            MainMenuOption::Play => StringId::MenuPlay,
            MainMenuOption::Continue => StringId::MenuContinue,
            MainMenuOption::Settings => StringId::MenuSettings,
            MainMenuOption::Quit => StringId::MenuQuit,
        }
    }

    /// Etiqueta visible en el idioma indicado.
    pub fn label_in(self, lang: Language) -> &'static str {
        tr(lang, self.string_id())
    }

    /// Etiqueta visible en español de la opción.
    pub fn label(self) -> &'static str {
        self.label_in(Language::Es)
    }

    /// Lista ordenada de opciones visibles según haya save cargado.
    pub fn visible_options(has_save: bool) -> Vec<Self> {
        let mut options = vec![Self::Play];
        if has_save {
            options.push(Self::Continue);
        }
        options.push(Self::Settings);
        options.push(Self::Quit);
        options
    }
}

/// Índice actualmente resaltado en el menú principal.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MainMenuSelection {
    pub index: usize,
}

/// Opciones del submenú de pausa (`PauseState::Paused`).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseMenuOption {
    Resume,
    ReturnToMenu,
}

impl PauseMenuOption {
    /// Lista fija de opciones del menú de pausa.
    pub const ALL: [Self; 2] = [Self::Resume, Self::ReturnToMenu];

    /// Clave de traducción de la opción.
    pub const fn string_id(self) -> StringId {
        match self {
            PauseMenuOption::Resume => StringId::PauseResume,
            PauseMenuOption::ReturnToMenu => StringId::PauseReturnToMenu,
        }
    }

    /// Etiqueta visible en el idioma indicado.
    pub fn label_in(self, lang: Language) -> &'static str {
        tr(lang, self.string_id())
    }

    /// Etiqueta visible en español de la opción.
    pub fn label(self) -> &'static str {
        self.label_in(Language::Es)
    }
}

/// Índice actualmente resaltado en el submenú de pausa.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PauseMenuSelection {
    pub index: usize,
}

#[derive(Resource, Debug, Default)]
struct MenuSaveStatus {
    available: bool,
}

/// DAT-01 de la auditoría: con partida guardada, "Jugar" exige confirmación
/// antes de sobrescribir el slot (el save, además, crea un `.bak` al escribir).
#[derive(Resource, Debug, Default)]
pub struct NewGameConfirmPending(pub bool);

#[derive(Resource, Debug, Default)]
struct MainMenuLatch(InputLatch);

#[derive(Resource, Debug, Default)]
struct PauseMenuLatch(InputLatch);

#[derive(Resource, Debug, Default)]
struct PendingMainClick(Option<MainMenuOption>);

#[derive(Resource, Debug, Default)]
struct PendingPauseClick(Option<PauseMenuOption>);

#[derive(Component, Debug)]
struct MainMenuOptionsContainer {
    rendered_save_available: bool,
}

#[derive(Component, Debug, Clone, Copy)]
struct MainMenuOptionText {
    option: MainMenuOption,
}

#[derive(Component, Debug)]
struct MainMenuNoticeText;

#[derive(Component, Debug, Clone, Copy)]
struct PauseMenuOptionText {
    option: PauseMenuOption,
}

#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct InputLatch {
    prev_mask: u8,
}

impl InputLatch {
    pub(crate) fn from_actions(actions: &PlayerActions) -> Self {
        Self::from_actions_and_keyboard(actions, None)
    }

    pub(crate) fn from_actions_and_keyboard(
        actions: &PlayerActions,
        keyboard: Option<&ButtonInput<KeyCode>>,
    ) -> Self {
        Self {
            prev_mask: current_nav_mask(actions, keyboard),
        }
    }

    pub(crate) fn poll_edges(&mut self, actions: &PlayerActions) -> MenuNavInput {
        self.poll_edges_with_keyboard(actions, None)
    }

    pub(crate) fn poll_edges_with_keyboard(
        &mut self,
        actions: &PlayerActions,
        keyboard: Option<&ButtonInput<KeyCode>>,
    ) -> MenuNavInput {
        let current = current_nav_mask(actions, keyboard);
        let rising = current & !self.prev_mask;
        self.prev_mask = current;
        MenuNavInput {
            up: rising & BIT_UP != 0,
            down: rising & BIT_DOWN != 0,
            confirm: rising & BIT_CONFIRM != 0,
            left: rising & BIT_LEFT != 0,
            right: rising & BIT_RIGHT != 0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct MenuNavInput {
    pub(crate) up: bool,
    pub(crate) down: bool,
    pub(crate) confirm: bool,
    pub(crate) left: bool,
    pub(crate) right: bool,
}

fn current_nav_mask(actions: &PlayerActions, keyboard: Option<&ButtonInput<KeyCode>>) -> u8 {
    let mut mask = current_action_mask(actions);
    if let Some(keyboard) = keyboard {
        if keyboard.pressed(KeyCode::ArrowUp) {
            mask |= BIT_UP;
        }
        if keyboard.pressed(KeyCode::ArrowDown) {
            mask |= BIT_DOWN;
        }
        if keyboard.pressed(KeyCode::Enter) || keyboard.pressed(KeyCode::NumpadEnter) {
            mask |= BIT_CONFIRM;
        }
        if keyboard.pressed(KeyCode::ArrowLeft) {
            mask |= BIT_LEFT;
        }
        if keyboard.pressed(KeyCode::ArrowRight) {
            mask |= BIT_RIGHT;
        }
    }
    mask
}

fn current_action_mask(actions: &PlayerActions) -> u8 {
    let mut mask = 0;
    if actions.pressed(PlayerAction::MoveForward) {
        mask |= BIT_UP;
    }
    if actions.pressed(PlayerAction::MoveBack) {
        mask |= BIT_DOWN;
    }
    if actions.pressed(PlayerAction::Interact) {
        mask |= BIT_CONFIRM;
    }
    if actions.pressed(PlayerAction::MoveLeft) {
        mask |= BIT_LEFT;
    }
    if actions.pressed(PlayerAction::MoveRight) {
        mask |= BIT_RIGHT;
    }
    mask
}

pub(crate) fn step_index(index: &mut usize, len: usize, delta: isize) {
    if len == 0 {
        *index = 0;
        return;
    }
    let current = (*index).min(len - 1) as isize;
    *index = current.wrapping_add(delta).rem_euclid(len as isize) as usize;
}

/// Plugin que gestiona el menú principal y el overlay de pausa.
pub struct MenusPlugin;

impl Plugin for MenusPlugin {
    fn build(&self, app: &mut App) {
        // `Language` y los mensajes de dominio (`SaveAvailable`,
        // `AudioSettingsChanged`) los registra `CorePlugin` como dueño único.
        app.init_state::<PauseState>()
            .init_state::<SettingsScreen>()
            .init_resource::<SettingsSelection>()
            .init_resource::<MenuAudioSettings>()
            .init_resource::<SettingsLatch>()
            .init_resource::<scar_core::input::KeyBindings>()
            .init_resource::<crate::settings::RebindCaptureState>()
            .init_resource::<crate::settings::PendingSettingsClick>()
            .init_resource::<MainMenuSelection>()
            .init_resource::<PauseMenuSelection>()
            .init_resource::<MenuSaveStatus>()
            .init_resource::<NewGameConfirmPending>()
            .init_resource::<MainMenuLatch>()
            .init_resource::<PauseMenuLatch>()
            .init_resource::<PendingMainClick>()
            .init_resource::<PendingPauseClick>()
            .add_systems(
                OnEnter(AppState::Menu),
                (ensure_unpaused_in_menu, spawn_main_menu).chain(),
            )
            .add_systems(Update, receive_save_available)
            .add_systems(
                Update,
                (sync_main_menu_options, handle_main_menu_input)
                    .chain()
                    .after(receive_save_available)
                    .run_if(in_state(AppState::Menu))
                    .run_if(in_state(SettingsScreen::Closed)),
            )
            .add_systems(
                Update,
                render_main_menu_selection
                    .after(handle_main_menu_input)
                    .run_if(in_state(AppState::Menu)),
            )
            .add_systems(
                OnEnter(SettingsScreen::Open),
                crate::settings::spawn_settings_screen,
            )
            .add_systems(
                Update,
                (
                    crate::settings::handle_settings_input,
                    crate::settings::render_settings,
                )
                    .chain()
                    .run_if(in_state(SettingsScreen::Open)),
            )
            .add_systems(Update, toggle_pause.run_if(in_state(AppState::InGame)))
            .add_systems(OnEnter(PauseState::Paused), (pause_time, spawn_pause_menu))
            .add_systems(
                Update,
                (handle_pause_menu_input, render_pause_menu_selection)
                    .chain()
                    .run_if(in_state(AppState::InGame))
                    .run_if(in_state(PauseState::Paused)),
            )
            .add_systems(OnExit(PauseState::Paused), unpause_time);
    }
}

fn ensure_unpaused_in_menu(
    pause: Res<State<PauseState>>,
    mut next_pause: ResMut<NextState<PauseState>>,
    mut virtual_time: ResMut<Time<Virtual>>,
) {
    virtual_time.unpause();
    if *pause.get() != PauseState::Running {
        next_pause.set(PauseState::Running);
    }
}

fn receive_save_available(
    mut reader: MessageReader<SaveAvailable>,
    mut status: ResMut<MenuSaveStatus>,
) {
    if let Some(latest) = reader.read().last() {
        status.available = latest.available;
    }
}

/// Parámetros agrupados en un `SystemParam` para no superar el límite de
/// argumentos de clippy (mismo patrón que `settings.rs`).
#[derive(bevy::ecs::system::SystemParam)]
struct SpawnMainMenuParams<'w, 's> {
    commands: Commands<'w, 's>,
    save_status: Res<'w, MenuSaveStatus>,
    actions: Res<'w, PlayerActions>,
    language: Res<'w, Language>,
    selection: ResMut<'w, MainMenuSelection>,
    latch: ResMut<'w, MainMenuLatch>,
    pending_click: ResMut<'w, PendingMainClick>,
    confirm_pending: ResMut<'w, NewGameConfirmPending>,
}

fn spawn_main_menu(mut params: SpawnMainMenuParams) {
    params.selection.index = 0;
    params.latch.0 = InputLatch::from_actions(&params.actions);
    params.pending_click.0 = None;
    params.confirm_pending.0 = false;

    params.commands.spawn((
        Name::new("main_menu_camera"),
        Camera2d,
        DespawnOnExit(AppState::Menu),
    ));

    let has_save = params.save_status.available;
    let options = MainMenuOption::visible_options(has_save);
    let language = *params.language;
    let selected_index = params.selection.index;

    params
        .commands
        .spawn((
            Name::new("main_menu"),
            Node {
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: px(20),
                ..default()
            },
            BackgroundColor(COLOR_MENU_BACKDROP),
            DespawnOnExit(AppState::Menu),
        ))
        .with_children(|parent| {
            parent.spawn((
                Name::new("main_menu_title"),
                LocalizedText(StringId::MainMenuTitle),
                Text::new(tr(language, StringId::MainMenuTitle)),
                TextFont {
                    font_size: 52.0.into(),
                    ..default()
                },
                TextColor(COLOR_TITLE),
            ));

            parent
                .spawn((
                    Name::new("main_menu_options"),
                    MainMenuOptionsContainer {
                        rendered_save_available: has_save,
                    },
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Stretch,
                        row_gap: px(10),
                        min_width: px(260),
                        ..default()
                    },
                ))
                .with_children(|list| {
                    for (idx, option) in options.iter().copied().enumerate() {
                        spawn_main_option_row(list, option, idx == selected_index, language);
                    }
                });

            parent.spawn((
                Name::new("main_menu_notice"),
                MainMenuNoticeText,
                Text::new(""),
                TextFont {
                    font_size: 20.0.into(),
                    ..default()
                },
                TextColor(COLOR_TEXT_NORMAL),
            ));
        });
}

fn option_visuals(selected: bool, label: &str) -> (String, Color, Color) {
    let prefix = if selected { "> " } else { "  " };
    let text_color = if selected {
        COLOR_TEXT_SELECTED
    } else {
        COLOR_TEXT_NORMAL
    };
    let bg_color = if selected {
        COLOR_BG_SELECTED
    } else {
        COLOR_BG_NORMAL
    };
    (format!("{prefix}{label}"), text_color, bg_color)
}

fn spawn_main_option_row(
    parent: &mut ChildSpawnerCommands,
    option: MainMenuOption,
    selected: bool,
    language: Language,
) {
    let (text, text_color, bg_color) = option_visuals(selected, option.label_in(language));

    parent
        .spawn((
            option,
            Node {
                padding: UiRect::axes(px(20), px(10)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(bg_color),
        ))
        .observe(
            move |_: On<PointerOver>,
                  save_status: Res<MenuSaveStatus>,
                  mut selection: ResMut<MainMenuSelection>| {
                if let Some(pos) = MainMenuOption::visible_options(save_status.available)
                    .iter()
                    .position(|candidate| *candidate == option)
                {
                    selection.index = pos;
                }
            },
        )
        .observe(
            move |mut click: On<PointerClick>,
                  save_status: Res<MenuSaveStatus>,
                  mut selection: ResMut<MainMenuSelection>,
                  mut pending: ResMut<PendingMainClick>| {
                if click.button != PointerButton::Primary {
                    return;
                }
                click.propagate(false);
                if let Some(pos) = MainMenuOption::visible_options(save_status.available)
                    .iter()
                    .position(|candidate| *candidate == option)
                {
                    selection.index = pos;
                }
                pending.0 = Some(option);
            },
        )
        .with_children(|row| {
            row.spawn((
                MainMenuOptionText { option },
                Text::new(text),
                TextFont {
                    font_size: 28.0.into(),
                    ..default()
                },
                TextColor(text_color),
            ));
        });
}

fn sync_main_menu_options(
    mut commands: Commands,
    save_status: Res<MenuSaveStatus>,
    language: Res<Language>,
    mut selection: ResMut<MainMenuSelection>,
    mut containers: Query<(Entity, &mut MainMenuOptionsContainer)>,
    existing_options: Query<Entity, With<MainMenuOption>>,
) {
    let Ok((container_entity, mut container)) = containers.single_mut() else {
        return;
    };
    if container.rendered_save_available == save_status.available {
        return;
    }

    let prev_options = MainMenuOption::visible_options(container.rendered_save_available);
    let prev_selected = prev_options.get(selection.index).copied();

    for entity in &existing_options {
        commands.entity(entity).despawn();
    }

    let next_options = MainMenuOption::visible_options(save_status.available);
    selection.index = prev_selected
        .and_then(|target| next_options.iter().position(|opt| *opt == target))
        .unwrap_or(0);
    container.rendered_save_available = save_status.available;

    let selected_index = selection.index;
    commands.entity(container_entity).with_children(|list| {
        for (idx, option) in next_options.iter().copied().enumerate() {
            spawn_main_option_row(list, option, idx == selected_index, *language);
        }
    });
}

#[derive(bevy::ecs::system::SystemParam)]
struct MainMenuInputParams<'w, 's> {
    actions: Res<'w, PlayerActions>,
    save_status: Res<'w, MenuSaveStatus>,
    latch: ResMut<'w, MainMenuLatch>,
    selection: ResMut<'w, MainMenuSelection>,
    pending_click: ResMut<'w, PendingMainClick>,
    confirm_pending: ResMut<'w, NewGameConfirmPending>,
    next_app: ResMut<'w, NextState<AppState>>,
    next_ingame: ResMut<'w, NextState<InGameState>>,
    next_settings: ResMut<'w, NextState<SettingsScreen>>,
    new_game: MessageWriter<'w, scar_core::messages::NewGameRequested>,
    #[allow(dead_code)]
    _marker: std::marker::PhantomData<&'s ()>,
    app_exit: MessageWriter<'w, AppExit>,
}

fn handle_main_menu_input(mut params: MainMenuInputParams) {
    let options = MainMenuOption::visible_options(params.save_status.available);
    if options.is_empty() {
        return;
    }
    if params.selection.index >= options.len() {
        params.selection.index = 0;
    }

    let nav = params.latch.0.poll_edges(&params.actions);
    if nav.up {
        step_index(&mut params.selection.index, options.len(), -1);
    }
    if nav.down {
        step_index(&mut params.selection.index, options.len(), 1);
    }

    let activated = params
        .pending_click
        .0
        .take()
        .or_else(|| nav.confirm.then_some(options[params.selection.index]));

    let Some(option) = activated else {
        return;
    };

    // DAT-01: el primer "Jugar" con partida guardada sólo arma la confirmación.
    if option == MainMenuOption::Play && params.save_status.available && !params.confirm_pending.0 {
        params.confirm_pending.0 = true;
        return;
    }
    // Confirmar con cualquier opción distinta de "Jugar" descarta el aviso.
    if option != MainMenuOption::Play {
        params.confirm_pending.0 = false;
    }
    // Esc/Pausa cancela la confirmación pendiente.
    if params.confirm_pending.0 && params.actions.just_pressed(PlayerAction::Pause) {
        params.confirm_pending.0 = false;
        return;
    }

    match option {
        MainMenuOption::Play => {
            // Jugar empieza de cero; Continuar mantiene la partida.
            params.confirm_pending.0 = false;
            params.new_game.write(scar_core::messages::NewGameRequested);
            params.next_app.set(AppState::InGame);
            params.next_ingame.set(InGameState::Hub);
        }
        MainMenuOption::Continue => {
            params.next_app.set(AppState::InGame);
            params.next_ingame.set(InGameState::Hub);
        }
        MainMenuOption::Settings => {
            params.next_settings.set(SettingsScreen::Open);
        }
        MainMenuOption::Quit => {
            params.app_exit.write(AppExit::Success);
        }
    }
}

fn render_main_menu_selection(
    save_status: Res<MenuSaveStatus>,
    selection: Res<MainMenuSelection>,
    language: Res<Language>,
    confirm: Res<NewGameConfirmPending>,
    mut rows: Query<(&MainMenuOption, &mut BackgroundColor)>,
    // `Without<MainMenuNoticeText>` hace disjoint el access a `Text` frente al
    // query de avisos (B0001 de Bevy si dos parámetros mutan el mismo tipo).
    mut labels: Query<
        (&MainMenuOptionText, &mut Text, &mut TextColor),
        Without<MainMenuNoticeText>,
    >,
    mut notices: Query<&mut Text, With<MainMenuNoticeText>>,
) {
    let options = MainMenuOption::visible_options(save_status.available);
    let selected_option = options.get(selection.index).copied();

    for (option, mut bg) in &mut rows {
        let is_selected = Some(*option) == selected_option;
        bg.0 = if is_selected {
            COLOR_BG_SELECTED
        } else {
            COLOR_BG_NORMAL
        };
    }

    for (label, mut text, mut color) in &mut labels {
        let is_selected = Some(label.option) == selected_option;
        let (expected, text_color, _) =
            option_visuals(is_selected, label.option.label_in(*language));
        if **text != expected {
            **text = expected;
        }
        color.0 = text_color;
    }

    // DAT-01: el aviso de sobrescritura se muestra bajo las opciones y se
    // re-traduce en caliente (PER-02: sólo escribe si cambia).
    if let Ok(mut notice) = notices.single_mut() {
        let text = if confirm.0 {
            tr(*language, StringId::ConfirmNewGame).to_string()
        } else {
            String::new()
        };
        if **notice != text {
            **notice = text;
        }
    }
}

/// Alterna la pausa con la acción `Pause` (Esc o P).
fn toggle_pause(
    actions: Res<PlayerActions>,
    pause: Res<State<PauseState>>,
    mut next: ResMut<NextState<PauseState>>,
) {
    if !actions.just_pressed(PlayerAction::Pause) {
        return;
    }
    next.set(match pause.get() {
        PauseState::Running => PauseState::Paused,
        PauseState::Paused => PauseState::Running,
    });
}

fn pause_time(mut virtual_time: ResMut<Time<Virtual>>) {
    virtual_time.pause();
}

fn unpause_time(mut virtual_time: ResMut<Time<Virtual>>) {
    virtual_time.unpause();
}

fn spawn_pause_menu(
    mut commands: Commands,
    actions: Res<PlayerActions>,
    language: Res<Language>,
    mut selection: ResMut<PauseMenuSelection>,
    mut latch: ResMut<PauseMenuLatch>,
    mut pending_click: ResMut<PendingPauseClick>,
) {
    selection.index = 0;
    latch.0 = InputLatch::from_actions(&actions);
    pending_click.0 = None;

    commands
        .spawn((
            Name::new("pause_menu"),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: px(16),
                ..default()
            },
            BackgroundColor(COLOR_PAUSE_BACKDROP),
            DespawnOnExit(PauseState::Paused),
        ))
        .with_children(|parent| {
            parent.spawn((
                Name::new("pause_menu_title"),
                LocalizedText(StringId::PauseTitle),
                Text::new(tr(*language, StringId::PauseTitle)),
                TextFont {
                    font_size: 48.0.into(),
                    ..default()
                },
                TextColor(COLOR_TITLE),
            ));

            parent
                .spawn((
                    Name::new("pause_menu_options"),
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Stretch,
                        row_gap: px(10),
                        min_width: px(260),
                        ..default()
                    },
                ))
                .with_children(|list| {
                    for (idx, option) in PauseMenuOption::ALL.iter().copied().enumerate() {
                        spawn_pause_option_row(list, option, idx == selection.index, *language);
                    }
                });

            parent.spawn((
                LocalizedText(StringId::PauseContinueHint),
                Text::new(tr(*language, StringId::PauseContinueHint)),
                TextFont {
                    font_size: 20.0.into(),
                    ..default()
                },
                TextColor(COLOR_TEXT_NORMAL),
            ));
        });
}

fn spawn_pause_option_row(
    parent: &mut ChildSpawnerCommands,
    option: PauseMenuOption,
    selected: bool,
    language: Language,
) {
    let (text, text_color, bg_color) = option_visuals(selected, option.label_in(language));

    parent
        .spawn((
            option,
            Node {
                padding: UiRect::axes(px(20), px(10)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(bg_color),
        ))
        .observe(
            move |_: On<PointerOver>, mut selection: ResMut<PauseMenuSelection>| {
                if let Some(pos) = PauseMenuOption::ALL
                    .iter()
                    .position(|candidate| *candidate == option)
                {
                    selection.index = pos;
                }
            },
        )
        .observe(
            move |mut click: On<PointerClick>,
                  mut selection: ResMut<PauseMenuSelection>,
                  mut pending: ResMut<PendingPauseClick>| {
                if click.button != PointerButton::Primary {
                    return;
                }
                click.propagate(false);
                if let Some(pos) = PauseMenuOption::ALL
                    .iter()
                    .position(|candidate| *candidate == option)
                {
                    selection.index = pos;
                }
                pending.0 = Some(option);
            },
        )
        .with_children(|row| {
            row.spawn((
                PauseMenuOptionText { option },
                Text::new(text),
                TextFont {
                    font_size: 26.0.into(),
                    ..default()
                },
                TextColor(text_color),
            ));
        });
}

fn handle_pause_menu_input(
    actions: Res<PlayerActions>,
    mut latch: ResMut<PauseMenuLatch>,
    mut selection: ResMut<PauseMenuSelection>,
    mut pending_click: ResMut<PendingPauseClick>,
    mut next_pause: ResMut<NextState<PauseState>>,
    mut next_app: ResMut<NextState<AppState>>,
    mut virtual_time: ResMut<Time<Virtual>>,
) {
    let options = PauseMenuOption::ALL;
    if selection.index >= options.len() {
        selection.index = 0;
    }

    let nav = latch.0.poll_edges(&actions);
    if nav.up {
        step_index(&mut selection.index, options.len(), -1);
    }
    if nav.down {
        step_index(&mut selection.index, options.len(), 1);
    }

    let activated = pending_click
        .0
        .take()
        .or_else(|| nav.confirm.then_some(options[selection.index]));

    let Some(option) = activated else {
        return;
    };

    match option {
        PauseMenuOption::Resume => {
            next_pause.set(PauseState::Running);
        }
        PauseMenuOption::ReturnToMenu => {
            virtual_time.unpause();
            next_pause.set(PauseState::Running);
            next_app.set(AppState::Menu);
        }
    }
}

fn render_pause_menu_selection(
    selection: Res<PauseMenuSelection>,
    language: Res<Language>,
    mut rows: Query<(&PauseMenuOption, &mut BackgroundColor)>,
    mut labels: Query<(&PauseMenuOptionText, &mut Text, &mut TextColor)>,
) {
    let selected_option = PauseMenuOption::ALL.get(selection.index).copied();

    for (option, mut bg) in &mut rows {
        let is_selected = Some(*option) == selected_option;
        bg.0 = if is_selected {
            COLOR_BG_SELECTED
        } else {
            COLOR_BG_NORMAL
        };
    }

    for (label, mut text, mut color) in &mut labels {
        let is_selected = Some(label.option) == selected_option;
        let (expected, text_color, _) =
            option_visuals(is_selected, label.option.label_in(*language));
        if **text != expected {
            **text = expected;
        }
        color.0 = text_color;
    }
}
