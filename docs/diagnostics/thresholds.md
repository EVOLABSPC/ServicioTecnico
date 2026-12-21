# Umbrales de diagnóstico (perfiles versionados)

> **AVISO**: los valores de este documento son **puntos de partida provisionales**, no verdades
> científicas. Se calibran en las fases 3 y 4 con mediciones reales de mandos **sanos**. Mientras
> un umbral no esté calibrado, la regla que lo usa **solo puede emitir "Requiere revisión"**,
> nunca "Anomalía" (§9, ADR-0006).

## Por qué existen versiones

Un informe de hace seis meses debe poder explicarse con los umbrales que se usaron entonces. Por
eso:

- cada perfil tiene un identificador de versión (`sticks-v0`, `buttons-v0`, …);
- el `TestResult` guarda `thresholds_version`;
- cambiar un valor exige: nueva versión del perfil, justificación con datos reales, entrada en
  `CHANGELOG.md` y revisión humana.

## Perfil `sticks-v0` — PROVISIONAL (sin calibrar)

| Umbral | Valor v0 | Estado | Regla asociada |
| --- | --- | --- | --- |
| Muestras mínimas por captura | 200 | Provisional | Evidencia suficiente |
| Duración mínima (reposo) | 3 000 ms | Provisional | Evidencia suficiente |
| Cobertura mínima de sectores (circularidad) | 0.90 | Provisional | Evidencia suficiente |
| Desviación de centro (revisión) | ≥ 0.03 de escala completa | Provisional (§9) | `NeedsReview` |
| Ruido σ (revisión) | ≥ 0.01 de escala completa | Provisional (§9) | `NeedsReview` |
| Banda de reposo | `±3σ` medido, mínimo 0.02 | Provisional | Zona muerta / retorno |
| Hueco de señal | `Δt > 3 × mediana(Δt)` | Provisional | Interrupciones |
| Pérdidas del recorder | > 0 | Fijo por diseño | Evidencia insuficiente |
| Error de circularidad (revisión) | ≥ 0.10 | **Sin fuente**: no se usa todavía | — |
| Saltos de señal (anomalía) | ≥ 0.5 en una muestra durante barrido lento | **Sin fuente** | — |

Las dos últimas filas están deliberadamente **vacías de efecto**: no hay base para fijarlas y no se
inventan. Se calibrarán con datos reales.

## Perfil `buttons-v0` — PROVISIONAL (sin calibrar)

| Umbral | Valor v0 | Estado | Regla |
| --- | --- | --- | --- |
| Rebote sospechoso | intervalo liberar→pulsar < 20 ms | Provisional (§9) | `NeedsReview` |
| Pulsaciones mínimas por botón | 10 | Provisional (protocolo de prueba) | Evidencia suficiente |
| Ventana de reposo (involuntarias) | 2 000 ms | Provisional | Evidencia suficiente |
| Pulsación larga | > 500 ms | Provisional | Clasificación, no veredicto |

## Perfil `triggers-v0` — PROVISIONAL (sin calibrar)

| Umbral | Valor v0 | Estado |
| --- | --- | --- |
| Recorridos completos mínimos | 3 | Provisional (protocolo) |
| Cobertura mínima del rango | 0.90 | Provisional |
| Reposo máximo admitido | 0.02 | **Sin fuente** (no produce veredicto) |
| Histéresis (revisión) | ≥ 0.05 | **Sin fuente** (no produce veredicto) |

## Perfil `signal-v0` — reglas **sin** umbral de modelo

Estas sí pueden producir `Anomaly` con evidencia suficiente, porque describen hechos observables,
no comparaciones con una referencia calibrada:

| Regla | Condición | Estado permitido |
| --- | --- | --- |
| Reporte congelado | mismo `raw_report` repetido ≥ N veces con el técnico moviendo el mando | `Anomaly` |
| Huecos repetidos | ≥ 3 huecos de señal en una captura de 10 s | `Anomaly` |
| Valor atascado en extremo | `|norm| ≥ 0.98` constante ≥ 1 s con instrucción de mover el stick | `Anomaly` |
| Pérdida de conexión durante la prueba | `run_state = Interrupted` | `NeedsReview` (nunca `Ok`) |
| Latencia física | **no medible** | prohibido emitir veredicto |

`N` del reporte congelado queda **sin fijar** hasta calibrar: en v0 la regla solo puede emitir
`NeedsReview`.

## Proceso de calibración (fases 3 y 4)

1. Grabar con el taller: **≥ 3 repeticiones por stick** en **≥ 1 mando sano por familia** (DS4,
   DualSense, Xbox, Switch Pro si hay).
2. Grabar además un mando **con falla conocida**, si el taller dispone de uno.
3. Calcular la distribución de cada métrica en los mandos sanos (p50, p95, p99).
4. Proponer `sticks-v1` con umbrales derivados de esa distribución (no de intuiciones).
5. **Aprobación humana** antes de convertir cualquier regla en "puede emitir Anomalía".
6. Registrar la tabla final, la fecha, el número de mandos y el técnico responsable.

## Reglas de honestidad al redactar

- "Se midió una desviación de centro de 4.1 % sobre 1 850 muestras en 3.2 s" ✅
- "El stick está roto" ❌
- "No se detectaron fallos en 12 pulsaciones" ✅
- "El botón está perfecto" ❌
