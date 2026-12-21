//! # evo-signal
//!
//! Normalización de señal (rango, centro, signo, convención X→derecha+ / Y→arriba+)
//! **conservando siempre el valor crudo**, y primitivas estadísticas propias
//! (Welford, regresión lineal, percentiles, histogramas, detección de huecos y
//! saltos).
//!
//! Reglas de este crate: sin dependencias pesadas, sin I/O, `unsafe` prohibido.
//!
//! Implementación prevista: normalización en Fase 1; estadística de diagnóstico en
//! Fase 3.
#![forbid(unsafe_code)]

/// Nombre del crate, útil en diagnósticos y logs.
pub const CRATE_NAME: &str = "evo-signal";
