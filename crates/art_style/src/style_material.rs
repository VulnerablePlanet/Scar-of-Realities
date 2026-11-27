//! Material del estilo visual propio: contorno irregular + textura pictórica.
//!
//! Se construye como `ExtendedMaterial<StandardMaterial, StyleExtension>`:
//! conserva todo el pipeline PBR de Bevy (texturas, UVs, sombras, prepass) y
//! añade un fragment shader WESL propio (`assets/shaders/style.wesl`).
//!
//! Todas las dimensiones usan este material a través de `scar_art_style`;
//! ninguna dimensión define su propio look.

use bevy::pbr::{ExtendedMaterial, MaterialExtension, StandardMaterial};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

/// Ruta del shader del estilo dentro de `assets/`.
pub const STYLE_SHADER_PATH: &str = "shaders/style.wesl";

/// Material del estilo.
pub type StyleMaterial = ExtendedMaterial<StandardMaterial, StyleExtension>;

/// Datos propios del estilo, añadidos al material estándar.
/// Las bindings empiezan en 100 para no colisionar con las del material base.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct StyleExtension {
    #[uniform(100)]
    pub outline_color: LinearRgba,
    /// x = ancho de contorno, y = escala de ruido, z = fuerza pictórica, w = semilla
    #[uniform(101)]
    pub params: Vec4,
    /// x = umbral de tinta, y = jitter del umbral, z = intensidad de tinta,
    /// w = octavas de fBm (1..4)
    #[uniform(102)]
    pub ink: Vec4,
}

impl Default for StyleExtension {
    fn default() -> Self {
        Self {
            outline_color: LinearRgba::new(0.02, 0.0, 0.05, 1.0),
            params: Vec4::new(0.8, 3.0, 0.7, 0.0),
            ink: Vec4::new(0.18, 0.10, 1.0, 3.0),
        }
    }
}

impl MaterialExtension for StyleExtension {
    fn fragment_shader() -> ShaderRef {
        STYLE_SHADER_PATH.into()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        STYLE_SHADER_PATH.into()
    }
}

/// Construye un material del estilo a partir de una paleta.
pub fn style_material(base: StandardMaterial, params: &StyleParams) -> StyleMaterial {
    ExtendedMaterial {
        base,
        extension: StyleExtension {
            outline_color: params.outline_color,
            params: Vec4::new(
                params.outline_width,
                params.noise_scale,
                params.painterly_strength,
                params.seed,
            ),
            ink: Vec4::new(
                params.ink_threshold,
                params.ink_jitter,
                params.ink_strength,
                params.fbm_octaves as f32,
            ),
        },
    }
}

/// Parámetros del estilo compartidos por todos los materiales.
///
/// Se cargan por dimensión desde RON (`DimensionStyleProfile`): mismos roles,
/// distinta paleta e intensidad.
#[derive(Clone, Debug)]
pub struct StyleParams {
    pub base_color: LinearRgba,
    pub outline_color: LinearRgba,
    /// Ancho del contorno en el rango 0..1.
    pub outline_width: f32,
    /// Frecuencia del ruido pictórico (más alto = manchas más pequeñas).
    pub noise_scale: f32,
    /// Mezcla entre textura plana (0) y pictórica (1).
    pub painterly_strength: f32,
    /// Semilla del ruido para que dos objetos no se vean idénticos.
    pub seed: f32,
    /// Umbral de cobertura de la tinta (0 = todo contorno, 1 = nada).
    pub ink_threshold: f32,
    /// Perturbación del umbral por ruido (contorno irregular).
    pub ink_jitter: f32,
    /// Intensidad final de la tinta (0 = sin contorno).
    pub ink_strength: f32,
    /// Octavas de fBm (1..4); menos octavas = más barato.
    pub fbm_octaves: u8,
}

impl Default for StyleParams {
    fn default() -> Self {
        Self {
            base_color: LinearRgba::new(0.55, 0.22, 0.78, 1.0),
            outline_color: LinearRgba::new(0.02, 0.0, 0.05, 1.0),
            outline_width: 0.8,
            noise_scale: 3.0,
            painterly_strength: 0.7,
            seed: 0.0,
            ink_threshold: 0.18,
            ink_jitter: 0.10,
            ink_strength: 1.0,
            fbm_octaves: 3,
        }
    }
}

impl StyleParams {
    /// Perfil de bajo coste (Steam Deck / fallback): menos octavas, menos jitter.
    pub fn low() -> Self {
        Self {
            fbm_octaves: 2,
            ink_jitter: 0.06,
            painterly_strength: 0.5,
            ..Self::default()
        }
    }

    /// Perfil de alta calidad (PC potente): más octavas y detalle.
    pub fn high() -> Self {
        Self {
            fbm_octaves: 4,
            ink_jitter: 0.14,
            painterly_strength: 0.85,
            ..Self::default()
        }
    }
}
