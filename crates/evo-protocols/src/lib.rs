//! # evo-protocols
//!
//! Adaptadores de protocolo **puros**: bytes → estado, y (más adelante) comando → bytes.
//! Sin E/S, sin reloj, sin hilos y sin dependencias de plataforma (§4.2).
//!
//! # Qué hay implementado y qué no
//! | Adaptador | Lectura | Escritura | Validado físicamente |
//! | --- | --- | --- | --- |
//! | DualShock 4 (USB) | Sí | No | No |
//! | DualSense (USB) | Sí | No | No |
//! | XInput | Sí | No | No |
//! | HID genérico (por descriptor) | Sí | No | No |
//! | DualShock 3 | No | No | No |
//! | Switch Pro | No | No | No |
//!
//! "Lectura Sí" significa que el decodificador existe y está probado con buffers
//! **sintéticos**; **no** significa que se haya visto un mando real funcionando con él. Eso
//! es lo que separa `pending_validation` de `implemented` en el registro de compatibilidad
//! (§3) y por lo que ningún dispositivo se promociona en la Fase 1A.
#![forbid(unsafe_code)]

pub mod common;
pub mod ds4;
pub mod dualsense;
pub mod generic_hid;
pub mod whitelist;
pub mod xinput;

pub use ds4::Ds4Adapter;
pub use dualsense::DualSenseAdapter;
pub use generic_hid::{GenericHidAdapter, HidField, ReportDescriptor};
pub use xinput::{XinputAdapter, XinputGamepad};

use evo_core::{AdapterId, ProtocolAdapter};

static DS4: Ds4Adapter = Ds4Adapter;
static DUALSENSE: DualSenseAdapter = DualSenseAdapter;
static XINPUT: XinputAdapter = XinputAdapter;

/// Estado real de soporte de cada adaptador, para informes y para la UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdapterSupport {
    /// Adaptador.
    pub adapter: AdapterId,
    /// ¿Existe el decodificador de entrada?
    pub read_implemented: bool,
    /// ¿Existe la ruta de escritura? (`false` en toda la v1 hasta la Fase 5)
    pub write_implemented: bool,
    /// ¿Se ha validado con hardware real y evidencia?
    pub physically_validated: bool,
}

/// Tabla de soporte, en el orden de [`AdapterId::ALL`].
pub const SUPPORT: [AdapterSupport; 6] = [
    AdapterSupport {
        adapter: AdapterId::Ds3,
        read_implemented: false,
        write_implemented: false,
        physically_validated: false,
    },
    AdapterSupport {
        adapter: AdapterId::Ds4,
        read_implemented: true,
        write_implemented: false,
        physically_validated: false,
    },
    AdapterSupport {
        adapter: AdapterId::DualSense,
        read_implemented: true,
        write_implemented: false,
        physically_validated: false,
    },
    AdapterSupport {
        adapter: AdapterId::SwitchPro,
        read_implemented: false,
        write_implemented: false,
        physically_validated: false,
    },
    AdapterSupport {
        adapter: AdapterId::Xinput,
        read_implemented: true,
        write_implemented: false,
        physically_validated: false,
    },
    AdapterSupport {
        adapter: AdapterId::GenericHid,
        read_implemented: true,
        write_implemented: false,
        physically_validated: false,
    },
];

/// Devuelve el adaptador estático de un identificador.
///
/// `None` cuando el adaptador no está implementado (DS3, Switch Pro) **o** cuando necesita
/// datos del dispositivo que no se conocen de antemano (HID genérico, que se construye con
/// [`GenericHidAdapter::new`] a partir del descriptor capturado).
#[must_use]
pub fn adapter(id: AdapterId) -> Option<&'static dyn ProtocolAdapter> {
    match id {
        AdapterId::Ds4 => Some(&DS4),
        AdapterId::DualSense => Some(&DUALSENSE),
        AdapterId::Xinput => Some(&XINPUT),
        AdapterId::Ds3 | AdapterId::SwitchPro | AdapterId::GenericHid => None,
    }
}

/// Estado de soporte de un adaptador.
#[must_use]
pub fn support(id: AdapterId) -> AdapterSupport {
    SUPPORT
        .into_iter()
        .find(|entry| entry.adapter == id)
        .unwrap_or(AdapterSupport {
            adapter: id,
            read_implemented: false,
            write_implemented: false,
            physically_validated: false,
        })
}

/// Adaptadores con decodificador de entrada disponible.
#[must_use]
pub fn readable_adapters() -> Vec<AdapterId> {
    SUPPORT
        .into_iter()
        .filter(|entry| entry.read_implemented)
        .map(|entry| entry.adapter)
        .collect()
}

/// Nombre del crate, útil en diagnósticos y logs.
pub const CRATE_NAME: &str = "evo-protocols";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn support_table_covers_every_adapter_once() {
        for adapter_id in AdapterId::ALL {
            let entries = SUPPORT
                .into_iter()
                .filter(|entry| entry.adapter == adapter_id)
                .count();
            assert_eq!(
                entries, 1,
                "{adapter_id} aparece {entries} veces en SUPPORT"
            );
        }
    }

    #[test]
    fn nothing_is_physically_validated_or_writable_in_phase_1a() {
        for entry in SUPPORT {
            assert!(
                !entry.physically_validated,
                "{}: sin captura real no se puede afirmar validación física",
                entry.adapter
            );
            assert!(
                !entry.write_implemented,
                "{}: la Fase 1A es solo lectura",
                entry.adapter
            );
        }
    }

    #[test]
    fn static_adapters_exist_only_where_the_table_says_so() {
        for entry in SUPPORT {
            let static_adapter = adapter(entry.adapter).is_some();
            if entry.adapter == AdapterId::GenericHid {
                // Se construye con el descriptor, no hay instancia estática.
                assert!(!static_adapter);
                continue;
            }
            assert_eq!(
                static_adapter, entry.read_implemented,
                "{}: la tabla y la fábrica no coinciden",
                entry.adapter
            );
        }
    }

    #[test]
    fn readable_adapters_are_exactly_the_documented_ones() {
        assert_eq!(
            readable_adapters(),
            vec![
                AdapterId::Ds4,
                AdapterId::DualSense,
                AdapterId::Xinput,
                AdapterId::GenericHid
            ]
        );
    }

    #[test]
    fn crate_stays_platform_free() {
        let manifest = include_str!("../Cargo.toml");
        for forbidden in ["evo-hal", "tauri", "windows", "hidapi", "tokio"] {
            assert!(
                !manifest.contains(forbidden),
                "dependencia prohibida en evo-protocols: {forbidden}"
            );
        }
    }
}
