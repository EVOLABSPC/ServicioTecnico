//! # evo-registry
//!
//! Registro de compatibilidad (`data/compat/registry.toml`) y resolución de dispositivos
//! (§3, §4.2).
//!
//! # Reparto de responsabilidades
//! - **Este crate** valida el esquema y responde "¿qué es este VID:PID y qué prometo de
//!   él?" a partir de un `&str`. Es puro: no toca el sistema de archivos ni el registro de
//!   Windows.
//! - **`xtask check-compat`** añade lo que exige disco: comprobar que una entrada
//!   `implemented` tiene carpeta de evidencia fechada y firmada por un técnico.
//!
//! Esa separación es deliberada: la regla "nadie promociona a `implemented` desde el
//! código" se puede verificar sin que el runtime pueda escribir en el registro.
//!
//! # Lo que este crate **no** hace
//! No crea entradas, no cambia estados y no decide que un mando es original. Un VID/PID
//! demuestra identificación, no autenticidad (riesgo 19).
#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use evo_core::{AdapterId, CompatStatus, ConnectionKind, DeviceFamily};
use serde::Deserialize;
use thiserror::Error;

/// Versión de esquema que entiende esta implementación.
pub const SUPPORTED_SCHEMA_VERSION: u32 = 1;

/// Errores de carga o validación del registro.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RegistryError {
    /// El texto no es TOML válido o no tiene la forma esperada.
    #[error("el registro no es TOML válido: {detail}")]
    Toml {
        /// Detalle del parser.
        detail: String,
    },
    /// Versión de esquema desconocida: se rechaza en lugar de interpretarla a medias.
    #[error("schema_version {found} no soportada (se espera {expected})")]
    UnsupportedSchemaVersion {
        /// Versión encontrada en el fichero.
        found: u32,
        /// Versión soportada.
        expected: u32,
    },
    /// El registro es TOML válido pero incumple las reglas de integridad.
    #[error("{message}")]
    Invalid {
        /// Resumen legible.
        message: String,
        /// Lista de problemas concretos.
        problems: Vec<String>,
    },
}

/// Entrada del registro de compatibilidad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryEntry {
    /// Identificador estable (slug).
    pub id: String,
    /// Fabricante declarado.
    pub vendor: String,
    /// Modelo declarado.
    pub model: String,
    /// Vendor ID.
    pub vid: u16,
    /// Product ID.
    pub pid: u16,
    /// Familia de dispositivo.
    pub family: DeviceFamily,
    /// Canales de conexión admitidos por la entrada.
    pub connection: Vec<ConnectionKind>,
    /// Adaptador declarado, si existe.
    pub adapter: Option<AdapterId>,
    /// Grado de soporte.
    pub status: CompatStatus,
    /// Notas para el técnico (texto libre, del registro).
    pub notes: Option<String>,
}

impl RegistryEntry {
    /// `VVVV:PPPP` en hexadecimal.
    #[must_use]
    pub fn vid_pid(&self) -> String {
        format!("{:04X}:{:04X}", self.vid, self.pid)
    }

    /// ¿La entrada declara este canal?
    #[must_use]
    pub fn supports_connection(&self, connection: ConnectionKind) -> bool {
        self.connection.contains(&connection)
    }

    /// ¿Se puede abrir el dispositivo en modo lectura?
    #[must_use]
    pub fn allows_reading(&self) -> bool {
        self.status.allows_reading()
    }

    /// ¿Se puede ofrecer el diagnóstico completo?
    ///
    /// Solo con `implemented` **y** adaptador declarado: sin validación física no hay
    /// veredicto.
    #[must_use]
    pub fn allows_full_diagnosis(&self) -> bool {
        self.status.allows_full_diagnosis() && self.adapter.is_some()
    }

