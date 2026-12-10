//! Núcleo compartido del juego: estados, contrato de dimensión, mensajes, localización y errores.
//!
//! Regla de dependencias: este crate no depende de ningún otro crate del workspace.

pub mod dimension;
pub mod errors;
pub mod input;
pub mod localization;
pub mod messages;
pub mod noise;
pub mod plugins;
pub mod states;
pub mod time;

use bevy::prelude::*;

/// Reexportaciones de uso común para los crates de juego.
pub mod prelude {
    pub use crate::dimension::{Dimension, DimensionCleanup, DimensionRoot, add_dimension};
    pub use crate::errors::GameError;
    pub use crate::input::{PlayerAction, PlayerActions};
    pub use crate::localization::{Language, StringId, tr, tr_args};
    pub use crate::messages::{
        DimensionCompleted, DimensionFailed, DockPrompt, EchoId, EchoUnlocked, PlayerModifiers,
        SaveAvailable, SaveFailed,
    };
    pub use crate::noise::MultiverseNoise;
    pub use crate::plugins::add_shared_plugin;
    pub use crate::states::{AppState, CurrentDimension, DimensionId, InGameState};
}

pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<localization::Language>() {
            app.insert_resource(localization::detect_system_language());
        }
        app.add_plugins(errors::ErrorHandlingPlugin)
            .add_plugins(input::KeyboardActionPlugin)
            .init_state::<states::AppState>()
            .add_sub_state::<states::InGameState>()
            .add_sub_state::<states::CurrentDimension>()
            .init_resource::<states::DimensionId>()
            .init_resource::<messages::PlayerModifiers>()
            .init_resource::<noise::MultiverseNoise>()
            // Dueño único de los mensajes de dominio: el resto de plugins los
            // leen y escriben, pero nunca los vuelven a registrar (auditoría #9).
            .add_message::<messages::DimensionCompleted>()
            .add_message::<messages::DimensionFailed>()
            .add_message::<messages::EchoUnlocked>()
            .add_message::<messages::DockPrompt>()
            .add_message::<messages::GameCompleted>()
            .add_message::<messages::NewGameRequested>()
            .add_message::<messages::SaveAvailable>()
            .add_message::<messages::SaveFailed>()
            .add_message::<messages::GraphicsQualityChanged>()
            .add_message::<messages::AudioSettingsChanged>();
    }
}
