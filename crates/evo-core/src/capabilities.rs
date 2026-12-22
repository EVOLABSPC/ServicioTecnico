use std::fmt;
use std::str::FromStr;

use crate::axes::AxisPresence;
use crate::buttons::{ButtonState, LogicalButton};
use crate::error::EvoError;
use crate::ids::AxisId;

/// Tipo de conexión física del dispositivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ConnectionKind {
    /// Cable USB (único canal soportado en v1).
    Usb,
    /// Bluetooth: se identifica, pero v1 lo declara no soportado.
    Bluetooth,
    /// No se pudo determinar.
    #[default]
    Unknown,
}

impl ConnectionKind {
    /// Representación canónica (la que usa `data/compat/registry.toml`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            ConnectionKind::Usb => "usb",
            ConnectionKind::Bluetooth => "bluetooth",
            ConnectionKind::Unknown => "unknown",
        }
    }

    /// Clave de traducción para la interfaz.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            ConnectionKind::Usb => "connection.usb",
            ConnectionKind::Bluetooth => "connection.bluetooth",
            ConnectionKind::Unknown => "connection.unknown",
        }
    }

    /// ¿Este canal está soportado en la versión 1?
    #[must_use]
    pub const fn is_supported_in_v1(self) -> bool {
        matches!(self, ConnectionKind::Usb)
    }
}

impl FromStr for ConnectionKind {
    type Err = EvoError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "usb" => Ok(ConnectionKind::Usb),
            "bluetooth" => Ok(ConnectionKind::Bluetooth),
            "unknown" => Ok(ConnectionKind::Unknown),
            other => Err(EvoError::InvalidConfiguration(format!(
                "conexión desconocida «{other}» (válidas: usb, bluetooth, unknown)"
            ))),
        }
    }
}

impl fmt::Display for ConnectionKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Grado de soporte de un dispositivo (§3). No hay otros estados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum CompatStatus {
    /// Adaptador completo **y** validado físicamente con evidencia firmada.
    Implemented,
    /// Hay adaptador escrito desde documentación, sin evidencia física.
    PendingValidation,
    /// Se identifica por VID/PID; lectura genérica o inexistente.
    #[default]
    Detected,
    /// Reconocido pero sin soporte en esta versión.
    Unsupported,
}

impl CompatStatus {
    /// Representación canónica (la que usa el registro de compatibilidad).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            CompatStatus::Implemented => "implemented",
            CompatStatus::PendingValidation => "pending_validation",
            CompatStatus::Detected => "detected",
            CompatStatus::Unsupported => "unsupported",
        }
    }

    /// Clave de traducción para la interfaz.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            CompatStatus::Implemented => "compat.implemented",
            CompatStatus::PendingValidation => "compat.pending_validation",
            CompatStatus::Detected => "compat.detected",
            CompatStatus::Unsupported => "compat.unsupported",
        }
    }

    /// ¿Se puede realizar un diagnóstico completo y confiar en él?
    #[must_use]
    pub const fn allows_full_diagnosis(self) -> bool {
        matches!(self, CompatStatus::Implemented)
    }

    /// ¿Se puede leer el dispositivo (aunque sea sin adaptador validado)?
    #[must_use]
    pub const fn allows_reading(self) -> bool {
        !matches!(self, CompatStatus::Unsupported)
    }
}

impl FromStr for CompatStatus {
    type Err = EvoError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "implemented" => Ok(CompatStatus::Implemented),
            "pending_validation" => Ok(CompatStatus::PendingValidation),
            "detected" => Ok(CompatStatus::Detected),
            "unsupported" => Ok(CompatStatus::Unsupported),
            other => Err(EvoError::InvalidConfiguration(format!(
                "estado de compatibilidad desconocido «{other}» (válidos: implemented, \
                 pending_validation, detected, unsupported)"
            ))),
        }
    }
}

impl fmt::Display for CompatStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Familia de dispositivo, que decide qué ilustración y qué etiquetas usa la interfaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DeviceFamily {
    /// DualShock 3.
    Ds3,
    /// DualShock 4 (v1 y v2).
    Ds4,
    /// DualSense.
    DualSense,
    /// DualSense Edge.
    DualSenseEdge,
    /// Switch Pro Controller.
    SwitchPro,
    /// Joy-Con (L/R).
    SwitchJoyCon,
    /// Mando Xbox leído por XInput.
    Xinput,
    /// Dispositivo HID sin adaptador específico.
    #[default]
    GenericHid,
}

