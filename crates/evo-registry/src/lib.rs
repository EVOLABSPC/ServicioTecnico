//! # evo-registry
//!
//! Carga, valida y resuelve el registro de compatibilidad declarativo
//! (`data/compat/registry.toml`): (VID, PID, interfaz, conexión) → modelo,
//! familia, adaptador y `CompatStatus`.
//!
//! Reglas de este crate: sin I/O de hardware, `unsafe` prohibido, depende solo de
//! `evo-core`. La lectura del fichero la hace el borde que lo invoque y le pasa el
//! contenido (así el crate se mantiene puro y testeable).
//!
//! Implementación prevista: Fase 1.
#![forbid(unsafe_code)]

/// Nombre del crate, útil en diagnósticos y logs.
pub const CRATE_NAME: &str = "evo-registry";
