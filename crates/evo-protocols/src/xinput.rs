//! Mandos Xbox leídos por XInput.
//!
//! # Por qué este adaptador es distinto
//! XInput **no** entrega reportes HID: entrega una estructura `XINPUT_GAMEPAD`. Aquí se
//! decodifica su forma canónica (12 bytes, little-endian) para que el resto del sistema
//! reciba lo mismo que de cualquier otro adaptador. La HAL (Fase 1B) será quien serialice
//! la estructura de Windows a esos 12 bytes.
//!
//! # Limitaciones del canal (van al informe, no son defectos del mando)
//! - Gatillos de **8 bits** ([`Limitation::XinputTriggers8Bit`]).
//! - Sin botón Guide por la API pública ([`Limitation::XinputNoGuideButton`]).
//! - Como máximo cuatro mandos por índice de usuario
//!   ([`Limitation::XinputMaxFourControllers`]).
//! - No informa VID/PID ([`Limitation::XinputNoVidPid`]): la identidad es la del canal.

use evo_core::{
    AdapterId, AxisId, AxisPolarity, ButtonState, EvoError, Limitation, LogicalButton,
    ProtocolAdapter, RawAxes, RawInputState, RawTriggers, TriggerId,
};

use crate::common::{axis_i16, trigger_u8_pressed};

/// `XINPUT_GAMEPAD_DPAD_UP`.
pub const BUTTON_DPAD_UP: u16 = 0x0001;
/// `XINPUT_GAMEPAD_DPAD_DOWN`.
pub const BUTTON_DPAD_DOWN: u16 = 0x0002;
/// `XINPUT_GAMEPAD_DPAD_LEFT`.
pub const BUTTON_DPAD_LEFT: u16 = 0x0004;
/// `XINPUT_GAMEPAD_DPAD_RIGHT`.
pub const BUTTON_DPAD_RIGHT: u16 = 0x0008;
/// `XINPUT_GAMEPAD_START`.
pub const BUTTON_START: u16 = 0x0010;
/// `XINPUT_GAMEPAD_BACK`.
pub const BUTTON_BACK: u16 = 0x0020;
/// `XINPUT_GAMEPAD_LEFT_THUMB` (click del stick izquierdo).
pub const BUTTON_LEFT_THUMB: u16 = 0x0040;
/// `XINPUT_GAMEPAD_RIGHT_THUMB` (click del stick derecho).
pub const BUTTON_RIGHT_THUMB: u16 = 0x0080;
/// `XINPUT_GAMEPAD_LEFT_SHOULDER`.
pub const BUTTON_LEFT_SHOULDER: u16 = 0x0100;
/// `XINPUT_GAMEPAD_RIGHT_SHOULDER`.
pub const BUTTON_RIGHT_SHOULDER: u16 = 0x0200;
/// `XINPUT_GAMEPAD_A`.
pub const BUTTON_A: u16 = 0x1000;
/// `XINPUT_GAMEPAD_B`.
pub const BUTTON_B: u16 = 0x2000;
/// `XINPUT_GAMEPAD_X`.
pub const BUTTON_X: u16 = 0x4000;
/// `XINPUT_GAMEPAD_Y`.
pub const BUTTON_Y: u16 = 0x8000;

/// Longitud de la forma canónica de `XINPUT_GAMEPAD`: 2 + 1 + 1 + 2·4.
pub const MIN_REPORT_LEN: usize = 12;

/// Limitaciones que este canal impone a cualquier mando leído por XInput.
pub const CHANNEL_LIMITATIONS: [Limitation; 4] = [
    Limitation::XinputTriggers8Bit,
    Limitation::XinputNoGuideButton,
    Limitation::XinputMaxFourControllers,
    Limitation::XinputNoVidPid,
];

