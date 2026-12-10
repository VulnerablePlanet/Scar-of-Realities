//! UI del juego: HUD y pantallas.
//!
//! Reglas:
//! - La UI nunca lee resources internos de una dimensión: se alimenta de
//!   `Messages` del dominio (`DimensionCompleted`, `EchoUnlocked`).
//! - Todo nodo se marca con `DespawnOnExit` del estado en el que vive.
//! - La tipografía usa la fuente por defecto de Bevy (`default_font`).
//! - Todos los textos visibles usan claves de `scar_core::localization::StringId`.

pub mod menus;
pub mod settings;
pub mod touch;

use bevy::prelude::*;
use bevy::state::state_scoped::DespawnOnExit;
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::localization::{Language, StringId, tr, tr_args};
use scar_core::messages::{DimensionCompleted, DockPrompt, EchoId, EchoUnlocked};
use scar_core::states::{AppState, CurrentDimension, InGameState};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        // `Language` lo registra `CorePlugin` como dueño único (auditoría #15).
        app.init_resource::<EndingState>()
            .init_resource::<ActiveDockPrompt>()
            .init_resource::<scar_core::input::TouchButtons>()
            .add_systems(OnEnter(AppState::InGame), spawn_hud)
            .add_systems(OnExit(AppState::InGame), reset_ending_on_exit)
            .add_systems(OnEnter(InGameState::Hub), spawn_hub_prompt)
            .add_plugins(menus::MenusPlugin)
            .add_plugins(touch::TouchHudPlugin)
            .add_systems(Update, sync_localized_texts)
            .add_systems(
                Update,
                (
                    update_hud,
                    show_toast,
                    update_dock_prompt,
                    show_ending,
                    ending_input,
                )
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

/// Marca un nodo [`Text`] con su clave fija para actualizarlo en caliente al cambiar [`Language`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalizedText(pub StringId);

fn sync_localized_texts(language: Res<Language>, mut texts: Query<(&LocalizedText, &mut Text)>) {
    if !language.is_changed() {
        return;
    }
    for (localized, mut text) in &mut texts {
        let translated = tr(*language, localized.0);
        if **text != translated {
            **text = translated.to_string();
        }
    }
}

/// Último estado del aviso de entrada a dimensión para re-traducirlo en caliente.
#[derive(Resource, Debug, Default, Clone)]
struct ActiveDockPrompt(Option<DockPrompt>);

/// El final del juego se muestra una vez y espera confirmación.
#[derive(Resource, Debug, Default)]
pub struct EndingState {
    pub visible: bool,
}

/// Pantalla de cierre: se muestra al completar las 10 dimensiones.
#[derive(Component)]
struct EndingScreen;

fn show_ending(
    mut commands: Commands,
    mut completed: MessageReader<scar_core::messages::GameCompleted>,
    mut ending: ResMut<EndingState>,
    language: Res<Language>,
) {
    if ending.visible || completed.read().count() == 0 {
        return;
    }
    ending.visible = true;
    let (font, _color) = text_style(36.0);
    commands
        .spawn((
            Name::new("ending_screen"),
            EndingScreen,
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
            BackgroundColor(Color::srgba(0.02, 0.0, 0.05, 0.85)),
            DespawnOnExit(AppState::InGame),
        ))
        .with_children(|parent| {
            parent.spawn((
                LocalizedText(StringId::EndingHeadline),
                Text::new(tr(*language, StringId::EndingHeadline)),
                font.clone(),
                TextColor(Color::srgb(0.5, 1.0, 0.8)),
            ));
            let (small, _) = text_style(22.0);
            parent.spawn((
                LocalizedText(StringId::EndingReturnPrompt),
                Text::new(tr(*language, StringId::EndingReturnPrompt)),
                small,
                TextColor(Color::srgb(0.8, 0.8, 0.9)),
            ));
        });
}

/// Con el final en pantalla, Enter vuelve al menú principal.
fn ending_input(
    ending: Res<EndingState>,
    actions: Res<PlayerActions>,
    mut next: ResMut<NextState<AppState>>,
) {
    if ending.visible && actions.just_pressed(PlayerAction::Interact) {
        next.set(AppState::Menu);
    }
}

/// Reinicia el aviso de final al salir de la partida.
///
/// Sin esto, tras volver al menú y reentrar, el primer Enter devolvía al menú
/// aunque el final no estuviera ya en pantalla.
fn reset_ending_on_exit(mut ending: ResMut<EndingState>) {
    ending.visible = false;
}

/// Marcador del texto del HUD.
#[derive(Component)]
struct HudText;

#[derive(Debug, Clone)]
enum ToastKind {
    Completed(CurrentDimension),
    Abandoned(CurrentDimension),
    Echo(EchoId),
    /// RES-01: el guardado en disco falló; el aviso debe ser visible.
    SaveFailed(String),
}

impl ToastKind {
    fn render(self, language: Language) -> String {
        match self {
            ToastKind::Completed(dimension) => {
                let dim = format!("{dimension:?}");
                tr_args(
                    language,
                    StringId::ToastDimensionCompleted,
                    &[("dim", &dim)],
                )
            }
            ToastKind::Abandoned(dimension) => {
                let dim = format!("{dimension:?}");
                tr_args(
                    language,
                    StringId::ToastDimensionAbandoned,
                    &[("dim", &dim)],
                )
            }
            ToastKind::Echo(echo) => {
                let echo_name = format!("{echo:?}");
                tr_args(
                    language,
                    StringId::ToastEchoUnlocked,
                    &[("echo", &echo_name)],
                )
            }
            ToastKind::SaveFailed(reason) => {
                tr_args(language, StringId::ToastSaveFailed, &[("reason", &reason)])
            }
        }
    }
}

/// Mensaje breve en pantalla (p. ej. "Eco desbloqueado").
#[derive(Component)]
struct Toast {
    kind: ToastKind,
    timer: Timer,
}

fn text_style(size: f32) -> (TextFont, TextColor) {
    (
        TextFont {
            font_size: size.into(),
            ..default()
        },
        TextColor(Color::WHITE),
    )
}

fn spawn_hud(mut commands: Commands) {
    let (font, color) = text_style(20.0);
    commands.spawn((
        Name::new("hud"),
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(12),
            ..default()
        },
        Text::new(""),
        font,
        color,
        HudText,
        DespawnOnExit(AppState::InGame),
    ));
}

