//! Perfiles de estilo por dimensión.
//!
//! La gramática visual es común (roles de color y señales), pero cada dimensión
//! ajusta paleta, intensidad y coste. Se cargan desde RON con hot-reload en una
//! fase posterior; aquí viven los perfiles por defecto en código.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::style_material::StyleParams;

/// Perfil de una dimensión o del Hub.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DimensionStyleProfile {
    pub name: String,
    pub params: StyleParamsData,
}

impl DimensionStyleProfile {
    /// Perfil visual de Dimensión 04 (Vórtice): alta legibilidad y tinta marcada.
    pub fn vortex_dim04() -> Self {
        Self {
            name: "dim_04_vortex".into(),
            params: StyleParamsData {
                outline_width: 0.85,
                noise_scale: 2.6,
                painterly_strength: 0.75,
                ink_threshold: 0.20,
                ink_jitter: 0.10,
                ink_strength: 1.0,
                fbm_octaves: 3,
            },
        }
    }
}

/// Datos serializables de `StyleParams` (RON).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StyleParamsData {
    pub outline_width: f32,
    pub noise_scale: f32,
    pub painterly_strength: f32,
    pub ink_threshold: f32,
    pub ink_jitter: f32,
    pub ink_strength: f32,
    pub fbm_octaves: u8,
}

impl From<&StyleParams> for StyleParamsData {
    fn from(params: &StyleParams) -> Self {
        Self {
            outline_width: params.outline_width,
            noise_scale: params.noise_scale,
            painterly_strength: params.painterly_strength,
            ink_threshold: params.ink_threshold,
            ink_jitter: params.ink_jitter,
            ink_strength: params.ink_strength,
            fbm_octaves: params.fbm_octaves,
        }
    }
}

impl StyleParamsData {
    /// Aplica el perfil sobre los parámetros base (conserva paleta y semilla).
    pub fn apply_to(&self, base: &StyleParams) -> StyleParams {
        StyleParams {
            outline_width: self.outline_width,
            noise_scale: self.noise_scale,
            painterly_strength: self.painterly_strength,
            ink_threshold: self.ink_threshold,
            ink_jitter: self.ink_jitter,
            ink_strength: self.ink_strength,
            fbm_octaves: self.fbm_octaves,
            ..base.clone()
        }
    }
}

/// Rol visual de gameplay: separa el significado de la identidad cromática.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameplayVisualRole {
    Player,
    Enemy,
    Traversable,
    Interaction,
    Hazard,
    Background,
}

impl GameplayVisualRole {
    /// Color base de alto contraste por rol semántico.
    pub fn default_color(self) -> Color {
        match self {
            GameplayVisualRole::Player => Color::srgb(0.20, 0.92, 0.95),
            GameplayVisualRole::Enemy => Color::srgb(0.95, 0.30, 0.28),
            GameplayVisualRole::Traversable => Color::srgb(0.32, 0.22, 0.56),
            GameplayVisualRole::Interaction => Color::srgb(1.0, 0.84, 0.22),
            GameplayVisualRole::Hazard => Color::srgb(0.98, 0.45, 0.12),
            GameplayVisualRole::Background => Color::srgb(0.62, 0.24, 0.78),
        }
    }
}

/// Setting de calidad: elige el número de octavas y extras sin tocar
/// las opciones de accesibilidad.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StyleQuality {
    Low,
    #[default]
    Medium,
    High,
}

impl StyleQuality {
    pub fn params(self) -> StyleParams {
        match self {
            StyleQuality::Low => StyleParams::low(),
            StyleQuality::Medium => StyleParams::default(),
            StyleQuality::High => StyleParams::high(),
        }
    }
}

/// Intensidad artística 0..100 %: escala el grano y la tinta decorativa pero
/// nunca desactiva señales de gameplay.
#[derive(Resource, Debug, Clone, Copy)]
pub struct ArtisticIntensity(pub f32);

impl Default for ArtisticIntensity {
    fn default() -> Self {
        Self(1.0)
    }
}

impl ArtisticIntensity {
    /// Parámetros con la intensidad aplicada.
    pub fn apply(self, params: &StyleParams) -> StyleParams {
        let factor = self.0.clamp(0.0, 1.0);
        StyleParams {
            painterly_strength: params.painterly_strength * factor,
            ink_jitter: params.ink_jitter * factor,
            ..params.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quality_presets_are_ordered_by_cost() {
        assert!(StyleQuality::Low.params().fbm_octaves < StyleQuality::High.params().fbm_octaves);
    }

    #[test]
    fn zero_intensity_keeps_gameplay_signals() {
        let base = StyleParams::default();
        let params = ArtisticIntensity(0.0).apply(&base);
        assert_eq!(params.painterly_strength, 0.0);
        // La fuerza de la tinta no se apaga: es señal de legibilidad.
        assert_eq!(params.ink_strength, base.ink_strength);
    }

    #[test]
    fn profile_serializes_roundtrip() {
        let profile = DimensionStyleProfile {
            name: "dim_01".into(),
            params: StyleParamsData::from(&StyleParams::high()),
        };
        let text = ron::to_string(&profile).unwrap();
        let back: DimensionStyleProfile = ron::from_str(&text).unwrap();
        assert_eq!(back.params.fbm_octaves, 4);
    }
}
