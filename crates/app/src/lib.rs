//! Librería del binario: expone la composición de plugins y el punto de entrada
//! multiplataforma (`#[bevy_main]`) para escritorio, móvil y tests de integración.

use bevy::prelude::*;

pub mod boot;
pub mod bridge;
pub mod dimensions;
pub mod plugins;

/// Punto de entrada compartido entre el binario de escritorio (`src/main.rs`) y
/// los objetivos móviles.
///
/// En `target_os = "android"`, `#[bevy_main]` genera el símbolo `android_main`
/// que inicializa `bevy::android::ANDROID_APP` antes de invocar `main()`.
#[bevy_main]
pub fn main() {
    App::new()
        .add_plugins(plugins::ScarPlugins)
        .add_plugins(boot::BootPlugin)
        .run();
}
