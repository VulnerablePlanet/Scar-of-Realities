//! Estilo visual: contornos irregulares, texturas pictóricas, paletas saturadas.
//!
//! Todo material del juego pasa por aquí; ninguna dimensión define su propio look.
//! La gramática visual es común y cada dimensión ajusta su perfil
//! (`DimensionStyleProfile`), no su shader.

use bevy::pbr::MaterialPlugin;
use bevy::prelude::*;

pub mod outline;
pub mod procedural;
pub mod profiles;
pub mod style_material;

pub use outline::{
    OUTLINE_SHADER_PATH, OutlineSettings, ScreenOutlinePlugin, enable_outline_on_camera,
};
pub use procedural::{
    CharacterPart, MIDNIGHT_GOSPEL_PALETTE, alien_character_parts, midnight_gospel_texture,
    painterly_brush_texture, surreal_pillar_mesh,
};
pub use profiles::{
    ArtisticIntensity, DimensionStyleProfile, GameplayVisualRole, StyleParamsData, StyleQuality,
};
pub use style_material::{
    STYLE_SHADER_PATH, StyleExtension, StyleMaterial, StyleParams, style_material,
};

pub struct ArtStylePlugin;

impl Plugin for ArtStylePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ArtStyle>()
            .init_resource::<StyleQuality>()
            .init_resource::<ArtisticIntensity>()
            // `GraphicsQualityChanged` lo registra `CorePlugin` (dueño único).
            .add_systems(Update, apply_graphics_quality)
            .add_plugins(MaterialPlugin::<StyleMaterial>::default());
    }
}

/// Aplica la calidad elegida en el menú.
///
/// No hay que tocar materiales ya creados: las dimensiones leen `StyleQuality`
/// al entrar, así que el cambio surte efecto en la siguiente dimensión.
fn apply_graphics_quality(
    mut changed: MessageReader<scar_core::messages::GraphicsQualityChanged>,
    mut quality: ResMut<StyleQuality>,
) {
    let Some(latest) = changed.read().last() else {
        return;
    };
    *quality = match latest.quality {
        scar_core::messages::GraphicsQuality::Low => StyleQuality::Low,
        scar_core::messages::GraphicsQuality::Medium => StyleQuality::Medium,
        scar_core::messages::GraphicsQuality::High => StyleQuality::High,
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use scar_core::messages::{GraphicsQuality, GraphicsQualityChanged};

    #[test]
    fn graphics_quality_message_updates_style_quality() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<StyleQuality>()
            .add_message::<GraphicsQualityChanged>()
            .add_systems(Update, apply_graphics_quality);

        app.world_mut().write_message(GraphicsQualityChanged {
            quality: GraphicsQuality::Low,
        });
        app.update();
        assert_eq!(*app.world().resource::<StyleQuality>(), StyleQuality::Low);

        app.world_mut().write_message(GraphicsQualityChanged {
            quality: GraphicsQuality::High,
        });
        app.update();
        assert_eq!(*app.world().resource::<StyleQuality>(), StyleQuality::High);
    }
}

/// Paleta y parámetros globales del estilo.
#[derive(Resource, Debug, Clone, Default)]
pub struct ArtStyle {
    pub params: StyleParams,
}

/// Parámetros efectivos: calidad elegida + intensidad artística del usuario.
pub fn effective_params(
    base: &StyleParams,
    quality: StyleQuality,
    intensity: ArtisticIntensity,
) -> StyleParams {
    let quality_params = quality.params();
    let merged = StyleParams {
        // Paleta y semilla vienen del perfil artístico; el coste, de la calidad.
        outline_color: base.outline_color,
        base_color: base.base_color,
        seed: base.seed,
        ..quality_params
    };
    intensity.apply(&merged)
}
