//! Botones táctiles de acción para móvil (COR-02 de la auditoría).
//!
//! Sin ellos la entrada táctil sólo generaba `Move*` y `Shoot`
//! (`scar_core::input::update_touch_actions`): era imposible entrar a una
//! dimensión (`Interact`), pausar (`Pause`) o impulsar (`Boost`). Cada toque
//! emite un pulso de un frame hacia [`TouchButtons`], que `PlayerActions`
//! fusiona como una cuarta fuente de entrada (teclado, mando, toques, botones).
//!
//! Los botones sólo se spawnean cuando existe el recurso `Touches`
//! (dispositivos con pantalla táctil); en escritorio no aparecen.

use bevy::prelude::*;
use bevy::state::state_scoped::DespawnOnExit;
use scar_core::input::{PlayerAction, TouchButtons};
use scar_core::states::AppState;

/// Marcador de un botón de acción táctil.
#[derive(Component, Debug, Clone, Copy)]
pub struct TouchActionButton(pub PlayerAction);

/// Botones a generar: (acción, glifo). El glifo es un símbolo neutro (no
/// depende del idioma) para no acoplar el HUD táctil al catálogo de
/// traducciones.
pub const TOUCH_BUTTONS: [(PlayerAction, &str); 3] = [
    (PlayerAction::Interact, "A"),
    (PlayerAction::Pause, "II"),
    (PlayerAction::Boost, "»"),
];

pub struct TouchHudPlugin;

impl Plugin for TouchHudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TouchButtons>()
            .add_systems(OnEnter(AppState::InGame), spawn_touch_buttons);
    }
}

/// Spawnea la barra de acciones sólo en dispositivos táctiles.
fn spawn_touch_buttons(mut commands: Commands, touches: Option<Res<bevy::input::touch::Touches>>) {
    if touches.is_none() {
        return;
    }
    for (index, (action, glyph)) in TOUCH_BUTTONS.into_iter().enumerate() {
        commands
            .spawn((
                TouchActionButton(action),
                Name::new(format!("touch_button_{action:?}")),
                Node {
                    position_type: PositionType::Absolute,
                    right: px(24 + index as u32 * 96),
                    bottom: px(24),
                    width: px(80),
                    height: px(80),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.3, 0.2, 0.45, 0.55)),
                DespawnOnExit(AppState::InGame),
            ))
            .observe(
                move |click: On<PointerClick>, mut buttons: ResMut<TouchButtons>| {
                    if click.button != PointerButton::Primary {
                        return;
                    }
                    // Pulso de un frame: `clear_button_pulses` lo consume en el
                    // próximo PreUpdate y `just_pressed` ve siempre un flanco.
                    buttons.press(action);
                },
            )
            .with_children(|parent| {
                parent.spawn((
                    Text::new(glyph),
                    TextFont {
                        font_size: 28.0.into(),
                        ..default()
                    },
                    TextColor(Color::srgba(0.9, 0.9, 0.95, 0.9)),
                ));
            });
    }
}
