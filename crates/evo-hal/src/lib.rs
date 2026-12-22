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
/// - Windows: lee la copia del descriptor que el sistema guarda en
///   `HKLM\SYSTEM\CurrentControlSet\Enum\<dispositivo>\Device Parameters\Report
///   Descriptor` (`REG_BINARY`). Win32 no expone el descriptor crudo a modo usuario:
///   `HidP_GetReportDescriptor` no existe en `hid.dll` e
///   `IOCTL_HID_GET_REPORT_DESCRIPTOR` es `METHOD_NEITHER` y el controlador HID la
///   rechaza. Decisión revisada en el ADR-0007.
/// - Otras plataformas: `HalError::Unsupported`.
///
/// **No abre el dispositivo**: consulta una clave del registro con `KEY_READ`, así que
/// no compite por el handle del mando con la aplicación del técnico ni escribe nada en
/// él (§5).
///
/// # Errors
///
/// [`HalError::NotExposed`] si el sistema no guardó el descriptor de ese dispositivo
/// (es el caso habitual de los mandos que solo exponen XInput), [`HalError::Platform`]
/// si la ruta no tiene forma de interfaz HID o el registro devuelve otro error, y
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
