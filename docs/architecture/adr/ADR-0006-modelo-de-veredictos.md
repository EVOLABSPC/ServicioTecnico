# ADR-0006 — Modelo de veredictos, evidencia y umbrales

- **Estado**: Aceptado (implementación en fases 3–6)
- **Fecha**: 2026-12-21
- **Fase**: 0

## Contexto

El valor del producto está en la frase "este mando tiene un problema en el stick derecho". Esa
frase puede arruinar la reputación del taller si es falsa. La diferencia entre una observación
útil y una acusación injusta está en tres cosas: **cuánta evidencia** hay, **qué umbral** se
aplicó y **cómo se redacta**.

## Decisión

### 1. Estructura del resultado

```rust
pub struct TestResult {
    pub test_id: String,
    pub test_version: u16,          // cambia si cambia el procedimiento
    pub thresholds_version: String, // p. ej. "sticks-v0"
    pub status: TestStatus,         // Ok | Anomaly | NeedsReview | Unavailable | Unsupported
    pub run_state: RunState,        // Completed | Interrupted | Aborted | Invalid
    pub measurements: Vec<Measurement>,
    pub findings: Vec<Finding>,
    pub evidence: Evidence,
    pub technician_confirmations: Vec<TechnicianConfirmation>,
}

pub struct Evidence {
    pub sample_count: u64,
    pub duration_ms: u64,
    pub dropped_frames: u64,
    pub validity: Validity,         // Sufficient | Insufficient
}
```

Cada `Measurement` lleva `threshold_ref` (identificador del umbral aplicado) para que el informe
pueda citar exactamente qué regla se usó y con qué versión.

### 2. Reglas duras

1. **Evidencia insuficiente ⇒ nunca categórico.** Si `validity == Insufficient` (muestras
   escasas, cobertura baja o `dropped_frames > 0`), el estado es `NeedsReview` o `Unavailable`,
   jamás `Ok` ni `Anomaly`.
2. **Umbral no calibrado ⇒ máximo `NeedsReview`.** Mientras un umbral dependa del modelo y no se
   haya calibrado con mandos sanos reales, solo puede producir "Requiere revisión".
3. **Excepción de anomalía inequívoca.** Reporte congelado, huecos repetidos, valores atascados
   en los extremos o pérdida de conexión durante la prueba **sí** pueden ser `Anomaly` con
   evidencia suficiente, porque no dependen de calibración: se observan directamente.
4. **Precedencia global.** `Anomaly > NeedsReview > Ok`; si faltan pruebas obligatorias, el
   resultado global es `Parcial`, nunca `Ok`.
5. **Redacción de observación.** Se escribe "Se midió X sobre N muestras en T s" o "No se
   detectaron fallos en N pulsaciones". Prohibido "el mando está defectuoso" y prohibido "el
   botón está perfecto".
6. **Confirmación humana es evidencia, no opinión del software.** La vibración y los fallos
   intermitentes se registran como `TechnicianConfirmation { question, answer, at }`; el sistema
   nunca deduce lo que solo se puede sentir.

### 3. Versionado de umbrales

- Los perfiles viven en `docs/diagnostics/thresholds.md` (documentación legible) y en código
  (estructura tipada), con el **mismo identificador de versión**.
- Cambiar un umbral exige: nueva versión del perfil, justificación con datos reales, entrada en
  el CHANGELOG y —si cambia el veredicto posible— nueva `test_version` cuando cambie también el
  procedimiento.
- La comparación antes/después avisa si difieren versión de prueba, de umbrales o de adaptador.

## Consecuencias

- **Positivas**: cada veredicto es auditable; el informe puede defender su conclusión; un mando
  sano no se marca como defectuoso por un umbral provisional.
- **Negativas**: muchos resultados serán "Requiere revisión" hasta calibrar. Es el precio
  correcto: la alternativa es emitir diagnósticos falsos.
- **Riesgos asociados**: 7 (umbrales sin base), 14 (latencia no medible).

## Verificación prevista

- Tabla de verdad de agregación en `docs/diagnostics/verdict-rules.md`, con test automatizado por
  fila (Fase 6).
- Tests de que ningún `Ok` ni `Anomaly` se emite con `validity == Insufficient`.