/// Estado de un mando XInput, en la forma canónica de 12 bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct XinputGamepad {
    /// Máscara de botones (`XINPUT_GAMEPAD_*`).
    pub buttons: u16,
    /// Gatillo izquierdo, `0..=255`.
    pub left_trigger: u8,
    /// Gatillo derecho, `0..=255`.
    pub right_trigger: u8,
    /// Stick izquierdo, eje X (`-32768..=32767`).
    pub thumb_lx: i16,
    /// Stick izquierdo, eje Y (**arriba positivo** en XInput).
    pub thumb_ly: i16,
    /// Stick derecho, eje X.
    pub thumb_rx: i16,
    /// Stick derecho, eje Y (**arriba positivo** en XInput).
    pub thumb_ry: i16,
}

impl XinputGamepad {
    /// Decodifica la forma canónica de 12 bytes.
    ///
    /// # Errors
    /// Devuelve [`EvoError::InvalidReport`] si el buffer no mide al menos
    /// [`MIN_REPORT_LEN`] bytes.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, EvoError> {
        if bytes.len() < MIN_REPORT_LEN {
            return Err(EvoError::InvalidReport {
                adapter: "xinput",
                detail: format!("longitud {} < {MIN_REPORT_LEN}", bytes.len()),
            });
        }
        Ok(Self {
            buttons: u16::from_le_bytes([bytes[0], bytes[1]]),
            left_trigger: bytes[2],
            right_trigger: bytes[3],
            thumb_lx: i16::from_le_bytes([bytes[4], bytes[5]]),
            thumb_ly: i16::from_le_bytes([bytes[6], bytes[7]]),
            thumb_rx: i16::from_le_bytes([bytes[8], bytes[9]]),
            thumb_ry: i16::from_le_bytes([bytes[10], bytes[11]]),
        })
    }

    /// Serializa a la forma canónica de 12 bytes (lo usará la HAL en las pruebas).
    #[must_use]
    pub fn to_bytes(self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(MIN_REPORT_LEN);
        bytes.extend_from_slice(&self.buttons.to_le_bytes());
        bytes.push(self.left_trigger);
        bytes.push(self.right_trigger);
        bytes.extend_from_slice(&self.thumb_lx.to_le_bytes());
        bytes.extend_from_slice(&self.thumb_ly.to_le_bytes());
        bytes.extend_from_slice(&self.thumb_rx.to_le_bytes());
        bytes.extend_from_slice(&self.thumb_ry.to_le_bytes());
        bytes
    }

    /// ¿Algún botón pulsado?
    #[must_use]
    pub fn is_idle(self) -> bool {
        self.buttons == 0 && self.left_trigger == 0 && self.right_trigger == 0
    }

    /// Convierte al estado crudo común.
    #[must_use]
    pub fn to_raw_state(self) -> RawInputState {
        let mut buttons = ButtonState::empty();
        buttons.set(
            LogicalButton::DpadUp,
            has_bits_u16(self.buttons, BUTTON_DPAD_UP),
        );
        buttons.set(
            LogicalButton::DpadDown,
            has_bits_u16(self.buttons, BUTTON_DPAD_DOWN),
        );
        buttons.set(
            LogicalButton::DpadLeft,
            has_bits_u16(self.buttons, BUTTON_DPAD_LEFT),
        );
        buttons.set(
            LogicalButton::DpadRight,
            has_bits_u16(self.buttons, BUTTON_DPAD_RIGHT),
        );
        buttons.set(
            LogicalButton::Start,
            has_bits_u16(self.buttons, BUTTON_START),
        );
        buttons.set(
            LogicalButton::Select,
            has_bits_u16(self.buttons, BUTTON_BACK),
        );
        buttons.set(
            LogicalButton::StickLeftClick,
            has_bits_u16(self.buttons, BUTTON_LEFT_THUMB),
        );
        buttons.set(
            LogicalButton::StickRightClick,
            has_bits_u16(self.buttons, BUTTON_RIGHT_THUMB),
        );
        buttons.set(
            LogicalButton::ShoulderLeft,
            has_bits_u16(self.buttons, BUTTON_LEFT_SHOULDER),
        );
        buttons.set(
            LogicalButton::ShoulderRight,
            has_bits_u16(self.buttons, BUTTON_RIGHT_SHOULDER),
        );
        buttons.set(
            LogicalButton::FaceSouth,
            has_bits_u16(self.buttons, BUTTON_A),
        );
        buttons.set(
            LogicalButton::FaceEast,
            has_bits_u16(self.buttons, BUTTON_B),
        );
        buttons.set(
            LogicalButton::FaceWest,
            has_bits_u16(self.buttons, BUTTON_X),
        );
        buttons.set(
            LogicalButton::FaceNorth,
            has_bits_u16(self.buttons, BUTTON_Y),
        );

        // XInput informa del click digital del gatillo al fondo del recorrido; ese bit no
        // existe en la API pública, así que se deriva del valor máximo y se documenta:
        // es una aproximación de presentación, no una medida del click.
        let left_pressed = self.left_trigger == u8::MAX;
        let right_pressed = self.right_trigger == u8::MAX;
        buttons.set(LogicalButton::TriggerLeft, left_pressed);
        buttons.set(LogicalButton::TriggerRight, right_pressed);

        let mut axes = RawAxes::default();
        axes.set(AxisId::LeftX, axis_i16(self.thumb_lx));
        axes.set(AxisId::LeftY, axis_i16(self.thumb_ly));
        axes.set(AxisId::RightX, axis_i16(self.thumb_rx));
        axes.set(AxisId::RightY, axis_i16(self.thumb_ry));

        let mut triggers = RawTriggers::default();
        triggers.set(
            TriggerId::Left,
            trigger_u8_pressed(self.left_trigger, left_pressed),
        );
        triggers.set(
            TriggerId::Right,
            trigger_u8_pressed(self.right_trigger, right_pressed),
        );

        RawInputState {
            buttons,
            hat: None,
            axes,
            triggers,
        }
    }
}

