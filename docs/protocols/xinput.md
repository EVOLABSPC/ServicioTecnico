# Protocolo — XInput

- **Adaptador**: `xinput`
- **Fase de implementación**: Fase 1 (lectura); Fase 5 (vibración con `XInputSetState`)
- **Fuente principal**: documentación oficial de Microsoft
  - `XINPUT_GAMEPAD`: <https://learn.microsoft.com/en-us/windows/win32/api/xinput/ns-xinput-xinput_gamepad>
  - `XINPUT_STATE` y `XInputGetState`: <https://learn.microsoft.com/en-us/windows/win32/api/xinput/nf-xinput-xinputgetstate>
  - `XInputSetState` (vibración): <https://learn.microsoft.com/en-us/windows/win32/api/xinput/nf-xinput-xinputsetstate>
  - Licencia: documentación de Microsoft (se usan hechos de la API, no se copia código).

## Modelo de lectura

XInput es **sondeo**, no flujo de bytes:

1. `XInputGetState(dwUserIndex, &state)` para los 4 slots (0–3).
2. `state.dwPacketNumber` cambia cuando cambia el estado del mando ⇒ base para detectar novedad
   sin procesar estado idéntico.
3. Slots conectados: sondeo a ~250 Hz. Slots **desconectados**: ~1 Hz (consultarlos es costoso;
   ver `docs/architecture/threading.md`).
4. La resolución temporal efectiva queda limitada por el ciclo de sondeo: **se declara en
   `Capabilities.limitations`** y nunca se atribuye al mando (riesgo 8).

## Mapeo de datos (según la documentación de `XINPUT_GAMEPAD`)

| Campo | Tipo | Notas |
| --- | --- | --- |
| `wButtons` | bitfield 16 bits | DPAD_UP/DOWN/LEFT/RIGHT, START, BACK, LEFT_THUMB, RIGHT_THUMB, LEFT_SHOULDER, RIGHT_SHOULDER, A, B, X, Y. **No hay bit para el botón Guide** en la API pública. |
| `bLeftTrigger` / `bRightTrigger` | `u8` | **8 bits** (0–255). Limitación del canal, no del mando. |
| `sThumbLX` / `sThumbLY` / `sThumbRX` / `sThumbRY` | `i16` | Rango −32768..32767; zona muerta del sistema aplicable si se pide (nosotros no la aplicamos: queremos el crudo). |

Conversión a `AxisSample`: `raw = sThumbLX as i32`, `raw_min = -32768`, `raw_max = 32767`, y
`norm` aplicando la convención X→derecha+ / Y→arriba+ (XInput ya entrega Y arriba positivo).

## Escritura (Fase 5)

| Comando | Payload | Lista blanca | Motivo |
| --- | --- | --- | --- |
| `rumble` | `XINPUT_VIBRATION { wLeftMotorSpeed, wRightMotorSpeed }` (0–65535) | **Sí** | Prueba de motores del Módulo F |
| `rumble.stop` | ambos a 0 | **Sí** | Watchdog / desconexión / cierre app |
| Cualquier otro | — | **No** | No hay más API |

`XInputSetState` sobre un mando desconectado devuelve error: se trata como "no disponible", no
como fallo del mando.

## Limitaciones que la UI debe mostrar

- Máximo 4 mandos, slots 0–3.
- Gatillos de 8 bits.
- Sin botón Guide por la API pública.
- Sin acceso a IMU, touchpad ni batería (según el modelo, puede haber interfaz HID que sí los
  exponga; se leerán por HID si se confirman con capturas).
- No informa VID/PID (ver spike S2).

## Vibración de gatillos

`Windows.Gaming.Input.GamepadVibration` expone `LeftTrigger` y `RightTrigger`. Su adopción está
condicionada al spike S5 y a un ADR propio en la Fase 5. Si no se adopta, la UI muestra "rumble de
gatillo: no disponible en este canal".

## Pruebas previstas

- Tests sintéticos del mapeo (bits → `LogicalButton`) etiquetados `synthetic`.
- Test real: `evo-probe monitor` con un mando Xbox (Fase 1).
