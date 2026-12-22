//! Adaptador para dispositivos HID sin protocolo conocido, guiado por su **descriptor de
//! reporte**.
//!
//! # Idea
//! Cuando no hay adaptador específico, la única fuente de verdad sobre qué controles tiene
//! el mando es su descriptor de reporte HID (el que `evo-probe descriptor` volcará a
//! `fixtures/probe/`). Este módulo lo interpreta y extrae:
//! - qué campos de 1 bit son botones (Usage Page *Button*),
//! - qué ejes existen y con qué rango lógico (Usage Page *Generic Desktop*),
//! - qué gatillos existen (Usage Page *Simulation Controls*).
//!
//! # Honestidad sobre las etiquetas
//! Las etiquetas son **posicionales** y siguen la convención habitual de los gamepads HID;
//! no se afirma que un botón sea "✕" o "A". Por eso el dispositivo arrastra siempre
//! [`Limitation::GenericLabelsOnly`]. Deducir la forma real del mando exige su descriptor
//! capturado y su validación física: eso es Fase 1B.

use std::collections::BTreeMap;
use std::sync::Arc;

use evo_core::{
    AdapterId, AxisId, AxisPolarity, ButtonState, EvoError, LogicalButton, ProtocolAdapter,
    RawAxes, RawAxis, RawInputState, RawTrigger, RawTriggers, TriggerId,
};

/// Usage Page *Generic Desktop* (`0x01`).
pub const PAGE_GENERIC_DESKTOP: u16 = 0x01;
/// Usage Page *Simulation Controls* (`0x02`).
pub const PAGE_SIMULATION: u16 = 0x02;
/// Usage Page *Button* (`0x09`).
pub const PAGE_BUTTON: u16 = 0x09;

/// Usage `X` de *Generic Desktop*.
pub const USAGE_X: u16 = 0x30;
/// Usage `Y` de *Generic Desktop*.
pub const USAGE_Y: u16 = 0x31;
/// Usage `Z` de *Generic Desktop*.
pub const USAGE_Z: u16 = 0x32;
/// Usage `Rz` de *Generic Desktop*.
pub const USAGE_RZ: u16 = 0x35;
/// Usage `Accelerator` de *Simulation Controls*.
pub const USAGE_ACCELERATOR: u16 = 0xC4;
/// Usage `Brake` de *Simulation Controls*.
pub const USAGE_BRAKE: u16 = 0xC5;

/// Un campo de entrada del descriptor, ya expandido (un elemento por bit/valor).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HidField {
    /// Report ID al que pertenece (`0` si el descriptor no usa Report IDs).
    pub report_id: u8,
    /// Desplazamiento en bits dentro del reporte (sin contar el byte de Report ID).
    pub bit_offset: u32,
    /// Tamaño del campo en bits.
    pub bit_size: u32,
    /// Usage Page del campo.
    pub usage_page: u16,
    /// Usage del campo.
    pub usage: u16,
    /// Mínimo lógico declarado.
    pub logical_min: i32,
    /// Máximo lógico declarado.
    pub logical_max: i32,
    /// `true` si es relleno (Constant), que se ignora.
    pub constant: bool,
    /// `true` si es un valor por elemento (Variable), `false` si es un array.
    pub variable: bool,
}

impl HidField {
    /// ¿Es un botón según el descriptor?
    #[must_use]
    pub fn is_button(&self) -> bool {
        !self.constant && self.variable && self.usage_page == PAGE_BUTTON && self.bit_size == 1
    }

    /// ¿Es un eje analógico según el descriptor?
    #[must_use]
    pub fn is_axis(&self) -> bool {
        !self.constant && self.variable && self.bit_size > 1 && self.logical_max > self.logical_min
    }

    /// Número de valores distintos que caben en el campo.
    #[must_use]
    pub fn span(&self) -> i64 {
        i64::from(self.logical_max) - i64::from(self.logical_min)
    }
}

/// Descriptor de reporte interpretado.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReportDescriptor {
    fields: Vec<HidField>,
    bits_per_report: BTreeMap<u8, u32>,
}

