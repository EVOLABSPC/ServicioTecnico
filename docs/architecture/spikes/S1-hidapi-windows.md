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
| **Descriptor de reporte** | **`HidP_GetReportDescriptor` de `hid.dll`** vía crate `windows` | La API pública de `hidapi` que se ha decidido usar no expone el descriptor. `HidP_*` es la API documentada de Microsoft para ello. Implementado en `crates/evo-hal/src/windows_hid.rs`. |
| Hotplug | **No** depende de `hidapi`: `CM_Register_Notification` (spike S3) | `hidapi` no notifica cambios de topología; hay que escuchar al PnP. |

### Consecuencia arquitectónica

El acceso a `HidP_*` vive en `evo-hal` (único crate con `unsafe` y código Windows), **no** en
`evo-probe` ni en `evo-protocols`. Así el 100 % del código específico de plataforma queda
confinado y auditable, y las herramientas de campo consumen una función segura:
`evo_hal::report_descriptor(path) -> Result<Vec<u8>, HalError>`.

### Modo de apertura del dispositivo (política de solo lectura)

Para consultar el descriptor se abre el dispositivo con `CreateFileW` y
`FILE_SHARE_READ | FILE_SHARE_WRITE`, sin escritura. Es la opción menos intrusiva posible y
respeta la política §5. Si el dispositivo está acaparado por otra aplicación, la apertura falla
y se devuelve un error con la ruta afectada para que el técnico sepa qué cerrar.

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
