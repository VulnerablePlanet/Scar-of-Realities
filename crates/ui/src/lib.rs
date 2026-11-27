//! UI del juego: HUD y pantallas.
//!
//! Reglas:
//! - La UI nunca lee resources internos de una dimensión: se alimenta de
//!   `Messages` del dominio (`DimensionCompleted`, `EchoUnlocked`).
//! - Todo nodo se marca con `DespawnOnExit` del estado en el que vive.
//! - La tipografía usa la fuente por defecto de Bevy (`default_font`).

use bevy::prelude::*;
use bevy::state::state_scoped::DespawnOnExit;
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::messages::{DimensionCompleted, EchoUnlocked};
use scar_core::states::{AppState, InGameState};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), spawn_hud)
            .add_systems(OnEnter(InGameState::Hub), spawn_hub_prompt)
            .add_systems(
                Update,
                (update_hud, show_toast).run_if(in_state(AppState::InGame)),
            );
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
        Text::new("WASD mover  Enter entrar a la dimensión"),
        font,
        color,
        DespawnOnExit(InGameState::Hub),
    ));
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
            "Dimensión {:?}",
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
            format!("¡Dimensión {:?} completada!", done.dimension)
        } else {
            format!("Dimensión {:?} abandonada", done.dimension)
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
