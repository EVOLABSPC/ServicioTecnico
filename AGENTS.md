# AGENTS.md — Reglas para trabajar en este repositorio

Resumen operativo de la especificación maestra. **La fuente de verdad es
[`docs/ARENA_MASTER_SPEC.md`](docs/ARENA_MASTER_SPEC.md)**: si este resumen y la especificación
difieren, manda la especificación y hay que corregir este archivo.

Producto: **EVO CONTROLLER LAB** — laboratorio de diagnóstico de mandos para Windows 11 x64.
Código e identificadores en inglés; interfaz, documentación y mensajes al usuario en español.

## 1. Modo de trabajo

- Desarrollo **por fases (0 a 8)**. Se ejecuta **solo** la fase indicada. Al terminar: informe en
  `docs/progress/phase-N-report.md`, actualización de `docs/progress/PROGRESS.md` y **parada**.
  No se avanza sin el mensaje explícito `APROBADA FASE N`.
- Si algo es ambiguo: elegir la opción **más conservadora**, registrarla como ADR en
  `docs/architecture/adr/` y continuar. Solo se para ante un bloqueo crítico.
- No implementar funcionalidades de fases futuras. No hacer trabajo cosmético repetitivo.
- Antes de modificar nada: inspeccionar el repositorio (`git status`, árbol, configuración).

## 2. Reglas inviolables (resumen de R1–R15)

| # | Regla |
| --- | --- |
| R1 | Inspeccionar el repositorio antes de tocar nada y documentarlo. |
| R2 | Respetar la arquitectura (§4). No duplicar funcionalidad ni bibliotecas. |
| R3 | **Prohibido simular hardware en el producto**: sin modo demo, sin mock devices, sin `--simulate`, sin datos de ejemplo mostrados como reales. Solo `evo-testkit` (dev-dependency) puede contener fixtures reales y generadores sintéticos para tests. |
| R4 | No inventar mediciones, umbrales, compatibilidades ni capacidades. Todo umbral es provisional y versionado hasta calibrarse con datos reales. |
| R5 | Estados permitidos: "Implementado y probado automáticamente", "Pendiente de validación física", "Validado físicamente (con evidencia)", "No implementado". Nunca afirmar terminado sin probar. |
| R6 | No tocar archivos fuera del alcance de la fase ni borrar código funcional. |
| R7 | Ejecutar las pruebas al final de cada fase y corregir antes de entregar. |
| R8 | Ramas `phase/N-nombre`, Conventional Commits, commits atómicos, sin force-push ni reescritura de historial. Tag `phase-N-complete` solo tras aprobación. |
| R9 | Mantener documentación y `docs/progress/PROGRESS.md` al día en cada fase. |
| R10 | Sin despliegues, sin releases, sin subir nada a servicios externos. |
| R11 | No adelantar fases. |
| R12 | Solo licencias permisivas (MIT/Apache-2.0/BSD/zlib/MPL-2.0). **Nunca** código GPL/LGPL. Protocolos implementados desde hechos documentados y fuentes citadas en `docs/protocols/*.md`. Mantener `THIRD_PARTY_NOTICES.md`. |
| R13 | Prohibido leer mandos desde el navegador (Gamepad API, WebHID, WebUSB). El motor es nativo (Rust). |
| R14 | Prioridad: funcionamiento correcto > rendimiento > diseño. |
| R15 | Marcas solo para identificar compatibilidad; ilustraciones de mandos son vectores propios. |

## 3. Veracidad de compatibilidad

Estados en `data/compat/registry.toml`: `implemented` | `detected` | `pending_validation` |
`unsupported`.

- Solo un **humano** puede promover a `implemented`, aportando evidencia en
  `docs/validation/evidence/<dispositivo>/<fecha>/` (capturas, notas, técnico).
- `cargo run -p xtask -- check-compat` falla si un `implemented` no tiene carpeta de evidencia.
- La UI muestra siempre el estado de compatibilidad; los informes lo incluyen.
- Nunca declarar "compatibilidad universal". Los VID/PID del registro son **semillas a verificar**,
  no verdad.

