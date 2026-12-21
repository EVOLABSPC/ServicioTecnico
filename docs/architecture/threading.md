# Modelo de hilos y tiempo

## Hilos

| Hilo | Cantidad | Función | Bloqueante | Notas |
| --- | --- | --- | --- | --- |
| UI (WebView) | 1 | React | no | Recibe estado coalescido ≤60 Hz |
| Tauri main | 1 | Bucle de eventos, IPC | no | Nunca hace E/S de dispositivo |
| Enumerador/hotplug | 1 | `CM_Register_Notification` + reenumeración de respaldo (~2 s) | sí (espera) | Emite eventos de conexión con debounce |
| Lectura HID | 1 por dispositivo | `hid_read_timeout` (10–50 ms) | sí | Termina limpio al desconectar |
| Sondeo XInput | 1 | Consulta con `dwPacketNumber` | no (duerme) | Slots conectados a ~250 Hz; desconectados a ~1 Hz |
| Análisis de prueba | 1 por prueba activa | Consume del Recorder, calcula métricas | no | Nunca en el hilo de lectura |
| Persistencia | 1 (o pool acotado) | SQLite | sí | Transacción por escritura de sesión |

Reglas:

1. **Nada de `async` en la capa de hardware.** Los hilos del sistema son suficientes y
   predecibles.
2. Un solo dueño por dispositivo: el hilo de lectura es el único que toca el handle.
3. Los canales entre hilos son `crossbeam-channel` con capacidad **acotada**. Una cola
   infinita es una fuga de memoria esperando a ocurrir.
4. El cierre de la app señaliza a todos los hilos (canal de parada), espera con `join()` un
   tiempo acotado y, si un hilo no responde, lo registra en el log antes de matar el proceso.
5. La vibración tiene un hilo propio con watchdog: si no llega confirmación de renovación
   dentro del máximo de pulso, escribe "motores a 0" (§5).

## Tiempo

- **QPC / `Instant`** para todo: `t_host_ns` de cada reporte, duraciones, intervalos,
  regresiones, jitter, watchdog.
- **Reloj de pared** (`SystemTime`) solo para: fecha de sesión, fecha de informe, marcas en
  `audit_log` y cabecera de los volcados de `evo-probe`.
- Nunca se mezclan: un cálculo de duración con reloj de pared sería incorrecto (saltos de NTP,
  cambios de hora).

## Temporizadores

- En los hilos de sondeo (XInput) se solicita **temporizador de alta resolución**
  (`timeBeginPeriod(1)`) al entrar y se libera (`timeEndPeriod(1)`) al salir, con un guard
  para que no se quede activo si el hilo entra en pánico.
- Los `sleep` de sondeo son de duración fija y compensan el trabajo hecho, para no derivar a
  la baja.

## Desconexión (requisito de robustez)

Secuencia obligatoria cuando el sistema informa de la retirada de un dispositivo:

1. El hilo de lectura deja de leer (timeout de lectura expira o `read` falla).
2. Se envía "motores a 0" si la vibración estaba activa y se espera confirmación acotada.
3. Se cierra el handle (`Drop`) y se verifica que no queda ninguna referencia.
4. `FrameHub` marca la sesión como cerrada y emite evento a la UI.
5. Las pruebas en curso pasan a `Interrupted` conservando sus muestras.
6. Se registra el evento de conexión con hora y detalle de error (si lo hubo).

Criterio medible: desconexión detectada en **≤ 2 s**, sin cuelgue, sin pánico y sin fugas de
handles (verificado en la Fase 1 con soak de 30 min).

## Presupuesto de CPU (objetivo §13, a medir en Fase 8)

- Hilo de lectura: coste dominado por la espera bloqueante; presupuesto de parseo pequeño por
  reporte (a medir con `criterion`).
- Sondeo XInput: despertar a ~250 Hz con trabajo trivial; slots vacíos a 1 Hz.
- UI: sin re-render por frame; mutación directa de refs en `requestAnimationFrame`.
- Objetivo: **< 3 % de un núcleo** en el backend con 1 mando a frecuencia nativa y **< 60 MB**
  de memoria residente.
