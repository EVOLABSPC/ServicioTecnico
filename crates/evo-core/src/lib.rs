//! # evo-core
//!
//! Tipos de dominio, traits y errores de EVO CONTROLLER LAB.
//!
//! Reglas de este crate (especificación §4.2):
//! - **Sin I/O.** Nada de ficheros, red, hilos ni hardware.
//! - **Sin dependencias de otros crates EVO.** Es la raíz del grafo.
//! - `unsafe` prohibido.
//!
//! Contenido por capas:
//! - [`ids`]: identidad de dispositivo y ejes/gatillos/hat.
//! - [`buttons`]: botones lógicos y su bitset.
//! - [`axes`]: valores crudos y muestras normalizadas.
//! - [`capabilities`]: lo que un adaptador **demuestra** que el mando tiene.
//! - [`frame`]: reporte crudo, estado crudo y muestra normalizada.
//! - [`device`]: descripción completa de un dispositivo conectado.
//! - [`traits`]: fronteras de E/S (`DeviceTransport`, `OutputPort`) y de protocolo
//!   (`ProtocolAdapter`).
//! - [`error`]: el enum de errores del dominio.
#![forbid(unsafe_code)]

mod app_info;
pub mod axes;
pub mod buttons;
pub mod capabilities;
pub mod device;
pub mod error;
pub mod frame;
pub mod ids;
pub mod traits;

pub use app_info::AppInfo;
pub use axes::{
    Axes, AxisPolarity, AxisPresence, AxisSample, RawAxes, RawAxis, RawTrigger, RawTriggers,
    TriggerSample, Triggers,
};
pub use buttons::{ButtonState, LogicalButton};
pub use capabilities::{
    AdapterId, Capabilities, CompatStatus, ConnectionKind, DeviceFamily, Limitation, TriggerKind,
    VibrationCapability,
};
pub use device::DeviceDescriptor;
pub use error::EvoError;
pub use frame::{InputFrame, RawInputState, RawReport};
pub use ids::{AxisId, DeviceId, HatDirection, TriggerId};
pub use traits::{DeviceTransport, OutputCommand, OutputCommandKind, OutputPort, ProtocolAdapter};

/// Nombre del crate, útil en diagnósticos y logs.
pub const CRATE_NAME: &str = "evo-core";
