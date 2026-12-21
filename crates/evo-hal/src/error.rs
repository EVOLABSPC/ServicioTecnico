use thiserror::Error;

/// Errores de la capa de hardware.
///
/// En la Fase 1 se consolidarán en `evo-core` junto al resto de errores de
/// dominio; de momento viven aquí porque son los únicos que existen.
#[derive(Debug, Error)]
pub enum HalError {
    /// La operación no está disponible en esta plataforma.
    #[error("operación no soportada en esta plataforma: {operation}")]
    Unsupported {
        /// Nombre de la operación solicitada.
        operation: &'static str,
    },

    /// Fallo devuelto por la API del sistema.
    #[error("fallo de la API del sistema en {operation}: {detail}")]
    Platform {
        /// Operación que falló.
        operation: &'static str,
        /// Detalle legible del error (código de error de Windows o descripción).
        detail: String,
    },

    /// El dispositivo no expone la información solicitada.
    #[error("el dispositivo no expone {what}")]
    NotExposed {
        /// Información ausente.
        what: &'static str,
    },

    /// El dispositivo ya no está presente.
    #[error("el dispositivo no está disponible: {0}")]
    DeviceGone(String),
}