const fn has_bits_u16(value: u16, mask: u16) -> bool {
    value & mask != 0
}

/// Adaptador de mandos Xbox leídos por XInput.
#[derive(Debug, Clone, Copy, Default)]
pub struct XinputAdapter;

impl ProtocolAdapter for XinputAdapter {
    fn adapter(&self) -> AdapterId {
        AdapterId::Xinput
    }

    fn min_report_len(&self) -> usize {
        MIN_REPORT_LEN
    }

    fn accepts_report_id(&self, report_id: Option<u8>) -> bool {
        // XInput no tiene Report ID: el "reporte" es la estructura del paquete.
        report_id.is_none()
    }

    fn parse(&self, report: &[u8]) -> Result<RawInputState, EvoError> {
        Ok(XinputGamepad::from_bytes(report)?.to_raw_state())
    }

    fn axis_polarity(&self, _axis: AxisId) -> AxisPolarity {
        // XInput ya entrega Y hacia arriba: no hay nada que invertir, y eso es una
        // ventaja de este canal frente a los informes HID de Sony.
        AxisPolarity::Normal
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Estructura **sintética** (no capturada de hardware): sticks al centro.
    fn synthetic_centered() -> XinputGamepad {
        XinputGamepad {
            buttons: 0,
            left_trigger: 0,
            right_trigger: 0,
            thumb_lx: 0,
            thumb_ly: 0,
            thumb_rx: 0,
            thumb_ry: 0,
        }
    }

    #[test]
    fn canonical_form_round_trips() {
        let gamepad = XinputGamepad {
            buttons: BUTTON_A | BUTTON_DPAD_LEFT,
            left_trigger: 200,
            right_trigger: 7,
            thumb_lx: -12_345,
            thumb_ly: 32_000,
            thumb_rx: -1,
            thumb_ry: 0,
        };
        let bytes = gamepad.to_bytes();
        assert_eq!(bytes.len(), MIN_REPORT_LEN);
        let decoded = XinputGamepad::from_bytes(&bytes).expect("round trip");
        assert_eq!(decoded, gamepad);
    }

    #[test]
    fn short_buffers_are_rejected() {
        let error = XinputGamepad::from_bytes(&[0x00; 11]).expect_err("faltan bytes");
        assert!(matches!(
            error,
            EvoError::InvalidReport {
                adapter: "xinput",
                ..
            }
        ));
        assert!(XinputAdapter.parse(&[0x00; 11]).is_err());
        assert!(XinputAdapter.parse(&[0x00; 12]).is_ok());
    }

    #[test]
    fn buttons_map_to_the_shared_logical_set() {
        let gamepad = XinputGamepad {
            buttons: BUTTON_A | BUTTON_Y | BUTTON_LEFT_SHOULDER | BUTTON_BACK | BUTTON_DPAD_UP,
            ..synthetic_centered()
        };
        let state = gamepad.to_raw_state();
        for button in [
            LogicalButton::FaceSouth,
            LogicalButton::FaceNorth,
            LogicalButton::ShoulderLeft,
            LogicalButton::Select,
            LogicalButton::DpadUp,
        ] {
            assert!(state.buttons.is_pressed(button), "falta {button:?}");
        }
        assert!(!state.buttons.is_pressed(LogicalButton::FaceEast));
        assert!(!state.buttons.is_pressed(LogicalButton::DpadDown));
    }

    #[test]
    fn guide_is_not_available_over_xinput() {
        let mut gamepad = synthetic_centered();
        gamepad.buttons = u16::MAX;
        let state = gamepad.to_raw_state();
        assert!(
            !state.buttons.is_pressed(LogicalButton::Guide),
            "XInput no expone el botón Guide: no debe inventarse"
        );
        assert!(CHANNEL_LIMITATIONS.contains(&Limitation::XinputNoGuideButton));
    }

    #[test]
    fn triggers_are_eight_bit_and_end_of_travel_marks_the_click() {
        let mut gamepad = synthetic_centered();
        gamepad.left_trigger = 128;
        let half = gamepad.to_raw_state();
        let left = half.triggers.get(TriggerId::Left).expect("hay LT");
        assert_eq!(left.raw, 128);
        assert_eq!(left.raw_max, 255, "8 bits, no 10");
        assert!(!left.pressed);

        gamepad.left_trigger = 255;
        let full = gamepad.to_raw_state();
        let left = full.triggers.get(TriggerId::Left).expect("hay LT");
        assert!(left.pressed);
        assert!(full.buttons.is_pressed(LogicalButton::TriggerLeft));
    }

    #[test]
    fn y_axes_are_not_inverted_in_this_channel() {
        assert_eq!(
            XinputAdapter.axis_polarity(AxisId::LeftY),
            AxisPolarity::Normal
        );
        assert!(!XinputAdapter.needs_polarity_fix());
    }

    #[test]
    fn axes_keep_sixteen_bit_range() {
        let gamepad = XinputGamepad {
            thumb_lx: -32_768,
            thumb_ry: 32_767,
            ..synthetic_centered()
        };
        let state = gamepad.to_raw_state();
        let left_x = state.axes.get(AxisId::LeftX).expect("hay LX");
        assert_eq!(
            (left_x.raw, left_x.raw_min, left_x.raw_max),
            (-32_768, -32_768, 32_767)
        );
        let right_y = state.axes.get(AxisId::RightY).expect("hay RY");
        assert_eq!(right_y.raw, 32_767);
    }

    #[test]
    fn idle_detection_ignores_sticks_and_axes_without_report_id() {
        assert!(synthetic_centered().is_idle());
        assert!(XinputAdapter.accepts_report_id(None));
        assert!(!XinputAdapter.accepts_report_id(Some(0x01)));
    }
}
