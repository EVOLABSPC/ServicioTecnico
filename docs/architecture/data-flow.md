# Flujo de datos

## Camino caliente (lectura en vivo)

```
[timeout 10 ms]
evo-hal::session  ──read()-> bytes crudos + t_host_ns (QPC)
        │
        ├─► RawReport { device_id, seq, t_host_ns, bytes }
        │
evo-protocols::*  ──parse()──► RawInputState { botones, ejes crudos, gatillos, … }
        │
evo-signal        ──normalize()──► InputFrame { …, axes[n].raw, .norm }
        │
evo-app::FrameHub
        ├─► último estado  ──coalescido ≤60 Hz──► Tauri Channel ──► UI
        ├─► Recorder (cola acotada, contador de pérdidas) ──► evo-diagnostics
        └─► ReportMetrics (Hz, jitter, huecos) ──► UI (telemetría)
```

**Invariantes:**

- El valor crudo (`raw`, `raw_min`, `raw_max`) viaja siempre junto al normalizado. La UI puede
  mostrarlo; nunca lo sustituye.
- `t_host_ns` es monótono (QPC/`Instant`). El reloj de pared solo se usa al abrir una sesión y
  al escribir en la base de datos.
- La UI **nunca** calcula la frecuencia de reporte. La mide `evo-app` sobre las muestras
  nativas; la interfaz solo la presenta.
- La coalescencia ≤60 Hz afecta **solo** a la presentación. Ningún análisis se hace sobre
  frames coalescidos.

## Camino de prueba (diagnóstico)

```
evo-diagnostics::Plan  (derivado de Capabilities)
        │  instrucciones al técnico
        ▼
   Fase de captura  ──► Recorder SIN pérdidas (frecuencia nativa)
        │                   └─ contador de pérdidas > 0 ⇒ evidencia Insuficiente
        ▼
   Cálculo de métricas (evo-signal)  ──► Measurements
        │
   Reglas de veredicto (umbrales versionados) ──► TestResult
        │
   evo-app::DiagnosticService ──► evo-storage (persistencia, Fase 7)
                              └─► evo-reports (PDF, Fase 7)
```

Si el dispositivo se desconecta durante la captura: el hilo de lectura termina, el evento
llega a `evo-app`, la prueba pasa a `run_state = Interrupted` **conservando** las muestras ya
capturadas, y el asistente lo refleja ("Interrumpida"). Nunca se descarta lo medido.

## Reglas de evidencia

| Situación | Efecto |
| --- | --- |
| Muestras insuficientes (`<` mínimo del perfil) | `validity = Insufficient` ⇒ `NeedsReview` |
| Pérdidas del recorder `> 0` | `validity = Insufficient` ⇒ `NeedsReview` |
| Cobertura de circularidad `< 90 %` de sectores | `NeedsReview` (no se evalúa circularidad) |
| Desconexión durante la prueba | `run_state = Interrupted`; se conserva lo medido |
| Todo correcto y evidencia suficiente | `Ok` (redacción: "no se detectaron anomalías en N muestras") |

## Frontera con la interfaz

| Sale del backend | Forma |
| --- | --- |
| Último estado del dispositivo | DTO coalescido (≤60 Hz), sin arrays grandes |
| Series para gráficas | Lotes decimados explícitos (con el factor de decimación indicado) |
| Resultados de prueba | `TestResult` completo con mediciones, hallazgos y evidencia |
| Errores | Código tipado + mensaje accionable en español |

Nada de lo que la UI muestra procede de cálculos hechos en React: la interfaz solo formatea.