fn spawn_hub_prompt(
    mut commands: Commands,
    language: Res<Language>,
    mut active_dock: ResMut<ActiveDockPrompt>,
) {
    active_dock.0 = None;
    let (font, color) = text_style(24.0);
    commands.spawn((
        Name::new("hub_prompt"),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(24),
            left: px(24),
            ..default()
        },
        LocalizedText(StringId::HubControlsPrompt),
        Text::new(tr(*language, StringId::HubControlsPrompt)),
        font,
        color,
        DespawnOnExit(InGameState::Hub),
    ));
    // Aviso de entrada: se rellena con `DockPrompt` cuando hay un planeta al alcance.
    let (font, _color) = text_style(28.0);
    commands.spawn((
        Name::new("dock_prompt"),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(72),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Text::new(""),
        font,
        TextColor(Color::srgb(1.0, 0.9, 0.4)),
        DockPromptText,
        DespawnOnExit(InGameState::Hub),
    ));
}

/// Texto del aviso de entrada a dimensión.
#[derive(Component)]
struct DockPromptText;

/// Muestra el planeta al alcance. La UI no lee `DockTarget` del Hub: recibe el mensaje.
fn update_dock_prompt(
    mut prompts: MessageReader<DockPrompt>,
    language: Res<Language>,
    mut active_dock: ResMut<ActiveDockPrompt>,
    mut text: Query<&mut Text, With<DockPromptText>>,
) {
    let mut updated = false;
    if let Some(prompt) = prompts.read().last() {
        active_dock.0 = Some(prompt.clone());
        updated = true;
    }
    if !updated && !language.is_changed() {
        return;
    }
    let Some(prompt) = active_dock.0.as_ref() else {
        return;
    };
    let Ok(mut text) = text.single_mut() else {
        return;
    };
    // PER-02: escritura sólo si el texto cambia.
    let next = match (prompt.dimension, prompt.locked) {
        (Some(dimension), true) => {
            let dim = format!("{dimension:?}");
            tr_args(*language, StringId::DockPromptLocked, &[("dim", &dim)])
        }
        (Some(dimension), false) => {
            let dim = format!("{dimension:?}");
            tr_args(*language, StringId::DockPromptReady, &[("dim", &dim)])
        }
        (None, _) => String::new(),
    };
    if **text != next {
        **text = next;
    }
}

