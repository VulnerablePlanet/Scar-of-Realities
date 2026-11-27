//! Ruido del multiverso: fuente única de dificultad y variación.
//!
//! Las dimensiones no codifican dificultad en su lógica: leen este resource
//! (cargado de datos RON en producción) y lo escalan a sus parámetros.

use bevy::prelude::*;

/// Valor normalizado 0..1. 0 = más fácil, 1 = más difícil.
#[derive(Resource, Debug, Clone, Copy)]
pub struct MultiverseNoise(pub f32);

impl Default for MultiverseNoise {
    fn default() -> Self {
        Self(0.5)
    }
}

impl MultiverseNoise {
    pub fn clamped(self) -> f32 {
        self.0.clamp(0.0, 1.0)
    }

    /// Escala el ruido a un rango concreto.
    pub fn scaled(self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.clamped()
    }
}
