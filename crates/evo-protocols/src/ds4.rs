//! Adaptador del DualShock 4 (v1 y v2) por USB.
//!
//! # Estado real de este adaptador
//! Está escrito **a partir de documentación pública** del protocolo (informes de
//! ingeniería inversa ampliamente citados) y **no se ha validado con un mando físico**
//! en este repositorio: no hay captura en `fixtures/probe/` de un DS4 todavía. Por eso el
//! dispositivo correspondiente del registro está en `pending_validation`, no en
//! `implemented` (§3 y R7).
//!
//! # Alcance
//! - Solo USB (Report ID `0x01`). Bluetooth queda fuera de la v1 y este adaptador lo
//!   rechaza en lugar de interpretarlo mal.
//! - Solo lectura de entrada. La escritura (LED, vibración) está declarada en
//!   [`crate::whitelist`] pero **no implementada** en la Fase 1A.

use evo_core::{
    AdapterId, AxisId, AxisPolarity, ButtonState, EvoError, HatDirection, LogicalButton,
    ProtocolAdapter, RawAxes, RawInputState, RawTriggers, TriggerId,
};

use crate::common::{apply_hat, axis_u8, has_bits, trigger_u8_pressed};

/// Report ID del informe de entrada completo por USB.
pub const REPORT_ID_USB: u8 = 0x01;

/// Longitud mínima del informe USB con el Report ID incluido.
pub const MIN_REPORT_LEN: usize = 10;

/// Desplazamiento de `Y` y de la cruceta respecto de la convención del laboratorio.
///
/// El DS4 reporta Y **hacia abajo** positivo. No se toca el byte crudo: se declara la
/// polaridad y `evo-signal` la aplica al normalizar.
const Y_POLARITY: AxisPolarity = AxisPolarity::Inverted;

/// Adaptador del DualShock 4 por USB.
#[derive(Debug, Clone, Copy, Default)]
pub struct Ds4Adapter;

impl ProtocolAdapter for Ds4Adapter {
    fn adapter(&self) -> AdapterId {
        AdapterId::Ds4
    }

    fn min_report_len(&self) -> usize {
        MIN_REPORT_LEN
    }

    fn accepts_report_id(&self, report_id: Option<u8>) -> bool {
        report_id == Some(REPORT_ID_USB)
    }

    fn parse(&self, report: &[u8]) -> Result<RawInputState, EvoError> {
        parse_usb_report(report)
    }

    fn axis_polarity(&self, axis: AxisId) -> AxisPolarity {
        match axis {
            AxisId::LeftY | AxisId::RightY => Y_POLARITY,
            AxisId::LeftX | AxisId::RightX => AxisPolarity::Normal,
        }
    }
}

/// Decodifica un informe de entrada USB del DS4.
///
/// # Errors
/// Devuelve [`EvoError::InvalidReport`] si el buffer es más corto que
/// [`MIN_REPORT_LEN`] o si su Report ID no es [`REPORT_ID_USB`].
pub fn parse_usb_report(report: &[u8]) -> Result<RawInputState, EvoError> {
    if report.len() < MIN_REPORT_LEN {
        return Err(invalid(format!(
            "longitud {} < {MIN_REPORT_LEN} (informe USB incompleto)",
            report.len()
        )));
    }
    if report[0] != REPORT_ID_USB {
        return Err(invalid(format!(
            "Report ID 0x{:02X} inesperado (se esperaba 0x{REPORT_ID_USB:02X})",
            report[0]
        )));
    }

    // A partir de aquí los índices 1..=9 existen: la longitud ya está comprobada.
    let mut buttons = ButtonState::empty();

    // Byte 5: nibble bajo = hat; nibble alto = botones del diamante.
    let hat = HatDirection::from_hid_nibble(report[5] & 0x0F);
    apply_hat(&mut buttons, hat);
    buttons.set(LogicalButton::FaceWest, has_bits(report[5], 0x10));
    buttons.set(LogicalButton::FaceSouth, has_bits(report[5], 0x20));
    buttons.set(LogicalButton::FaceEast, has_bits(report[5], 0x40));
    buttons.set(LogicalButton::FaceNorth, has_bits(report[5], 0x80));

    // Byte 6: hombreras, gatillos digitales, Share/Options y clicks de stick.
    buttons.set(LogicalButton::ShoulderLeft, has_bits(report[6], 0x01));
    buttons.set(LogicalButton::ShoulderRight, has_bits(report[6], 0x02));
    buttons.set(LogicalButton::TriggerLeft, has_bits(report[6], 0x04));
    buttons.set(LogicalButton::TriggerRight, has_bits(report[6], 0x08));
    buttons.set(LogicalButton::Select, has_bits(report[6], 0x10));
    buttons.set(LogicalButton::Start, has_bits(report[6], 0x20));
    buttons.set(LogicalButton::StickLeftClick, has_bits(report[6], 0x40));
    buttons.set(LogicalButton::StickRightClick, has_bits(report[6], 0x80));

    // Byte 7: botón PS y click del touchpad.
    buttons.set(LogicalButton::Guide, has_bits(report[7], 0x01));
    buttons.set(LogicalButton::TouchpadClick, has_bits(report[7], 0x02));

    let mut axes = RawAxes::default();
    axes.set(AxisId::LeftX, axis_u8(report[1]));
    axes.set(AxisId::LeftY, axis_u8(report[2]));
    axes.set(AxisId::RightX, axis_u8(report[3]));
    axes.set(AxisId::RightY, axis_u8(report[4]));

    let mut triggers = RawTriggers::default();
    triggers.set(
        TriggerId::Left,
        trigger_u8_pressed(report[8], has_bits(report[6], 0x04)),
    );
    triggers.set(
        TriggerId::Right,
        trigger_u8_pressed(report[9], has_bits(report[6], 0x08)),
    );

    Ok(RawInputState {
        buttons,
        hat: Some(hat),
        axes,
        triggers,
    })
}

