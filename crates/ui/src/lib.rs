//! UI del juego: HUD y pantallas.
//!
//! Reglas:
//! - La UI nunca lee resources internos de una dimensiÃ³n: se alimenta de
//!   `Messages` del dominio (`DimensionCompleted`, `EchoUnlocked`).
//! - Todo nodo se marca con `DespawnOnExit` del estado en el que vive.
//! - La tipografÃ­a usa la fuente por defecto de Bevy (`default_font`).

pub mod menus;
pub mod settings;

use bevy::prelude::*;
use bevy::state::state_scoped::DespawnOnExit;
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::messages::{DimensionCompleted, DockPrompt, EchoUnlocked};
use scar_core::states::{AppState, InGameState};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EndingState>()
            .add_systems(OnEnter(AppState::InGame), spawn_hud)
            .add_systems(OnEnter(InGameState::Hub), spawn_hub_prompt)
            .add_plugins(menus::MenusPlugin)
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
                Text::new("Las diez realidades vuelven a latir"),
                font.clone(),
                TextColor(Color::srgb(0.5, 1.0, 0.8)),
            ));
            let (small, _) = text_style(22.0);
            parent.spawn((
                Text::new("Enter para volver al menú"),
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

/// Marcador del texto del HUD.
#[derive(Component)]
struct HudText;

/// Mensaje breve en pantalla (p. ej. "Eco desbloqueado").
#[derive(Component)]
struct Toast {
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

fn spawn_hub_prompt(mut commands: Commands) {
    let (font, color) = text_style(24.0);
    commands.spawn((
        Name::new("hub_prompt"),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(24),
            left: px(24),
            ..default()
        },
        Text::new("WASD mover  Q/E subir-bajar  Enter entrar a la dimensiÃ³n"),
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

/// Texto del aviso de entrada a dimensiÃ³n.
#[derive(Component)]
struct DockPromptText;

/// Muestra el planeta al alcance. La UI no lee `DockTarget` del Hub: recibe el mensaje.
fn update_dock_prompt(
    mut prompts: MessageReader<DockPrompt>,
    mut text: Query<&mut Text, With<DockPromptText>>,
) {
    let Some(prompt) = prompts.read().last() else {
        return;
    };
    let Ok(mut text) = text.single_mut() else {
        return;
    };
    **text = match (prompt.dimension, prompt.locked) {
        (Some(dimension), true) => format!(
            "{:?} está en un anillo cerrado: completa 2 dimensiones del anillo anterior",
            dimension
        ),
        (Some(dimension), false) => format!("Enter para entrar a {:?}", dimension),
        (None, _) => String::new(),
    };
}

fn update_hud(
    mut hud: Query<&mut Text, With<HudText>>,
    game: Res<State<InGameState>>,
    dimension: Option<Res<State<scar_core::states::CurrentDimension>>>,
    actions: Res<PlayerActions>,
) {
    let Ok(mut text) = hud.single_mut() else {
        return;
    };
    let location = match game.get() {
        InGameState::Hub => "Hub".to_string(),
        InGameState::Dimension => format!(
            "DimensiÃ³n {:?}",
            dimension.map(|state| *state.get()).unwrap_or_default()
        ),
    };
    let hint = if actions.pressed(PlayerAction::Shoot) {
        " [disparando]"
    } else {
        ""
    };
    **text = format!("{location}{hint}");
}

fn show_toast(
    mut commands: Commands,
    mut completed: MessageReader<DimensionCompleted>,
    mut unlocked: MessageReader<EchoUnlocked>,
    mut toasts: Query<(Entity, &mut Toast)>,
    time: Res<Time>,
) {
    let mut message: Option<String> = None;
    for done in completed.read() {
        message = Some(if done.success {
            format!("Â¡DimensiÃ³n {:?} completada!", done.dimension)
        } else {
            format!("DimensiÃ³n {:?} abandonada", done.dimension)
        });
    }
    for echo in unlocked.read() {
        message = Some(format!("Eco desbloqueado: {:?}", echo.echo));
    }

    if let Some(message) = message {
        // Un solo toast a la vez: se reemplaza el anterior.
        for (entity, _) in &toasts {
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
            Text::new(message),
            font,
            TextColor(Color::srgb(1.0, 0.9, 0.4)),
            Toast {
                timer: Timer::from_seconds(2.5, TimerMode::Once),
            },
            DespawnOnExit(AppState::InGame),
        ));
        let _ = color;
    }

    for (entity, mut toast) in &mut toasts {
        toast.timer.tick(time.delta());
        if toast.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}