fn update_hud(
    mut hud: Query<&mut Text, With<HudText>>,
    game: Res<State<InGameState>>,
    dimension: Option<Res<State<CurrentDimension>>>,
    actions: Res<PlayerActions>,
    language: Res<Language>,
) {
    let Ok(mut text) = hud.single_mut() else {
        return;
    };
    let location = match game.get() {
        InGameState::Hub => tr(*language, StringId::HudLocationHub).to_string(),
        InGameState::Dimension => {
            let dim = format!(
                "{:?}",
                dimension.map(|state| *state.get()).unwrap_or_default()
            );
            tr_args(*language, StringId::HudLocationDimension, &[("dim", &dim)])
        }
    };
    let hint = if actions.pressed(PlayerAction::Shoot) {
        tr(*language, StringId::HudShootingHint)
    } else {
        ""
    };
    // PER-02: sólo se reescribe el `Text` cuando cambia (Bevy re-layouta en
    // cada escritura; el HUD corría todos los frames en InGame).
    let next = format!("{location}{hint}");
    if **text != next {
        **text = next;
    }
}

fn show_toast(
    mut commands: Commands,
    mut completed: MessageReader<DimensionCompleted>,
    mut unlocked: MessageReader<EchoUnlocked>,
    mut save_failed: MessageReader<scar_core::messages::SaveFailed>,
    mut toasts: Query<(Entity, &mut Toast, &mut Text)>,
    language: Res<Language>,
    time: Res<Time>,
) {
    let mut kind: Option<ToastKind> = None;
    for done in completed.read() {
        kind = Some(if done.success {
            ToastKind::Completed(done.dimension)
        } else {
            ToastKind::Abandoned(done.dimension)
        });
    }
    for echo in unlocked.read() {
        kind = Some(ToastKind::Echo(echo.echo));
    }
    // El fallo de guardado es lo más urgente: se muestra por encima.
    for failed in save_failed.read() {
        kind = Some(ToastKind::SaveFailed(failed.reason.clone()));
    }

    if let Some(kind) = kind {
        // Un solo toast a la vez: se reemplaza el anterior.
        for (entity, _, _) in &toasts {
            commands.entity(entity).despawn();
        }
        let (font, color) = text_style(32.0);
        commands.spawn((
            Name::new("toast"),
            Node {
                position_type: PositionType::Absolute,
                top: px(80),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Text::new(kind.clone().render(*language)),
            font,
            TextColor(Color::srgb(1.0, 0.9, 0.4)),
            Toast {
                kind,
                timer: Timer::from_seconds(2.5, TimerMode::Once),
            },
            DespawnOnExit(AppState::InGame),
        ));
        let _ = color;
    }

    for (entity, mut toast, mut text) in &mut toasts {
        if language.is_changed() {
            **text = toast.kind.clone().render(*language);
        }
        toast.timer.tick(time.delta());
        if toast.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}