    /// ¿El adaptador declarado corresponde a la familia? (Invariante del registro.)
    #[must_use]
    pub fn adapter_matches_family(&self) -> bool {
        let Some(adapter) = self.adapter else {
            return true;
        };
        matches!(
            (self.family, adapter),
            (DeviceFamily::Ds3, AdapterId::Ds3)
                | (DeviceFamily::Ds4, AdapterId::Ds4)
                | (DeviceFamily::DualSense, AdapterId::DualSense)
                | (DeviceFamily::DualSenseEdge, AdapterId::DualSense)
                | (DeviceFamily::SwitchPro, AdapterId::SwitchPro)
                | (DeviceFamily::SwitchJoyCon, AdapterId::SwitchPro)
                | (DeviceFamily::Xinput, AdapterId::Xinput)
                | (DeviceFamily::GenericHid, AdapterId::GenericHid)
        )
    }
}

/// Resolución de un VID:PID conectado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution<'a> {
    /// Dispositivo conocido y utilizable por este canal.
    Known(&'a RegistryEntry),
    /// Conocido, pero no por este canal (p. ej. emparejado por Bluetooth en la v1).
    KnownButUnsupportedChannel(&'a RegistryEntry),
    /// Conocido, pero esta versión no lo soporta.
    KnownButUnsupported(&'a RegistryEntry),
    /// No está en el registro: se identificará por descriptor, sin promesas.
    Unknown {
        /// Vendor ID observado.
        vid: u16,
        /// Product ID observado.
        pid: u16,
    },
}

impl<'a> Resolution<'a> {
    /// Entrada asociada, si la hay (también cuando el canal o el estado no sirven).
    #[must_use]
    pub fn entry(&self) -> Option<&'a RegistryEntry> {
        match self {
            Resolution::Known(entry)
            | Resolution::KnownButUnsupportedChannel(entry)
            | Resolution::KnownButUnsupported(entry) => Some(entry),
            Resolution::Unknown { .. } => None,
        }
    }

    /// ¿Se puede abrir el dispositivo en modo lectura con esta resolución?
    #[must_use]
    pub fn allows_reading(&self) -> bool {
        matches!(self, Resolution::Known(_))
    }

    /// Clave de traducción para la interfaz (sin texto incrustado).
    #[must_use]
    pub const fn key(&self) -> &'static str {
        match self {
            Resolution::Known(_) => "resolution.known",
            Resolution::KnownButUnsupportedChannel(_) => "resolution.unsupported_channel",
            Resolution::KnownButUnsupported(_) => "resolution.unsupported",
            Resolution::Unknown { .. } => "resolution.unknown",
        }
    }
}

/// Registro validado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registry {
    schema_version: u32,
    entries: Vec<RegistryEntry>,
}

impl Registry {
    /// Interpreta y valida un registro en TOML.
    ///
    /// # Errors
    /// Devuelve [`RegistryError::Toml`] si el texto no es TOML válido,
    /// [`RegistryError::UnsupportedSchemaVersion`] si la versión no es la esperada y
    /// [`RegistryError::Invalid`] con la lista completa de problemas de integridad.
    pub fn from_toml_str(text: &str) -> Result<Self, RegistryError> {
        Self::parse(text)
    }

