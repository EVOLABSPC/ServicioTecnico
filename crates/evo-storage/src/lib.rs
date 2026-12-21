//! # evo-storage
//!
//! Persistencia local en SQLite (WAL, claves foráneas, migraciones versionadas y
//! repositorios). La base de datos vive en
//! `%LOCALAPPDATA%\EVO Controller Lab\`. Sin nube, sin red.
//!
//! Reglas de este crate: depende solo de `evo-core`, `unsafe` prohibido.
//!
//! Implementación prevista: Fase 7.
#![forbid(unsafe_code)]

/// Nombre del crate, útil en diagnósticos y logs.
pub const CRATE_NAME: &str = "evo-storage";
