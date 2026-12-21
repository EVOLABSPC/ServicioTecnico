//! # evo-local-api
//!
//! **Solo contrato** de la futura API HTTP local (§12). No hay servidor: en v1 la
//! feature `local-api` está desactivada por defecto y este crate únicamente
//! documenta el contrato y expone los DTOs versionados compartidos con `evo-app`.
//!
//! Requisitos futuros: solo loopback (127.0.0.1), token de sesión, desactivada por
//! defecto, sin CORS abierto.
//!
//! Reglas de este crate: `unsafe` prohibido, sin dependencias de red.
#![forbid(unsafe_code)]

/// Nombre del crate, útil en diagnósticos y logs.
pub const CRATE_NAME: &str = "evo-local-api";

/// Versión del contrato de la API local prevista.
pub const CONTRACT_VERSION: &str = "v1";
