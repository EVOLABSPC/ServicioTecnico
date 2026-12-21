# Reglas de veredicto

Especificación de cómo se decide el estado de una prueba y del diagnóstico global (Módulo G).
Implementación prevista: `evo-diagnostics` (fases 3–6) y `evo-app` (agregación en Fase 6).

> **Estado en Fase 0**: documento de diseño. No hay implementación ni resultados reales.

## Estados por prueba

| Estado | Significado | Cuándo se emite |
| --- | --- | --- |
| `Ok` | Se midió y no se detectó anomalía **con evidencia suficiente** | Todas las reglas aplicables pasan y `validity = Sufficient` |
| `Anomaly` | Hecho observable incompatible con funcionamiento normal | Solo reglas sin umbral de modelo (`signal-v0`), con evidencia suficiente |
| `NeedsReview` | Hay algo que el técnico debe valorar, o la evidencia no permite concluir | Umbral de modelo superado, evidencia insuficiente, versión no calibrada |
| `Unavailable` | La prueba no se puede hacer en este dispositivo/canal | P. ej. gatillo digital en Trigger Lab, touchpad inexistente |
| `Unsupported` | El dispositivo no está soportado por esta versión | Entrada `unsupported` en el registro |

## Reglas duras (no negociables)

1. `validity = Insufficient` ⇒ **el estado nunca puede ser `Ok` ni `Anomaly`**. Se degrada a
   `NeedsReview`.
2. Un umbral **no calibrado** solo puede producir `NeedsReview` (ADR-0006).
3. `Anomaly` exige: evidencia suficiente **y** una regla sin umbral de modelo que se haya
   disparado.
4. Si la prueba se interrumpió (`run_state = Interrupted`), el estado es `NeedsReview` con
   `run_state` visible; lo medido se conserva y se informa.
5. Si el adaptador no soporta la capacidad, es `Unavailable`, nunca `Ok` por omisión.

## Tabla de verdad del resultado global (Módulo G)

Precedencia: **Anomalía > Requiere revisión > Correcto**, con "Parcial" cuando falta cobertura.

| Pruebas aplicables | ¿Todas con evidencia suficiente? | Global |
| --- | --- | --- |
| Ninguna aplicable | — | `Incompleto` (no se puede diagnosticar) |
| Alguna `Anomaly` | sí | `Anomalia detectada` |
| Alguna `Anomaly` con evidencia insuficiente | no | `Requiere revisión` + aviso de que la anomalía no está confirmada |
| Ninguna `Anomaly`, alguna `NeedsReview` | cualquiera | `Requiere revisión` |
| Todas `Ok` | **sí** | `Correcto` |
| Todas `Ok` pero falta alguna obligatoria | no | `Parcial` |
| Todas `Unavailable`/`Unsupported` | — | `No evaluable` |
| Cualquier caso con `Interrupted` en una obligatoria | — | `Parcial` |

Notas:

- "Correcto" exige que **todas las pruebas aplicables** estén `Ok` **y** con evidencia suficiente,
  incluidas las obligatorias del plan.
- Si falta una prueba obligatoria (no ejecutada), el global es `Parcial` aunque el resto esté
  perfecto.
- El informe siempre incluye la **cobertura** (qué se probó, qué no y por qué).

## Redacción obligatoria

- Base: "Se midió X sobre N muestras en T s (versión de umbral `sticks-v0`)."
- Cuando no hay anomalía: "No se detectaron anomalías en N muestras." Nunca "todo correcto de
  forma definitiva".
- Cuando hay anomalía: describir el hecho ("se observaron 4 huecos de señal en 10 s"), no la causa
  ("el cable está roto").
- Advertencia de alcance en todo informe: qué no puede afirmar la herramienta (latencia física,
  autenticidad) y qué no se probó.

## Ejemplos de cálculo (correctos por diseño)

**Ejemplo 1** — Stick con centro desviado 4.1 %, 1850 muestras, sin pérdidas, umbral no calibrado:

- `d = 0.041 ≥ 0.03` ⇒ regla de revisión disparada
- `validity = Sufficient`, `thresholds_version = sticks-v0` (sin calibrar)
- Resultado: `NeedsReview`, finding: "desviación de centro de 4.1 % sobre 1850 muestras en 3.2 s"

**Ejemplo 2** — Misma captura pero con 60 pérdidas del recorder:

- `validity = Insufficient`
- Resultado: `NeedsReview` con finding "evidencia insuficiente: 60 muestras perdidas de 1850".
  La desviación se reporta como medición, no como veredicto.

**Ejemplo 3** — Mando que repite exactamente el mismo `raw_report` durante 2 s mientras el técnico
mueve el stick:

- Regla `reporte congelado` (anomalía inequívoca) con `validity = Sufficient`
- Resultado: `Anomaly`, finding con el número de reportes idénticos consecutivos y la duración.