    /// Igual que [`Self::from_toml_str`], con el nombre que describe lo que hace.
    ///
    /// # Errors
    /// Las mismas condiciones que [`Self::from_toml_str`].
    pub fn parse(text: &str) -> Result<Self, RegistryError> {
        let raw: RawRegistry = toml::from_str(text).map_err(|error| RegistryError::Toml {
            detail: error.to_string(),
        })?;

        if raw.schema_version != SUPPORTED_SCHEMA_VERSION {
            return Err(RegistryError::UnsupportedSchemaVersion {
                found: raw.schema_version,
                expected: SUPPORTED_SCHEMA_VERSION,
            });
        }

        let mut problems: Vec<String> = Vec::new();
        let mut entries: Vec<RegistryEntry> = Vec::with_capacity(raw.device.len());
        let mut seen_ids: BTreeSet<String> = BTreeSet::new();
        let mut seen_pairs: BTreeMap<(u16, u16), String> = BTreeMap::new();

        if raw.device.is_empty() {
            problems.push("el registro no contiene ninguna entrada [[device]]".to_string());
        }

        for device in raw.device {
            // Se recogen **todos** los problemas de una entrada, no solo el primero: un
            // técnico que corrige el registro quiere la lista completa.
            let mut entry_problems: Vec<String> = Vec::new();
            let label = device.id.clone();

            if label.trim().is_empty() || !label.chars().all(is_slug_char) {
                entry_problems.push(format!(
                    "id inválido «{label}»: usa minúsculas, dígitos y guiones"
                ));
            }
            if !seen_ids.insert(label.clone()) {
                entry_problems.push(format!("id duplicado: «{label}»"));
            }
            if device.vendor.trim().is_empty() {
                entry_problems.push(format!("«{label}»: vendor vacío"));
            }
            if device.model.trim().is_empty() {
                entry_problems.push(format!("«{label}»: model vacío"));
            }

            let vid = match to_u16(device.vid) {
                Some(vid) => vid,
                None => {
                    entry_problems.push(format!(
                        "«{label}»: vid {} fuera de rango de 16 bits",
                        device.vid
                    ));
                    0
                },
            };
            let pid = match to_u16(device.pid) {
                Some(pid) => pid,
                None => {
                    entry_problems.push(format!(
                        "«{label}»: pid {} fuera de rango de 16 bits",
                        device.pid
                    ));
                    0
                },
            };
            if device.vid <= u32::from(u16::MAX) && device.pid <= u32::from(u16::MAX) {
                if let Some(previous) = seen_pairs.insert((vid, pid), label.clone()) {
                    entry_problems.push(format!(
                        "VID:PID {vid:04X}:{pid:04X} declarado dos veces («{previous}» y «{label}»)"
                    ));
                }
            }

            let family = device_family(&device.family, &label, &mut entry_problems);
            let status = compat_status(&device.status, &label, &mut entry_problems);
            let adapter = adapter_id(device.adapter.as_deref(), &label, &mut entry_problems);

            if device.connection.is_empty() {
                entry_problems.push(format!(
                    "«{label}»: connection vacío (usa usb / bluetooth / unknown)"
                ));
            }
            let mut connection: Vec<ConnectionKind> = Vec::with_capacity(device.connection.len());
            for value in &device.connection {
                match ConnectionKind::from_str(value) {
                    Ok(kind) => {
                        if !connection.contains(&kind) {
                            connection.push(kind);
                        }
                    },
                    Err(error) => entry_problems.push(format!("«{label}»: {error}")),
                }
            }

            let entry = RegistryEntry {
                id: label.clone(),
                vendor: device.vendor,
                model: device.model,
                vid,
                pid,
                family,
                connection,
                adapter,
                status,
                notes: device.notes,
            };

            // Reglas de honestidad que se pueden comprobar sin disco (§3, R7).
            if entry.status.allows_full_diagnosis() && entry.adapter.is_none() {
                entry_problems.push(format!(
                    "«{label}»: `implemented` exige declarar el adaptador usado"
                ));
            }
            if entry.adapter.is_some() && entry.status == CompatStatus::Detected {
                entry_problems.push(format!(
                    "«{label}»: declara adaptador pero sigue en `detected`; con adaptador \
                     escrito desde documentación el estado correcto es `pending_validation`"
                ));
            }
            if !entry.adapter_matches_family() {
                entry_problems.push(format!(
                    "«{label}»: el adaptador {:?} no corresponde a la familia {:?}",
                    entry.adapter, entry.family
                ));
            }
            if entry.status == CompatStatus::Unsupported && entry.adapter.is_some() {
                entry_problems.push(format!(
                    "«{label}»: una entrada `unsupported` no debe declarar adaptador"
                ));
            }

            if entry_problems.is_empty() {
                entries.push(entry);
            } else {
                problems.extend(entry_problems);
            }
        }

        if !problems.is_empty() {
            let message = format!(
                "el registro tiene {} problema(s):\n  - {}",
                problems.len(),
                problems.join("\n  - ")
            );
            return Err(RegistryError::Invalid { message, problems });
        }

        Ok(Self {
            schema_version: raw.schema_version,
            entries,
        })
    }

