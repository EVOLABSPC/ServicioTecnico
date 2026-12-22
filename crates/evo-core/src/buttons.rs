/// Botón **lógico**, independiente del protocolo.
///
/// El orden de este enum es parte del contrato: define el bit que ocupa cada botón
/// en [`ButtonState`]. Nunca se reordena; si hace falta un botón nuevo, se añade al
/// final. Los nombres son neutros (no "cruz"/"equis") para no mentir cuando un mando
/// Xbox reporta el mismo control físico: la etiqueta visible la pone la interfaz
/// según la familia del dispositivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LogicalButton {
    /// Botón inferior del diamante (✕ en PlayStation, A en Xbox).
    FaceSouth = 0,
    /// Botón derecho del diamante (○ / B).
    FaceEast = 1,
    /// Botón izquierdo del diamante (□ / X).
    FaceWest = 2,
    /// Botón superior del diamante (△ / Y).
    FaceNorth = 3,
    /// Cruceta arriba.
    DpadUp = 4,
    /// Cruceta abajo.
    DpadDown = 5,
    /// Cruceta izquierda.
    DpadLeft = 6,
    /// Cruceta derecha.
    DpadRight = 7,
    /// Botón superior izquierdo (L1/LB).
    ShoulderLeft = 8,
    /// Botón superior derecho (R1/RB).
    ShoulderRight = 9,
    /// Click del gatillo izquierdo (L2 digital / LT como botón).
    TriggerLeft = 10,
    /// Click del gatillo derecho (R2 digital / RT como botón).
    TriggerRight = 11,
    /// Pulsación del stick izquierdo (L3).
    StickLeftClick = 12,
    /// Pulsación del stick derecho (R3).
    StickRightClick = 13,
    /// Options / Menu / Plus.
    Start = 14,
    /// Share / Create / Minus / Back.
    Select = 15,
    /// Botón central del sistema (PS / Guide / Home), si el canal lo expone.
    Guide = 16,
    /// Click del touchpad (DS4/DualSense).
    TouchpadClick = 17,
    /// Botón de silencio del DualSense.
    Mute = 18,
    /// Palanca trasera izquierda (DualSense Edge y similares).
    PaddleLeft = 19,
    /// Palanca trasera derecha.
    PaddleRight = 20,
    /// Botón extra 1 detectado por descriptor (mandos genéricos).
    Extra1 = 21,
    /// Botón extra 2 detectado por descriptor.
    Extra2 = 22,
    /// Botón extra 3 detectado por descriptor.
    Extra3 = 23,
    /// Botón extra 4 detectado por descriptor.
    Extra4 = 24,
}

impl LogicalButton {
    /// Número total de botones lógicos definidos (debe cubrir todos los bits).
    pub const COUNT: usize = 25;

    /// Todos los botones, en el orden de sus bits.
    pub const ALL: [LogicalButton; 25] = [
        LogicalButton::FaceSouth,
        LogicalButton::FaceEast,
        LogicalButton::FaceWest,
        LogicalButton::FaceNorth,
        LogicalButton::DpadUp,
        LogicalButton::DpadDown,
        LogicalButton::DpadLeft,
        LogicalButton::DpadRight,
        LogicalButton::ShoulderLeft,
        LogicalButton::ShoulderRight,
        LogicalButton::TriggerLeft,
        LogicalButton::TriggerRight,
        LogicalButton::StickLeftClick,
        LogicalButton::StickRightClick,
        LogicalButton::Start,
        LogicalButton::Select,
        LogicalButton::Guide,
        LogicalButton::TouchpadClick,
        LogicalButton::Mute,
        LogicalButton::PaddleLeft,
        LogicalButton::PaddleRight,
        LogicalButton::Extra1,
        LogicalButton::Extra2,
        LogicalButton::Extra3,
        LogicalButton::Extra4,
    ];

    /// Índice del bit (0..=24) que representa este botón.
    #[must_use]
    pub const fn index(self) -> u32 {
        self as u32
    }

    /// Máscara de un solo bit para este botón.
    #[must_use]
    pub const fn mask(self) -> u32 {
        1u32 << self.index()
    }

    /// Botón a partir de su índice de bit.
    #[must_use]
    pub const fn from_index(index: u32) -> Option<LogicalButton> {
        if index >= Self::COUNT as u32 {
            return None;
        }
        Some(Self::ALL[index as usize])
    }

    /// Clave de traducción para la interfaz. El texto visible lo decide el idioma.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            LogicalButton::FaceSouth => "button.face_south",
            LogicalButton::FaceEast => "button.face_east",
            LogicalButton::FaceWest => "button.face_west",
            LogicalButton::FaceNorth => "button.face_north",
            LogicalButton::DpadUp => "button.dpad_up",
            LogicalButton::DpadDown => "button.dpad_down",
            LogicalButton::DpadLeft => "button.dpad_left",
            LogicalButton::DpadRight => "button.dpad_right",
            LogicalButton::ShoulderLeft => "button.shoulder_left",
            LogicalButton::ShoulderRight => "button.shoulder_right",
            LogicalButton::TriggerLeft => "button.trigger_left",
            LogicalButton::TriggerRight => "button.trigger_right",
            LogicalButton::StickLeftClick => "button.stick_left_click",
            LogicalButton::StickRightClick => "button.stick_right_click",
            LogicalButton::Start => "button.start",
            LogicalButton::Select => "button.select",
            LogicalButton::Guide => "button.guide",
            LogicalButton::TouchpadClick => "button.touchpad_click",
            LogicalButton::Mute => "button.mute",
            LogicalButton::PaddleLeft => "button.paddle_left",
            LogicalButton::PaddleRight => "button.paddle_right",
            LogicalButton::Extra1 => "button.extra_1",
            LogicalButton::Extra2 => "button.extra_2",
            LogicalButton::Extra3 => "button.extra_3",
            LogicalButton::Extra4 => "button.extra_4",
        }
    }
}

