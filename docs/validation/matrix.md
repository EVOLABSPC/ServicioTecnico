# Matriz de validación y compatibilidad

Estado **real** a fecha de Fase 0 (2026-12-21). Esta matriz se actualiza al final de cada fase y
nunca se adelanta a la evidencia: una casilla en blanco significa "no validado", no "pendiente de
rellenar por el agente".

## Leyenda

- **✔ Validado físicamente (con evidencia)** — existe carpeta en `docs/validation/evidence/` y la
  entrada del registro puede ser `implemented`.
- **P Pendiente de validación física** — el adaptador existe, falta evidencia.
- **D Detectado** — se identifica por VID/PID; sin adaptador propio.
- **U No soportado** en esta versión.
- **– No evaluado** (sin hardware disponible para probarlo).

## Estado por dispositivo

| Dispositivo | VID:PID (semilla) | Registro | Vid/PID verificado | Descriptor obtenido | Lectura de botones/ejes | Diagnóstico | Vibración | Evidencia |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| DualShock 3 | 054C:0268 | D | – | – | – | – | – | – |
| DualShock 4 (v1) | 054C:05C4 | D | – | – | – | – | – | – |
| DualShock 4 (v2) | 054C:09CC | D | – | – | – | – | – | – |
| Adaptador inalámbrico DS4 | 054C:0BA0 | U | – | – | – | – | – | – |
| DualSense | 054C:0CE6 | D | – | – | – | – | – | – |
| DualSense Edge | 054C:0DF2 | D | – | – | – | – | – | – |
| Xbox 360 (cable) | 045E:028E | D | – | – | – | – | – | – |
| Xbox One (1697) | 045E:02D1 | D | – | – | – | – | – | – |
| Xbox One (1698) | 045E:02DD | D | – | – | – | – | – | – |
| Xbox One S | 045E:02EA | D | – | – | – | – | – | – |
| Xbox Series X\|S | 045E:0B12 | D | – | – | – | – | – | – |
| Joy-Con (L) | 057E:2006 | U | – | – | – | – | – | – |
| Joy-Con (R) | 057E:2007 | U | – | – | – | – | – | – |
| Switch Pro | 057E:2009 | D | – | – | – | – | – | – |
| Charging Grip | 057E:200E | D | – | – | – | – | – | – |

**Ningún dispositivo está en `implemented`.** Es correcto: no hay ni un adaptador escrito todavía.

## Estado por capacidad del producto

| Capacidad | Estado | Fase |
| --- | --- | --- |
| Detección HID / enumeración | Pendiente de ejecución humana (código de `evo-probe list` escrito) | 0/1 |
| Lectura de descriptor de reporte | Pendiente de compilación y validación física | 0/1 |
| Identificación por VID/PID + registro | No implementado | 1 |
| Hotplug con debounce | No implementado | 1 |
| Lectura en streaming (frames) | No implementado | 1 |
| Normalización con valor crudo | No implementado | 1 |
| Live Tester (UI) | No implementado | 2 |
| Analog Lab (drift, circularidad…) | No implementado | 3 |
| Button Lab | No implementado | 4 |
| Trigger Lab | No implementado | 4 |
| Vibration Lab | No implementado | 5 |
| Diagnóstico automático | No implementado | 6 |
| Historial SQLite | No implementado | 7 |
| Informe PDF + comparación | No implementado | 7 |
| API local | Solo contrato de diseño | 7/8 |

## Pruebas de robustez física (a ejecutar cuando exista motor)

| Prueba | Estado | Plantilla |
| --- | --- | --- |
| Desconectar durante lectura | No ejecutada | `templates/fase-1-motor-lectura.md` |
| Desconectar durante una prueba | No ejecutada | (fase 3/6) |
| Desconectar durante vibración | No ejecutada | (fase 5) |
| Reconectar | No ejecutada | `templates/fase-1-motor-lectura.md` |
| Dos mandos conectados | No ejecutada | `templates/fase-1-motor-lectura.md` |
| Mando con otra app abierta (Steam/DS4Windows) | No ejecutada | `templates/fase-1-motor-lectura.md` |
| Soak de 30 min | No ejecutada | `templates/fase-1-motor-lectura.md` |

## Cómo se actualiza esta matriz

1. El técnico ejecuta la plantilla correspondiente y guarda la evidencia.
2. Rellena la fila del dispositivo con ✔ y la ruta de la evidencia.
3. Actualiza `data/compat/registry.toml` (solo el humano promueve estados).
4. `cargo run -p xtask -- check-compat` debe pasar.
