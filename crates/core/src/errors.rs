//! Manejo de errores: los sistemas devuelven `Result` y un handler propio
//! registra con contexto en lugar de re-panicar.
//!
//! En Bevy 0.20 el handler por defecto (`match_severity`) respeta la severidad del
//! error: un `Result::Err` devuelto desde un sistema con `Severity::Error` solo se
//! registra, no hace panic. Se instala igualmente un handler explícito para
//! garantizar el comportamiento en cualquier build y dejar el punto de extensión.

use bevy::ecs::error::{ErrorContext, Severity, panic};
use bevy::prelude::*;

use crate::messages::DimensionFailed;
use crate::states::CurrentDimension;

#[derive(Debug, thiserror::Error)]
pub enum GameError {
    #[error("asset de dimensión no disponible: {0}")]
    MissingAsset(String),
    #[error("dato de juego inválido: {0}")]
    InvalidData(String),
    #[error("error de guardado: {0}")]
    Save(String),
}

pub struct ErrorHandlingPlugin;

impl Plugin for ErrorHandlingPlugin {
    fn build(&self, app: &mut App) {
        app.set_error_handler(fallback_error_handler);
    }
}

/// Handler global: registra el error con contexto y no hace panic.
pub fn fallback_error_handler(error: BevyError, context: ErrorContext) {
    tracing::error!("{context}: {error}");
    if error.severity() == Severity::Panic {
        // Los panics reales sí se propagan: la política convierte errores de
        // dominio en estados seguros, no oculta bugs.
        panic(error, context);
    }
}

/// Sistema de ejemplo del contrato: al fallar, avisa al Hub mediante mensaje.
pub fn report_dimension_failure(
    dimension: CurrentDimension,
    reason: &str,
    writer: &mut MessageWriter<DimensionFailed>,
) {
    writer.write(DimensionFailed {
        dimension,
        reason: reason.to_owned(),
    });
}
