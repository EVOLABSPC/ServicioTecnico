# Spike S5 — Streaming de frames a ≤ 60 Hz y rumble de gatillos

- **Estado**: **Decisión de diseño adoptada. Pendiente de medir CPU/fps reales en Windows.**
- **Fecha**: 2026-12-21
- **Fase**: 0

## Parte A — Enviar estado del mando a la UI sin quemar CPU

### Problema

Un DualSense por USB puede emitir del orden de 250–1000 reportes por segundo. Si cada reporte
provoca un `emit` de Tauri y un `setState` de React, la UI se convierte en el cuello de botella y
el objetivo "≥ 30 fps sin GPU con CPU < 3 %" (§13) se pierde.

### Decisión

1. **Un solo productor, un solo consumidor por ventana**: el backend mantiene el "último estado"
   en un `parking_lot::RwLock` (lectura barata) y un hilo de publicación lo envía a la UI a un
   máximo de **60 Hz** (temporizador con *deadline* absoluto, no acumulativo).
2. **`tauri::ipc::Channel` como transporte** (Tauri 2), no `emit` global: el canal es específico
   de la ventana y se puede cerrar limpiamente.
3. **Coalescencia, no muestreo**: si entre dos envíos llegaron 7 reportes, se envía el último
   (el estado ya incorpora los 7). El backend **sí** procesa todas las muestras a frecuencia
   nativa: la coalescencia afecta solo a la presentación.
4. **Nada de JSON por frame si se puede evitar**: el payload es un DTO plano y pequeño (bitset +
   arrays de ejes + contadores). Se medirá el coste; si es alto, se valorará un esquema binario
   (bytes + decodificación en el worker de la UI) — **sin** romper la regla de no calcular
   métricas en React.
5. **Gráficas**: nunca se envían series completas por frame. Se envían lotes decimados con el
   factor de decimación explícito, bajo demanda de la vista que los necesita.
6. **Dibujo**: el Live Tester mutará refs del DOM/SVG y dibujará en canvas dentro de
   `requestAnimationFrame`; React no re-renderiza a 60 Hz (Fase 2).

### Verificación pendiente (procedimiento)

En la máquina de referencia (sin GPU dedicada), con un mando real conectado:

1. Con la vista Live Tester abierta y el mando en reposo, medir CPU del proceso (Administrador de
   tareas / Process Explorer) durante 60 s. Objetivo: CPU total < 3 % de un núcleo.
2. Mover sticks y pulsar botones de forma continua 60 s: medir fps con el contador interno de
   desarrollo y CPU. Objetivo: ≥ 30 fps sostenidos (deseable 60).
3. Medir el tamaño del payload por frame (log temporal) y el tiempo de serialización.
4. Medir el arranque a ventana usable: objetivo < 3 s.
5. Registrar los números en `docs/progress/phase-2-report.md`, cumplan o no.

## Parte B — `Windows.Gaming.Input` para rumble de gatillos

### Hecho documentado

`Windows.Gaming.Input.GamepadVibration` expone cuatro motores: `LeftMotor`, `RightMotor`,
`LeftTrigger`, `RightTrigger` (documentación pública de Microsoft: <https://learn.microsoft.com/en-us/uwp/api/windows.gaming.input.gamepadvibration>).
XInput, en cambio, solo permite controlar los dos motores principales.

### Decisión

- **Se mantiene como candidato para la Fase 5**, exclusivamente para el **rumble de gatillo** en
  mandos Xbox One/Series, porque XInput no puede y la lista blanca de escritura HID para esos
  mandos no está documentada.
- Requiere WinRT (feature del crate `windows`), así que **exige su propio ADR antes de
  implementarse** (§7: "WinRT solo si el spike S5 lo justifica"). Este spike justifica
  *considerarlo*, no adoptarlo.
- Criterios para adoptarlo en Fase 5: (a) funciona con el mando real del taller; (b) no interfiere
  con la lectura por XInput; (c) el watchdog y la auto-parada de §5 se pueden aplicar igual
  (comprobar que `GamepadVibration` se puede poner a cero siempre); (d) no abre superficie de red
  ni telemetría.
- Si no se cumple, el rumble de gatillo se declara **"no disponible en este canal"** y el
  Vibration Lab lo muestra como tal. Nunca se simula.

## Riesgos relacionados

11 (UI lenta sin GPU), 2 (límites de XInput), 9 (jitter de temporizador).
