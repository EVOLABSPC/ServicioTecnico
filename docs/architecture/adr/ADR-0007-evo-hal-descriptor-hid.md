# ADR-0007 — `evo-hal` contiene la lectura de descriptores HID en la Fase 0

- **Estado**: Aceptado
- **Fecha**: 2026-12-21
- **Fase**: 0 (formaliza una desviación detectada al entregar la fase)

## Contexto

La Fase 0 pide, literalmente, "los 11 crates vacíos" (§15). A la vez pide dos cosas que, juntas,
hacen imposible cumplirlo al pie de la letra:

1. `tools/evo-probe` con el subcomando `descriptor`, que debe volcar **el descriptor de reporte
   HID de un dispositivo real** (es el insumo con el que se escribirán las capacidades de los
   mandos genéricos en la Fase 1).
2. Que `evo-hal` sea el **único** crate con código de Windows y con `unsafe` (§4.2).

El crate `hidapi` (decidido) no expone el descriptor de reporte, así que hay que usar
`HidD_GetPreparsedData` + `HidP_GetReportDescriptor` de `hid.dll` con `CreateFileW`. Eso obliga a
`unsafe` y a tipos de Windows. La pregunta era **dónde** ponerlo.

## Decisión

La lectura del descriptor se implementa en `evo-hal`, como **única** función pública de
plataforma de la fase:

```rust
pub fn report_descriptor(path: &str) -> Result<Vec<u8>, HalError>
```

Con estas reglas:

1. **`evo-hal` no está vacío en la Fase 0**, pero su superficie se limita a esta función y a
   `HalError`. No hay enumeración, ni sesiones, ni hotplug: eso es Fase 1B y se construirá sobre
   este mismo módulo.
2. **`unsafe` confinado**: el crate declara `#![deny(unsafe_code)]` y solo el módulo
   `windows_hid` lo permite (`#![allow(unsafe_code)]`). Cualquier `unsafe` nuevo en otro sitio
   rompe la compilación, que es exactamente la garantía que se busca.
3. **Todo `unsafe` lleva comentario `SAFETY:`** justificando la validez de punteros, handles y
   tiempos de vida.
4. **Solo lectura, modo compartido**: se abre con `FILE_SHARE_READ | FILE_SHARE_WRITE` y sin
   permisos de escritura; se liberan preparsed data y handle en todas las rutas (incluida la de
   error). Respeta §5.
