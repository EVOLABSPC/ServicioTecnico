//! # evo-protocols
//!
//! Adaptadores de protocolo **puros**: funciones `bytes → estado` y
//! `comando → bytes` para `generic_hid`, `xinput`, `ds4`, `dualsense` (+Edge),
//! `ds3` y `switch_pro`.
//!
//! Reglas de este crate (especificación §4.2 y §5):
//! - **Nunca hace I/O.** No abre dispositivos, no escribe: devuelve bytes.
//! - Cada adaptador declara su lista blanca de escrituras permitidas.
//! - Los hechos de protocolo se documentan con fuentes en `docs/protocols/`.
//!
//! Implementación prevista: lectura en Fase 1, salida en Fase 5.
#![forbid(unsafe_code)]

/// Nombre del crate, útil en diagnósticos y logs.
pub const CRATE_NAME: &str = "evo-protocols";
