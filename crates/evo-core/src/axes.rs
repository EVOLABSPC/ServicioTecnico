use crate::ids::{AxisId, TriggerId};

/// Valor **crudo** de un eje tal como lo reporta el dispositivo, con el rango que el
/// adaptador declara. No lleva normalización: eso es responsabilidad de `evo-signal`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RawAxis {
    /// Valor leído del reporte.
    pub raw: i32,
    /// Mínimo lógico del rango declarado.
    pub raw_min: i32,
    /// Máximo lógico del rango declarado.
    pub raw_max: i32,
}

impl RawAxis {
    /// Construye un valor crudo de eje.
    #[must_use]
    pub const fn new(raw: i32, raw_min: i32, raw_max: i32) -> Self {
        Self {
            raw,
            raw_min,
            raw_max,
        }
    }

    /// ¿El rango declarado es utilizable (máximo mayor que mínimo)?
    #[must_use]
    pub const fn has_valid_range(&self) -> bool {
        self.raw_max > self.raw_min
    }
}

/// Valor **crudo** de un gatillo, más el estado del click digital si el protocolo lo
/// reporta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RawTrigger {
    /// Valor leído del reporte.
    pub raw: i32,
    /// Mínimo lógico del rango.
    pub raw_min: i32,
    /// Máximo lógico del rango.
    pub raw_max: i32,
    /// `true` si el protocolo informa del click digital en este momento.
    pub pressed: bool,
}

impl RawTrigger {
    /// Construye un valor crudo de gatillo.
    #[must_use]
    pub const fn new(raw: i32, raw_min: i32, raw_max: i32, pressed: bool) -> Self {
        Self {
            raw,
            raw_min,
            raw_max,
            pressed,
        }
    }

    /// ¿El rango declarado es utilizable?
    #[must_use]
    pub const fn has_valid_range(&self) -> bool {
        self.raw_max > self.raw_min
    }
}

/// Eje **normalizado**, que conserva el valor crudo (§4.4, ADR-0003).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AxisSample {
    /// Valor crudo.
    pub raw: i32,
    /// Mínimo del rango declarado.
    pub raw_min: i32,
    /// Máximo del rango declarado.
    pub raw_max: i32,
    /// Valor normalizado en `[-1.0, 1.0]` con la convención X→derecha+, Y→arriba+.
    pub norm: f32,
}

impl AxisSample {
    /// Construye una muestra normalizada.
    ///
    /// `norm` no se recalcula aquí: lo calcula `evo-signal` (una sola
    /// implementación de la normalización) y este tipo solo lo transporta junto al
    /// crudo.
    #[must_use]
    pub const fn new(raw: i32, raw_min: i32, raw_max: i32, norm: f32) -> Self {
        Self {
            raw,
            raw_min,
            raw_max,
            norm,
        }
    }
}

/// Gatillo **normalizado**, conservando el crudo y el click digital.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TriggerSample {
    /// Valor crudo.
    pub raw: i32,
    /// Mínimo del rango declarado.
    pub raw_min: i32,
    /// Máximo del rango declarado.
    pub raw_max: i32,
    /// Valor normalizado en `[0.0, 1.0]`.
    pub norm: f32,
    /// Click digital informado por el protocolo.
    pub pressed: bool,
}

impl TriggerSample {
    /// Construye una muestra normalizada de gatillo.
    #[must_use]
    pub const fn new(
        raw: i32,
        raw_min: i32,
        raw_max: i32,
        norm: f32,
        pressed: bool,
    ) -> Self {
        Self {
            raw,
            raw_min,
            raw_max,
            norm,
            pressed,
        }
    }

    /// ¿El gatillo está al fondo (≥ 95 % del recorrido)?
    ///
    /// Es una ayuda de presentación. **No** es un umbral de diagnóstico: los
    /// umbrales viven en `evo-diagnostics` con su versión.
    #[must_use]
    pub fn is_at_end(self) -> bool {
        self.norm >= 0.95
    }
}

