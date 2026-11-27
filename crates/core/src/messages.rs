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

/// La dimensión falló y el FallbackErrorHandler pidió volver al Hub.
#[derive(Message, Debug, Clone)]
pub struct DimensionFailed {
    pub dimension: CurrentDimension,
    pub reason: String,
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
