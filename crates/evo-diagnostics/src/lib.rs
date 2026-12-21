//! # evo-diagnostics
//!
//! Procedimientos de prueba (Analog, Button, Trigger, Vibration), métricas, reglas
//! de veredicto, máquina de estados del asistente y perfiles de umbrales
//! versionados.
//!
//! Reglas de este crate (especificación §4.2 y §9):
//! - **Nunca toca hardware.** La vibración se pide a través de `OutputPort`.
//! - Todo veredicto cita umbral y versión; con evidencia insuficiente el estado es
//!   `NeedsReview`/`Unavailable`, jamás `Ok`/`Anomaly`.
//!
//! Implementación prevista: Fases 3, 4, 5 y 6.
#![forbid(unsafe_code)]

/// Nombre del crate, útil en diagnósticos y logs.
pub const CRATE_NAME: &str = "evo-diagnostics";
