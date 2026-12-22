# Spike S1 — hidapi en Windows: enumeración, descriptor de reporte, lectura, escritura y hotplug

- **Estado**: **Parcialmente resuelto por documentación. Pendiente de ejecución humana en Windows.**
- **Fecha**: 2026-12-21
- **Fase**: 0

## Pregunta

¿`hidapi` (crate Rust) cubre todo lo que el motor necesita en Windows, y qué hay que usar para
obtener el **descriptor de reporte HID** (base de las capacidades de un mando genérico)?

## Lo que se ha decidido (y por qué)

| Necesidad | Decisión | Justificación |
| --- | --- | --- |
| Enumeración | `hidapi::HidApi::new()` + `api.device_list()` | Da VID, PID, fabricante, producto, serie, número de release, `usage_page`, `usage`, interfaz y tipo de bus. Es lo que usa `evo-probe list`. |
| Lectura | `HidDevice::read_timeout()` en un hilo por dispositivo | Lectura bloqueante con timeout: sin *busy-wait*, sin async, cancelable al desconectar. |
| Escritura | `HidDevice::write()` desde el `OutputPort` con lista blanca (Fase 5) | Único punto de escritura; auditado. |
| **Descriptor de reporte** | **Copia del descriptor en el registro de Windows** (`...\Enum\<dispositivo>\Device Parameters` → `Report Descriptor`, `REG_BINARY`) | `hidapi` no expone el descriptor y `HidP_GetReportDescriptor` **no existe** en `hid.dll` (lo confirmó la primera compilación en CI); `IOCTL_HID_GET_REPORT_DESCRIPTOR` es `METHOD_NEITHER` y el controlador HID la rechaza en modo usuario. Decisión revisada en el ADR-0007. Implementado en `crates/evo-hal/src/windows_hid.rs`. |
| Hotplug | **No** depende de `hidapi`: `CM_Register_Notification` (spike S3) | `hidapi` no notifica cambios de topología; hay que escuchar al PnP. |

### Consecuencia arquitectónica

El acceso a `HidP_*` vive en `evo-hal` (único crate con `unsafe` y código Windows), **no** en
`evo-probe` ni en `evo-protocols`. Así el 100 % del código específico de plataforma queda
confinado y auditable, y las herramientas de campo consumen una función segura:
`evo_hal::report_descriptor(path) -> Result<Vec<u8>, HalError>`.

### Modo de apertura del dispositivo (política de solo lectura)

**Revisión 2026-12-22**: ya no se abre el dispositivo. Al leer la copia del descriptor desde el
registro, la consulta no pide handle ni compite con la aplicación del técnico: es la opción
menos intrusiva posible y cumple el §5 por construcción. Si el sistema no guardó el descriptor,
la función devuelve `HalError::NotExposed` y `evo-probe` lo informa como «sin descriptor», no
como fallo de plataforma.

## Lo que **no** se ha podido verificar (honestidad)

Este entorno de trabajo **no tiene toolchain de Rust ni sistema Windows**, así que:

- El código de `evo-hal::windows_hid` **no se ha compilado**.
- No se ha probado contra hardware real.
- La firma exacta de `CreateFileW`/`HidP_*` depende de la versión del crate `windows` fijada en
  `Cargo.lock` (declarada como `0.58` en el workspace). Si el primer CI falla, el ajuste es local
  a `crates/evo-hal/src/windows_hid.rs` y se limita a tipos de parámetro (p. ej. tipo de
  `dwDesiredAccess`), no a la lógica.

## Procedimiento de ejecución humana (obligatorio)

En un equipo **Windows 11 x64** con toolchain Rust estable:

```powershell
# 1. Compilar todo
cargo build --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 2. Enumerar el hardware conectado (con al menos un mando por USB)
cargo run -p evo-probe -- list --pretty --output fixtures\probe\2026-12-21-listado.json

# 3. Copiar la ruta del mando desde el JSON y leer su descriptor
cargo run -p evo-probe -- descriptor --path "<ruta del dispositivo>" --pretty
```

### Criterios de aceptación del spike

- [ ] `list` devuelve el mando con VID/PID iguales a los grabados en la carcasa/manual.
- [ ] `descriptor` devuelve un descriptor no vacío (los mandos reales suelen dar 50–400 bytes).
- [ ] El volcado hex del descriptor empieza por un *usage page* coherente (`05 01` = Generic
      Desktop suele ser lo habitual en un mando HID).
- [ ] Abrir dos veces seguidas el mismo descriptor funciona (no deja el handle colgado).
- [ ] Con otra aplicación usando el mando (p. ej. Steam abierto), el error es claro y no hay
      cuelgue.
- [ ] Se archivan los JSON en `fixtures/probe/` con su `meta.json` de procedencia.

### Qué hacer si falla

| Síntoma | Acción |
| --- | --- |
| Error de compilación en `windows_hid.rs` | Ajustar los tipos de parámetro a la versión del crate `windows` (ver el error del compilador); la lógica no cambia. |
| `CreateFileW` devuelve acceso denegado | Repetir con el mando sin otras apps abiertas; si persiste, documentar el modelo y el driver como limitación. |
| `HidP_GetReportDescriptor` devuelve estado distinto de `HIDP_STATUS_SUCCESS` | Capturar el código NTSTATUS en el error, probar con búfer mayor y documentar el dispositivo en el registro con estado `detected`. |

## Decisión final

Se adopta `hidapi` para enumeración/lectura/escritura y `HidP_*` (crate `windows`) para el
descriptor de reporte, con **todo** el código Win32 confinado en `evo-hal`. La verificación
física queda asignada al humano; hasta entonces el descriptor se considera "Pendiente de
validación física".