impl ReportDescriptor {
    /// Interpreta un descriptor de reporte HID.
    ///
    /// # Errors
    /// Devuelve [`EvoError::InvalidConfiguration`] si el descriptor está truncado o
    /// declara un tamaño de informe fuera de rango.
    pub fn parse(bytes: &[u8]) -> Result<Self, EvoError> {
        let mut parser = Parser::default();
        let mut index = 0;
        while index < bytes.len() {
            let prefix = bytes[index];
            index += 1;

            // 0xFE = long item: bSize indica el número de bytes de datos y el prefijo va
            // seguido de un byte de tag y otro de longitud.
            if prefix == 0xFE {
                let Some(&length) = bytes.get(index + 1) else {
                    return Err(malformed("long item truncado"));
                };
                index += 2 + usize::from(length);
                continue;
            }

            let size = match prefix & 0x03 {
                0 => 0,
                1 => 1,
                2 => 2,
                _ => 4,
            };
            let item_type = (prefix >> 2) & 0x03;
            let tag = prefix >> 4;

            if index + size > bytes.len() {
                return Err(malformed(format!(
                    "item 0x{prefix:02X} truncado en el byte {index}"
                )));
            }
            let data = &bytes[index..index + size];
            index += size;

            match item_type {
                // Main
                0 => parser.main_item(tag, data)?,
                // Global
                1 => parser.global_item(tag, data),
                // Local
                2 => parser.local_item(tag, data)?,
                // Reserved: se ignora, pero se documenta que se vio.
                _ => {},
            }
        }

        Ok(Self {
            fields: parser.fields,
            bits_per_report: parser.bits_per_report,
        })
    }

    /// Todos los campos, en orden de declaración.
    #[must_use]
    pub fn fields(&self) -> &[HidField] {
        &self.fields
    }

    /// IDs de reporte declarados (incluye `0` si no se usan Report IDs).
    #[must_use]
    pub fn report_ids(&self) -> Vec<u8> {
        self.bits_per_report.keys().copied().collect()
    }

    /// ¿El descriptor declara este reporte?
    #[must_use]
    pub fn contains_report(&self, report_id: u8) -> bool {
        self.bits_per_report.contains_key(&report_id)
    }

    /// Tamaño máximo de un reporte de entrada, en bytes (sin el byte de Report ID).
    #[must_use]
    pub fn max_report_bytes(&self) -> usize {
        let max_bits = self.bits_per_report.values().copied().max().unwrap_or(0);
        (max_bits as usize).div_ceil(8)
    }

    /// Campos de entrada de un reporte.
    pub fn fields_of(&self, report_id: u8) -> impl Iterator<Item = &HidField> {
        self.fields
            .iter()
            .filter(move |field| field.report_id == report_id)
    }

    /// Número de botones declarados en un reporte.
    #[must_use]
    pub fn button_count(&self, report_id: u8) -> usize {
        self.fields_of(report_id)
            .filter(|field| field.is_button())
            .count()
    }

    /// Ejes declarados en un reporte.
    #[must_use]
    pub fn axis_fields(&self, report_id: u8) -> Vec<&HidField> {
        self.fields_of(report_id)
            .filter(|field| field.is_axis())
            .collect()
    }

    /// Extrae el valor crudo de un campo, con extensión de signo si el rango es negativo.
    ///
    /// `data` es el reporte **sin** el byte de Report ID. Devuelve `None` si el campo no
    /// cabe en los bytes recibidos: nunca se rellenan bits que no llegaron.
    #[must_use]
    pub fn extract(&self, field: &HidField, data: &[u8]) -> Option<i64> {
        if field.bit_size == 0 || field.bit_size > 32 {
            return None;
        }
        let raw = extract_bits(data, field.bit_offset, field.bit_size)?;
        if field.logical_min < 0 {
            Some(sign_extend(raw, field.bit_size))
        } else {
            Some(raw as i64)
        }
    }
}

#[derive(Default)]
struct Parser {
    fields: Vec<HidField>,
    bits_per_report: BTreeMap<u8, u32>,
    usage_page: u16,
    report_id: u8,
    report_size: u32,
    report_count: u32,
    logical_min: i32,
    logical_max: i32,
    usages: Vec<u16>,
    usage_minimum: Option<u16>,
}

impl Parser {
    fn global_item(&mut self, tag: u8, data: &[u8]) {
        let unsigned = read_unsigned(data);
        match tag {
            0x0 => self.usage_page = unsigned as u16,
            0x1 => self.logical_min = read_signed(data),
            0x2 => self.logical_max = read_signed(data),
            0x7 => self.report_size = unsigned,
            0x8 => self.report_id = unsigned as u8,
            0x9 => self.report_count = unsigned,
            // Physical min/max, unidad, exponente, Push/Pop: no cambian la decodificación
            // de controles y se ignoran a propósito.
            _ => {},
        }
    }