/// Polaridad de un eje respecto de la convención del laboratorio (Y→arriba+).
///
/// No se aplica al valor **crudo** (que se conserva tal cual llegó): se aplica a la
/// normalización. Así el volcado y el grabador siguen siendo fieles al dispositivo y,
/// aun así, dos mandos con el eje Y invertido producen números comparables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AxisPolarity {
    /// El dispositivo ya reporta con la convención del laboratorio.
    #[default]
    Normal,
    /// El dispositivo reporta el eje al revés (típico del Y de Sony sobre HID).
    Inverted,
}

impl AxisPolarity {
    /// Aplica la polaridad a un valor ya normalizado.
    #[must_use]
    pub const fn apply(self, normalized: f32) -> f32 {
        match self {
            AxisPolarity::Normal => normalized,
            AxisPolarity::Inverted => -normalized,
        }
    }
}

/// Conjunto de ejes crudos de un reporte (solo los que el dispositivo declara).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct RawAxes {
    /// Eje horizontal del stick izquierdo.
    pub left_x: Option<RawAxis>,
    /// Eje vertical del stick izquierdo.
    pub left_y: Option<RawAxis>,
    /// Eje horizontal del stick derecho.
    pub right_x: Option<RawAxis>,
    /// Eje vertical del stick derecho.
    pub right_y: Option<RawAxis>,
}

impl RawAxes {
    /// Devuelve el eje indicado, si el dispositivo lo reporta.
    #[must_use]
    pub const fn get(&self, id: AxisId) -> Option<RawAxis> {
        match id {
            AxisId::LeftX => self.left_x,
            AxisId::LeftY => self.left_y,
            AxisId::RightX => self.right_x,
            AxisId::RightY => self.right_y,
        }
    }

    /// Fija el eje indicado.
    pub fn set(&mut self, id: AxisId, value: RawAxis) {
        match id {
            AxisId::LeftX => self.left_x = Some(value),
            AxisId::LeftY => self.left_y = Some(value),
            AxisId::RightX => self.right_x = Some(value),
            AxisId::RightY => self.right_y = Some(value),
        }
    }
}

/// Conjunto de gatillos crudos de un reporte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct RawTriggers {
    /// Gatillo izquierdo.
    pub left: Option<RawTrigger>,
    /// Gatillo derecho.
    pub right: Option<RawTrigger>,
}

impl RawTriggers {
    /// Devuelve el gatillo indicado, si el dispositivo lo reporta.
    #[must_use]
    pub const fn get(&self, id: TriggerId) -> Option<RawTrigger> {
        match id {
            TriggerId::Left => self.left,
            TriggerId::Right => self.right,
        }
    }

    /// Fija el gatillo indicado.
    pub fn set(&mut self, id: TriggerId, value: RawTrigger) {
        match id {
            TriggerId::Left => self.left = Some(value),
            TriggerId::Right => self.right = Some(value),
        }
    }

    /// ¿Alguno de los dos está presente?
    #[must_use]
    pub const fn any(&self) -> bool {
        self.left.is_some() || self.right.is_some()
    }
}

/// Conjunto de ejes normalizados.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Axes {
    /// Eje horizontal del stick izquierdo.
    pub left_x: Option<AxisSample>,
    /// Eje vertical del stick izquierdo.
    pub left_y: Option<AxisSample>,
    /// Eje horizontal del stick derecho.
    pub right_x: Option<AxisSample>,
    /// Eje vertical del stick derecho.
    pub right_y: Option<AxisSample>,
}

impl Axes {
    /// Devuelve el eje indicado, si existe.
    #[must_use]
    pub const fn get(&self, id: AxisId) -> Option<AxisSample> {
        match id {
            AxisId::LeftX => self.left_x,
            AxisId::LeftY => self.left_y,
            AxisId::RightX => self.right_x,
            AxisId::RightY => self.right_y,
        }
    }

    /// Fija el eje indicado.
    pub fn set(&mut self, id: AxisId, value: AxisSample) {
        match id {
            AxisId::LeftX => self.left_x = Some(value),
            AxisId::LeftY => self.left_y = Some(value),
            AxisId::RightX => self.right_x = Some(value),
            AxisId::RightY => self.right_y = Some(value),
        }
    }
}

/// Conjunto de gatillos normalizados.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Triggers {
    /// Gatillo izquierdo.
    pub left: Option<TriggerSample>,
    /// Gatillo derecho.
    pub right: Option<TriggerSample>,
}

