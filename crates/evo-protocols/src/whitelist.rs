//! Lista blanca de escritura por adaptador (§5).
//!
//! Todo es de solo lectura **por defecto**. Un adaptador solo puede escribir los comandos
//! que aparecen aquí, y en la Fase 1A **no hay ninguna ruta de escritura implementada**:
//! [`validate`] acepta el comando por política y luego [`ensure_write_path`] lo rechaza
//! porque el `OutputPort` real llega en la Fase 5. Así ninguna prueba puede escribir en un
//! mando por accidente.
//!
//! Prohibido en v1 y, por tanto, ausente de todas las listas: escritura de calibración,
//! firmware, emparejamiento/dirección MAC y cualquier reporte *feature* desconocido.

use evo_core::{AdapterId, EvoError, OutputCommand, OutputCommandKind};

/// Comandos que el DS4 podría escribir cuando exista la ruta de salida.
pub const DS4_ALLOWED: [OutputCommandKind; 4] = [
    OutputCommandKind::HandshakeActivate,
    OutputCommandKind::Rumble,
    OutputCommandKind::RumbleStop,
    OutputCommandKind::LedBasic,
];

/// Comandos que el DualSense podría escribir cuando exista la ruta de salida.
pub const DUALSENSE_ALLOWED: [OutputCommandKind; 4] = [
    OutputCommandKind::HandshakeActivate,
    OutputCommandKind::Rumble,
    OutputCommandKind::RumbleStop,
    OutputCommandKind::LedBasic,
];

/// Comandos admitidos por XInput (la vibración va por `XInputSetState`).
pub const XINPUT_ALLOWED: [OutputCommandKind; 2] =
    [OutputCommandKind::Rumble, OutputCommandKind::RumbleStop];

/// Sin adaptador validado no se escribe **nada**.
pub const READ_ONLY: [OutputCommandKind; 0] = [];

/// Duración máxima de un pulso de vibración, en milisegundos.
///
/// **Provisional**: la especificación (§5) exige un máximo y un watchdog, pero no fija la
/// cifra. Se elige un valor conservador hasta que la Fase 5 lo confirme con el mando en la
/// mano; está marcado en el informe de la Fase 1A como decisión pendiente.
pub const MAX_PULSE_MS: u32 = 2_000;

// Invariante de diseño comprobada en **tiempo de compilación**: el techo provisional debe
// ser positivo (un pulso de duración cero no tendría sentido) y no pasar de 5 s (el mando
// no debe quedarse vibrando). Antes era un `#[test]` que solo comparaba constantes; subirlo
// aquí es más estricto: rompe el build en lugar de una prueba.
const _: () = assert!(MAX_PULSE_MS > 0 && MAX_PULSE_MS <= 5_000);

/// ¿La ruta de escritura real existe en este entregable?
///
/// `false` en la Fase 1A: `evo-hal` todavía no tiene `OutputPort`. Mantener esta constante
/// permite que la UI y los tests consulten el estado sin suponerlo.
pub const WRITE_PATH_IMPLEMENTED: bool = false;

/// Lista blanca de un adaptador.
#[must_use]
pub const fn allowed_commands(adapter: AdapterId) -> &'static [OutputCommandKind] {
    match adapter {
        AdapterId::Ds4 => &DS4_ALLOWED,
        AdapterId::DualSense => &DUALSENSE_ALLOWED,
        AdapterId::Xinput => &XINPUT_ALLOWED,
        // Sin adaptador validado físicamente no hay lista blanca: solo lectura.
        AdapterId::Ds3 | AdapterId::SwitchPro | AdapterId::GenericHid => &READ_ONLY,
    }
}

/// ¿Está permitido este tipo de comando en este adaptador?
#[must_use]
pub fn is_allowed(adapter: AdapterId, kind: OutputCommandKind) -> bool {
    allowed_commands(adapter).contains(&kind)
}