fn invalid(detail: String) -> EvoError {
    EvoError::InvalidReport {
        adapter: "ds4",
        detail,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Buffer **sintético** (no capturado de hardware): centro de sticks, sin botones.
    fn synthetic_centered() -> Vec<u8> {
        vec![
            0x01, // Report ID
            0x80, 0x80, // LX, LY al centro
            0x80, 0x80, // RX, RY al centro
            0x08, // hat centrado (8), sin botones del diamante
            0x00, // sin hombreras ni clicks
            0x00, // sin PS ni touchpad
            0x00, 0x00, // gatillos sueltos
        ]
    }

    #[test]
    fn centered_report_has_no_buttons_and_all_axes() {
        let state = Ds4Adapter
            .parse(&synthetic_centered())
            .expect("informe válido");
        assert!(state.buttons.is_empty(), "botones: {:?}", state.buttons);
        assert_eq!(state.hat, Some(HatDirection::Neutral));
        for axis in AxisId::ALL {
            assert!(state.axes.get(axis).is_some(), "falta el eje {axis:?}");
        }
        assert_eq!(state.triggers.get(TriggerId::Left).map(|t| t.raw), Some(0));
        assert_eq!(state.triggers.get(TriggerId::Right).map(|t| t.raw), Some(0));
    }

    #[test]
    fn face_buttons_and_dpad_map_to_logical_buttons() {
        let mut report = synthetic_centered();
        report[5] = 0xA0; // triángulo (0x80) + cruz (0x20); hat arriba (nibble bajo 0)
        let state = Ds4Adapter.parse(&report).expect("informe válido");
        assert!(state.buttons.is_pressed(LogicalButton::FaceNorth));
        assert!(state.buttons.is_pressed(LogicalButton::FaceSouth));
        assert!(state.buttons.is_pressed(LogicalButton::DpadUp));
        assert!(!state.buttons.is_pressed(LogicalButton::DpadDown));
    }

    #[test]
    fn shoulders_sticks_and_system_buttons_are_decoded() {
        let mut report = synthetic_centered();
        report[6] = 0x01 | 0x02 | 0x10 | 0x20 | 0x40 | 0x80;
        report[7] = 0x01 | 0x02;
        let state = Ds4Adapter.parse(&report).expect("informe válido");
        for button in [
            LogicalButton::ShoulderLeft,
            LogicalButton::ShoulderRight,
            LogicalButton::Select,
            LogicalButton::Start,
            LogicalButton::StickLeftClick,
            LogicalButton::StickRightClick,
            LogicalButton::Guide,
            LogicalButton::TouchpadClick,
        ] {
            assert!(state.buttons.is_pressed(button), "falta {button:?}");
        }
        assert!(!state.buttons.is_pressed(LogicalButton::TriggerLeft));
    }

    #[test]
    fn analog_triggers_keep_raw_value_and_digital_flag() {
        let mut report = synthetic_centered();
        report[8] = 0xFF;
        report[9] = 0x80;
        report[6] = 0x04; // solo el click del L2
        let state = Ds4Adapter.parse(&report).expect("informe válido");

        let left = state.triggers.get(TriggerId::Left).expect("hay L2");
        assert_eq!(left.raw, 255);
        assert!(left.pressed, "el click digital del L2 llegó");
        assert!(state.buttons.is_pressed(LogicalButton::TriggerLeft));

        let right = state.triggers.get(TriggerId::Right).expect("hay R2");
        assert_eq!(right.raw, 128);
        assert!(!right.pressed);
        assert!(!state.buttons.is_pressed(LogicalButton::TriggerRight));
    }

    #[test]
    fn axes_keep_the_raw_byte_untouched() {
        let mut report = synthetic_centered();
        report[1] = 0x00;
        report[2] = 0xFF;
        let state = Ds4Adapter.parse(&report).expect("informe válido");
        assert_eq!(state.axes.get(AxisId::LeftX).map(|a| a.raw), Some(0));
        assert_eq!(state.axes.get(AxisId::LeftY).map(|a| a.raw), Some(255));
        assert_eq!(state.axes.get(AxisId::LeftY).map(|a| a.raw_max), Some(255));
    }

    #[test]
    fn y_axes_declare_inverted_polarity_without_touching_the_bytes() {
        assert_eq!(
            Ds4Adapter.axis_polarity(AxisId::LeftY),
            AxisPolarity::Inverted
        );
        assert_eq!(
            Ds4Adapter.axis_polarity(AxisId::RightY),
            AxisPolarity::Inverted
        );
        assert_eq!(
            Ds4Adapter.axis_polarity(AxisId::LeftX),
            AxisPolarity::Normal
        );
        assert!(Ds4Adapter.needs_polarity_fix());
    }

    #[test]
    fn short_or_foreign_reports_are_rejected() {
        let short = vec![0x01, 0x80, 0x80];
        let error = Ds4Adapter.parse(&short).expect_err("debe rechazarse");
        assert!(matches!(
            error,
            EvoError::InvalidReport { adapter: "ds4", .. }
        ));

        let mut wrong_id = synthetic_centered();
        wrong_id[0] = 0x11; // informe de Bluetooth, no soportado
        assert!(Ds4Adapter.parse(&wrong_id).is_err());
        assert!(!Ds4Adapter.accepts_report_id(Some(0x11)));
        assert!(!Ds4Adapter.accepts_report_id(None));
    }
}
