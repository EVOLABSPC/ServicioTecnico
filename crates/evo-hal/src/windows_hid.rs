//! Lectura del descriptor de reporte HID en Windows (único punto del crate con
//! `unsafe`).
//!
//! # Por qué el registro y no `hid.dll`
//!
//! La decisión original (spike S1, `docs/architecture/spikes/S1-hidapi-windows.md`)
//! era `HidD_GetPreparsedData` + `HidP_GetReportDescriptor`. La primera compilación
//! en Windows demostró que `HidP_GetReportDescriptor` **no existe** en `hid.dll`: la
//! API documentada de Microsoft no expone el descriptor crudo a modo usuario. La vía
//! canónica que queda, `IOCTL_HID_GET_REPORT_DESCRIPTOR` sobre el handle del
//! dispositivo, es `METHOD_NEITHER` y el controlador HID de Windows la rechaza en
//! modo usuario (`STATUS_INVALID_DEVICE_REQUEST`).
//!
//! Lo que sí existe es la **copia que el propio sistema guarda** del descriptor en el
//! registro del equipo, cuando un controlador o un INF la depositó:
//!
//! ```text
//! HKLM\SYSTEM\CurrentControlSet\Enum\<enumerador>\<instancia>\<único>\Device Parameters
//!   Report Descriptor : REG_BINARY
//! ```
//!
//! Se lee de ahí, en solo lectura, y si el valor no está se devuelve
//! [`HalError::NotExposed`] con el motivo escrito. Nunca se fabrica ni se completa un
//! descriptor a partir de otra cosa: o son los bytes que el sistema tiene, o no hay
//! descriptor.
//!
//! # Política de acceso (§5)
//!
//! **No se abre el dispositivo.** Antes se hacía `CreateFileW` en modo compartido para
//! pedirle el descriptor al controlador; ahora basta con consultar una clave del
//! registro, así que no se toca el mando ni se compite por su handle con la app del
//! técnico. La operación es de solo lectura por construcción: no hay `WriteFile`, no
//! hay `HidD_Set*` y la clave se abre con `KEY_READ`.
#![allow(unsafe_code)]

use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_SUCCESS, WIN32_ERROR,
};
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
    KEY_WOW64_64KEY, REG_BINARY, REG_VALUE_TYPE,
};

use crate::HalError;

/// Raíz de las claves de instancia de dispositivo del Administrador de dispositivos.
const ENUM_ROOT: &str = r"SYSTEM\CurrentControlSet\Enum";

/// Subclave donde el controlador deja los parámetros del dispositivo.
const DEVICE_PARAMETERS: &str = "Device Parameters";

/// Nombre del valor que contiene el descriptor de reporte.
const DESCRIPTOR_VALUE: &str = "Report Descriptor";

/// Tamaño inicial del búfer del descriptor. Los descriptores de mando reales rondan
/// 100–400 bytes; 4 KiB cubre con holgura el caso general y, si no basta, se reintenta
/// con el tamaño que indique el sistema.
const INITIAL_DESCRIPTOR_CAPACITY: usize = 4096;

/// Lee el descriptor de reporte HID de un dispositivo ya enumerado.
///
/// `path` es la ruta de interfaz que devuelve la enumeración HID, del estilo
/// `\\?\HID#VID_054C&PID_0CE6&MI_03&Col01#8&2f0b8e3a&0&0000#{4d1e55b2-...}`.
///
/// # Errors
///
/// [`HalError::NotExposed`] si el sistema no guardó el descriptor de ese dispositivo;
/// [`HalError::Platform`] si la ruta no tiene la forma esperada o el registro devuelve
/// un error distinto de «no existe».
pub fn report_descriptor(path: &str) -> Result<Vec<u8>, HalError> {
    let key_path = registry_key_path(path)?;
    let key = open_key(&key_path)?;

    let result = read_registry_value(key);

    // SAFETY: `key` se abrió con éxito en `open_key` y se cierra exactamente una vez
    // aquí, tanto si la lectura salió bien como si no.
    unsafe {
        let _ = RegCloseKey(key);
    }

    result
}

/// Traduce la ruta de interfaz HID a la clave del registro que guarda sus parámetros.
///
/// La ruta usa `#` como separador (`enumerador#instancia#único#{GUID}`) y el registro
/// usa `\`: `...\Enum\enumerador\instancia\único\Device Parameters`.
fn registry_key_path(device_path: &str) -> Result<String, HalError> {
    let trimmed = device_path.trim_start_matches(r"\\?\");
    let mut parts = trimmed.split('#');

    let (Some(enumerator), Some(instance), Some(unique)) =
        (parts.next(), parts.next(), parts.next())
    else {
        return Err(HalError::Platform {
            operation: "report_descriptor",
            detail: format!(
                "la ruta del dispositivo no tiene forma de interfaz HID: {device_path}"
            ),
        });
    };

    if [enumerator, instance, unique]
        .iter()
        .any(|part| part.is_empty())
    {
        return Err(HalError::Platform {
            operation: "report_descriptor",
            detail: format!("la ruta del dispositivo tiene un tramo vacío: {device_path}"),
        });
    }

    Ok(format!(
        r"{ENUM_ROOT}\{enumerator}\{instance}\{unique}\{DEVICE_PARAMETERS}"
    ))
}

/// Abre la clave de parámetros del dispositivo en solo lectura.
fn open_key(key_path: &str) -> Result<HKEY, HalError> {
    let wide = to_wide(key_path);
    let mut key = HKEY::default();

    // SAFETY: `wide` es una cadena UTF-16 terminada en NUL que vive durante toda la
    // llamada y `key` es una variable local alineada que la API rellena. `KEY_READ`
    // (más la vista de 64 bits) no permite ninguna escritura: la consulta no puede
    // modificar el registro ni el dispositivo.
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(wide.as_ptr()),
            0,
            KEY_READ | KEY_WOW64_64KEY,
            &mut key,
        )
    };

    if status == ERROR_SUCCESS {
        return Ok(key);
    }

    if status == ERROR_FILE_NOT_FOUND {
        return Err(HalError::NotExposed {
            what: "el descriptor de reporte (el sistema no guardó una copia en el registro)",
        });
    }

    Err(platform_error("RegOpenKeyExW", status, key_path))
}