    /// Versión de esquema del registro cargado.
    #[must_use]
    pub const fn schema_version(&self) -> u32 {
        self.schema_version
    }

    /// Entradas, en el orden del fichero.
    #[must_use]
    pub fn entries(&self) -> &[RegistryEntry] {
        &self.entries
    }

    /// Número de entradas.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// ¿El registro está vacío? (Solo podría pasar en construcciones manuales.)
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Busca por VID:PID.
    #[must_use]
    pub fn find(&self, vid: u16, pid: u16) -> Option<&RegistryEntry> {
        self.entries
            .iter()
            .find(|entry| entry.vid == vid && entry.pid == pid)
    }

    /// Busca por identificador estable.
    #[must_use]
    pub fn find_by_id(&self, id: &str) -> Option<&RegistryEntry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    /// Resuelve un dispositivo conectado por un canal concreto.
    #[must_use]
    pub fn resolve(&self, vid: u16, pid: u16, connection: ConnectionKind) -> Resolution<'_> {
        let Some(entry) = self.find(vid, pid) else {
            return Resolution::Unknown { vid, pid };
        };
        // §4: en la v1 el Bluetooth se IDENTIFICA pero no se lee, aunque la entrada lo
        // declare en `connection` (los formatos de reporte difieren y el soporte es
        // posterior). Sin esta comprobación, un mando con el canal declarado resolvía como
        // legible por Bluetooth.
        if !connection.is_supported_in_v1() || !entry.supports_connection(connection) {
            return Resolution::KnownButUnsupportedChannel(entry);
        }
        if !entry.status.allows_reading() {
            return Resolution::KnownButUnsupported(entry);
        }
        Resolution::Known(entry)
    }

    /// Recuento por estado, para informes y para la UI.
    #[must_use]
    pub fn count_by_status(&self) -> BTreeMap<CompatStatus, usize> {
        let mut counts: BTreeMap<CompatStatus, usize> = BTreeMap::new();
        for entry in &self.entries {
            *counts.entry(entry.status).or_insert(0) += 1;
        }
        counts
    }
}

fn device_family(value: &str, label: &str, problems: &mut Vec<String>) -> DeviceFamily {
    match DeviceFamily::from_str(value) {
        Ok(family) => family,
        Err(error) => {
            problems.push(format!("«{label}»: {error}"));
            DeviceFamily::default()
        },
    }
}

fn compat_status(value: &str, label: &str, problems: &mut Vec<String>) -> CompatStatus {
    match CompatStatus::from_str(value) {
        Ok(status) => status,
        Err(error) => {
            problems.push(format!("«{label}»: {error}"));
            CompatStatus::default()
        },
    }
}

fn adapter_id(value: Option<&str>, label: &str, problems: &mut Vec<String>) -> Option<AdapterId> {
    let value = value?;
    match AdapterId::from_str(value) {
        Ok(adapter) => Some(adapter),
        Err(error) => {
            problems.push(format!("«{label}»: {error}"));
            None
        },
    }
}

fn is_slug_char(character: char) -> bool {
    character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
}

fn to_u16(value: u32) -> Option<u16> {
    u16::try_from(value).ok()
}

#[derive(Debug, Deserialize)]
struct RawRegistry {
    schema_version: u32,
    #[serde(default)]
    device: Vec<RawDevice>,
}

#[derive(Debug, Deserialize)]
struct RawDevice {
    id: String,
    vendor: String,
    model: String,
    vid: u32,
    pid: u32,
    family: String,
    #[serde(default)]
    connection: Vec<String>,
    #[serde(default)]
    adapter: Option<String>,
    status: String,
    #[serde(default)]
    notes: Option<String>,
}

/// Nombre del crate, útil en diagnósticos y logs.
pub const CRATE_NAME: &str = "evo-registry";

#[cfg(test)]
mod tests {
    use super::*;

    /// El registro real que se envía con la aplicación, incluido en tiempo de compilación:
    /// si alguien rompe `data/compat/registry.toml`, esta prueba falla antes que cualquier
    /// otra cosa.
    const SHIPPED: &str = include_str!("../../../data/compat/registry.toml");

