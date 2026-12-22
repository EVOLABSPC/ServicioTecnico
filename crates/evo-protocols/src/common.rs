//! Piezas compartidas por los adaptadores: rangos, conversión a `RawAxis`/`RawTrigger`
//! y traducción del hat a la cruceta.
//!
//! Aquí **no** se normaliza nada: el adaptador solo declara el rango que el dispositivo
//! usa y el valor crudo. La normalización es de `evo-signal` (§4.4).

use evo_core::{ButtonState, HatDirection, LogicalButton, RawAxis, RawTrigger};

/// Mínimo de un eje de 8 bits sin signo.
pub const RANGE_U8_MIN: i32 = 0;
/// Máximo de un eje de 8 bits sin signo.
pub const RANGE_U8_MAX: i32 = 255;
/// Mínimo de un eje de 16 bits con signo.
pub const RANGE_I16_MIN: i32 = -32_768;
/// Máximo de un eje de 16 bits con signo.
pub const RANGE_I16_MAX: i32 = 32_767;

/// Eje de 8 bits sin signo (`0..=255`).
#[must_use]
pub const fn axis_u8(value: u8) -> RawAxis {
    RawAxis::new(value as i32, RANGE_U8_MIN, RANGE_U8_MAX)
}

/// Gatillo de 8 bits sin signo (`0..=255`).
#[must_use]
pub const fn trigger_u8(value: u8) -> RawTrigger {
    RawTrigger::new(value as i32, RANGE_U8_MIN, RANGE_U8_MAX, false)
}

/// Gatillo de 8 bits sin signo con su click digital.
#[must_use]
pub const fn trigger_u8_pressed(value: u8, pressed: bool) -> RawTrigger {
    RawTrigger::new(value as i32, RANGE_U8_MIN, RANGE_U8_MAX, pressed)
}

/// Eje de 16 bits con signo (`-32768..=32767`), como los de XInput.
#[must_use]
pub const fn axis_i16(value: i16) -> RawAxis {
    RawAxis::new(value as i32, RANGE_I16_MIN, RANGE_I16_MAX)
}

/// ¿El byte tiene activado algún bit de la máscara?
#[must_use]
pub const fn has_bits(byte: u8, mask: u8) -> bool {
    byte & mask != 0
}

/// Activa en `buttons` los botones de cruceta que corresponden a un hat de 8 direcciones.
///
/// La cruceta se normaliza **siempre** a los cuatro botones de dirección: el resto del
/// sistema no necesita saber si venían de un hat o de cuatro contactos separados.
pub fn apply_hat(buttons: &mut ButtonState, hat: HatDirection) {
    let up = matches!(
        hat,
        HatDirection::Up | HatDirection::UpRight | HatDirection::UpLeft
    );
    let down = matches!(
        hat,
        HatDirection::Down | HatDirection::DownRight | HatDirection::DownLeft
    );
    let left = matches!(
        hat,
        HatDirection::Left | HatDirection::UpLeft | HatDirection::DownLeft
    );
    let right = matches!(
        hat,
        HatDirection::Right | HatDirection::UpRight | HatDirection::DownRight
    );

    buttons.set(LogicalButton::DpadUp, up);
    buttons.set(LogicalButton::DpadDown, down);
    buttons.set(LogicalButton::DpadLeft, left);
    buttons.set(LogicalButton::DpadRight, right);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_are_the_documented_ones() {
        let axis = axis_u8(128);
        assert_eq!((axis.raw, axis.raw_min, axis.raw_max), (128, 0, 255));
        let signed = axis_i16(-1);
        assert_eq!(
            (signed.raw, signed.raw_min, signed.raw_max),
            (-1, -32_768, 32_767)
        );
        assert!(!trigger_u8(0).pressed);
        assert!(trigger_u8_pressed(200, true).pressed);
    }

    #[test]
    fn hat_diagonals_press_two_directions() {
        let mut buttons = ButtonState::empty();
        apply_hat(&mut buttons, HatDirection::UpRight);
        assert!(buttons.is_pressed(LogicalButton::DpadUp));
        assert!(buttons.is_pressed(LogicalButton::DpadRight));
        assert!(!buttons.is_pressed(LogicalButton::DpadDown));
        assert!(!buttons.is_pressed(LogicalButton::DpadLeft));
    }

    #[test]
    fn neutral_hat_releases_every_direction() {
        let mut buttons = ButtonState::empty();
        apply_hat(&mut buttons, HatDirection::Up);
        apply_hat(&mut buttons, HatDirection::Neutral);
        assert!(
            buttons.is_empty(),
            "quedaron direcciones pulsadas: {:?}",
            buttons
        );
    }

    #[test]
    fn bit_helper_is_strict() {
        assert!(has_bits(0b1010_0000, 0b1000_0000));
        assert!(!has_bits(0b0000_0001, 0b1000_0000));
    }
}
