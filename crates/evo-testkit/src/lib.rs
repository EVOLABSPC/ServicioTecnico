//! # evo-testkit
//!
//! Fixtures de capturas **reales**, generadores de señal **sintéticos** y
//! utilidades de prueba (transportes de prueba, relojes falsos).
//!
//! Reglas de este crate (especificación R3):
//! - **Solo dev-dependency.** Ningún crate de producción puede depender de él;
//!   CI lo verifica con `cargo run -p xtask -- check-no-testkit`.
//! - Los datos sintéticos se etiquetan siempre como `synthetic` y existen para
//!   verificar la matemática de los algoritmos, nunca para simular hardware en el
//!   producto.
//! - Las capturas reales incluyen `meta.json` con procedencia (dispositivo, fecha,
//!   técnico, herramienta y versión).
//!
//! Implementación prevista: Fase 1.
#![forbid(unsafe_code)]

/// Nombre del crate, útil en diagnósticos y logs.
pub const CRATE_NAME: &str = "evo-testkit";

/// Etiqueta obligatoria de cualquier dato sintético generado por este crate.
pub const SYNTHETIC_MARKER: &str = "synthetic";
