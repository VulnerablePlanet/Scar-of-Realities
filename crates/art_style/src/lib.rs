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
pub use procedural::{painterly_brush_texture, surreal_pillar_mesh};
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
            .add_plugins(MaterialPlugin::<StyleMaterial>::default());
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
