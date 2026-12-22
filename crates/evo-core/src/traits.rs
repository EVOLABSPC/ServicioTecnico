use std::time::Duration;

use crate::axes::AxisPolarity;
use crate::capabilities::AdapterId;
use crate::error::EvoError;
use crate::frame::{RawInputState, RawReport};
use crate::ids::{AxisId, DeviceId};

/// Lectura de reportes crudos de un dispositivo ya abierto.
///
/// La implementa `evo-hal` (Windows) y, en pruebas, un doble en memoria. Es la única
/// frontera de E/S de entrada: las capas puras no saben que existe Windows.
pub trait DeviceTransport {
    /// Identidad del dispositivo abierto.
    fn device_id(&self) -> &DeviceId;

    /// Lee el siguiente reporte, esperando como máximo `timeout`.
    ///
    /// Devuelve `Ok(None)` si el tiempo se agotó **sin** datos: no es un error, es el
    /// comportamiento normal de un mando en reposo (§4.3).
    ///
    /// # Errors
    /// Devuelve [`EvoError::DeviceNotFound`] si el dispositivo desapareció y
    /// [`EvoError::PermissionDenied`] si Windows retiró el acceso.
    fn read_report(&mut self, timeout: Duration) -> Result<Option<RawReport>, EvoError>;

    /// Cierra el dispositivo liberando el handle.
    ///
    /// # Errors
    /// Devuelve el error del sistema si el cierre falla; el llamante debe registrar el
    /// fallo pero no puede hacer nada más.
    fn close(&mut self) -> Result<(), EvoError>;
}

/// Interpretación de los reportes de una familia de mandos.
///
/// Es una función pura de bytes a estado: sin E/S, sin estado mutable y sin reloj. Eso
/// permite probarla con buffers sintéticos y reproducir un volcado exacto.
pub trait ProtocolAdapter: Send + Sync {
    /// Identificador del adaptador.
    fn adapter(&self) -> AdapterId;

    /// Longitud mínima de un reporte aceptable, en bytes.
    fn min_report_len(&self) -> usize;

    /// ¿Este adaptador puede interpretar el Report ID indicado?
    ///
    /// `None` significa "reporte sin id explícito" (algunos dispositivos).
    fn accepts_report_id(&self, report_id: Option<u8>) -> bool;

    /// Decodifica un reporte crudo.
    ///
    /// # Errors
    /// Devuelve [`EvoError::InvalidReport`] si el buffer es demasiado corto o su
    /// Report ID no corresponde a este adaptador.
    fn parse(&self, report: &[u8]) -> Result<RawInputState, EvoError>;

    /// Polaridad con la que el dispositivo reporta cada eje, respecto de la convención
    /// del laboratorio (Y→arriba+).
    ///
    /// El valor por defecto es [`AxisPolarity::Normal`]; los adaptadores que invierten
    /// un eje (el Y de Sony sobre HID) lo declaran aquí en lugar de tocar el byte crudo.
    fn axis_polarity(&self, _axis: AxisId) -> AxisPolarity {
        AxisPolarity::Normal
    }

    /// ¿El adaptador entrega valores que ya cumplen la convención del laboratorio?
    ///
    /// Atajo de documentación para el informe: `false` obliga a aplicar
    /// [`Self::axis_polarity`] antes de medir.
    fn needs_polarity_fix(&self) -> bool {
        AxisId::ALL
            .into_iter()
            .any(|axis| self.axis_polarity(axis) == AxisPolarity::Inverted)
    }
}

/// Comandos de salida que el laboratorio puede necesitar (§5: con confirmación explícita).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OutputCommandKind {
    /// Detener la vibración (se envía al cerrar la prueba, pase lo que pase).
    RumbleStop,
    /// Vibración con intensidad.
    Rumble,
    /// LED de color básico.
    LedBasic,
    /// Handshake de activación del reporte completo (DS4/DualSense sobre USB).
    HandshakeActivate,
}