impl DeviceFamily {
    /// Representación canónica (la que usa el registro de compatibilidad).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            DeviceFamily::Ds3 => "ds3",
            DeviceFamily::Ds4 => "ds4",
            DeviceFamily::DualSense => "dualsense",
            DeviceFamily::DualSenseEdge => "dualsense_edge",
            DeviceFamily::SwitchPro => "switch_pro",
            DeviceFamily::SwitchJoyCon => "switch_joycon",
            DeviceFamily::Xinput => "xinput",
            DeviceFamily::GenericHid => "generic_hid",
        }
    }

    /// Clave de traducción del nombre visible de la familia.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            DeviceFamily::Ds3 => "family.ds3",
            DeviceFamily::Ds4 => "family.ds4",
            DeviceFamily::DualSense => "family.dualsense",
            DeviceFamily::DualSenseEdge => "family.dualsense_edge",
            DeviceFamily::SwitchPro => "family.switch_pro",
            DeviceFamily::SwitchJoyCon => "family.switch_joycon",
            DeviceFamily::Xinput => "family.xinput",
            DeviceFamily::GenericHid => "family.generic_hid",
        }
    }
}

impl FromStr for DeviceFamily {
    type Err = EvoError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "ds3" => Ok(DeviceFamily::Ds3),
            "ds4" => Ok(DeviceFamily::Ds4),
            "dualsense" => Ok(DeviceFamily::DualSense),
            "dualsense_edge" => Ok(DeviceFamily::DualSenseEdge),
            "switch_pro" => Ok(DeviceFamily::SwitchPro),
            "switch_joycon" => Ok(DeviceFamily::SwitchJoyCon),
            "xinput" => Ok(DeviceFamily::Xinput),
            "generic_hid" => Ok(DeviceFamily::GenericHid),
            other => Err(EvoError::InvalidConfiguration(format!(
                "familia desconocida «{other}»"
            ))),
        }
    }
}

impl fmt::Display for DeviceFamily {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Adaptador de protocolo que interpreta los reportes de un dispositivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AdapterId {
    /// DualShock 3 (pendiente de validación física).
    Ds3,
    /// DualShock 4.
    Ds4,
    /// DualSense y DualSense Edge.
    DualSense,
    /// Switch Pro Controller (pendiente de validación física).
    SwitchPro,
    /// Mandos Xbox leídos por XInput.
    Xinput,
    /// HID genérico descrito por su descriptor de reporte.
    GenericHid,
}

impl AdapterId {
    /// Identificador canónico (el que usa el registro de compatibilidad).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            AdapterId::Ds3 => "ds3",
            AdapterId::Ds4 => "ds4",
            AdapterId::DualSense => "dualsense",
            AdapterId::SwitchPro => "switch_pro",
            AdapterId::Xinput => "xinput",
            AdapterId::GenericHid => "generic_hid",
        }
    }

    /// Todos los adaptadores previstos.
    pub const ALL: [AdapterId; 6] = [
        AdapterId::Ds3,
        AdapterId::Ds4,
        AdapterId::DualSense,
        AdapterId::SwitchPro,
        AdapterId::Xinput,
        AdapterId::GenericHid,
    ];
}

impl FromStr for AdapterId {
    type Err = EvoError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "ds3" => Ok(AdapterId::Ds3),
            "ds4" => Ok(AdapterId::Ds4),
            "dualsense" => Ok(AdapterId::DualSense),
            "switch_pro" => Ok(AdapterId::SwitchPro),
            "xinput" => Ok(AdapterId::Xinput),
            "generic_hid" => Ok(AdapterId::GenericHid),
            other => Err(EvoError::InvalidConfiguration(format!(
                "adaptador desconocido «{other}»"
            ))),
        }
    }
}

impl fmt::Display for AdapterId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Naturaleza de un gatillo. Un gatillo digital **no** admite la prueba analógica del
/// Trigger Lab, y la UI debe decirlo en lugar de mostrar un valor a cero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TriggerKind {
    /// El dispositivo no tiene este gatillo.
    #[default]
    None,
    /// Recorrido analógico (valor continuo).
    Analog,
    /// Solo digital (pulsado / liberado).
    Digital,
}

