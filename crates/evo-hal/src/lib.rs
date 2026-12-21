//! # evo-hal
//!
//! Capa de acceso al hardware de Windows: enumeración HID, XInput, PnP/hotplug,
//! sesiones de lectura (un hilo por dispositivo), timestamps QPC y temporizador
//! de alta resolución.
//!
//! Reglas de este crate (especificación §4.2):
//! - Es el **único** crate con código específico de Windows y con `unsafe`.
//! - Depende solo de `evo-core`.
//! - Todo `unsafe` va aislado en un módulo y documentado con comentarios `SAFETY:`.
//! - Sin `async`: hilos del sistema y lecturas bloqueantes con timeout.
//!
//! Estado en la Fase 0: solo existe la lectura del descriptor de reporte HID, que
//! `tools/evo-probe` necesita para volcar dispositivos reales (`evo-probe
//! descriptor`, spike S1). El resto del motor (enumeración, hotplug, sesiones,
//! XInput, QPC) es Fase 1.
//!
//! El crate declara `deny(unsafe_code)` y levanta la prohibición **únicamente** en
//! el módulo que invoca Win32, de modo que cualquier `unsafe` nuevo en otro sitio
//! rompe la compilación.
#![deny(unsafe_code)]

mod error;

pub use error::HalError;

#[cfg(windows)]
mod windows_hid;

/// Nombre del crate, útil en diagnósticos y logs.
pub const CRATE_NAME: &str = "evo-hal";

/// Lee el descriptor de reporte HID de un dispositivo (solo lectura).
///
/// - Windows: `CreateFileW` en modo compartido + `HidD_GetPreparsedData` +
///   `HidP_GetReportDescriptor` (decisión del spike S1; `hidapi` no expone el
///   descriptor de reporte).
/// - Otras plataformas: `HalError::Unsupported`.
///
/// No abre el dispositivo para lectura de reportes ni escribe nada en él: la
/// consulta usa un handle sin permisos de lectura/escritura cuando es posible
/// (§5, no interferir con otras aplicaciones).
///
/// # Errors
///
/// Devuelve [`HalError::Platform`] si Windows rechaza la operación (acceso
/// denegado, dispositivo retirado, otra aplicación lo tiene en exclusiva) y
/// [`HalError::Unsupported`] fuera de Windows.
pub fn report_descriptor(path: &str) -> Result<Vec<u8>, HalError> {
    #[cfg(windows)]
    {
        windows_hid::report_descriptor(path)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err(HalError::Unsupported {
            operation: "report_descriptor",
        })
    }
}