/// Valida por política un comando de salida.
///
/// # Errors
/// Devuelve [`EvoError::Unsupported`] si el comando no está en la lista blanca del
/// adaptador o si viene vacío.
pub fn validate(adapter: AdapterId, command: &OutputCommand) -> Result<(), EvoError> {
    if command.is_empty() {
        return Err(EvoError::Unsupported {
            what: "comando de salida sin bytes".to_string(),
        });
    }
    if !is_allowed(adapter, command.kind) {
        return Err(EvoError::Unsupported {
            what: format!(
                "«{:?}» no está en la lista blanca de {adapter} (§5)",
                command.kind
            ),
        });
    }
    Ok(())
}

/// Comprueba que existe una ruta de escritura real antes de intentar escribir.
///
/// # Errors
/// Siempre devuelve [`EvoError::Unsupported`] mientras [`WRITE_PATH_IMPLEMENTED`] sea
/// `false`: es la garantía de "solo lectura" de la Fase 1A.
pub fn ensure_write_path() -> Result<(), EvoError> {
    if WRITE_PATH_IMPLEMENTED {
        return Ok(());
    }
    Err(EvoError::Unsupported {
        what: "escritura no implementada (Fase 1A es solo lectura; la ruta de salida llega \
               en la Fase 5)"
            .to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(kind: OutputCommandKind) -> OutputCommand {
        OutputCommand::new(kind, vec![0x05, 0x00, 0x00, 0x00])
    }

    #[test]
    fn adapters_without_physical_validation_write_nothing() {
        for adapter in [AdapterId::Ds3, AdapterId::SwitchPro, AdapterId::GenericHid] {
            assert!(
                allowed_commands(adapter).is_empty(),
                "{adapter} no debe escribir"
            );
            let result = validate(adapter, &command(OutputCommandKind::Rumble));
            assert!(result.is_err(), "{adapter} aceptó un comando de vibración");
        }
    }

    #[test]
    fn ds4_and_dualsense_allow_only_the_declared_commands() {
        for adapter in [AdapterId::Ds4, AdapterId::DualSense] {
            assert!(is_allowed(adapter, OutputCommandKind::RumbleStop));
            assert!(is_allowed(adapter, OutputCommandKind::HandshakeActivate));
            assert!(validate(adapter, &command(OutputCommandKind::Rumble)).is_ok());
            assert!(validate(adapter, &command(OutputCommandKind::LedBasic)).is_ok());
        }
    }

    #[test]
    fn empty_payloads_are_rejected_even_if_the_kind_is_allowed() {
        let empty = OutputCommand::new(OutputCommandKind::RumbleStop, Vec::new());
        assert!(validate(AdapterId::Ds4, &empty).is_err());
    }

    #[test]
    fn write_path_is_not_implemented_in_phase_1a() {
        // No se afirma `!WRITE_PATH_IMPLEMENTED` como aserción aparte (clippy lo rechaza
        // por ser una condición constante): la propia llamada lo demuestra, porque
        // `ensure_write_path` devuelve Ok en cuanto esa constante pase a `true`.
        let error = ensure_write_path().expect_err("no debe haber escritura");
        assert!(error.to_string().contains("solo lectura"));
    }

    #[test]
    fn no_whitelist_contains_forbidden_v1_operations() {
        // §5: nada de calibración, firmware ni emparejamiento. La lista de tipos de comando
        // es cerrada, así que basta con comprobar que no se colaron tipos nuevos.
        for adapter in AdapterId::ALL {
            for kind in allowed_commands(adapter) {
                assert!(
                    matches!(
                        kind,
                        OutputCommandKind::Rumble
                            | OutputCommandKind::RumbleStop
                            | OutputCommandKind::LedBasic
                            | OutputCommandKind::HandshakeActivate
                    ),
                    "tipo de comando no previsto en {adapter}: {kind:?}"
                );
            }
        }
    }

}
