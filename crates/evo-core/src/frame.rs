use crate::axes::{Axes, RawAxes, RawTriggers, Triggers};
use crate::buttons::ButtonState;
use crate::ids::{DeviceId, HatDirection};

/// Reporte crudo leído del dispositivo, con su marca de tiempo del host.
///
/// Se guarda **íntegro** para el grabador (§4.3): la decodificación nunca destruye ni
/// compacta el byte en crudo. `t_host_ns` es una marca monótona (QPC), no una fecha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawReport {
    /// Número de secuencia de lectura asignado por la sesión (no por el dispositivo).
    pub seq: u64,
    /// Marca de tiempo de alta resolución del host, en nanosegundos.
    pub t_host_ns: u64,
    /// Bytes tal cual llegaron del dispositivo, incluido el Report ID si lo hay.
    pub data: Vec<u8>,
}

impl RawReport {
    /// Construye un reporte crudo.
    #[must_use]
    pub fn new(seq: u64, t_host_ns: u64, data: Vec<u8>) -> Self {
        Self {
            seq,
            t_host_ns,
            data,
        }
    }

    /// Longitud del reporte en bytes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// ¿El reporte está vacío? (Nunca debería: la HAL ya lo rechaza.)
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

/// Estado de entrada **crudo** de un reporte, tal como lo produce un adaptador.
///
/// Contiene solo lo que el dispositivo declara: si un mando no tiene stick derecho,
/// `right_x`/`right_y` son `None` en lugar de ceros inventados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct RawInputState {
    /// Botones pulsados.
    pub buttons: ButtonState,
    /// Dirección de la cruceta si el protocolo la reporta como hat.
    pub hat: Option<HatDirection>,
    /// Ejes crudos presentes.
    pub axes: RawAxes,
    /// Gatillos crudos presentes.
    pub triggers: RawTriggers,
}

impl RawInputState {
    /// ¿No hay ningún control activo? (Útil para detectar "reposo".)
    #[must_use]
    pub fn is_idle(&self) -> bool {
        self.buttons.is_empty()
            && self.hat.unwrap_or(HatDirection::Neutral) == HatDirection::Neutral
    }
}

/// Muestra normalizada del flujo de entrada (§4.4).
#[derive(Debug, Clone, PartialEq)]
pub struct InputFrame {
    /// Dispositivo de origen.
    pub device_id: DeviceId,
    /// Número de secuencia de lectura.
    pub seq: u64,
    /// Marca de tiempo del host en nanosegundos desde el inicio del sistema (QPC).
    pub t_host_ns: u64,
    /// Botones, incluida la cruceta ya convertida desde el hat si aplica.
    pub buttons: ButtonState,
    /// Dirección del hat (solo informativa: la cruceta se normaliza a botones).
    pub hat: Option<HatDirection>,
    /// Ejes normalizados.
    pub axes: Axes,
    /// Gatillos normalizados.
    pub triggers: Triggers,
    /// Reporte crudo asociado, si el grabador está activo.
    pub raw_report: Option<RawReport>,
}

impl InputFrame {
    /// Construye una muestra normalizada.
    #[must_use]
    pub fn new(
        device_id: DeviceId,
        seq: u64,
        t_host_ns: u64,
        buttons: ButtonState,
        hat: Option<HatDirection>,
        axes: Axes,
        triggers: Triggers,
    ) -> Self {
        Self {
            device_id,
            seq,
            t_host_ns,
            buttons,
            hat,
            axes,
            triggers,
            raw_report: None,
        }
    }

    /// Adjunta el reporte crudo (lo hace el grabador cuando está activo).
    #[must_use]
    pub fn with_raw_report(mut self, report: RawReport) -> Self {
        self.raw_report = Some(report);
        self
    }

    /// Tiempo transcurrido entre esta muestra y una anterior, en milisegundos.
    ///
    /// Devuelve `None` si el tiempo no avanza (fuera de orden o duplicado), que es
    /// justo lo que el análisis de intervalos debe poder detectar.
    #[must_use]
    pub fn delta_ms(&self, previous_ns: u64) -> Option<f64> {
        if self.t_host_ns <= previous_ns {
            return None;
        }
        let delta_ns = self.t_host_ns - previous_ns;
        Some(delta_ns as f64 / 1_000_000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::axes::{AxisSample, RawAxis};
    use crate::buttons::LogicalButton;
    use crate::ids::AxisId;

    fn device() -> DeviceId {
        DeviceId::new(0x054C, 0x09CC, Some("SYNTH".to_string()), 0, "path")
    }

    #[test]
    fn raw_state_without_axes_does_not_invent_zeros() {
        let state = RawInputState::default();
        assert!(state.axes.get(AxisId::LeftX).is_none());
        assert!(state.is_idle());
    }

    #[test]
    fn raw_report_keeps_the_bytes_untouched() {
        // Buffer sintético: no proviene de hardware.
        let report = RawReport::new(7, 1_000, vec![0x01, 0x80, 0x80, 0x00]);
        assert_eq!(report.len(), 4);
        assert!(!report.is_empty());
        assert_eq!(report.data, vec![0x01, 0x80, 0x80, 0x00]);
    }

    #[test]
    fn frame_carries_normalized_values_and_attaches_the_raw_report() {
        let mut axes = Axes::default();
        axes.set(AxisId::LeftX, AxisSample::new(255, 0, 255, 1.0));
        let mut buttons = ButtonState::empty();
        buttons.press(LogicalButton::FaceSouth);

        let frame = InputFrame::new(
            device(),
            3,
            2_000_000,
            buttons,
            None,
            axes,
            Triggers::default(),
        )
        .with_raw_report(RawReport::new(3, 2_000_000, vec![0x01]));

        assert_eq!(frame.axes.get(AxisId::LeftX).map(|s| s.norm), Some(1.0));
        assert!(frame.buttons.is_pressed(LogicalButton::FaceSouth));
        assert!(frame.raw_report.is_some());
    }

    #[test]
    fn delta_ms_rejects_non_advancing_timestamps() {
        let frame = InputFrame::new(
            device(),
            1,
            5_000_000,
            ButtonState::empty(),
            None,
            Axes::default(),
            Triggers::default(),
        );
        assert_eq!(frame.delta_ms(0), Some(5.0));
        assert!(frame.delta_ms(5_000_000).is_none());
        assert!(frame.delta_ms(6_000_000).is_none());
    }

    #[test]
    fn raw_state_with_only_a_stick_is_not_idle_when_hat_moves() {
        let mut state = RawInputState::default();
        state.axes.set(AxisId::RightX, RawAxis::new(0, -128, 127));
        assert!(
            state.is_idle(),
            "moverse no es pulsar: la cruceta es la que manda"
        );
        state.hat = Some(HatDirection::Up);
        assert!(!state.is_idle());
    }
}
