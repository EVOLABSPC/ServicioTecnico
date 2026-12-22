use crate::capabilities::{AdapterId, Capabilities, CompatStatus, ConnectionKind, DeviceFamily};
use crate::ids::DeviceId;

/// Descripción completa de un dispositivo conectado: identidad, familia, adaptador y
/// capacidades **declaradas**.
///
/// Es lo único que la UI necesita para dibujar el mando y decidir qué pruebas
/// ofrecer. Si un dato no se conoce, es `None`; no se rellena con suposiciones.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceDescriptor {
    /// Identidad de la sesión.
    pub id: DeviceId,
    /// Fabricante informado por el sistema (no del registro).
    pub manufacturer: Option<String>,
    /// Nombre de producto informado por el sistema.
    pub product: Option<String>,
    /// Canal de conexión.
    pub connection: ConnectionKind,
    /// Familia asignada por el registro de compatibilidad.
    pub family: DeviceFamily,
    /// Adaptador que lo interpreta, si hay uno.
    pub adapter: Option<AdapterId>,
    /// Grado de soporte declarado por el registro.
    pub compat: CompatStatus,
    /// Capacidades declaradas por el adaptador o por el descriptor de reporte.
    pub capabilities: Capabilities,
}

impl DeviceDescriptor {
    /// Construye una descripción de dispositivo.
    #[must_use]
    pub fn new(id: DeviceId, connection: ConnectionKind) -> Self {
        Self {
            id,
            manufacturer: None,
            product: None,
            connection,
            family: DeviceFamily::GenericHid,
            adapter: None,
            compat: CompatStatus::Detected,
            capabilities: Capabilities::default(),
        }
    }

    /// ¿Se puede ofrecer el diagnóstico completo?
    ///
    /// Solo cuando el registro lo declara `implemented` **y** hay adaptador. Es la
    /// comprobación central que impide promocionar un dispositivo sin evidencia.
    #[must_use]
    pub fn allows_full_diagnosis(&self) -> bool {
        self.compat.allows_full_diagnosis() && self.adapter.is_some()
    }

    /// ¿Se puede abrir el dispositivo en modo lectura?
    #[must_use]
    pub fn allows_reading(&self) -> bool {
        self.compat.allows_reading()
    }

    /// Etiqueta para listados: producto, fabricante y VID/PID; nunca vacía.
    #[must_use]
    pub fn label(&self) -> String {
        let name = self
            .product
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or("Dispositivo HID sin nombre");
        match self.manufacturer.as_deref() {
            Some(manufacturer) if !manufacturer.trim().is_empty() => {
                format!("{name} ({manufacturer}, {})", self.id.vid_pid())
            },
            _ => format!("{name} ({})", self.id.vid_pid()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn descriptor(compat: CompatStatus, adapter: Option<AdapterId>) -> DeviceDescriptor {
        let mut descriptor = DeviceDescriptor::new(
            DeviceId::new(0x054C, 0x09CC, None, 0, "path"),
            ConnectionKind::Usb,
        );
        descriptor.compat = compat;
        descriptor.adapter = adapter;
        descriptor
    }

    #[test]
    fn full_diagnosis_needs_implemented_status_and_an_adapter() {
        assert!(descriptor(CompatStatus::Implemented, Some(AdapterId::Ds4)).allows_full_diagnosis());
        assert!(!descriptor(CompatStatus::Implemented, None).allows_full_diagnosis());
        assert!(!descriptor(CompatStatus::Detected, Some(AdapterId::Ds4)).allows_full_diagnosis());
    }

    #[test]
    fn unsupported_devices_cannot_be_read() {
        assert!(!descriptor(CompatStatus::Unsupported, None).allows_reading());
        assert!(descriptor(CompatStatus::Detected, None).allows_reading());
    }

    #[test]
    fn label_falls_back_to_vid_pid_without_inventing_a_name() {
        let descriptor = descriptor(CompatStatus::Detected, None);
        assert_eq!(descriptor.label(), "Dispositivo HID sin nombre (054C:09CC)");

        let mut named = descriptor;
        named.product = Some("Wireless Controller".to_string());
        named.manufacturer = Some("Sony".to_string());
        assert_eq!(named.label(), "Wireless Controller (Sony, 054C:09CC)");
    }
}