/// Lee el valor `Report Descriptor` de la clave abierta.
fn read_registry_value(key: HKEY) -> Result<Vec<u8>, HalError> {
    let name = to_wide(DESCRIPTOR_VALUE);
    let mut capacity = INITIAL_DESCRIPTOR_CAPACITY;

    for _ in 0..2 {
        let mut buffer = vec![0u8; capacity];
        let mut length = u32::try_from(capacity).unwrap_or(u32::MAX);
        let mut kind = REG_VALUE_TYPE::default();

        // SAFETY: `name` es una cadena UTF-16 terminada en NUL válida durante la
        // llamada; `buffer` tiene `capacity` bytes reservados y `length` declara
        // exactamente esa capacidad, que es el contrato de `RegQueryValueExW`. La API
        // escribe como mucho `length` bytes y los parámetros de salida son locales.
        // `cast()` deja que el compilador fije el tipo apuntado según la firma real de
        // la API en la versión fijada del crate `windows`, sin cambiar la lógica.
        let status = unsafe {
            RegQueryValueExW(
                key,
                PCWSTR(name.as_ptr()),
                None,
                Some(std::ptr::from_mut(&mut kind).cast()),
                Some(buffer.as_mut_ptr()),
                Some(std::ptr::from_mut(&mut length).cast()),
            )
        };

        if status == ERROR_SUCCESS {
            if kind != REG_BINARY {
                return Err(HalError::Platform {
                    operation: "RegQueryValueExW",
                    detail: format!("el valor {DESCRIPTOR_VALUE} no es REG_BINARY"),
                });
            }
            let length = usize::try_from(length).unwrap_or(0).min(buffer.len());
            if length == 0 {
                return Err(HalError::NotExposed {
                    what: "el descriptor de reporte (el valor del registro está vacío)",
                });
            }
            buffer.truncate(length);
            return Ok(buffer);
        }

        if status == ERROR_FILE_NOT_FOUND {
            return Err(HalError::NotExposed {
                what: "el descriptor de reporte (el valor no existe en la clave del dispositivo)",
            });
        }

        // Búfer insuficiente: el sistema informó del tamaño necesario en `length`.
        let required = usize::try_from(length).unwrap_or(0);
        if status == ERROR_MORE_DATA && required > capacity {
            capacity = required;
            continue;
        }

        return Err(platform_error("RegQueryValueExW", status, DESCRIPTOR_VALUE));
    }

    Err(HalError::Platform {
        operation: "RegQueryValueExW",
        detail: "el descriptor no cabe en el búfer tras el reintento".to_string(),
    })
}

/// Construye el error de plataforma con el código numérico de Windows.
fn platform_error(operation: &'static str, status: WIN32_ERROR, target: &str) -> HalError {
    HalError::Platform {
        operation,
        // `{status:?}` evita depender de si `WIN32_ERROR` es un alias de `u32` o un
        // newtype en la versión fijada del crate `windows`.
        detail: format!("código {status:?} en {target}"),
    }
}

/// Cadena UTF-16 terminada en NUL, como exige la API de registro.
fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEVICE_PATH: &str = r"\\?\HID#VID_054C&PID_0CE6&MI_03&Col01#8&2f0b8e3a&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}";

    #[test]
    fn la_ruta_de_interfaz_se_traduce_a_la_clave_del_registro() {
        let key = registry_key_path(DEVICE_PATH).expect("ruta válida");

        assert_eq!(
            key,
            r"SYSTEM\CurrentControlSet\Enum\HID\VID_054C&PID_0CE6&MI_03&Col01\8&2f0b8e3a&0&0000\Device Parameters"
        );
    }

    #[test]
    fn la_ruta_sin_separadores_es_un_error_de_plataforma() {
        let error = registry_key_path(r"\\?\USB\VID_1234&PID_5678").expect_err("debe fallar");

        assert!(matches!(
            error,
            HalError::Platform {
                operation: "report_descriptor",
                ..
            }
        ));
    }

    #[test]
    fn la_ruta_con_tramos_vacios_es_un_error_de_plataforma() {
        assert!(registry_key_path("HID##8&2f0b8e3a&0&0000#{guid}").is_err());
    }

    #[test]
    fn to_wide_termina_en_nul_y_no_se_come_el_texto() {
        let wide = to_wide(DESCRIPTOR_VALUE);

        assert_eq!(wide.last().copied(), Some(0));
        assert_eq!(wide.len(), DESCRIPTOR_VALUE.encode_utf16().count() + 1);
        assert_eq!(wide[0], u16::from(b'R'));
    }
}