    fn local_item(&mut self, tag: u8, data: &[u8]) -> Result<(), EvoError> {
        let unsigned = read_unsigned(data);
        match tag {
            0x0 => self.usages.push(unsigned as u16),
            0x1 => {
                let minimum = unsigned as u16;
                self.usage_minimum = Some(minimum);
                self.usages.push(minimum);
            },
            0x2 => {
                let Some(minimum) = self.usage_minimum.take() else {
                    return Err(malformed("Usage Maximum sin Usage Minimum"));
                };
                let maximum = unsigned as u16;
                if maximum < minimum {
                    return Err(malformed("Usage Maximum menor que Usage Minimum"));
                }
                // El mínimo ya entró en la lista al ver Usage Minimum: aquí se añade el
                // resto del rango (min+1..=max). Antes se volvía a añadir el mínimo, así
                // que el rango 1..4 quedaba como [1, 1, 2, 3, 4] y el cuarto botón se
                // perdía mientras el primero se asignaba dos veces (ver la prueba
                // `decoding_reads_buttons_axes_and_triggers_from_the_right_bits`).
                if maximum > minimum {
                    for usage in (minimum + 1)..=maximum {
                        self.usages.push(usage);
                    }
                }
            },
            // Designadores, cadenas y delimitadores: no afectan a la decodificación.
            _ => {},
        }
        Ok(())
    }

    fn main_item(&mut self, tag: u8, data: &[u8]) -> Result<(), EvoError> {
        // Input (0x8) aporta campos de entrada. Output (0x9), Feature (0xB),
        // Collection (0xA) y End Collection (0xC) no aportan campos de lectura, pero
        // igualmente cierran la lista de usos del ítem: el `clear` de abajo corre en
        // ambos casos.
        if tag == 0x8 {
            self.push_input_fields(data)?;
        }
        self.usages.clear();
        self.usage_minimum = None;
        Ok(())
    }

    fn push_input_fields(&mut self, data: &[u8]) -> Result<(), EvoError> {
        let flags = read_unsigned(data);
        let constant = flags & 0x01 != 0;
        let variable = flags & 0x02 != 0;
        let bit_size = self.report_size;
        if bit_size == 0 || bit_size > 32 {
            return Err(malformed(format!("Report Size {bit_size} fuera de rango")));
        }
        if self.report_count > 1_024 {
            return Err(malformed(format!(
                "Report Count {} irrazonable",
                self.report_count
            )));
        }

        let mut offset = self
            .bits_per_report
            .get(&self.report_id)
            .copied()
            .unwrap_or(0);

        for position in 0..self.report_count {
            let usage = self
                .usages
                .get(position as usize)
                .copied()
                .or_else(|| self.usages.last().copied())
                .unwrap_or(0);
            self.fields.push(HidField {
                report_id: self.report_id,
                bit_offset: offset,
                bit_size,
                usage_page: self.usage_page,
                usage,
                logical_min: self.logical_min,
                logical_max: self.logical_max,
                constant,
                variable,
            });
            offset += bit_size;
        }

        self.bits_per_report.insert(self.report_id, offset);
        Ok(())
    }
}

fn read_unsigned(data: &[u8]) -> u32 {
    let mut value = 0u32;
    for (index, byte) in data.iter().enumerate() {
        value |= u32::from(*byte) << (8 * index);
    }
    value
}

fn read_signed(data: &[u8]) -> i32 {
    if data.is_empty() {
        return 0;
    }
    let raw = read_unsigned(data);
    let bits = (data.len() * 8) as i32;
    if bits >= 32 {
        raw as i32
    } else {
        let shift = 32 - bits;
        ((raw << shift) as i32) >> shift
    }
}

fn extract_bits(data: &[u8], offset: u32, size: u32) -> Option<u32> {
    let end = offset.checked_add(size)?;
    if end as usize > data.len() * 8 {
        return None;
    }
    let mut value = 0u32;
    for bit in 0..size {
        let absolute = offset + bit;
        let byte = data.get(absolute as usize / 8)?;
        let bit_value = (byte >> (absolute % 8)) & 0x01;
        value |= u32::from(bit_value) << bit;
    }
    Some(value)
}

