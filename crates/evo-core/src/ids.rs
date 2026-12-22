use std::fmt;

/// Identidad de un dispositivo tal como la ve el sistema en esta sesión.
///
/// `path` es el identificador de dispositivo que da Windows: es único mientras el
/// dispositivo está conectado, pero **no** es estable entre sesiones. La
/// estabilidad de identidad se deriva de `serial` (ver [`DeviceId::identity_is_stable`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DeviceId {
    /// Vendor ID.
    pub vid: u16,
    /// Product ID.
    pub pid: u16,
    /// Número de serie, si el dispositivo lo expone.
    pub serial: Option<String>,
    /// Número de interfaz dentro del dispositivo compuesto (0 si no aplica).
    pub interface_number: i16,
    /// Ruta del dispositivo en el sistema (identificador de esta sesión).
    pub path: String,
}

impl DeviceId {
    /// Construye una identidad de dispositivo.
    #[must_use]
    pub fn new(
        vid: u16,
        pid: u16,
        serial: Option<String>,
        interface_number: i16,
        path: impl Into<String>,
    ) -> Self {
        Self {
            vid,
            pid,
            serial,
            interface_number,
            path: path.into(),
        }
    }

    /// Forma legible `VVVV:PPPP` en hexadecimal, como en el registro de compatibilidad.
    #[must_use]
    pub fn vid_pid(&self) -> String {
        format!("{:04X}:{:04X}", self.vid, self.pid)
    }

    /// ¿Se puede garantizar que esta identidad corresponde al mismo mando físico en
    /// otra sesión?
    ///
    /// Solo si hay número de serie. Sin él, la UI debe avisarlo y la asociación al
    /// historial es manual (riesgo 17 de `docs/architecture/risks.md`).
    #[must_use]
    pub fn identity_is_stable(&self) -> bool {
        self.serial
            .as_ref()
            .is_some_and(|serial| !serial.trim().is_empty())
    }
}

impl fmt::Display for DeviceId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.vid_pid())?;
        if self.interface_number >= 0 {
            write!(formatter, " iface {}", self.interface_number)?;
        }
        Ok(())
    }
}

/// Eje físico de un stick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AxisId {
    /// Stick izquierdo, eje horizontal (derecha positivo).
    LeftX,
    /// Stick izquierdo, eje vertical (arriba positivo).
    LeftY,
    /// Stick derecho, eje horizontal.
    RightX,
    /// Stick derecho, eje vertical.
    RightY,
}

impl AxisId {
    /// Todos los ejes, en orden estable.
    pub const ALL: [AxisId; 4] = [AxisId::LeftX, AxisId::LeftY, AxisId::RightX, AxisId::RightY];

    /// Clave de traducción para la interfaz (no contiene texto en español).
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            AxisId::LeftX => "axis.left_x",
            AxisId::LeftY => "axis.left_y",
            AxisId::RightX => "axis.right_x",
            AxisId::RightY => "axis.right_y",
        }
    }
}

/// Gatillo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TriggerId {
    /// Gatillo izquierdo (L2/LT/ZL).
    Left,
    /// Gatillo derecho (R2/RT/ZR).
    Right,
}

impl TriggerId {
    /// Ambos gatillos, en orden estable.
    pub const ALL: [TriggerId; 2] = [TriggerId::Left, TriggerId::Right];

    /// Clave de traducción para la interfaz.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            TriggerId::Left => "trigger.left",
            TriggerId::Right => "trigger.right",
        }
    }
}

/// Dirección de la cruceta cuando el dispositivo la reporta como "hat" (8 direcciones).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HatDirection {
    /// Arriba.
    Up,
    /// Arriba-derecha.
    UpRight,
    /// Derecha.
    Right,
    /// Abajo-derecha.
    DownRight,
    /// Abajo.
    Down,
    /// Abajo-izquierda.
    DownLeft,
    /// Izquierda.
    Left,
    /// Arriba-izquierda.
    UpLeft,
    /// Centrada.
    Neutral,
}

impl HatDirection {
    /// Interpreta el valor típico de un hat HID (0 = arriba, 1..7 en sentido
    /// horario, 8 o 15 = centrado). Los adaptadores que usan otra codificación
    /// deben convertirla explícitamente.
    #[must_use]
    pub const fn from_hid_nibble(value: u8) -> Self {
        match value & 0x0F {
            0 => HatDirection::Up,
            1 => HatDirection::UpRight,
            2 => HatDirection::Right,
            3 => HatDirection::DownRight,
            4 => HatDirection::Down,
            5 => HatDirection::DownLeft,
            6 => HatDirection::Left,
            7 => HatDirection::UpLeft,
            _ => HatDirection::Neutral,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vid_pid_is_uppercase_hex_with_padding() {
        let id = DeviceId::new(0x054C, 0x09CC, None, 0, "\\\\?\\hid#test");
        assert_eq!(id.vid_pid(), "054C:09CC");
        assert_eq!(id.to_string(), "054C:09CC iface 0");
    }

    #[test]
    fn identity_is_stable_only_with_a_serial() {
        let without = DeviceId::new(0x054C, 0x09CC, None, 0, "path");
        let empty = DeviceId::new(0x054C, 0x09CC, Some("   ".to_string()), 0, "path");
        let with = DeviceId::new(0x054C, 0x09CC, Some("ABC123".to_string()), 0, "path");

        assert!(!without.identity_is_stable());
        assert!(!empty.identity_is_stable());
        assert!(with.identity_is_stable());
    }

    #[test]
    fn hat_nibble_maps_the_eight_directions_and_centres() {
        assert_eq!(HatDirection::from_hid_nibble(0), HatDirection::Up);
        assert_eq!(HatDirection::from_hid_nibble(3), HatDirection::DownRight);
        assert_eq!(HatDirection::from_hid_nibble(7), HatDirection::UpLeft);
        assert_eq!(HatDirection::from_hid_nibble(8), HatDirection::Neutral);
        assert_eq!(HatDirection::from_hid_nibble(0x0F), HatDirection::Neutral);
    }

    #[test]
    fn axis_keys_are_stable() {
        assert_eq!(AxisId::ALL.len(), 4);
        assert_eq!(AxisId::LeftX.key(), "axis.left_x");
        assert_eq!(TriggerId::Right.key(), "trigger.right");
    }
}
