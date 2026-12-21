# Reglas de evidencia

Qué cuenta como evidencia suficiente para sostener un veredicto, cómo se registra y cómo se
conserva. Este documento es la referencia de `evo-diagnostics` y de `evo-reports`.

## Estructura de la evidencia en un `TestResult`

```rust
pub struct Evidence {
    pub sample_count: u64,   // muestras analizadas (a frecuencia nativa)
    pub duration_ms: u64,    // duración observada
    pub dropped_frames: u64, // pérdidas del recorder (0 si no hubo)
    pub validity: Validity,  // Sufficient | Insufficient
}
```

Además, el informe incluye, por prueba: versión de la prueba (`test_version`), versión de umbrales
(`thresholds_version`), versión del adaptador y del motor, y el `device_id` con su estado de
compatibilidad.

## Criterios de suficiencia

| Criterio | Mínimo v0 | Fuente |
| --- | --- | --- |
| Muestras analizadas | 200 por captura de sticks | Provisional |
| Duración | 3 000 ms en reposo; ≥3 recorridos en gatillos | Provisional |
| Cobertura angular (circularidad) | ≥ 90 % de 36 sectores | Provisional |
| Pérdidas del recorder | **exactamente 0** | Fijo por diseño (Recorder sin pérdidas) |
| Pulsaciones por botón | ≥ 10 | Provisional (protocolo de prueba) |

Incumplir cualquiera ⇒ `Insufficient`.

## Por qué las pérdidas invalidan la prueba

El Recorder usa una cola acotada con contador. Una pérdida significa que el análisis no vio todas
las muestras del dispositivo: un hueco real y un hueco por pérdida de la aplicación son
indistinguibles. Por eso se marca la prueba como no concluyente en lugar de atribuir el hueco al
mando (sería un diagnóstico falso, severidad crítica).

## Evidencia que aporta el técnico (no deducible por software)

| Pregunta al técnico | Cuándo | Por qué no la puede responder el sistema |
| --- | --- | --- |
| "¿Ha notado vibración? (sí/no)" | Vibration Lab | El mando no informa del movimiento del motor |
| "Ha pulsado N veces: ¿cuántas se registraron?" | Fallos intermitentes | Una pulsación física no registrada no deja rastro en los datos |
| "¿El gatillo hace click en todo el recorrido?" | Trigger Lab | El click es mecánico, no eléctrico |

Se almacenan como `TechnicianConfirmation { question, answer, at }` y se muestran en el informe.
Nunca se convierten en un `Ok` automático: el sistema informa "requiere confirmación del técnico".

## Conservación de la evidencia

- **Análisis**: siempre sobre todos los datos de la sesión, a frecuencia nativa, en el backend.
- **Persistencia** (Fase 7): `sample_blobs` puede guardar una versión **decimada** de las series
  para que el informe sea reproducible y ligero; la decimación se registra (`kind`, `codec`, `n`,
  factor) y nunca se aplica al análisis.
- **Trazabilidad del informe**: hash SHA-256 del contenido del informe, más versiones de app,
  adaptador, prueba y umbrales.

## Qué nunca se hace

- Rellenar huecos, interpolar o "suavizar" datos para que la gráfica se vea mejor.
- Presentar una captura resumida como si fuera la señal completa.
- Usar datos sintéticos en un informe (los sintéticos existen solo en tests y llevan la etiqueta
  `synthetic`).
- Reutilizar la evidencia de otra sesión o de otro dispositivo.

## Relación con el registro de compatibilidad

- Un dispositivo `detected` (sin adaptador validado) puede producir mediciones, pero el informe
  debe decir que el adaptador no está validado.
- Un dispositivo `unsupported` no produce mediciones: el resultado es `Unsupported`.
- Un dispositivo `implemented` incluye en el informe la referencia a su carpeta de evidencia de
  validación (`docs/validation/evidence/<id>/<fecha>/`).
