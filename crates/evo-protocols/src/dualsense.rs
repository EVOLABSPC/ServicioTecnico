//! Adaptador del DualSense y DualSense Edge por USB.
//!
//! # Estado real de este adaptador
//! Escrito desde documentación pública del protocolo, **sin validación física** en este
//! repositorio (no hay captura de un DualSense en `fixtures/probe/`): el registro lo deja
//! en `pending_validation`.
//!
//! # Alcance
//! - Solo USB (Report ID `0x01`); Bluetooth no está soportado en la v1.
//! - Se decodifican los controles que el informe estándar expone siempre. Los datos de
//!   touchpad, IMU y batería **no** se decodifican en la Fase 1A: requieren el informe
//!   completo y su contrato de activación, que es trabajo de la Fase 1B/2 con captura
//!   real. La UI no los mostrará mientras tanto.

use evo_core::{
    AdapterId, AxisId, AxisPolarity, ButtonState, EvoError, HatDirection, LogicalButton,
    ProtocolAdapter, RawAxes, RawInputState, RawTriggers, TriggerId,
};

use crate::common::{apply_hat, axis_u8, has_bits, trigger_u8_pressed};

/// Report ID del informe de entrada USB.
pub const REPORT_ID_USB: u8 = 0x01;

/// Longitud mínima aceptada: cubre los bytes 0..=9 (ID, ejes, gatillos y botones).
pub const MIN_REPORT_LEN: usize = 10;

/// Índice del byte que contiene PS, touchpad y mute.
const SYSTEM_BYTE: usize = 10;

/// Adaptador del DualSense por USB.
#[derive(Debug, Clone, Copy, Default)]
pub struct DualSenseAdapter;

impl ProtocolAdapter for DualSenseAdapter {
    fn adapter(&self) -> AdapterId {
        AdapterId::DualSense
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
            AxisId::LeftY | AxisId::RightY => AxisPolarity::Inverted,
            AxisId::LeftX | AxisId::RightX => AxisPolarity::Normal,
        }
    }
}