5. **`evo-probe` consume la función segura** y no contiene código de plataforma. `evo-probe` es una
   herramienta de campo: puede depender de `evo-hal`; la prohibición de §4.2 ("la UI nunca habla
   con `evo-hal`") se refiere a la interfaz de usuario, no a las herramientas.
6. **Documentación del estado real**: el módulo, el spike S1 y el informe de fase declaran que este
   código **no se ha compilado ni validado físicamente** en el entorno del agente.

## Alternativas descartadas

| Alternativa | Por qué se descarta |
| --- | --- |
| Poner el código Win32 en `tools/evo-probe` | Rompe §4.2: habría dos crates con código de Windows y `unsafe`, y la Fase 1 tendría que duplicarlo o moverlo igualmente. |
| Ponerlo en `evo-protocols` | `evo-protocols` debe ser puro y sin I/O; el descriptor se obtiene del sistema, no de un buffer. Sería una violación directa de la arquitectura. |
| Ponerlo en `evo-core` | `evo-core` no tiene dependencias de plataforma ni I/O; es la raíz del grafo. |
| Usar solo `hidapi` | No expone el descriptor de reporte; sin él no hay capacidades para mandos genéricos (§4.4). |
| Dejar `evo-probe descriptor` sin implementar (solo `list`) | Dejaría la Fase 1 sin el insumo principal: los descriptores reales. Se entregaría un esqueleto que no cumple su función. |

## Consecuencias

**Positivas**

- El código de plataforma queda donde la arquitectura dice que debe estar, desde el primer día.
- La herramienta de campo puede ejecutarse sin que el técnico compile nada con `unsafe`.
- El gate `check-no-testkit` y el `deny(unsafe_code)` global siguen siendo significativos.

**Negativas / costes**

- La Fase 0 no entrega "crates vacíos" literalmente: `evo-hal` tiene una función. Se documenta aquí
  y en el informe de fase para que no parezca un adelanto de fase encubierto.
- `evo-probe` arrastra la dependencia `windows` en Windows (vía `evo-hal`), lo que aumenta el
  tiempo de compilación de la herramienta.

**Riesgos asociados**: 20 (el entorno del agente no compila) y 21 (versiones no verificadas). La
firma exacta de `CreateFileW`/`PHIDP_PREPARSED_DATA` puede requerir un ajuste local en
`crates/evo-hal/src/windows_hid.rs` en la primera compilación en Windows; el resto del crate no
cambia.

## Verificación

| Qué | Cómo |
| --- | --- |
| `unsafe` confinado | `cargo clippy --workspace --all-targets -- -D warnings` + revisión: `#![deny(unsafe_code)]` en los 10 crates restantes |
| Liberación de recursos | Revisión de las tres rutas (éxito, fallo de preparsed, fallo de descriptor) |
| No escritura | La apertura no pide permisos de escritura; no se llama a `WriteFile` ni a `HidD_Set*` |
| Funcionamiento real | Spike S1, procedimiento de ejecución humana (pendiente) |

## Revisión 2026-12-22 — la API elegida no existe en `hid.dll`

La primera compilación real en Windows (CI) dio, en `crates/evo-hal/src/windows_hid.rs`:

```text
error[E0432]: unresolved import `windows::Win32::Devices::HumanInterfaceDevice::HidP_GetReportDescriptor`
  --> crates\evo-hal\src\windows_hid.rs:13:52
help: a similar name exists in the module ... HidD_GetMsGenreDescriptor
```

`HidP_GetReportDescriptor` **no existe**: ni en el crate `windows` 0.58 ni en la API
pública de `hid.dll`. Win32 no expone el descriptor de reporte crudo a modo usuario. La
vía canónica que queda, `IOCTL_HID_GET_REPORT_DESCRIPTOR` sobre el handle del
dispositivo, es `METHOD_NEITHER` y el controlador HID de Windows la rechaza con
`STATUS_INVALID_DEVICE_REQUEST` en las versiones actuales. El ajuste ya no es de firmas
(lo que este ADR preveía en sus riesgos): **el mecanismo no existe**, y eso se decide,
no se parchea.

### Decisión revisada

Se mantiene todo lo demás (ubicación en `evo-hal`, `unsafe` confinado, firma
`pub fn report_descriptor(path: &str) -> Result<Vec<u8>, HalError>`, `SAFETY:` en cada
bloque) y cambia la **fuente** del descriptor:

> Se lee la copia que el propio sistema guarda en el registro del equipo:
> `HKLM\SYSTEM\CurrentControlSet\Enum\<enumerador>\<instancia>\<único>\Device Parameters`,
> valor `Report Descriptor` (`REG_BINARY`), con la clave abierta en `KEY_READ`.
> Si el valor no está, se devuelve `HalError::NotExposed` con el motivo escrito.

Consecuencias de la revisión:

1. **No se abre el dispositivo.** Desaparece `CreateFileW` y con él la necesidad de
   competir por el handle con la aplicación del técnico. El §5 se cumple por
   construcción: no hay `WriteFile`, no hay `HidD_Set*`, y la clave se abre en solo
   lectura.
2. **Features de Windows**: se quitan `Win32_Storage_FileSystem`, `Win32_Security` y
   `Win32_Devices_HumanInterfaceDevice` (ya no se usan) y se añade `Win32_System_Registry`.
3. **Nunca se fabrica un descriptor.** Si el sistema no lo guardó, no hay descriptor: se
   informa como `NotExposed`. Es el caso habitual de los mandos que solo exponen
   XInput, y el motor debe tratarlo como «sin capacidades declaradas», no como un error
   de plataforma.
4. **Los `SAFETY:` siguen siendo obligatorios** y ahora justifican punteros a cadenas
   UTF-16 y handles de registro, no handles de dispositivo.
5. **Pruebas**: la traducción ruta-de-interfaz → clave de registro y la codificación
   UTF-16 son funciones puras y llevan pruebas unitarias en el propio módulo, así que
   la lógica deja de depender de ejecutar hardware.

### Lo que sigue sin verificarse

Que un mando concreto tenga la copia del descriptor en el registro. Eso solo se
comprueba en un equipo Windows 11 con el mando conectado y `evo-probe descriptor`
(procedimiento de S1). El código compila y está cubierto en lo que es lógica pura; la
existencia del valor en el registro es un hecho del equipo, no del código.
