//! Acceso a HID mediante Win32 (único punto del crate con `unsafe`).
//!
//! Se usa la API documentada de `hid.dll` porque `hidapi` no expone el descriptor
//! de reporte (decisión registrada en el spike S1,
//! `docs/architecture/spikes/S1-hidapi-windows.md`).
//!
//! Política de acceso: el dispositivo se abre **en modo compartido y solo
//! lectura**, y la consulta del descriptor no escribe nada en el mando (§5).
#![allow(unsafe_code)]

use windows::core::PCWSTR;
use windows::Win32::Devices::HumanInterfaceDevice::{
    HidD_FreePreparsedData, HidD_GetPreparsedData, HidP_GetReportDescriptor, HIDP_STATUS_SUCCESS,
    PHIDP_PREPARSED_DATA,
};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, GENERIC_READ,
    OPEN_EXISTING,
};

use crate::HalError;

/// Tamaño inicial del búfer del descriptor. Los descriptores de mando reales
/// rondan 100–400 bytes; 4 KiB cubre con holgura el caso general y, si no basta,
/// se reintenta con el tamaño que indique el sistema.
const INITIAL_DESCRIPTOR_CAPACITY: usize = 4096;

/// Lee el descriptor de reporte HID de un dispositivo ya enumerado.
///
/// # Errors
///
/// [`HalError::Platform`] si Windows rechaza abrir el dispositivo (acceso
/// denegado o exclusividad por otra aplicación) o la consulta falla;
/// [`HalError::NotExposed`] si el descriptor está vacío.
pub fn report_descriptor(path: &str) -> Result<Vec<u8>, HalError> {
    let handle = open_device(path)?;

    // `PHIDP_PREPARSED_DATA` es un alias de puntero opaco: se inicializa a nulo y la
    // API lo rellena. (Verificar el tipo exacto contra la versión fijada del crate
    // `windows`: si fuese un newtype, sustituir por su constructor.)
    let mut preparsed: PHIDP_PREPARSED_DATA = std::ptr::null_mut();
    // SAFETY: `handle` es un handle válido abierto por `open_device` y `preparsed`
    // es una variable local alineada que la API rellena. La llamada solo lee
    // información del sistema y no modifica el estado del dispositivo.
    let got_preparsed = unsafe { HidD_GetPreparsedData(handle, std::ptr::addr_of_mut!(preparsed)) };

    if !got_preparsed.as_bool() {
        // SAFETY: el handle se cerró con éxito en `open_device`; cerrarlo una sola
        // vez aquí es correcto y evita la fuga de handle (riesgo de §17.11).
        unsafe {
            let _ = CloseHandle(handle);
        }
        return Err(HalError::Platform {
            operation: "HidD_GetPreparsedData",
            detail: format!("Windows no devolvió los datos preparseados de {path}"),
        });
    }

    let result = read_descriptor(preparsed);

    // SAFETY: libera los datos preparseados obtenidos arriba; se hace siempre,
    // incluso si la lectura falló.
    unsafe {
        let _ = HidD_FreePreparsedData(preparsed);
    }
    // SAFETY: cierra el handle abierto por `open_device` exactamente una vez.
    unsafe {
        let _ = CloseHandle(handle);
    }

    result
}

fn read_descriptor(preparsed: PHIDP_PREPARSED_DATA) -> Result<Vec<u8>, HalError> {
    let mut capacity = INITIAL_DESCRIPTOR_CAPACITY;

    for _ in 0..2 {
        let mut buffer = vec![0u16; capacity];
        let mut length: u32 = 0;

        // SAFETY: `preparsed` es válido (obtenido con éxito de HidD_GetPreparsedData)
        // y `buffer`/`length` son locales mutables con capacidad declarada; la API
        // escribe como máximo `capacity` elementos USHORT.
        let status = unsafe {
            HidP_GetReportDescriptor(
                preparsed,
                buffer.as_mut_ptr(),
                std::ptr::addr_of_mut!(length),
                u32::try_from(buffer.len()).unwrap_or(u32::MAX),
            )
        };

        if status == HIDP_STATUS_SUCCESS {
            let length = usize::try_from(length).unwrap_or(0).min(buffer.len());
            if length == 0 {
                return Err(HalError::NotExposed {
                    what: "el descriptor de reporte",
                });
            }
            let mut descriptor = Vec::with_capacity(length * 2);
            for word in &buffer[..length] {
                descriptor.extend_from_slice(&word.to_le_bytes());
            }
            return Ok(descriptor);
        }

        // Búfer insuficiente: el sistema informó del tamaño necesario en `length`.
        let required = usize::try_from(length).unwrap_or(0);
        if required <= capacity {
            return Err(HalError::Platform {
                operation: "HidP_GetReportDescriptor",
                detail: format!(
                    "estado NTSTATUS 0x{:08X} (tamaño de búfer {capacity})",
                    status.0
                ),
            });
        }
        capacity = required;
    }

    Err(HalError::Platform {
        operation: "HidP_GetReportDescriptor",
        detail: "el descriptor no cabe en el búfer tras el reintento".to_string(),
    })
}

/// Abre el dispositivo HID en modo compartido y solo lectura.
fn open_device(path: &str) -> Result<windows::Win32::Foundation::HANDLE, HalError> {
    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();

    // SAFETY: `wide` es una cadena UTF-16 terminada en NUL que vive durante toda la
    // llamada; el resto de parámetros son constantes de la API y `None` para los
    // opcionales documentados.
    let handle = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            GENERIC_READ,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
    };

    handle.map_err(|error| HalError::Platform {
        operation: "CreateFileW",
        detail: format!("{error} (ruta {path})"),
    })
}