## 4. Arquitectura y dependencias

```
Windows (HID/XInput/PnP) → evo-hal → RawReport(bytes, ts) → evo-protocols → RawInputState
  → evo-signal (conserva crudo) → InputFrame → FrameHub (evo-app)
  → {"último estado para la UI (≤60 Hz)", Recorder sin pérdidas, métricas (Hz, jitter, huecos)}
  → evo-diagnostics → evo-storage / evo-reports → evo-app (casos de uso/DTOs) → Tauri → React
```

- `evo-hal` es el **único** crate con código Windows y `unsafe` (aislado y documentado con SAFETY).
- `#![forbid(unsafe_code)]` en el resto de los crates.
- Sin dependencias circulares. La UI nunca habla con `evo-hal`. Los adaptadores no hacen I/O.
  `evo-diagnostics` no toca hardware (usa `OutputPort`).
- `evo-testkit` solo como dev-dependency: CI falla si aparece en `cargo tree -e normal`.
- `evo-local-api` es solo contrato futuro (`feature local-api` desactivado por defecto).
- Hilos del sistema (`std::thread`) para E/S; sin async en la capa de hardware.
- Tiempo: timestamps monotónicos (QPC/Instant); reloj de pared solo para fechas.

## 5. Seguridad del dispositivo

Todo es **solo lectura** por defecto. Cada adaptador declara una lista blanca de escrituras
(handshake/activación y output reports de vibración/LED). Prohibido en v1: calibración, firmware,
emparejamiento/MAC, feature reports desconocidos, fuzzing de comandos. Vibración con watchdog,
auto-parada por desconexión/cierre/pánico (Drop guard + panic hook). Abrir el dispositivo en modo
compartido.

## 6. Veredictos y evidencia

- `TestResult` cita `test_version`, `thresholds_version`, umbral usado y evidencia
  (nº de muestras, duración, pérdidas, `Sufficient|Insufficient`).
- Evidencia insuficiente ⇒ `NeedsReview`/`Unavailable`, **jamás** `Ok`/`Anomaly`.
- Con umbrales no calibrados, el máximo veredicto por umbral es "Requiere revisión". Solo las
  anomalías inequívocas (reporte congelado, huecos repetidos, caída de conexión) pueden ser
  "Anomalía".
- Redacción orientada a observaciones: "Se midió X sobre N muestras en T s". Nunca "el mando está
  defectuoso". Nunca "el botón está perfecto": "No se detectaron fallos en N pulsaciones".
- La latencia física extremo a extremo **no es medible** aquí: solo se informa intervalo de reporte
  y jitter.

## 7. Stack cerrado

Tauri 2, Rust estable (ed. 2021+), hidapi, crate `windows`, rusqlite(bundled) +
rusqlite_migration, serde/toml, thiserror, anyhow en bordes, tracing, crossbeam-channel,
parking_lot, ts-rs, uuid, time, sha2, PDF (printpdf o genpdf, según spike S4) + plotters.
Frontend: React, TypeScript estricto, Vite, zustand, uplot, Canvas 2D, Vitest + Testing Library.
Prohibido: SDL3, Raw Input, DirectInput, Gamepad API/WebHID/WebUSB, cloud, UI pesada, WebGL,
CDN/fuentes remotas, auto-actualizadores, telemetría. Dependencia nueva ⇒ ADR (justificación,
licencia, alternativa descartada).

## 8. Calidad

`clippy -D warnings`, TypeScript `strict` + `noUncheckedIndexedAccess` +
`exactOptionalPropertyTypes` sin `any`, CSP estricta en Tauri, capabilities mínimas. Toda la
batería de §14 antes de entregar una fase. Sin pruebas físicas ⇒ "Pendiente de validación física".

## 9. Qué NO hacer nunca

- No inventar datos, capturas, resultados de tests ni números de rendimiento. Si un comando no se
  pudo ejecutar aquí, se dice y se marca como pendiente.
- No promocionar compatibilidad sin evidencia humana.
- No escribir en el mando fuera de la lista blanca.
- No commitear secretos, binarios pesados ni capturas sin `meta.json` de procedencia.
