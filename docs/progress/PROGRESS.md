# PROGRESS — estado del proyecto

Última actualización: **2026-12-21** (Fase 0 aprobada; Fase 1A ejecutada y entregada para revisión).

## Resumen

| Fase | Estado | Informe |
| --- | --- | --- |
| 0 — Inspección, arquitectura, estructura y decisiones | **Aprobada por el usuario** (gate automático parcial: Rust pendiente de compilación) | `docs/progress/phase-0-report.md` |
| 1A — `evo-core`, `evo-signal`, `evo-protocols` (lectura), `evo-registry` | **Ejecutada. Pendiente de compilación y pruebas en Windows** | `docs/progress/phase-1a-report.md` |
| 1B — `evo-hal` Windows, enumeración, hotplug, hilo de lectura | **No iniciada** (prohibida en esta entrega) | — |
| 2 — Interfaz principal y Live Tester | No iniciada | — |
| 3 — Analog Lab y diagnóstico de drift | No iniciada | — |
| 4 — Button Lab y Trigger Lab | No iniciada | — |
| 5 — Vibration Lab y protocolos específicos | No iniciada | — |
| 6 — Automatic Diagnostic | No iniciada | — |
| 7 — Historial, SQLite e informes PDF | No iniciada | — |
| 8 — Optimización, compatibilidad, distribución | No iniciada | — |

## Estado de la Fase 0 por entregable

| Entregable | Estado (R5) |
| --- | --- |
| Inspección del repositorio | Implementado (`docs/progress/PHASE-0-inspection.md`) |
| Especificación archivada + `AGENTS.md` | Implementado |
| Workspace Rust (11 crates, reglas de dependencia) | Pendiente de compilación y ejecución en Windows |
| `evo-core` (`AppInfo`) y `evo-app` (`app_info`) | Pendiente de compilación; pruebas escritas, no ejecutadas |
| `evo-hal::report_descriptor` (registro de Windows) | Compilado en CI; ejecución pendiente de validación física (riesgo 20) |
| `evo-probe list` / `descriptor` | Pendiente de compilación y validación física |
| `evo-capture` (esqueleto honesto) | Implementado como esqueleto declarado (no graba nada) |
| `xtask` (check-compat, check-no-testkit, gen-types, release-checklist) | Pendiente de compilación |
| Ventana Tauri + comando IPC | Pendiente de compilación y ejecución en Windows |
| Frontend (tokens, i18n, IPC tipado, ventana) | **Implementado y probado automáticamente** (typecheck, lint, 10 tests, build) |
| Tipos TS generados + comprobación de deriva | Escritos a mano en esta fase; CI los regenera y compara |
| CI windows-latest | Implementado (no ejecutado: requiere GitHub Actions) |
| 7 ADR (0001–0007) | Implementado |
| 6 informes de spike | 4 decididos por documentación/sin hardware, 2 pendientes de ejecución humana (S1, S2 + verificación de S3–S6) |
| Documentación de protocolos (6) | Implementado como documento de **hechos no verificados** |
| Documentación de diagnóstico (4) | Implementado como especificación |
| Matriz de validación + plantillas | Implementado (matriz honesta: sin ningún `implemented`) |
| Contrato de API local futura | Implementado (solo diseño) |
| Sistema de diseño y layouts | Implementado (tokens + documento) |

## Estado de la Fase 1A por entregable

| Entregable | Estado (R5) |
| --- | --- |
| `evo-core`: identidad, botones, ejes, capacidades, frames, traits y errores | Escrito y revisado estáticamente; **pendiente de compilación y pruebas (PC)** |
| `evo-signal`: normalización (con polaridad declarada), Welford, mínimos cuadrados, percentiles, huecos | Escrito; **pendiente de compilación y pruebas (PC)** |
| `evo-protocols`: DS4 (USB), DualSense (USB), XInput, HID genérico por descriptor | Escrito; **pendiente de compilación y pruebas (PC)**; ninguno validado con hardware |
| `evo-protocols`: lista blanca de escritura | Declarada por política; **la escritura no está implementada** (Fase 5) |
| `evo-registry`: lector validado + resolución por VID/PID y canal | Escrito; **pendiente de compilación y pruebas (PC)** |
| Registro de compatibilidad coherente con el código | 8 entradas en `pending_validation` (adaptador escrito), 4 `detected`, 3 `unsupported`, **0 `implemented`** |
| `evo-hal` | **No modificado en esta fase** (instrucción explícita del usuario) |
| Verificador de integridad de la especificación + paso de CI | Ejecutado: 20 secciones, R1–R15, módulos A–H, fases 0–8, 19 riesgos, 143 anclas |
| Buffers de prueba | **Todos sintéticos y etiquetados como tales**: no hay ni una captura real en `fixtures/probe/` |

