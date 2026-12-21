//! # evo-reports
//!
//! Modelo de informe técnico, composición del PDF (con gráficas de datos reales y
//! hash SHA-256 del contenido) y comparación antes/después.
//!
//! Reglas de este crate: depende solo de `evo-core`, `unsafe` prohibido, sin red
//! (todo se genera localmente).
//!
//! Implementación prevista: Fase 7 (pila PDF decidida en el spike S4).
#![forbid(unsafe_code)]

/// Nombre del crate, útil en diagnósticos y logs.
pub const CRATE_NAME: &str = "evo-reports";
