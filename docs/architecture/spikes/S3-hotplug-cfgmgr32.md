# Spike S3 — Hotplug con `CM_Register_Notification` sin ventana

- **Estado**: **Resuelto por diseño. Pendiente de ejecución humana para confirmar latencia y rebotes.**
- **Fecha**: 2026-12-21
- **Fase**: 0

## Pregunta

¿Se puede detectar la conexión/desconexión de un mando sin una ventana ni un bucle de mensajes,
y con una latencia compatible con el objetivo de ≤ 2 s (§13)?

## Hallazgos de la revisión de documentación

- `CM_Register_Notification` (CfgMgr32) permite registrar una **función de callback** que el
  sistema invoca ante eventos de interfaz de dispositivo. No requiere una `HWND` ni un bucle de
  mensajes: el contexto es un puntero libre que se devuelve en cada notificación. Fuente:
  <https://learn.microsoft.com/en-us/windows/win32/api/cfgmgr32/nf-cfgmgr32-cm_register_notification>
  (documentación pública de Microsoft; sin código copiado).
- El callback se ejecuta en un hilo del sistema con restricciones: **no** se debe hacer trabajo
  pesado dentro. Hay que encolar y salir.
- Los eventos de PnP pueden llegar duplicados o en ráfaga (retirada y reinserción del mismo
  hub/energía). Sin debounce se producen "conexiones fantasma" (riesgo 12).

## Decisión

1. **Notificación**: `CM_Register_Notification` con un callback mínimo que envía un mensaje por
   un `crossbeam-channel` acotado y vuelve inmediatamente. Nada de enumerar dentro del callback.
2. **Reenumeración de respaldo** cada ~2 s en el hilo de enumeración: si una notificación se
   pierde (o si el sistema no la emite en algún escenario), la reenumeración completa mantiene el
   estado correcto. Coste despreciable (enumeración HID de decenas de dispositivos).
3. **Debounce de 300 ms** por `DeviceId`: un evento repetido dentro de la ventana se colapsa. La
   intención es que la UI no parpadee y que no se reinicien sesiones de lectura por nada.
4. **Deduplicación por identidad**: la clave es `(VID, PID, ruta de dispositivo, interfaz)`. Un
   cambio de ruta es una desconexión + conexión nuevas (y un evento de historial distinto).
5. **El callback no toca el dispositivo**: solo informa de que "algo cambió".
6. **Cierre limpio**: al terminar la aplicación se llama a `CM_Unregister_Notification` y se
   espera al hilo de enumeración con `join()` acotado.

## Por qué no se usan alternativas

- **`WM_DEVICECHANGE`**: exige una ventana (o un HWND oculto) y un bucle de mensajes; además
  informa de volúmenes/clases y no de interfaces concretas. Contradice ADR-0002.
- **Sondeo puro** (sin notificaciones): latencia de hasta 2 s garantizada y CPU constante. Se
  mantiene solo como respaldo.
- **`RegisterDeviceNotification` + ventana oculta**: mismo problema que `WM_DEVICECHANGE` y
  añade una ventana fantasma a la app.

## Procedimiento de ejecución humana (Windows 11)

1. Con la aplicación (Fase 1) en marcha y `evo-probe monitor` activo, **conecta** un mando:
   mide con cronómetro el tiempo hasta que aparece en la interfaz. Objetivo: **≤ 2 s**.
2. **Desconéctalo** durante la lectura: el hilo debe terminar sin cuelgue, sin pánico y sin
   fugas (comprobar con el Administrador de tareas: handles estables tras 20 ciclos).
3. Repite conectando/desconectando **20 veces seguidas**: no debe aparecer ninguna conexión
   fantasma ni duplicados en el registro de eventos.
4. Conecta **dos mandos** simultáneamente y desconecta uno: el otro debe seguir leyendo sin
   interrupción.
5. Suspende y reanuda el equipo con el mando conectado: el estado debe converger al real en ≤ 2 s
   después de reanudar.

### Criterios de aceptación

- [ ] Latencia de detección medida ≤ 2 s (conexión y desconexión).
- [ ] 20 ciclos sin conexiones fantasma ni fugas de handles.
- [ ] Dos mandos simultáneos, uno desconectado, el otro sin interrupción.
- [ ] Reanudación tras suspensión converge al estado real.

## Riesgos relacionados

12 (hotplug inestable) y 20/21 del entorno de desarrollo. Estado: **mitigado por diseño**;
confirmación física pendiente.