fn sign_extend(value: u32, size: u32) -> i64 {
    if size >= 32 {
        return i64::from(value as i32);
    }
    let shift = 32 - size;
    i64::from(((value << shift) as i32) >> shift)
}

fn malformed(detail: impl Into<String>) -> EvoError {
    EvoError::InvalidConfiguration(format!("descriptor HID inválido: {}", detail.into()))
}

/// Adaptador guiado por descriptor para mandos HID sin protocolo conocido.
#[derive(Debug, Clone)]
pub struct GenericHidAdapter {
    descriptor: Arc<ReportDescriptor>,
}

impl GenericHidAdapter {
    /// Crea el adaptador a partir de un descriptor ya interpretado.
    #[must_use]
    pub fn new(descriptor: ReportDescriptor) -> Self {
        Self {
            descriptor: Arc::new(descriptor),
        }
    }

    /// Descriptor que guía la decodificación.
    #[must_use]
    pub fn descriptor(&self) -> &ReportDescriptor {
        &self.descriptor
    }

    /// Deduce qué controles tiene el mando, según su descriptor.
    #[must_use]
    pub fn capabilities(&self) -> evo_core::Capabilities {
        let mut capabilities = evo_core::Capabilities::default();
        capabilities.add_limitation(evo_core::Limitation::GenericLabelsOnly);

        for report_id in self.descriptor.report_ids() {
            for field in self.descriptor.fields_of(report_id) {
                if let Some(button) = button_for_usage(field) {
                    capabilities.buttons.press(button);
                }
                if let Some(axis) = axis_for_field(field) {
                    capabilities.axes.set(axis, true);
                }
                if trigger_for_field(field).is_some() {
                    match trigger_for_field(field) {
                        Some(TriggerId::Left) => {
                            capabilities.left_trigger = evo_core::TriggerKind::Analog;
                        },
                        Some(TriggerId::Right) => {
                            capabilities.right_trigger = evo_core::TriggerKind::Analog;
                        },
                        None => {},
                    }
                }
            }
        }

        capabilities
    }

    /// Bytes mínimos que debe tener un reporte del ID indicado (sin contar su ID).
    fn bytes_needed(&self, report_id: u8) -> usize {
        self.descriptor
            .fields_of(report_id)
            .map(|field| (field.bit_offset + field.bit_size) as usize)
            .max()
            .map_or(0, |bits| bits.div_ceil(8))
    }
}

impl ProtocolAdapter for GenericHidAdapter {
    fn adapter(&self) -> AdapterId {
        AdapterId::GenericHid
    }

    fn min_report_len(&self) -> usize {
        // Longitud **completa** del reporte declarado más pequeño (más su byte de ID si lo
        // lleva). `parse` sí tolera recortes: decodifica lo que llegó y no inventa el resto,
        // porque un mismo dispositivo puede emitir informes de distinta longitud.
        self.descriptor
            .report_ids()
            .into_iter()
            .map(|id| self.bytes_needed(id) + usize::from(u8::from(id != 0)))
            .min()
            .unwrap_or(0)
    }

    fn accepts_report_id(&self, report_id: Option<u8>) -> bool {
        match report_id {
            Some(id) => self.descriptor.contains_report(id),
            None => self.descriptor.contains_report(0),
        }
    }

    fn parse(&self, report: &[u8]) -> Result<RawInputState, EvoError> {
        let (report_id, payload) = split_report_id(&self.descriptor, report)?;

        let mut buttons = ButtonState::empty();
        let mut axes = RawAxes::default();
        let mut triggers = RawTriggers::default();

        for field in self.descriptor.fields_of(report_id) {
            if field.constant {
                continue;
            }
            if let Some(button) = button_for_usage(field) {
                let pressed = self
                    .descriptor
                    .extract(field, payload)
                    .is_some_and(|value| value != 0);
                buttons.set(button, pressed);
                continue;
            }
            let Some(value) = self.descriptor.extract(field, payload) else {
                continue;
            };
            if let Some(axis) = axis_for_field(field) {
                axes.set(
                    axis,
                    RawAxis::new(
                        i32::try_from(value).unwrap_or(i32::MAX),
                        field.logical_min,
                        field.logical_max,
                    ),
                );
                continue;
            }
            if let Some(trigger) = trigger_for_field(field) {
                triggers.set(
                    trigger,
                    RawTrigger::new(
                        i32::try_from(value).unwrap_or(i32::MAX),
                        field.logical_min,
                        field.logical_max,
                        false,
                    ),
                );
            }
        }

        Ok(RawInputState {
            buttons,
            hat: None,
            axes,
            triggers,
        })
    }

