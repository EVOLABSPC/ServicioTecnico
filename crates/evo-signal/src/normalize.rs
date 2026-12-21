//! Normalización de ejes y gatillos.
//!
//! Es la **única** implementación de la conversión crudo → normalizado (§4.4): todos los
//! adaptadores pasan por aquí, de modo que dos mandos con rangos distintos producen
//! números comparables y el valor crudo se conserva al lado.

/// Normaliza un eje bipolar a `[-1.0, 1.0]`, conservando la proporción del rango.
///
/// # Convención
/// El resultado es lineal respecto de `raw`: el centro del rango es `0.0`, el máximo
/// `1.0` y el mínimo `-1.0`. Un rango degenerado (`raw_max <= raw_min`) devuelve `0.0`
/// en lugar de `NaN` o infinito: es un dato inválido, no una posición del stick.
#[must_use]
pub fn normalize_bipolar(raw: i32, raw_min: i32, raw_max: i32) -> f32 {
    if raw_max <= raw_min {
        return 0.0;
    }
    let span = f64::from(raw_max) - f64::from(raw_min);
    let offset = f64::from(raw) - f64::from(raw_min);
    let normalized = 2.0 * (offset / span) - 1.0;
    clamp(normalized, -1.0, 1.0) as f32
}

/// Normaliza un gatillo a `[0.0, 1.0]`.
///
/// Un rango degenerado devuelve `0.0` (nunca se inventa un valor a media escala).
#[must_use]
pub fn normalize_unipolar(raw: i32, raw_min: i32, raw_max: i32) -> f32 {
    if raw_max <= raw_min {
        return 0.0;
    }
    let span = f64::from(raw_max) - f64::from(raw_min);
    let offset = f64::from(raw) - f64::from(raw_min);
    clamp(offset / span, 0.0, 1.0) as f32
}

/// Invierte una señal bipolar ya normalizada.
///
/// Necesario para los dispositivos que reportan Y hacia abajo (los sticks de Sony sobre
/// HID): el adaptador lo aplica y lo documenta, y el resto del sistema ve siempre la
/// convención Y→arriba+.
#[must_use]
pub fn invert_bipolar(normalized: f32) -> f32 {
    if normalized.is_nan() {
        return 0.0;
    }
    -clamp(f64::from(normalized), -1.0, 1.0) as f32
}

/// Normaliza un eje crudo aplicando la polaridad que declara el adaptador.
///
/// Es la función que deben usar los adaptadores y el diagnóstico: una sola ruta para
/// convertir `RawAxis` en un valor con la convención del laboratorio.
#[must_use]
pub fn normalize_axis(axis: evo_core::RawAxis, polarity: evo_core::AxisPolarity) -> f32 {
    let normalized = normalize_bipolar(axis.raw, axis.raw_min, axis.raw_max);
    if polarity == evo_core::AxisPolarity::Inverted {
        invert_bipolar(normalized)
    } else {
        normalized
    }
}

/// Normaliza un gatillo crudo a `[0.0, 1.0]`.
#[must_use]
pub fn normalize_trigger(trigger: evo_core::RawTrigger) -> f32 {
    normalize_unipolar(trigger.raw, trigger.raw_min, trigger.raw_max)
}

/// ¿El valor normalizado está dentro de `[-1.0, 1.0]` (o de `[0.0, 1.0]`)?
#[must_use]
pub fn is_normalized(normalized: f32, unipolar: bool) -> bool {
    if !normalized.is_finite() {
        return false;
    }
    if unipolar {
        (0.0..=1.0).contains(&normalized)
    } else {
        (-1.0..=1.0).contains(&normalized)
    }
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    if value.is_nan() {
        return 0.0;
    }
    value.max(min).min(max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use evo_core::{AxisPolarity, RawAxis, RawTrigger};

    // Rango típico de un eje de 8 bits (sintético, no capturado de hardware).
    const MIN8: i32 = 0;
    const MAX8: i32 = 255;

    #[test]
    fn eight_bit_axis_maps_centre_and_extremes() {
        assert!((normalize_bipolar(128, MIN8, MAX8) - 0.003_921_6).abs() < 1e-6);
        assert_eq!(normalize_bipolar(0, MIN8, MAX8), -1.0);
        assert_eq!(normalize_bipolar(255, MIN8, MAX8), 1.0);
    }

    #[test]
    fn signed_sixteen_bit_axis_maps_extremes() {
        assert_eq!(normalize_bipolar(-32768, -32768, 32767), -1.0);
        assert_eq!(normalize_bipolar(32767, -32768, 32767), 1.0);
        assert!(normalize_bipolar(0, -32768, 32767).abs() < 1e-4);
    }

    #[test]
    fn out_of_range_values_are_clamped_not_wrapped() {
        assert_eq!(normalize_bipolar(1000, MIN8, MAX8), 1.0);
        assert_eq!(normalize_bipolar(-1000, MIN8, MAX8), -1.0);
        assert_eq!(normalize_unipolar(1000, MIN8, MAX8), 1.0);
        assert_eq!(normalize_unipolar(-1000, MIN8, MAX8), 0.0);
    }

    #[test]
    fn degenerate_ranges_return_zero_instead_of_nan() {
        assert_eq!(normalize_bipolar(7, 10, 10), 0.0);
        assert_eq!(normalize_bipolar(7, 20, 10), 0.0);
        assert_eq!(normalize_unipolar(7, 0, 0), 0.0);
        assert!(normalize_bipolar(7, 10, 10).is_finite());
    }

    #[test]
    fn triggers_are_unipolar_and_never_negative() {
        assert_eq!(normalize_unipolar(0, 0, 255), 0.0);
        assert_eq!(normalize_unipolar(255, 0, 255), 1.0);
        assert!(normalize_unipolar(10, 0, 255) >= 0.0);
    }

    #[test]
    fn inversion_is_its_own_inverse() {
        let value = normalize_bipolar(64, MIN8, MAX8);
        assert!((invert_bipolar(invert_bipolar(value)) - value).abs() < f32::EPSILON);
        assert_eq!(invert_bipolar(f32::NAN), 0.0);
    }

    #[test]
    fn raw_axis_with_polarity_follows_the_lab_convention() {
        // 200/255 está por encima del centro: con polaridad normal da positivo.
        let flipped = RawAxis::new(200, 0, 255);
        let normal = normalize_axis(flipped, AxisPolarity::Normal);
        let inverted = normalize_axis(flipped, AxisPolarity::Inverted);
        assert!(normal > 0.0, "valor {normal}");
        assert!(inverted < 0.0, "valor {inverted}");
        assert!((normal + inverted).abs() < 1e-6);
        // El crudo del eje no se modifica al normalizar.
        assert_eq!(flipped.raw, 200);
    }

    #[test]
    fn raw_trigger_normalisation_is_unipolar() {
        assert_eq!(normalize_trigger(RawTrigger::new(0, 0, 255, false)), 0.0);
        assert_eq!(normalize_trigger(RawTrigger::new(255, 0, 255, true)), 1.0);
    }

    #[test]
    fn normalized_check_matches_each_convention() {
        assert!(is_normalized(1.0, false));
        assert!(!is_normalized(1.5, false));
        assert!(!is_normalized(-0.1, true));
        assert!(!is_normalized(f32::NAN, false));
    }
}
