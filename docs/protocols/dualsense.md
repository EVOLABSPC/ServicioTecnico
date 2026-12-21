# Protocolo — DualSense y DualSense Edge

- **Adaptador**: `dualsense` (`054C:0CE6`, Edge `054C:0DF2` — semillas sin verificar)
- **Fase de implementación**: Fase 1 (lectura), Fase 5 (salida: rumble/LED básico y, si hay
  evidencia, gatillos adaptativos NO — ver abajo)
- **Canales**: USB soportado en v1 · Bluetooth **identificado pero no soportado** en v1

> ## Estado de verificación: NINGUNO
> Documento redactado en Fase 0 **sin capturas reales**. Todo offset es una hipótesis a
> confirmar con `evo-capture` sobre hardware físico antes de usar el adaptador en producción.

## Estructura esperada (a confirmar)

| Canal | Report ID esperado | Longitud | Nota |
| --- | --- | --- | --- |
| USB | `0x01` | 64 bytes | Estado completo |
| Bluetooth | `0x31` | ~78 bytes | Cabecera distinta; **no soportado en v1** |

## Campos previstos (offsets sobre el reporte USB, a confirmar)

| Offset | Campo | Observación |
| --- | --- | --- |
| 0 | Report ID (`0x01`) | |
| 1–4 | Sticks L/R | LX, LY, RX, RY (0–255) |
| 5–6 | Gatillos L2/R2 | Analógicos 0–255 |
| 7 | Contador de secuencia | Base para detectar reportes congelados |
| 8 | Botones 1 | Cruceta + △ ○ ✕ □ |
| 9 | Botones 2 | L1, R1, L2, R2, Create, Options, L3, R3 |
| 10 | Botones 3 | PS, touchpad (clic), mute |
| … | Touchpad, IMU, batería | Solo si se confirman |

## Capacidades previstas

- Botones: cruceta, △ ○ ✕ □, L1/R1, L2/R2 (digital), L3/R3, Create, Options, PS, touchpad (clic),
  **mute** (si se confirma).
- Gatillos **analógicos** L2/R2 (los mismos bytes que el botón digital).
- Vibración: dos motores de alta frecuencia (voz de bobina) — a confirmar por motor e intensidad.
- Touchpad de 2 puntos, IMU, batería: a confirmar.
- **DualSense Edge**: botones traseros (paddles), FN, perfiles. Solo se declaran si se observan en
  capturas reales; no se inventan nombres ni posiciones.

## Gatillos adaptativos — decisión explícita

El DualSense permite efectos de resistencia en los gatillos mediante reportes de salida complejos.
**En v1 no se implementan**: son escrituras de estado avanzado, con riesgo de dejar el mando en un
modo raro y sin documentación oficial estable. Si en el futuro se abordan, exigirán:

1. Documentación de los bytes exactos con fuente citable.
2. ADR propio, ampliación de la lista blanca y `max_duration_ms`.
3. Restauración garantizada al estado neutro al desconectar/cerrar/panickear.
4. Evidencia física de que el mando queda en estado normal.

Por ahora, la UI no muestra ninguna opción de gatillo adaptativo: **no implementado**, y se dice
como tal.

## Escritura (Fase 5) — lista blanca prevista

| Comando | Estado |
| --- | --- |
| `rumble` (dos motores) | A confirmar con captura del reporte de salida |
| `rumble.stop` | Obligatorio (watchdog, desconexión, cierre, pánico) |
| `led.basic` | Opcional |
| Gatillos adaptativos | **Prohibido en v1** |

## Riesgos específicos

- El reporte de entrada del DualSense es más largo y con cabecera distinta en Bluetooth: si el
  parser confunde longitudes, puede leer basura. De ahí la regla de validar **longitud mínima** y
  descartar el reporte (con contador de descartes) en lugar de reinterpretarlo.
- Existen variantes con firmware distinto: las capacidades se derivan del descriptor y de la
  longitud observada, no de una tabla fija por VID/PID.

## Fuentes y licencias

| Fuente | Licencia | Uso |
| --- | --- | --- |
| SDL — <https://github.com/libsdl-org/SDL> (`hidapi/`) | Zlib | Contraste de layout de reportes |
| `nondebug/dualsense` — <https://github.com/nondebug/dualsense> | Verificar en el repositorio antes de usar | Contraste de offsets |
| HID 1.11 (USB-IF) | Especificación pública | Descriptor y unidades |

Se verificará la licencia de cada fuente **antes** de usarla como contraste y se anotará aquí. No
se copia código; solo hechos.
