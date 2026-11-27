//! Registro de las dimensiones. El contrato vive en scar_core.

use bevy::prelude::*;

pub struct DimensionsPlugin;

impl Plugin for DimensionsPlugin {
    fn build(&self, app: &mut App) {
        scar_dim_01::register(app);
        scar_dim_02::register(app);
        scar_dim_03::register(app);
        scar_dim_04::register(app);
        scar_dim_05::register(app);
        scar_dim_06::register(app);
        scar_dim_07::register(app);
        scar_dim_08::register(app);
        scar_dim_09::register(app);
        scar_dim_10::register(app);
    }
}
