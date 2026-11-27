//! Binario delgado: compone plugins, no contiene lógica de juego.

use bevy::prelude::*;
use scar_app::boot::BootPlugin;
use scar_app::plugins::ScarPlugins;

fn main() {
    App::new()
        .add_plugins(ScarPlugins)
        .add_plugins(BootPlugin)
        .run();
}
