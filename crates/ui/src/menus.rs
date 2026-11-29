//! Menú de pausa y pantallas de juego.
//!
//! Reglas:
//! - La UI no lee resources de otros dominios: reacciona a `PlayerActions` y
//!   a mensajes del dominio.
//! - Todo nodo vive dentro del estado correspondiente con `DespawnOnExit`.
//! - La pausa congela el tiempo virtual (`Time<Virtual>`), no solo la UI.

use bevy::prelude::*;
use bevy::state::state_scoped::DespawnOnExit;
use scar_core::input::{PlayerAction, PlayerActions};
use scar_core::states::AppState;

/// Estado de pausa, independiente del estado de juego: pausar no desmonta la
/// escena, solo congela la simulación.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PauseState {
    #[default]
    Running,
    Paused,
}

pub struct MenusPlugin;

impl Plugin for MenusPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<PauseState>()
            .add_systems(Update, toggle_pause.run_if(in_state(AppState::InGame)))
            .add_systems(OnEnter(PauseState::Paused), (spawn_pause_menu, pause_time))
            .add_systems(OnExit(PauseState::Paused), unpause_time);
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

fn spawn_pause_menu(mut commands: Commands) {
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
                row_gap: px(12),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.0, 0.05, 0.75)),
            DespawnOnExit(PauseState::Paused),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("PAUSA"),
                TextFont {
                    font_size: 48.0.into(),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            parent.spawn((
                Text::new("Esc para continuar"),
                TextFont {
                    font_size: 22.0.into(),
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.8, 0.9)),
            ));
        });
}