    fn shipped() -> Registry {
        Registry::from_toml_str(SHIPPED).expect("el registro enviado debe ser válido")
    }

    const MINIMAL: &str = r#"
schema_version = 1

[[device]]
id = "prueba-sintetica"
vendor = "Prueba"
model = "Mando sintético"
vid = 0x1234
pid = 0x5678
family = "ds4"
connection = ["usb"]
adapter = "ds4"
status = "pending_validation"
notes = "Entrada sintética para pruebas; no describe hardware real."
"#;

    #[test]
    fn shipped_registry_parses_and_has_the_documented_size() {
        let registry = shipped();
        assert_eq!(registry.schema_version(), SUPPORTED_SCHEMA_VERSION);
        assert_eq!(registry.len(), 15, "el registro debe tener 15 entradas");
        assert_eq!(registry.entries().len(), registry.len());
    }

    #[test]
    fn no_shipped_entry_claims_physical_validation() {
        let registry = shipped();
        let counts = registry.count_by_status();
        assert_eq!(
            counts.get(&CompatStatus::Implemented).copied().unwrap_or(0),
            0,
            "promover a `implemented` exige evidencia humana; ninguna existe todavía"
        );
        for entry in registry.entries() {
            assert!(
                !entry.allows_full_diagnosis(),
                "{} no puede permitir diagnóstico completo sin evidencia física",
                entry.id
            );
            assert!(
                entry.adapter_matches_family(),
                "{}: adaptador incoherente con la familia",
                entry.id
            );
            if entry.status == CompatStatus::PendingValidation {
                assert!(
                    entry.adapter.is_some(),
                    "{} está en pending_validation sin adaptador declarado",
                    entry.id
                );
            }
        }
    }

    #[test]
    fn shipped_registry_resolves_the_seeded_devices() {
        let registry = shipped();
        let known = registry.resolve(0x054C, 0x09CC, ConnectionKind::Usb);
        assert!(known.allows_reading());
        let entry = known.entry().expect("entrada conocida");
        assert_eq!(entry.family, DeviceFamily::Ds4);
        assert_eq!(entry.adapter, Some(AdapterId::Ds4));

        // Por Bluetooth no se lee en la v1: el canal no está soportado.
        let bluetooth = registry.resolve(0x054C, 0x09CC, ConnectionKind::Bluetooth);
        assert!(matches!(
            bluetooth,
            Resolution::KnownButUnsupportedChannel(_)
        ));
        assert!(!bluetooth.allows_reading());

        // El adaptador inalámbrico de Sony está reconocido pero no soportado.
        let accessory = registry.resolve(0x054C, 0x0BA0, ConnectionKind::Usb);
        assert!(matches!(accessory, Resolution::KnownButUnsupported(_)));

        // VID:PID desconocido: no se promete nada.
        let unknown = registry.resolve(0xDEAD, 0xBEEF, ConnectionKind::Usb);
        assert_eq!(
            unknown,
            Resolution::Unknown {
                vid: 0xDEAD,
                pid: 0xBEEF
            }
        );
        assert!(unknown.entry().is_none());
        assert!(!unknown.allows_reading());
    }

    #[test]
    fn minimal_synthetic_registry_is_accepted() {
        let registry = Registry::from_toml_str(MINIMAL).expect("registro sintético válido");
        assert_eq!(registry.len(), 1);
        let entry = registry.find_by_id("prueba-sintetica").expect("existe");
        assert_eq!(entry.vid_pid(), "1234:5678");
        assert!(entry.supports_connection(ConnectionKind::Usb));
        assert!(!entry.supports_connection(ConnectionKind::Bluetooth));
        assert!(!entry.allows_full_diagnosis());
    }

    #[test]
    fn unsupported_schema_version_is_refused() {
        let text = MINIMAL.replace("schema_version = 1", "schema_version = 2");
        let error = Registry::from_toml_str(&text).expect_err("versión no soportada");
        assert_eq!(
            error,
            RegistryError::UnsupportedSchemaVersion {
                found: 2,
                expected: SUPPORTED_SCHEMA_VERSION
            }
        );
    }

