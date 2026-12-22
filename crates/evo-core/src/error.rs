use thiserror::Error;

/// Errores del dominio de EVO CONTROLLER LAB.
///
/// Es el único enum de error de las capas puras: los bordes (CLIs, Tauri) lo
/// envuelven con `anyhow` o lo traducen a un DTO con código estable. Los mensajes
/// van en español porque acaban siendo visibles para el técnico, y siempre dicen
/// qué hacer, no solo qué falló.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EvoError {
    /// El dispositivo ya no está presente (desconexión o nunca existió).
    #[error("el dispositivo no está disponible: {0}")]
    DeviceNotFound(String),

    /// Otra aplicación tiene el dispositivo en exclusiva.
    #[error(
        "otra aplicación está usando el dispositivo ({0}); cierra Steam, DS4Windows o HidHide e \
         inténtalo de nuevo"
    )]
    DeviceBusy(String),

    /// Windows denegó el acceso al dispositivo.
    #[error("Windows denegó el acceso al dispositivo: {0}")]
    PermissionDenied(String),

    /// La lectura agotó su tiempo de espera (no necesariamente un error del mando).
    #[error("se agotó el tiempo de espera al leer el dispositivo")]
    ReadTimeout,

    /// El reporte no cumple el contrato del adaptador (longitud o identificador).
    #[error("reporte inválido para el adaptador «{adapter}»: {detail}")]
    InvalidReport {
        /// Adaptador que rechazó el reporte.
        adapter: &'static str,
        /// Explicación concreta (longitud observada, report id inesperado…).
        detail: String,
    },

    /// La operación no está soportada por este canal o esta versión.
    #[error("operación no soportada: {what}")]
    Unsupported {
        /// Operación o capacidad no disponible.
        what: String,
    },

    /// Configuración inválida (registro de compatibilidad, perfil de umbrales…).
    #[error("configuración inválida: {0}")]
    InvalidConfiguration(String),

    /// Fallo de persistencia local.
    #[error("error de almacenamiento local: {0}")]
    Storage(String),

    /// Fallo interno que no debería ocurrir (se registra en el log).
    #[error("error interno: {0}")]
    Internal(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busy_message_names_the_usual_suspects() {
        let message = EvoError::DeviceBusy("054C:09CC".to_string()).to_string();
        assert!(
            message.contains("Steam"),
            "mensaje poco accionable: {message}"
        );
        assert!(
            message.contains("HidHide"),
            "mensaje poco accionable: {message}"
        );
    }

    #[test]
    fn invalid_report_keeps_adapter_and_detail() {
        let error = EvoError::InvalidReport {
            adapter: "ds4",
            detail: "longitud 4 < 10".to_string(),
        };
        let message = error.to_string();
        assert!(message.contains("ds4"));
        assert!(message.contains("longitud 4 < 10"));
    }
}