/// Comando de salida ya codificado, listo para escribir en el dispositivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputCommand {
    /// Qué comando es.
    pub kind: OutputCommandKind,
    /// Bytes exactos que se escribirán.
    pub payload: Vec<u8>,
}

impl OutputCommand {
    /// Construye un comando de salida.
    #[must_use]
    pub fn new(kind: OutputCommandKind, payload: Vec<u8>) -> Self {
        Self { kind, payload }
    }

    /// Longitud del payload.
    #[must_use]
    pub fn len(&self) -> usize {
        self.payload.len()
    }

    /// ¿El payload está vacío? (Ningún comando válido lo está.)
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.payload.is_empty()
    }
}

/// Escritura de comandos de salida.
///
/// En la Fase 1A **no hay implementación**: existe para que `evo-protocols` pueda
/// declarar la lista blanca de escritura (§5) sin que nadie escriba todavía en un mando.
pub trait OutputPort: Send {
    /// Ejecuta un comando previamente autorizado.
    ///
    /// # Errors
    /// Devuelve [`EvoError::Unsupported`] si el comando no está en la lista blanca del
    /// dispositivo y el error del sistema si la escritura falla.
    fn write_output(&self, command: &OutputCommand) -> Result<(), EvoError>;

    /// Comandos que este dispositivo admite, según su adaptador.
    fn supported_commands(&self) -> &'static [OutputCommandKind];
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FixedTransport {
        id: DeviceId,
        report: Option<RawReport>,
        closed: bool,
    }

    impl DeviceTransport for FixedTransport {
        fn device_id(&self) -> &DeviceId {
            &self.id
        }

        fn read_report(&mut self, _timeout: Duration) -> Result<Option<RawReport>, EvoError> {
            Ok(self.report.clone())
        }

        fn close(&mut self) -> Result<(), EvoError> {
            self.closed = true;
            Ok(())
        }
    }

    struct FixedAdapter;

    impl ProtocolAdapter for FixedAdapter {
        fn adapter(&self) -> AdapterId {
            AdapterId::GenericHid
        }

        fn min_report_len(&self) -> usize {
            2
        }

        fn accepts_report_id(&self, report_id: Option<u8>) -> bool {
            report_id == Some(0x01)
        }

        fn parse(&self, report: &[u8]) -> Result<RawInputState, EvoError> {
            if report.len() < self.min_report_len() {
                return Err(EvoError::InvalidReport {
                    adapter: "generic_hid",
                    detail: format!("longitud {} < 2", report.len()),
                });
            }
            Ok(RawInputState::default())
        }
    }

    #[test]
    fn transport_reports_exhaustion_as_none_not_error() {
        let mut transport = FixedTransport {
            id: DeviceId::new(0x0000, 0x0001, None, 0, "path"),
            report: None,
            closed: false,
        };
        assert!(matches!(
            transport.read_report(Duration::from_millis(1)),
            Ok(None)
        ));
        assert_eq!(transport.device_id().vid_pid(), "0000:0001");
        transport
            .close()
            .expect("cerrar siempre funciona en el doble");
        assert!(transport.closed);
    }

    #[test]
    fn adapters_are_object_safe_and_reject_short_reports() {
        let adapter: &dyn ProtocolAdapter = &FixedAdapter;
        assert_eq!(adapter.adapter(), AdapterId::GenericHid);
        assert!(adapter.accepts_report_id(Some(0x01)));
        assert!(!adapter.accepts_report_id(Some(0x02)));
        assert!(adapter.parse(&[0x01]).is_err());
        assert!(adapter.parse(&[0x01, 0x00]).is_ok());
        assert_eq!(adapter.axis_polarity(AxisId::LeftY), AxisPolarity::Normal);
        assert!(!adapter.needs_polarity_fix());
    }

    #[test]
    fn output_command_carries_exact_bytes() {
        let stop = OutputCommand::new(OutputCommandKind::RumbleStop, vec![0x05, 0xFF, 0x00, 0x00]);
        assert_eq!(stop.len(), 4);
        assert!(!stop.is_empty());
    }
}