    #[test]
    fn broken_toml_is_reported_as_such() {
        let error =
            Registry::from_toml_str("schema_version = 1\n[[device]\n").expect_err("TOML roto");
        assert!(matches!(error, RegistryError::Toml { .. }));
    }

    /// Construye una segunda entrada sintética a partir de la primera, cambiando campos.
    fn with_second_device(id: &str, vid: &str, pid: &str) -> String {
        let block = format!(
            r#"
[[device]]
id = "{id}"
vendor = "Prueba"
model = "Mando sintético 2"
vid = {vid}
pid = {pid}
family = "ds4"
connection = ["usb"]
adapter = "ds4"
status = "pending_validation"
"#
        );
        format!("{MINIMAL}{block}")
    }

    #[test]
    fn duplicate_ids_are_rejected() {
        let text = with_second_device("prueba-sintetica", "0x1235", "0x5679");
        let error = Registry::from_toml_str(&text).expect_err("id duplicado");
        assert!(
            error.to_string().contains("id duplicado"),
            "mensaje: {error}"
        );
    }

    #[test]
    fn duplicate_vid_pid_pairs_are_rejected() {
        let text = with_second_device("prueba-sintetica-2", "0x1234", "0x5678");
        let error = Registry::from_toml_str(&text).expect_err("VID:PID duplicado");
        assert!(
            error.to_string().contains("declarado dos veces"),
            "mensaje: {error}"
        );
    }

    #[test]
    fn implemented_without_adapter_is_rejected() {
        let text = MINIMAL
            .replace(
                "status = \"pending_validation\"",
                "status = \"implemented\"",
            )
            .replace("adapter = \"ds4\"\n", "");
        let error = Registry::from_toml_str(&text).expect_err("implemented sin adaptador");
        assert!(
            error.to_string().contains("exige declarar el adaptador"),
            "mensaje: {error}"
        );
    }

    #[test]
    fn unknown_enum_values_and_bad_vid_are_reported_together() {
        let text = MINIMAL
            .replace("family = \"ds4\"", "family = \"inventada\"")
            .replace("vid = 0x1234", "vid = 0x12345");
        let error = Registry::from_toml_str(&text).expect_err("valores inválidos");
        let RegistryError::Invalid { problems, .. } = &error else {
            panic!("se esperaba RegistryError::Invalid, llegó {error:?}");
        };
        assert!(problems
            .iter()
            .any(|problem| problem.contains("familia desconocida")));
        assert!(problems
            .iter()
            .any(|problem| problem.contains("fuera de rango")));
    }

    #[test]
    fn adapter_without_pending_status_is_flagged() {
        let text = MINIMAL.replace("status = \"pending_validation\"", "status = \"detected\"");
        let error = Registry::from_toml_str(&text).expect_err("adaptador con estado detected");
        assert!(
            error.to_string().contains("declara adaptador"),
            "mensaje: {error}"
        );
    }

    #[test]
    fn adapter_must_match_the_family() {
        let text = MINIMAL.replace("family = \"ds4\"", "family = \"xinput\"");
        let error = Registry::from_toml_str(&text).expect_err("adaptador incoherente");
        assert!(
            error.to_string().contains("no corresponde a la familia"),
            "mensaje: {error}"
        );
    }

    #[test]
    fn empty_registry_is_invalid() {
        let error = Registry::from_toml_str("schema_version = 1\n").expect_err("registro vacío");
        assert!(
            error.to_string().contains("ninguna entrada"),
            "mensaje: {error}"
        );
    }

    #[test]
    fn crate_stays_platform_free() {
        let manifest = include_str!("../Cargo.toml");
        for forbidden in ["evo-hal", "tauri", "windows", "hidapi", "tokio"] {
            assert!(
                !manifest.contains(forbidden),
                "dependencia prohibida en evo-registry: {forbidden}"
            );
        }
    }
}