## Deuda técnica registrada

| # | Deuda | Impacto | Prevista |
| --- | --- | --- | --- |
| D1 | El código Rust no se ha podido compilar en el entorno del agente (sin toolchain ni acceso a crates.io) | El gate automático real se ejecuta por primera vez en CI | Inmediato: primer paso del humano |
| D2 | Versiones exactas de `windows`, `hidapi` y `ts-rs` no verificadas | Posibles ajustes de firma/API en `evo-hal` y en la generación de tipos | Primer CI |
| D3 | `apps/desktop/ui/src/types-generated/AppInfo.ts` escrito a mano | Deriva silenciosa si no se regenera | `xtask gen-types` en el primer CI |
| D4 | No hay lockfiles comprometidos (`Cargo.lock`, `pnpm-lock.yaml`) — `pnpm-lock.yaml` sí, `Cargo.lock` no | Reproducibilidad del build de Rust | Se genera en el primer build y se compromete |
| D5 | La CSP de desarrollo incluye orígenes de loopback | Superficie mayor en dev | Revisión en Fase 8 (lista de release) |
| D6 | Los adaptadores DS4/DualSense se escribieron desde documentación; los desplazamientos de bytes no están confirmados con hardware | Un desplazamiento equivocado daría botones cruzados; el contador de descartes lo delataría | Primer mando real (gate físico) |
| D7 | Nada de `evo-*` se ha compilado nunca | Puede haber errores de compilación en los 5.814 renglones nuevos de la Fase 1A (4.087 de código y 1.727 de pruebas) | Primer CI en `windows-latest` |
| D8 | `MAX_PULSE_MS = 2000` es una constante de seguridad **provisional** (la especificación no fija cifra) | Pulso de vibración demasiado largo o corto | Fase 5 |

## Limitación de entorno (importante)

El entorno del agente **no tiene toolchain de Rust y no puede acceder al registro de crates**
(solo al de npm). Por eso:

- La parte Rust de esta fase queda **"Pendiente de compilación y ejecución en Windows"**.
- La parte de frontend **sí** se ha ejecutado y sus resultados están en el informe de fase.

Nada de lo no ejecutado se ha marcado como probado (R5).

## Acuerdos pendientes con el usuario

Detalle y consecuencias en `docs/project-inputs.md`.

- [ ] Máquina de referencia (CPU / RAM / GPU / build de Windows 11) — **pendiente**; bloquea las
      mediciones de §13 y el cierre de la Fase 8.
- [ ] Inventario de mandos físicos (modelo, revisión, falla conocida) — **pendiente**; determina
      qué adaptadores se escriben en la Fase 1 (sin mando físico, DS3 y Switch Pro se quedan en
      `detected`).
- [ ] Nombre del taller y del técnico para los informes — **pendiente**; sin firma no se puede
      promocionar ningún dispositivo a `implemented`.
- [x] ¿Puede Arena compilar para Windows? → **No** (confirmado por el usuario el 2026-12-21 y
      verificado: sin toolchain Rust y sin acceso al registro de crates).

**Regla operativa derivada** (aplica a todas las fases): el agente nunca declara código Rust como
"Implementado y probado automáticamente"; el estado máximo es "Pendiente de compilación y ejecución
en Windows". El gate automático real de Rust lo ejecuta GitHub Actions (`windows-latest`) o el
equipo Windows del taller.

## Cómo se actualiza este documento

Al final de cada fase: estado de la fase, entregables con su estado R5, deuda técnica y acuerdos
pendientes. Nunca se marca una fase como completada sin aprobación explícita del usuario.