/// Decodifica un informe de entrada USB del DualSense.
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

    let mut buttons = ButtonState::empty();

    // Byte 8: hat en el nibble bajo y botones del diamante en el alto (mismo orden que
    // el DS4, que es lo que comparten ambos protocolos).
    let hat = HatDirection::from_hid_nibble(report[8] & 0x0F);
    apply_hat(&mut buttons, hat);
    buttons.set(LogicalButton::FaceWest, has_bits(report[8], 0x10));
    buttons.set(LogicalButton::FaceSouth, has_bits(report[8], 0x20));
    buttons.set(LogicalButton::FaceEast, has_bits(report[8], 0x40));
    buttons.set(LogicalButton::FaceNorth, has_bits(report[8], 0x80));

    // Byte 9: hombreras, clicks de gatillo, Create/Options y clicks de stick.
    buttons.set(LogicalButton::ShoulderLeft, has_bits(report[9], 0x01));
    buttons.set(LogicalButton::ShoulderRight, has_bits(report[9], 0x02));
    buttons.set(LogicalButton::TriggerLeft, has_bits(report[9], 0x04));
    buttons.set(LogicalButton::TriggerRight, has_bits(report[9], 0x08));
    buttons.set(LogicalButton::Select, has_bits(report[9], 0x10));
    buttons.set(LogicalButton::Start, has_bits(report[9], 0x20));
    buttons.set(LogicalButton::StickLeftClick, has_bits(report[9], 0x40));
    buttons.set(LogicalButton::StickRightClick, has_bits(report[9], 0x80));

    // Byte 10 (opcional en informes recortados): PS, click del touchpad y mute.
    if let Some(system) = report.get(SYSTEM_BYTE) {
        buttons.set(LogicalButton::Guide, has_bits(*system, 0x01));
        buttons.set(LogicalButton::TouchpadClick, has_bits(*system, 0x02));
        buttons.set(LogicalButton::Mute, has_bits(*system, 0x04));
    }

    let mut axes = RawAxes::default();
    axes.set(AxisId::LeftX, axis_u8(report[1]));
    axes.set(AxisId::LeftY, axis_u8(report[2]));
    axes.set(AxisId::RightX, axis_u8(report[3]));
    axes.set(AxisId::RightY, axis_u8(report[4]));

    let mut triggers = RawTriggers::default();
    triggers.set(
        TriggerId::Left,
        trigger_u8_pressed(report[5], has_bits(report[9], 0x04)),
    );
    triggers.set(
        TriggerId::Right,
        trigger_u8_pressed(report[6], has_bits(report[9], 0x08)),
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
        adapter: "dualsense",
        detail,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Buffer **sintético** (no capturado de hardware): todo en reposo.
    fn synthetic_centered() -> Vec<u8> {
        vec![
            0x01, // índice 0: Report ID
            0x80, 0x80, // índices 1-2: LX, LY al centro
            0x80, 0x80, // índices 3-4: RX, RY al centro
            0x00, 0x00, // índices 5-6: L2, R2 sueltos
            0x00, // índice 7: contador de secuencia del dispositivo (no se usa)
            0x08, // índice 8: hat centrado (nibble bajo 8), sin botones del diamante
            0x00, // índice 9: sin hombreras ni clicks
            0x00, // índice 10: sin PS/touchpad/mute
        ]
    }

    #[test]
    fn centered_report_is_idle() {
        let state = DualSenseAdapter
            .parse(&synthetic_centered())
            .expect("informe válido");
        assert!(state.buttons.is_empty());
        assert_eq!(state.hat, Some(HatDirection::Neutral));
        assert_eq!(state.triggers.get(TriggerId::Left).map(|t| t.raw), Some(0));
        assert_eq!(state.axes.get(AxisId::RightY).map(|a| a.raw), Some(128));
    }

    #[test]
    fn triggers_come_before_the_button_byte_in_this_protocol() {
        let mut report = synthetic_centered();
        report[5] = 0xFF; // L2 al fondo
        report[6] = 0x01; // R2 apenas rozado
        let state = DualSenseAdapter.parse(&report).expect("informe válido");
        assert_eq!(
            state.triggers.get(TriggerId::Left).map(|t| t.raw),
            Some(255)
        );
        assert_eq!(state.triggers.get(TriggerId::Right).map(|t| t.raw), Some(1));
    }

    #[test]
    fn mute_and_touchpad_come_from_the_last_byte() {
        let mut report = synthetic_centered();
        report[10] = 0x02 | 0x04;
        let state = DualSenseAdapter.parse(&report).expect("informe válido");
        assert!(state.buttons.is_pressed(LogicalButton::TouchpadClick));
        assert!(state.buttons.is_pressed(LogicalButton::Mute));
        assert!(!state.buttons.is_pressed(LogicalButton::Guide));
    }

    #[test]
    fn a_short_but_valid_report_still_parses_without_inventing_system_buttons() {
        // 10 bytes: no hay byte de sistema, así que no se marca ninguno.
        let report = synthetic_centered()[..10].to_vec();
        let state = DualSenseAdapter.parse(&report).expect("informe válido");
        assert!(!state.buttons.is_pressed(LogicalButton::Guide));
        assert!(!state.buttons.is_pressed(LogicalButton::Mute));
    }

    #[test]
    fn dpad_diagonals_press_two_buttons() {
        let mut report = synthetic_centered();
        report[8] = 0x03; // hat abajo-derecha
        let state = DualSenseAdapter.parse(&report).expect("informe válido");
        assert!(state.buttons.is_pressed(LogicalButton::DpadDown));
        assert!(state.buttons.is_pressed(LogicalButton::DpadRight));
        assert_eq!(state.hat, Some(HatDirection::DownRight));
    }

    #[test]
    fn trigger_click_flag_is_read_from_the_button_byte() {
        let mut report = synthetic_centered();
        report[9] = 0x08; // click del R2
        let state = DualSenseAdapter.parse(&report).expect("informe válido");
        let right = state.triggers.get(TriggerId::Right).expect("hay R2");
        assert!(right.pressed);
        assert_eq!(
            right.raw, 0,
            "el click digital no altera el valor analógico"
        );
        assert!(state.buttons.is_pressed(LogicalButton::TriggerRight));
    }

    #[test]
    fn short_reports_and_foreign_ids_are_rejected() {
        assert!(DualSenseAdapter.parse(&[0x01, 0x80]).is_err());
        let mut wrong = synthetic_centered();
        wrong[0] = 0x31;
        assert!(DualSenseAdapter.parse(&wrong).is_err());
        assert!(!DualSenseAdapter.accepts_report_id(Some(0x31)));
        assert!(DualSenseAdapter.needs_polarity_fix());
    }
}