impl TriggerKind {
    /// Clave de traducción.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            TriggerKind::None => "trigger_kind.none",
            TriggerKind::Analog => "trigger_kind.analog",
            TriggerKind::Digital => "trigger_kind.digital",
        }
    }

    /// ¿Se puede ejecutar la prueba analógica de recorrido?
    #[must_use]
    pub const fn supports_analog_test(self) -> bool {
        matches!(self, TriggerKind::Analog)
    }
}

/// Capacidad de vibración declarada por el adaptador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct VibrationCapability {
    /// Número de motores controlables por separado (0 = sin vibración).
    pub motors: u8,
    /// ¿Se puede controlar la intensidad, o solo encender/apagar?
    pub intensity: bool,
}

impl VibrationCapability {
    /// Sin vibración disponible.
    #[must_use]
    pub const fn none() -> Self {
        Self {
            motors: 0,
            intensity: false,
        }
    }

    /// Dos motores con intensidad (lo habitual en DS4/DualSense/Xbox por XInput).
    #[must_use]
    pub const fn dual_motor() -> Self {
        Self {
            motors: 2,
            intensity: true,
        }
    }

    /// ¿Hay algún motor?
    #[must_use]
    pub const fn is_available(&self) -> bool {
        self.motors > 0
    }
}

/// Limitación del **canal** de lectura (no del mando).
///
/// Se muestran en la UI y en el informe: nunca deben convertirse en un diagnóstico.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Limitation {
    /// XInput entrega gatillos de 8 bits.
    XinputTriggers8Bit,
    /// XInput no expone el botón Guide por la API pública.
    XinputNoGuideButton,
    /// XInput admite como máximo 4 mandos por índice de usuario.
    XinputMaxFourControllers,
    /// XInput no informa VID/PID: la identidad es la del canal.
    XinputNoVidPid,
    /// La lectura es por sondeo, no por flujo de reportes.
    PollingResolutionLimited,
    /// Bluetooth no está soportado en esta versión.
    BluetoothUnsupported,
    /// Mandos genéricos: etiquetas derivadas del descriptor, sin nombres comerciales.
    GenericLabelsOnly,
    /// Identificado por VID/PID; no se verifica que sea original.
    CloneUnverified,
    /// Sin número de serie: la identidad no es estable entre sesiones.
    IdentityNotStable,
    /// El adaptador se escribió desde documentación y no se ha validado físicamente.
    PendingPhysicalValidation,
}

impl Limitation {
    /// Todas las limitaciones definidas (útil en pruebas y en la UI).
    pub const ALL: [Limitation; 10] = [
        Limitation::XinputTriggers8Bit,
        Limitation::XinputNoGuideButton,
        Limitation::XinputMaxFourControllers,
        Limitation::XinputNoVidPid,
        Limitation::PollingResolutionLimited,
        Limitation::BluetoothUnsupported,
        Limitation::GenericLabelsOnly,
        Limitation::CloneUnverified,
        Limitation::IdentityNotStable,
        Limitation::PendingPhysicalValidation,
    ];

    /// Clave de traducción para la interfaz (el texto en español vive en i18n).
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Limitation::XinputTriggers8Bit => "limitation.xinput_triggers_8bit",
            Limitation::XinputNoGuideButton => "limitation.xinput_no_guide_button",
            Limitation::XinputMaxFourControllers => "limitation.xinput_max_four_controllers",
            Limitation::XinputNoVidPid => "limitation.xinput_no_vid_pid",
            Limitation::PollingResolutionLimited => "limitation.polling_resolution_limited",
            Limitation::BluetoothUnsupported => "limitation.bluetooth_unsupported",
            Limitation::GenericLabelsOnly => "limitation.generic_labels_only",
            Limitation::CloneUnverified => "limitation.clone_unverified",
            Limitation::IdentityNotStable => "limitation.identity_not_stable",
            Limitation::PendingPhysicalValidation => "limitation.pending_physical_validation",
        }
    }
}

/// Lo que el adaptador **demuestra** que el dispositivo tiene.
///
/// La interfaz solo puede mostrar lo declarado aquí: no hay controles decorativos ni
/// placeholders (§4.4).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Capabilities {
    /// Botones presentes.
    pub buttons: ButtonState,
    /// Ejes presentes.
    pub axes: AxisPresence,
    /// Naturaleza del gatillo izquierdo.
    pub left_trigger: TriggerKind,
    /// Naturaleza del gatillo derecho.
    pub right_trigger: TriggerKind,
    /// Vibración disponible.
    pub vibration: VibrationCapability,
    /// ¿Tiene touchpad?
    pub touchpad: bool,
    /// ¿Tiene IMU (acelerómetro/giroscopio)?
    pub imu: bool,
    /// ¿Informa del nivel de batería?
    pub battery: bool,
    /// Limitaciones del canal, para mostrar en UI e informe.
    pub limitations: Vec<Limitation>,
}

