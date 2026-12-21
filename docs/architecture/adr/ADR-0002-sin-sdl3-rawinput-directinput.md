# ADR-0002 — Sin SDL3, sin Raw Input y sin DirectInput

- **Estado**: Aceptado
- **Fecha**: 2026-12-21
- **Fase**: 0

## Contexto

Para leer un mando en Windows hay al menos cinco vías: HID (`hidapi`/`hid.dll`), XInput, Raw
Input (`WM_INPUT`), DirectInput (legacy) y SDL3 (que envuelve a las anteriores). El producto
necesita algo que estas bibliotecas **no** dan por sí solas: acceso al descriptor HID, a los
bytes crudos del reporte con su timestamp, a la frecuencia nativa de reporte, y control total
sobre qué se escribe en el dispositivo.

Además, un diagnóstico técnico exige saber **por qué canal** se está leyendo, porque cada canal
tiene limitaciones propias (XInput entrega gatillos de 8 bits y no expone el botón Guide) y esas
limitaciones no deben confundirse nunca con un defecto del mando.

## Decisión

1. **No se usa SDL3.** Es una capa de abstracción pensada para juegos: oculta el descriptor, no
   garantiza el flujo de bytes crudos y su modelo de eventos está orientado a *gameplay*. Como
   dependencia añade superficie (y licencias) sin aportar nada al diagnóstico.
2. **No se usa Windows Raw Input.** Requiere una ventana con bucle de mensajes para recibir
   `WM_INPUT`, mezcla el dispositivo con el foco de la ventana y no da acceso al descriptor ni a
   la posibilidad de escribir con precisión. Además impide separar la E/S del hardware del hilo
   de UI, que es un requisito de arquitectura (§4.3).
3. **No se usa DirectInput.** Es una API legacy, en modo mantenimiento, con numeración de
   dispositivos inestable y sin idea de "sesión por dispositivo"; XInput y HID la cubren.
4. **Sí se usa XInput** (crate `windows`, API documentada) como **segundo canal** para mandos
   Xbox, porque es la vía soportada oficialmente para esos dispositivos y da acceso a
   `dwPacketNumber` (detección de cambios sin leer estado completo).
5. **Sí se usa HID** (`hidapi` + `HidP_*` de `hid.dll`) como canal principal: enumeración,
   descriptor de reporte, lectura bloqueante con timeout y escritura controlada.

## Consecuencias

- **Positivas**: bytes crudos y descriptores disponibles; canal identificable en todo momento
  (`Capabilities.limitations` puede decir "Xbox por XInput: gatillos de 8 bits"); hilos de E/S
  independientes de la UI; `deny.toml` prohíbe explícitamente `sdl2`/`sdl3` para que no entren
  por una dependencia transitiva.
- **Negativas**: hay que implementar a mano lo que SDL daría hecho (mapeo de botones genéricos,
  gestión de reconexión, hotplug). Es trabajo acotado y precisamente el que diferencia al
  producto.
- **Riesgo asociado**: riesgo 2 (limitaciones de XInput) — mitigado declarándolas en la UI.

## Verificación

- `deny.toml` → `[bans]` con `sdl2`, `sdl3` y `libusb-sys` denegados.
- Revisión de dependencias en cada fase (ADR requerido para cualquier dependencia nueva).
