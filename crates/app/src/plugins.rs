//! Composición de plugins del juego. El orden importa: Core primero.

use bevy::app::PluginGroupBuilder;
use bevy::prelude::*;
use scar_core::CorePlugin;

use crate::bridge::AudioBridgePlugin;
use crate::dimensions::DimensionsPlugin;

pub struct ScarPlugins;

impl PluginGroup for ScarPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add_group(
                DefaultPlugins
                    // Los assets viven en la raíz del workspace, no junto al binario.
                    // En release se despliegan junto al ejecutable (ver empaquetado).
                    .set(AssetPlugin {
                        file_path: workspace_asset_path(),
                        ..default()
                    }),
            )
            .add(CorePlugin)
            .add(scar_art_style::ArtStylePlugin)
            .add(scar_art_style::ScreenOutlinePlugin)
            .add(scar_ui::UiPlugin)
            .add(scar_audio::AudioPlugin)
            .add(scar_save::SavePlugin)
            // Puente save<->audio: la única capa que ve a scar_save, scar_audio
            // y scar_ui a la vez (auditoría #3).
            .add(AudioBridgePlugin)
            .add(scar_hub::HubPlugin)
            .add(DimensionsPlugin)
    }
}

/// Ruta a `assets/` relativa a la raíz del workspace.
///
/// `CARGO_MANIFEST_DIR` apunta a `crates/app` cuando se compila con cargo; en un
/// build empaquetado no existe y se usa `assets` junto al ejecutable.
///
/// En Android/iOS los assets viajan dentro del paquete y el backend del sistema
/// los sirve con la ruta por defecto (`assets`): usar la ruta del workspace de
/// desarrollo haría que no se encontrara ninguno.
fn workspace_asset_path() -> String {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        "assets".to_string()
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    match option_env!("CARGO_MANIFEST_DIR") {
        Some(dir) if cfg!(debug_assertions) => {
            format!("{dir}/../../assets")
        }
        _ => "assets".to_string(),
    }
}
