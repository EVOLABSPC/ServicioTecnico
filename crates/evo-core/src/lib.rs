//! # evo-core
//!
//! Tipos de dominio, traits y errores de EVO CONTROLLER LAB.
//!
//! Reglas de este crate (especificación §4.2):
//! - **Sin I/O.** Nada de ficheros, red, hilos ni hardware.
//! - **Sin dependencias de otros crates EVO.** Es la raíz del grafo.
//! - `unsafe` prohibido.
//!
//! La Fase 0 solo define aquí lo imprescindible para verificar el pipeline
//! Rust↔UI (`AppInfo`). Los tipos completos del modelo de dominio
//! (`DeviceDescriptor`, `InputFrame`, `Capabilities`, `TestResult`, …) se
//! implementan en la Fase 1, junto con sus pruebas.
#![forbid(unsafe_code)]

mod app_info;

pub use app_info::AppInfo;

/// Nombre del crate, útil en diagnósticos y logs.
pub const CRATE_NAME: &str = "evo-core";
