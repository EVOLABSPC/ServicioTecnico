# Protocolo — Switch Pro Controller (y Joy-Con)

- **Adaptador**: `switch_pro` (`057E:2009` — semilla sin verificar)
- **Otros dispositivos de la familia**: Joy-Con L/R (`2006`/`2007`, **`unsupported` en v1** por
  ser Bluetooth) y Charging Grip (`200E`, `detected`)
- **Estado previsto**: `detected`; `pending_validation` **solo** si hay mando físico para probar

> ## Estado de verificación: NINGUNO
> Documento redactado en Fase 0 con documentación pública de terceros, sin capturas. Ningún
> offset se considera hecho hasta confirmarlo con hardware real.

## Particularidad principal: hace falta un handshake

Por USB, el Switch Pro no emite el reporte completo de estado hasta que el host lo activa
(habitualmente con un output report que fija el **modo de reporte de entrada** y activa el envío
periódico). Esto tiene dos consecuencias:

1. **Requiere escritura**, luego debe estar en la lista blanca de §5 con justificación documentada
   y bytes exactos verificados.
2. Sin verificación física no se implementa: un handshake equivocado puede dejar el mando en un
   modo del que no salga hasta reconectarlo, y el técnico lo interpretaría como una avería.

## Estructura esperada (a confirmar)

| Aspecto | Referencia no verificada |
| --- | --- |
| Reporte de entrada completo por USB | Report ID distinto del de Bluetooth; contiene sticks, botones y estado de batería |
| Sticks | 12 bits por eje empaquetados en 3 bytes (formato habitual de la familia) |
| Gatillos | **ZL/ZR son digitales** en este mando (no analógicos) |
| Botones extra | Capture, Home, Plus, Minus |
| IMU | Acelerómetro y giroscopio presentes; se declaran solo si se confirman |
| Vibración | Motores de alta/baja frecuencia vía output report de rumble |

La consecuencia importante para el producto: **en el Trigger Lab, ZL/ZR no tendrán prueba
analógica**. `Capabilities` lo declara como gatillo digital y la UI muestra "prueba analógica no
disponible para este dispositivo", no un gatillo a cero que parecería roto.

## Joy-Con (L/R) — decisión ya tomada

- Se identifican por VID/PID y se declaran **`unsupported` en v1**: la conexión habitual es
  Bluetooth y el formato de reporte del Joy-Con suelto difiere del de Pro Controller.
- En el Charging Grip (USB) podrían leerse; queda en `detected` hasta tener evidencia.
- La UI debe decir "reconocido, no soportado en esta versión" en lugar de mostrar un dispositivo
  mudo sin explicación.

## Escritura (Fase 5) — lista blanca prevista

| Comando | Estado |
| --- | --- |
| `handshake.activate` (fijar modo de reporte) | **Condicionado** a evidencia física; bytes exactos documentados |
| `rumble` | Condicionado a lo anterior |
| `rumble.stop` | Obligatorio si hay rumble |
| `led.player` | Opcional; probablemente no en v1 |

## Riesgos específicos

- **Riesgo 4**: handshake obligatorio; Joy-Con en Bluetooth.
- Mandos clónicos de la familia que no responden al handshake: debe existir un **timeout** con
  mensaje claro ("no respondió a la activación") y el registro debe quedarse en `detected`, no
  `implemented`.

## Fuentes y licencias

| Fuente | Licencia | Uso |
| --- | --- | --- |
| `dekuNukem/Nintendo_Switch_Reverse_Engineering` — <https://github.com/dekuNukem/Nintendo_Switch_Reverse_Engineering> | MIT | Documentación de reportes, handshake y rumble |
| SDL (`hidapi/`) — <https://github.com/libsdl-org/SDL> | Zlib | Contraste de implementación |

Ambas son permisivas y compatibles (R12). Se usan como **documentación de hechos**; la
implementación es propia.

## Procedimiento para desbloquearlo (humano)

1. `evo-probe list` + `descriptor` con el mando por USB; archivar en `fixtures/probe/`.
2. Grabar con `evo-capture` 30 s por botón/eje (Fase 1).
3. Solo entonces escribir el adaptador y pasar la entrada a `pending_validation`.
4. Validación física completa en Fase 5 (incluye el handshake y el rumble con watchdog).
