//! Datos del save: estado del jugador y progreso por dimensión.
//!
//! Es la "forma" estable del save. Cambiarla requiere subir [`CURRENT_SCHEMA`]
//! y añadir una migración en `crate::MIGRATIONS`.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use scar_core::input::KeyBindings;
use scar_core::localization::Language;
use scar_core::messages::EchoId;
use scar_core::states::DimensionId;

/// Versión actual del formato del save.
///
/// Historial: 1 = inicial · 2 = controles reasignables · 3 = idioma ·
/// 4 = ajustes de audio.
pub const CURRENT_SCHEMA: u32 = 4;

/// Contenido completo de un save.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Resource)]
#[serde(default)]
pub struct SaveData {
    pub schema_version: u32,
    pub player: PlayerState,
    pub echoes: EchoSet,
    /// Progreso por dimensión (BTreeMap implícito vía Vec ordenado por el enum).
    pub dimensions: Vec<DimensionProgress>,
    pub playtime_seconds: f64,
    /// Controles personalizados del jugador (migrados a valores por defecto en v1 -> v2).
    pub bindings: KeyBindings,
    /// Idioma elegido por el jugador (migrado a `Language::Es` en v2 -> v3).
    pub language: Language,
    /// Ajustes de audio elegidos por el jugador (añadidos en v4, migrados a
    /// los valores por defecto de `scar_audio::AudioSettings`).
    pub audio: AudioSave,
}

impl SaveData {
    /// Progreso de una dimensión, creándolo si no existe.
    pub fn dimension_mut(&mut self, dimension: DimensionId) -> &mut DimensionProgress {
        if let Some(index) = self
            .dimensions
            .iter()
            .position(|progress| progress.dimension == dimension)
        {
            return &mut self.dimensions[index];
        }
        self.dimensions.push(DimensionProgress {
            dimension,
            ..default()
        });
        self.dimensions.last_mut().expect("recién añadido")
    }

    pub fn dimension(&self, dimension: DimensionId) -> Option<&DimensionProgress> {
        self.dimensions
            .iter()
            .find(|progress| progress.dimension == dimension)
    }
}

/// Estado del jugador persistente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerState {
    /// Reservado (auditoría DAT-03): la posición de la nave aún no la escribe
    /// ningún sistema de gameplay; se conserva para no romper el esquema.
    pub position: [f32; 3],
    pub last_dimension: Option<DimensionId>,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            position: [0.0, 0.0, 0.0],
            last_dimension: None,
        }
    }
}

/// Ecos desbloqueados (sin duplicados).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EchoSet {
    pub unlocked: BTreeSet<EchoKey>,
}

/// Clave estable del Eco en el save (no depende del orden del enum).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EchoKey {
    Dash,
    SlowTime,
    Shield,
    Magnet,
    Glide,
}

impl From<EchoId> for EchoKey {
    fn from(echo: EchoId) -> Self {
        match echo {
            EchoId::Dash => EchoKey::Dash,
            EchoId::SlowTime => EchoKey::SlowTime,
            EchoId::Shield => EchoKey::Shield,
            EchoId::Magnet => EchoKey::Magnet,
            EchoId::Glide => EchoKey::Glide,
        }
    }
}

impl From<EchoKey> for EchoId {
    fn from(key: EchoKey) -> Self {
        match key {
            EchoKey::Dash => EchoId::Dash,
            EchoKey::SlowTime => EchoId::SlowTime,
            EchoKey::Shield => EchoId::Shield,
            EchoKey::Magnet => EchoId::Magnet,
            EchoKey::Glide => EchoId::Glide,
        }
    }
}

impl EchoSet {
    pub fn unlock(&mut self, echo: EchoId) -> bool {
        self.unlocked.insert(echo.into())
    }

    pub fn contains(&self, key: EchoKey) -> bool {
        self.unlocked.contains(&key)
    }

    pub fn iter_ids(&self) -> impl Iterator<Item = EchoId> + '_ {
        self.unlocked.iter().copied().map(EchoId::from)
    }
}

/// Progreso en una dimensión.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DimensionProgress {
    pub dimension: DimensionId,
    pub completed: bool,
    pub times_completed: u32,
    /// Reservados (auditoría DAT-03): ningún sistema los escribe todavía;
    /// se conservan en el esquema porque eliminarlos obligaría a una migración.
    pub best_time_seconds: Option<f64>,
    pub best_score: u32,
}

impl Default for DimensionProgress {
    fn default() -> Self {
        Self {
            dimension: DimensionId::None,
            completed: false,
            times_completed: 0,
            best_time_seconds: None,
            best_score: 0,
        }
    }
}

/// Ajustes de audio persistidos (schema 4).
///
/// Los valores por defecto replican `scar_audio::AudioSettings::default`;
/// `scar_save` no puede depender de `scar_audio` (misma capa), de modo que la
/// sincronización vivo<->save la hace el puente de `scar_app`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioSave {
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub muted: bool,
}

impl Default for AudioSave {
    fn default() -> Self {
        Self {
            music_volume: 0.6,
            sfx_volume: 0.8,
            muted: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dimension_progress_is_created_once() {
        let mut save = SaveData::default();
        save.dimension_mut(DimensionId::Dim01).times_completed += 1;
        save.dimension_mut(DimensionId::Dim01).times_completed += 1;
        assert_eq!(save.dimensions.len(), 1);
        assert_eq!(
            save.dimension(DimensionId::Dim01).unwrap().times_completed,
            2
        );
    }

    #[test]
    fn echo_set_has_no_duplicates() {
        let mut echoes = EchoSet::default();
        assert!(echoes.unlock(EchoId::Dash));
        assert!(!echoes.unlock(EchoId::Dash));
        assert_eq!(echoes.unlocked.len(), 1);
    }
}