impl Capabilities {
    /// ¿El dispositivo tiene este botón?
    #[must_use]
    pub const fn has_button(&self, button: LogicalButton) -> bool {
        self.buttons.is_pressed(button)
    }

    /// ¿El dispositivo tiene este eje?
    #[must_use]
    pub const fn has_axis(&self, axis: AxisId) -> bool {
        self.axes.has(axis)
    }

    /// ¿Alguno de los gatillos es analógico?
    #[must_use]
    pub const fn has_analog_trigger(&self) -> bool {
        self.left_trigger.supports_analog_test() || self.right_trigger.supports_analog_test()
    }

    /// Añade una limitación si no estaba ya (evita duplicados en la UI).
    pub fn add_limitation(&mut self, limitation: Limitation) {
        if !self.limitations.contains(&limitation) {
            self.limitations.push(limitation);
        }
    }

    /// ¿Declara esta limitación?
    #[must_use]
    pub fn has_limitation(&self, limitation: Limitation) -> bool {
        self.limitations.contains(&limitation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_strings_round_trip_and_are_the_registry_ones() {
        for status in [
            CompatStatus::Implemented,
            CompatStatus::PendingValidation,
            CompatStatus::Detected,
            CompatStatus::Unsupported,
        ] {
            assert_eq!(CompatStatus::from_str(status.as_str()), Ok(status));
        }
        assert!(CompatStatus::from_str("works").is_err());
    }

    #[test]
    fn only_implemented_allows_a_full_diagnosis() {
        assert!(CompatStatus::Implemented.allows_full_diagnosis());
        assert!(!CompatStatus::Detected.allows_full_diagnosis());
        assert!(!CompatStatus::PendingValidation.allows_full_diagnosis());
        assert!(!CompatStatus::Unsupported.allows_reading());
        assert!(CompatStatus::Detected.allows_reading());
    }

    #[test]
    fn families_and_adapters_round_trip() {
        for family in [
            DeviceFamily::Ds3,
            DeviceFamily::Ds4,
            DeviceFamily::DualSense,
            DeviceFamily::DualSenseEdge,
            DeviceFamily::SwitchPro,
            DeviceFamily::SwitchJoyCon,
            DeviceFamily::Xinput,
            DeviceFamily::GenericHid,
        ] {
            assert_eq!(DeviceFamily::from_str(family.as_str()), Ok(family));
        }
        for adapter in AdapterId::ALL {
            assert_eq!(AdapterId::from_str(adapter.as_str()), Ok(adapter));
        }
    }

    #[test]
    fn bluetooth_is_identified_but_not_supported_in_v1() {
        assert!(ConnectionKind::Usb.is_supported_in_v1());
        assert!(!ConnectionKind::Bluetooth.is_supported_in_v1());
        assert_eq!(
            ConnectionKind::from_str("bluetooth"),
            Ok(ConnectionKind::Bluetooth)
        );
    }

    #[test]
    fn limitations_are_unique_and_namespaced() {
        let mut keys: Vec<&str> = Limitation::ALL.iter().map(|l| l.key()).collect();
        let total = keys.len();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(total, keys.len());
        assert!(keys.iter().all(|key| key.starts_with("limitation.")));
    }

    #[test]
    fn capabilities_do_not_duplicate_limitations() {
        let mut capabilities = Capabilities::default();
        capabilities.add_limitation(Limitation::BluetoothUnsupported);
        capabilities.add_limitation(Limitation::BluetoothUnsupported);
        assert_eq!(capabilities.limitations.len(), 1);
        assert!(capabilities.has_limitation(Limitation::BluetoothUnsupported));
    }

    #[test]
    fn digital_triggers_do_not_offer_the_analog_test() {
        let capabilities = Capabilities {
            left_trigger: TriggerKind::Digital,
            right_trigger: TriggerKind::Digital,
            ..Capabilities::default()
        };
        assert!(!capabilities.has_analog_trigger());
    }
}
