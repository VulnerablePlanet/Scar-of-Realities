//! Mensajes de dominio entre plugins.
//!
//! `Messages` para eventos de juego (una dimensión nunca escribe resources de otra),
//! `Observers` para reacciones locales de una entidad.

use bevy::prelude::*;

use crate::states::CurrentDimension;

/// La dimensión terminó (éxito o abandono).
#[derive(Message, Debug, Clone)]
pub struct DimensionCompleted {
    pub dimension: CurrentDimension,
    pub success: bool,
}

/// El jugador está a punto de entrar a una dimensión desde el Hub
/// (`None` = ya no hay planeta al alcance). La UI lo muestra; el Hub lo decide.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct DockPrompt {
    pub dimension: Option<CurrentDimension>,
    /// El anillo de esa dimensión aún está cerrado: se muestra el motivo en
    /// vez de "Enter para entrar".
    pub locked: bool,
}

/// La dimensión falló y el FallbackErrorHandler pidió volver al Hub.
#[derive(Message, Debug, Clone)]
pub struct DimensionFailed {
    pub dimension: CurrentDimension,
    pub reason: String,
}

/// Indica a la UI si existe una partida guardada disponible para continuar.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaveAvailable {
    pub available: bool,
}

/// Eco desbloqueado; modifica `PlayerModifiers`, nunca desbloquea mecánicas.
#[derive(Message, Debug, Clone)]
pub struct EchoUnlocked {
    pub echo: EchoId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EchoId {
    Dash,
    SlowTime,
    Shield,
    Magnet,
    Glide,
}

/// El jugador pidió empezar una partida nueva desde el menú.
///
/// Lo consumen el save (reinicia los datos) y el Hub (reinicia el progreso);
/// "Continuar" no lo emite.
#[derive(Message, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NewGameRequested;

/// El jugador completó todas las dimensiones: el bucle se cierra.
///
/// Lo emite el Hub y lo consumen la UI (pantalla de cierre) y el save.
#[derive(Message, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GameCompleted;

/// Calidad gráfica elegida por el jugador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GraphicsQuality {
    Low,
    #[default]
    Medium,
    High,
}

impl GraphicsQuality {
    /// Siguiente nivel en ciclo (para el menú).
    pub fn next(self) -> Self {
        match self {
            GraphicsQuality::Low => GraphicsQuality::Medium,
            GraphicsQuality::Medium => GraphicsQuality::High,
            GraphicsQuality::High => GraphicsQuality::Low,
        }
    }

    /// Clave de traducción del nivel gráfico.
    pub const fn string_id(self) -> crate::localization::StringId {
        match self {
            GraphicsQuality::Low => crate::localization::StringId::QualityLow,
            GraphicsQuality::Medium => crate::localization::StringId::QualityMedium,
            GraphicsQuality::High => crate::localization::StringId::QualityHigh,
        }
    }

    /// Etiqueta visible en el idioma indicado.
    pub fn label_in(self, lang: crate::localization::Language) -> &'static str {
        crate::localization::tr(lang, self.string_id())
    }

    /// Etiqueta visible en español.
    pub fn label(self) -> &'static str {
        self.label_in(crate::localization::Language::Es)
    }
}

/// El jugador cambió la calidad gráfica desde la UI.
///
/// La UI no conoce `scar_art_style`: emite el mensaje y el estilo lo aplica.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphicsQualityChanged {
    pub quality: GraphicsQuality,
}

/// El jugador cambió los ajustes de audio desde la UI.
///
/// La UI no conoce el crate de audio: emite este mensaje y `scar_audio` lo
/// aplica a sus canales.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct AudioSettingsChanged {
    /// Volumen de música 0..1.
    pub music_volume: f32,
    /// Volumen de efectos 0..1.
    pub sfx_volume: f32,
    pub muted: bool,
}

/// Modificadores genéricos que las dimensiones leen; nunca por nombre de Eco.
#[derive(Resource, Debug, Default, Clone)]
pub struct PlayerModifiers {
    pub dash: bool,
    pub slow_time: bool,
    pub shield: bool,
    pub magnet: bool,
    pub glide: bool,
}

impl PlayerModifiers {
    pub fn apply(&mut self, echo: EchoId) {
        match echo {
            EchoId::Dash => self.dash = true,
            EchoId::SlowTime => self.slow_time = true,
            EchoId::Shield => self.shield = true,
            EchoId::Magnet => self.magnet = true,
            EchoId::Glide => self.glide = true,
        }
    }
}