    fn axis_polarity(&self, _axis: AxisId) -> AxisPolarity {
        // El descriptor no dice la orientación física del eje, y no se puede suponer. Los
        // valores se presentan tal cual; si el mando resulta invertido, hará falta una
        // captura real y una corrección explícita (Fase 1B), no una adivinanza aquí.
        AxisPolarity::Normal
    }
}

fn split_report_id<'a>(
    descriptor: &ReportDescriptor,
    report: &'a [u8],
) -> Result<(u8, &'a [u8]), EvoError> {
    let Some(&first) = report.first() else {
        return Err(EvoError::InvalidReport {
            adapter: "generic_hid",
            detail: "reporte vacío".to_string(),
        });
    };
    if descriptor.contains_report(first) && first != 0 {
        return Ok((first, &report[1..]));
    }
    if descriptor.contains_report(0) {
        return Ok((0, report));
    }
    Err(EvoError::InvalidReport {
        adapter: "generic_hid",
        detail: format!("Report ID 0x{first:02X} no declarado en el descriptor"),
    })
}

/// Botón lógico que corresponde a un campo, según la convención posicional de gamepads HID.
fn button_for_usage(field: &HidField) -> Option<LogicalButton> {
    if !field.is_button() {
        return None;
    }
    Some(match field.usage {
        1 => LogicalButton::FaceSouth,
        2 => LogicalButton::FaceEast,
        3 => LogicalButton::FaceWest,
        4 => LogicalButton::FaceNorth,
        5 => LogicalButton::ShoulderLeft,
        6 => LogicalButton::ShoulderRight,
        7 => LogicalButton::TriggerLeft,
        8 => LogicalButton::TriggerRight,
        9 => LogicalButton::Select,
        10 => LogicalButton::Start,
        11 => LogicalButton::StickLeftClick,
        12 => LogicalButton::StickRightClick,
        13 => LogicalButton::Extra1,
        14 => LogicalButton::Extra2,
        15 => LogicalButton::Extra3,
        16 => LogicalButton::Extra4,
        _ => return None,
    })
}

/// Eje que corresponde a un campo *Generic Desktop*.
fn axis_for_field(field: &HidField) -> Option<AxisId> {
    if !field.is_axis() || field.usage_page != PAGE_GENERIC_DESKTOP {
        return None;
    }
    match field.usage {
        USAGE_X => Some(AxisId::LeftX),
        USAGE_Y => Some(AxisId::LeftY),
        USAGE_Z => Some(AxisId::RightX),
        USAGE_RZ => Some(AxisId::RightY),
        _ => None,
    }
}

