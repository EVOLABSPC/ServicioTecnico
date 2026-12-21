//! # evo-app
//!
//! Composición y casos de uso: `DeviceService`, `SessionService`,
//! `DiagnosticService`, `ReportService`, `HistoryService`, `FrameHub` y los DTOs
//! que consume la interfaz.
//!
//! Es la **única** capa que Tauri (y en el futuro `evo-local-api`) puede invocar.
//! Reglas de este crate: `unsafe` prohibido, sin código de Windows (eso es
//! `evo-hal`).
#![forbid(unsafe_code)]

mod app_info;

pub use app_info::app_info;

/// Nombre del crate, útil en diagnósticos y logs.
pub const CRATE_NAME: &str = "evo-app";