impl Triggers {
    /// Devuelve el gatillo indicado, si existe.
    #[must_use]
    pub const fn get(&self, id: TriggerId) -> Option<TriggerSample> {
        match id {
            TriggerId::Left => self.left,
            TriggerId::Right => self.right,
        }
    }

    /// Fija el gatillo indicado.
    pub fn set(&mut self, id: TriggerId, value: TriggerSample) {
        match id {
            TriggerId::Left => self.left = Some(value),
            TriggerId::Right => self.right = Some(value),
        }
    }
}

/// Qué ejes declara el dispositivo. `Capabilities` no promete nada que no esté aquí.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct AxisPresence {
    /// El dispositivo reporta el eje X izquierdo.
    pub left_x: bool,
    /// El dispositivo reporta el eje Y izquierdo.
    pub left_y: bool,
    /// El dispositivo reporta el eje X derecho.
    pub right_x: bool,
    /// El dispositivo reporta el eje Y derecho.
    pub right_y: bool,
}

impl AxisPresence {
    /// Presencia total (los cuatro ejes).
    #[must_use]
    pub const fn all() -> Self {
        Self {
            left_x: true,
            left_y: true,
            right_x: true,
            right_y: true,
        }
    }

    /// ¿Está presente este eje?
    #[must_use]
    pub const fn has(&self, id: AxisId) -> bool {
        match id {
            AxisId::LeftX => self.left_x,
            AxisId::LeftY => self.left_y,
            AxisId::RightX => self.right_x,
            AxisId::RightY => self.right_y,
        }
    }

    /// Declara la presencia de un eje.
    pub fn set(&mut self, id: AxisId, present: bool) {
        match id {
            AxisId::LeftX => self.left_x = present,
            AxisId::LeftY => self.left_y = present,
            AxisId::RightX => self.right_x = present,
            AxisId::RightY => self.right_y = present,
        }
    }

    /// Número de ejes presentes.
    #[must_use]
    pub const fn count(&self) -> usize {
        self.left_x as usize + self.left_y as usize + self.right_x as usize + self.right_y as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_axis_rejects_degenerate_ranges() {
        assert!(RawAxis::new(0, 0, 255).has_valid_range());
        assert!(!RawAxis::new(0, 128, 128).has_valid_range());
        assert!(!RawAxis::new(0, 255, 0).has_valid_range());
        assert!(!RawTrigger::new(0, 10, 10, false).has_valid_range());
    }

    #[test]
    fn axes_get_and_set_round_trip() {
        let mut axes = RawAxes::default();
        axes.set(AxisId::RightY, RawAxis::new(-100, -32768, 32767));
        assert_eq!(axes.get(AxisId::RightY).map(|axis| axis.raw), Some(-100));
        assert!(axes.get(AxisId::LeftX).is_none());
    }

    #[test]
    fn triggers_report_presence() {
        let mut triggers = RawTriggers::default();
        assert!(!triggers.any());
        triggers.set(TriggerId::Left, RawTrigger::new(0, 0, 255, false));
        assert!(triggers.any());
        assert!(triggers.get(TriggerId::Left).is_some());
        assert!(triggers.get(TriggerId::Right).is_none());
    }

    #[test]
    fn axis_presence_tracks_individual_axes() {
        let mut presence = AxisPresence::all();
        assert_eq!(presence.count(), 4);
        presence.set(AxisId::LeftY, false);
        assert!(!presence.has(AxisId::LeftY));
        assert_eq!(presence.count(), 3);
    }

    #[test]
    fn polarity_inverts_the_normalized_value_only() {
        assert_eq!(AxisPolarity::Normal.apply(0.5), 0.5);
        assert_eq!(AxisPolarity::Inverted.apply(0.5), -0.5);
        // El crudo no se toca: la inversión es de la normalización, no del reporte.
        let raw = RawAxis::new(0, 0, 255);
        assert_eq!(raw.raw, 0);
    }

    #[test]
    fn trigger_end_detection_is_display_only() {
        let at_end = TriggerSample::new(255, 0, 255, 1.0, true);
        let half = TriggerSample::new(128, 0, 255, 0.5, false);
        assert!(at_end.is_at_end());
        assert!(!half.is_at_end());
    }
}