/// Gatillo que corresponde a un campo *Simulation Controls*.
fn trigger_for_field(field: &HidField) -> Option<TriggerId> {
    if !field.is_axis() || field.usage_page != PAGE_SIMULATION {
        return None;
    }
    match field.usage {
        USAGE_BRAKE => Some(TriggerId::Left),
        USAGE_ACCELERATOR => Some(TriggerId::Right),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Descriptor **sintético** (no capturado de hardware): un mando mínimo con cuatro
    /// botones de 1 bit, dos ejes de 8 bits y dos gatillos de 8 bits, Report ID 1.
    ///
    /// Los máximos lógicos de los gatillos (0..255) se declaran con el ítem de **2 bytes**
    /// (`0x26, 0xFF, 0x00`): en HID 1.11 §6.2.2.7 el valor de Logical Maximum es
    /// *con signo*, así que `0x25, 0xFF` significaría -1 y el rango dejaría de ser válido.
    fn synthetic_descriptor() -> Vec<u8> {
        vec![
            0x05, 0x01, // Usage Page (Generic Desktop)
            0x09, 0x05, // Usage (Game Pad)
            0xA1, 0x01, // Collection (Application)
            0x85, 0x01, //   Report ID (1)
            0x05, 0x09, //   Usage Page (Button)
            0x19, 0x01, //   Usage Minimum (1)
            0x29, 0x04, //   Usage Maximum (4)
            0x15, 0x00, //   Logical Minimum (0)
            0x25, 0x01, //   Logical Maximum (1)
            0x75, 0x01, //   Report Size (1)
            0x95, 0x04, //   Report Count (4)
            0x81, 0x02, //   Input (Data, Variable, Absolute)
            0x75, 0x04, //   Report Size (4)
            0x95, 0x01, //   Report Count (1)
            0x81, 0x03, //   Input (Constant): relleno hasta el byte
            0x05, 0x01, //   Usage Page (Generic Desktop)
            0x09, 0x30, //   Usage (X)
            0x09, 0x31, //   Usage (Y)
            0x15, 0x81, //   Logical Minimum (-127)
            0x25, 0x7F, //   Logical Maximum (127)
            0x75, 0x08, //   Report Size (8)
            0x95, 0x02, //   Report Count (2)
            0x81, 0x02, //   Input (Data, Variable, Absolute)
            0x05, 0x02, //   Usage Page (Simulation Controls)
            0x09, 0xC5, //   Usage (Brake)
            0x09, 0xC4, //   Usage (Accelerator)
            0x15, 0x00, //   Logical Minimum (0)
            0x26, 0xFF, 0x00, //   Logical Maximum (255): ítem de 2 bytes
            0x75, 0x08, //   Report Size (8)
            0x95, 0x02, //   Report Count (2)
            0x81, 0x02, //   Input (Data, Variable, Absolute)
            0xC0, // End Collection
        ]
    }

    fn synthetic_adapter() -> GenericHidAdapter {
        GenericHidAdapter::new(
            ReportDescriptor::parse(&synthetic_descriptor()).expect("descriptor válido"),
        )
    }

    #[test]
    fn descriptor_declares_the_expected_fields() {
        let descriptor = ReportDescriptor::parse(&synthetic_descriptor()).expect("válido");
        assert_eq!(descriptor.report_ids(), vec![1]);
        assert_eq!(descriptor.button_count(1), 4);
        assert_eq!(
            descriptor.axis_fields(1).len(),
            4,
            "dos ejes y dos gatillos"
        );
        // 4 bits de botones + 4 de relleno + 2 ejes de 8 bits + 2 gatillos de 8 bits = 5 bytes.
        assert_eq!(descriptor.max_report_bytes(), 5);
    }

    #[test]
    fn padding_is_marked_constant_and_ignored() {
        let descriptor = ReportDescriptor::parse(&synthetic_descriptor()).expect("válido");
        let constant = descriptor
            .fields_of(1)
            .filter(|field| field.constant)
            .count();
        assert_eq!(constant, 1, "el relleno de 4 bits debe ser Constant");
    }

    #[test]
    fn capabilities_come_from_the_descriptor_and_are_labelled_generic() {
        let capabilities = synthetic_adapter().capabilities();
        assert!(capabilities.has_limitation(evo_core::Limitation::GenericLabelsOnly));
        assert!(capabilities.buttons.is_pressed(LogicalButton::FaceSouth));
        assert!(capabilities.buttons.is_pressed(LogicalButton::FaceNorth));
        assert!(!capabilities.buttons.is_pressed(LogicalButton::Guide));
        assert!(capabilities.has_axis(AxisId::LeftX));
        assert!(capabilities.has_axis(AxisId::LeftY));
        assert!(
            !capabilities.has_axis(AxisId::RightX),
            "el stick derecho no está en el descriptor: no debe aparecer"
        );
        assert!(!capabilities.has_axis(AxisId::RightY));
        assert_eq!(capabilities.left_trigger, evo_core::TriggerKind::Analog);
        assert_eq!(capabilities.right_trigger, evo_core::TriggerKind::Analog);
    }

    #[test]
    fn decoding_reads_buttons_axes_and_triggers_from_the_right_bits() {
        // Buffer SINTÉTICO: bits 0 y 3 (botones 1 y 4), X = -127, Y = 127, L2 = 10, R2 = 200.
        let mut report = vec![0x01];
        report.push(0b0000_1001); // botones 1 y 4
        report.push(0x81); // X = -127
        report.push(0x7F); // Y = 127
        report.push(0x0A); // Brake
        report.push(0xC8); // Accelerator

        let state = synthetic_adapter().parse(&report).expect("informe válido");
        assert!(state.buttons.is_pressed(LogicalButton::FaceSouth));
        assert!(state.buttons.is_pressed(LogicalButton::FaceNorth));
        assert!(!state.buttons.is_pressed(LogicalButton::FaceEast));

        let left_x = state.axes.get(AxisId::LeftX).expect("hay X");
        assert_eq!(
            (left_x.raw, left_x.raw_min, left_x.raw_max),
            (-127, -127, 127)
        );
        let left_y = state.axes.get(AxisId::LeftY).expect("hay Y");
        assert_eq!(left_y.raw, 127);

        let left = state.triggers.get(TriggerId::Left).expect("hay Brake");
        assert_eq!((left.raw, left.raw_max), (10, 255));
        let right = state
            .triggers
            .get(TriggerId::Right)
            .expect("hay Accelerator");
        assert_eq!(right.raw, 200);
    }

    #[test]
    fn truncated_reports_do_not_invent_values() {
        let adapter = synthetic_adapter();
        // Falta el último byte: se decodifica lo que llega y no se rellena el resto.
        let report = vec![0x01, 0x01, 0x81, 0x7F, 0x0A];
        let state = adapter.parse(&report).expect("informe parcial aceptable");
        assert!(state.axes.get(AxisId::LeftX).is_some());
        assert!(
            state.triggers.get(TriggerId::Right).is_none(),
            "no debe inventarse el gatillo que no llegó"
        );
    }

    #[test]
    fn unknown_report_ids_are_rejected() {
        let adapter = synthetic_adapter();
        let report = vec![0x02, 0x00, 0x00, 0x00, 0x00];
        let error = adapter.parse(&report).expect_err("ID no declarado");
        assert!(matches!(
            error,
            EvoError::InvalidReport {
                adapter: "generic_hid",
                ..
            }
        ));
        assert!(adapter.accepts_report_id(Some(1)));
        assert!(!adapter.accepts_report_id(Some(2)));
        assert!(!adapter.accepts_report_id(None));
        // Cinco bytes de datos declarados + el byte de Report ID.
        assert_eq!(adapter.min_report_len(), 6);
    }

    #[test]
    fn descriptor_without_report_ids_is_supported() {
        let descriptor = vec![
            0x05, 0x01, // Usage Page (Generic Desktop)
            0x09, 0x04, // Usage (Joystick)
            0xA1, 0x01, // Collection (Application)
            0x05, 0x09, //   Usage Page (Button)
            0x09, 0x01, //   Usage (1)
            0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x01, // un botón de 1 bit
            0x81, 0x02, //   Input
            0x95, 0x07, 0x81, 0x03, //   relleno hasta el byte
            0xC0,
        ];
        let parsed = ReportDescriptor::parse(&descriptor).expect("válido");
        assert_eq!(parsed.report_ids(), vec![0]);
        let adapter = GenericHidAdapter::new(parsed);
        let state = adapter.parse(&[0x01]).expect("informe sin ID");
        assert!(state.buttons.is_pressed(LogicalButton::FaceSouth));
        assert!(adapter.accepts_report_id(None));
    }

    #[test]
    fn malformed_descriptors_are_rejected_with_a_reason() {
        // Item truncado: declara 2 bytes de datos y solo llega uno.
        let truncated = vec![0x05, 0x01, 0x09];
        let error = ReportDescriptor::parse(&truncated).expect_err("truncado");
        assert!(error.to_string().contains("descriptor HID inválido"));

        // Report Size 0 no es decodificable.
        let zero_size = vec![0x75, 0x00, 0x95, 0x01, 0x81, 0x02];
        assert!(ReportDescriptor::parse(&zero_size).is_err());
    }

    #[test]
    fn extraction_never_reads_past_the_buffer() {
        let descriptor = ReportDescriptor::parse(&synthetic_descriptor()).expect("válido");
        let field = descriptor
            .axis_fields(1)
            .into_iter()
            .find(|field| field.usage == USAGE_Y)
            .copied()
            .expect("hay Y");
        assert!(descriptor.extract(&field, &[0x00, 0x00, 0xFF]).is_some());
        assert!(descriptor.extract(&field, &[0x00, 0x00]).is_none());
    }

    #[test]
    fn generic_adapter_never_claims_a_polarity_it_cannot_prove() {
        let adapter = synthetic_adapter();
        for axis in AxisId::ALL {
            assert_eq!(adapter.axis_polarity(axis), AxisPolarity::Normal);
        }
        assert!(!adapter.needs_polarity_fix());
    }
}