/// Conjunto de botones: bitset de 32 bits indexado por [`LogicalButton::index`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct ButtonState(u32);

impl ButtonState {
    /// Conjunto vacío (ningún botón pulsado).
    #[must_use]
    pub const fn empty() -> Self {
        Self(0)
    }

    /// Construye el conjunto a partir de una máscara de bits cruda.
    #[must_use]
    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }

    /// Máscara cruda de bits.
    #[must_use]
    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Marca un botón como pulsado.
    pub fn press(&mut self, button: LogicalButton) {
        self.0 |= button.mask();
    }

    /// Marca un botón como liberado.
    pub fn release(&mut self, button: LogicalButton) {
        self.0 &= !button.mask();
    }

    /// Fija el estado de un botón a partir de una condición.
    pub fn set(&mut self, button: LogicalButton, pressed: bool) {
        if pressed {
            self.press(button);
        } else {
            self.release(button);
        }
    }

    /// ¿Está pulsado el botón?
    #[must_use]
    pub const fn is_pressed(self, button: LogicalButton) -> bool {
        self.0 & button.mask() != 0
    }

    /// ¿Hay algún botón pulsado?
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Recorre los botones pulsados en orden de bit.
    pub fn pressed(&self) -> impl Iterator<Item = LogicalButton> + '_ {
        let bits = self.0;
        LogicalButton::ALL
            .into_iter()
            .filter(move |button| bits & button.mask() != 0)
    }

    /// Botones presentes en `self` que no están en `other` (transiciones liberar→pulsar
    /// al comparar dos muestras consecutivas).
    #[must_use]
    pub const fn newly_pressed(self, previous: Self) -> Self {
        Self(self.0 & !previous.0)
    }

    /// Botones que estaban en `previous` y ya no están (pulsar→liberar).
    #[must_use]
    pub const fn newly_released(self, previous: Self) -> Self {
        Self(previous.0 & !self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_button_has_a_unique_bit_within_the_bitset() {
        let mut seen = 0u32;
        for button in LogicalButton::ALL {
            let mask = button.mask();
            assert_eq!(mask.count_ones(), 1, "{:?} no es un único bit", button);
            assert_eq!(seen & mask, 0, "{:?} comparte bit", button);
            seen |= mask;
        }
        assert_eq!(seen.count_ones() as usize, LogicalButton::COUNT);
        assert_eq!(LogicalButton::ALL.len(), LogicalButton::COUNT);
    }

    #[test]
    fn indices_match_the_declared_order() {
        for (position, button) in LogicalButton::ALL.into_iter().enumerate() {
            assert_eq!(button.index(), position as u32);
            assert_eq!(LogicalButton::from_index(button.index()), Some(button));
        }
        assert_eq!(LogicalButton::from_index(LogicalButton::COUNT as u32), None);
    }

    #[test]
    fn press_and_release_track_state() {
        let mut state = ButtonState::empty();
        assert!(state.is_empty());
        assert!(!state.is_pressed(LogicalButton::FaceSouth));

        state.press(LogicalButton::FaceSouth);
        state.press(LogicalButton::Start);
        assert!(state.is_pressed(LogicalButton::FaceSouth));
        assert!(state.is_pressed(LogicalButton::Start));
        assert!(!state.is_empty());

        state.release(LogicalButton::FaceSouth);
        assert!(!state.is_pressed(LogicalButton::FaceSouth));
        assert_eq!(
            state.pressed().collect::<Vec<_>>(),
            vec![LogicalButton::Start]
        );
    }

    #[test]
    fn edge_detection_reports_only_changes() {
        let mut previous = ButtonState::empty();
        previous.press(LogicalButton::DpadUp);
        previous.press(LogicalButton::FaceWest);

        let mut current = ButtonState::empty();
        current.press(LogicalButton::DpadUp);
        current.press(LogicalButton::FaceNorth);

        let pressed = current.newly_pressed(previous);
        assert!(pressed.is_pressed(LogicalButton::FaceNorth));
        assert!(!pressed.is_pressed(LogicalButton::DpadUp));

        let released = current.newly_released(previous);
        assert!(released.is_pressed(LogicalButton::FaceWest));
        assert!(!released.is_pressed(LogicalButton::DpadUp));
    }

    #[test]
    fn keys_are_namespaced_and_unique() {
        let mut keys: Vec<&str> = LogicalButton::ALL
            .iter()
            .map(|button| button.key())
            .collect();
        keys.sort_unstable();
        let before = keys.len();
        keys.dedup();
        assert_eq!(before, keys.len(), "hay claves de traducción repetidas");
        assert!(keys.iter().all(|key| key.starts_with("button.")));
    }
}
