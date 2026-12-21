# Protocolo — DualShock 4 (DS4)

- **Adaptador**: `ds4` (v1 `054C:05C4`, v2 `054C:09CC` — semillas sin verificar)
- **Fase de implementación**: Fase 1 (lectura), Fase 5 (salida: rumble y LED básico)
- **Canales**: USB soportado en v1 · Bluetooth **identificado pero no soportado** en v1

> ## Estado de verificación: NINGUNO
> Este documento se redacta en la Fase 0 **antes** de tener capturas reales. Los offsets y
> significados de abajo provienen de documentación pública de terceros (citada al final) y
> **deben confirmarse con capturas de `evo-capture` sobre un DS4 físico** antes de declarar el
> adaptador como `pending_validation` o `implemented`. Cualquier número no confirmado es una
> hipótesis de trabajo, no un hecho del producto.

## Estructura esperada de los reportes de entrada (a confirmar)

| Canal | Report ID esperado | Longitud | Nota |
| --- | --- | --- | --- |
| USB | `0x01` | 64 bytes | Formato completo con sticks, gatillos analógicos y touchpad |
| Bluetooth | `0x11` | 78 bytes | Mismo contenido desplazado **+2 bytes** respecto al de USB |

Regla de implementación: el parser **no** asume el desplazamiento por canal de forma implícita;
recibe el canal (`ConnectionKind`) como parámetro y lo aplica explícitamente, con límites
verificados en cada acceso.

## Campos previstos (offsets sobre el reporte de USB, a confirmar)

| Offset | Campo | Tipo | Observación |
| --- | --- | --- | --- |
| 0 | Report ID | `u8` | `0x01` |
| 1–4 | Sticks | `u8` ×4 | LX, LY, RX, RY; rango 0–255, centro teórico 128 |
| 5 | Botones 1 | `u8` | Cruceta en nibble bajo, □ ○ ✕ △ en nibble alto |
| 6 | Botones 2 | `u8` | L1, R1, L2, R2, Share, Options, L3, R3 |
| 7 | Botones 3 | `u8` | PS y touchpad (como botón) |
| 8–9 | Gatillos analógicos | `u8` ×2 | L2, R2; rango 0–255 |
| 10–11 | Timestamp del dispositivo | `u16` | Solo referencia: **no** se usa para medir tiempos |
| 12 | Contador de reportes | `u8` | Útil para detectar reportes congelados |
| 13–… | IMU, batería, touch | — | Se declaran como capacidad **solo si se confirman** |

Los tiempos de todo cálculo usan el timestamp del host (QPC), nunca el del dispositivo.

## Capacidades que se declararán si se confirman

- Botones: cruceta (4 + diagonales), □ ○ ✕ △, L1, R1, L2, R2, L3, R3, Share, Options, PS,
  touchpad (clic).
- Ejes: sticks L/R analógicos; gatillos L2/R2 analógicos.
- Vibración: dos motores (izquierdo/derecho). Intensidad 0–255 por motor, probablemente
  proporcional — a verificar.
- Touchpad: 2 puntos de contacto (posición + activo), si se confirma el mapa.
- Batería: nivel y estado de carga, si se confirma.
- Limitación declarada: "Por USB. Bluetooth no soportado en esta versión".

## Escritura (Fase 5) — lista blanca prevista

| Comando | Candidato de payload | Estado |
| --- | --- | --- |
| `rumble` | Output report con bytes de motor izquierdo/derecho | A confirmar con captura del reporte de salida usado por otro cliente |
| `rumble.stop` | motores a 0 | A confirmar |
| `led.basic` | Color RGB simple | Opcional; solo si se documenta |
| Handshake de activación | — | **No previsto** para USB |

Todo comando exige: bytes exactos documentados, `max_duration_ms`, y test que enumerá los bytes
emitidos (Fase 5). Prohibido: calibración, firmware, MAC.

## Riesgos específicos

- **Clones**: muchos mandos genéricos declaran `054C:09CC`. Se mostrará "identificado por VID/PID,
  no verificado como original".
- **Steam Input / DS4Windows**: pueden ocultar o reconfigurar el mando. Si la apertura falla, el
  mensaje debe nombrarlos.
- **Dos interfaces HID**: el DS4 puede exponer más de una interfaz; hay que elegir la de juego
  (usage page 1, usage 5) y registrar la elección.

## Fuentes y licencias

| Fuente | Licencia | Uso |
| --- | --- | --- |
| `ds4drv` — <https://github.com/chrippa/ds4drv> | MIT | Contraste de offsets del reporte de entrada y de los comandos de salida |
| SDL — <https://github.com/libsdl-org/SDL> (`src/joystick/hidapi/`) | Zlib | Contraste de la variante Bluetooth y del desplazamiento de bytes |
| Documentación de HID 1.11 (USB-IF) | Especificación pública | Reglas de parseo del descriptor |

**No se copia código** de ninguna de estas fuentes: solo se extraen hechos documentados
(offsets, identificadores) y se reimplementan. Las fuentes GPL (p. ej. el driver
`hid-playstation` del kernel de Linux) **no** se usan como referencia de código.
