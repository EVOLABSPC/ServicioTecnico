# Informe de fase — FASE 1A

**Proyecto**: EVO CONTROLLER LAB · **Fase**: 1A (`evo-core`, `evo-signal`, `evo-protocols` en solo
lectura, `evo-registry`) · **Fecha**: 2026-12-21 · **Rama**: `arena/5dee3068-serviciotecnico`

**Estado global de la fase**: **Ejecutada en el código, NO verificada en ejecución.**

Se han escrito los cuatro crates de la Fase 1A completos (5.814 líneas: 4.087 de código y
documentación de módulo, 1.727 de pruebas), con **129 pruebas unitarias** y con los chequeos que sí
se pueden ejecutar en este entorno en verde. **Ni una sola línea de Rust se ha compilado ni
ejecutado**: este entorno no tiene toolchain de Rust, ni acceso a crates.io, ni Windows. Todo lo
Rust lleva por tanto la etiqueta **PC** (Pendiente de Compilación y ejecución en Windows) junto a la
etiqueta R5 que corresponda.

**`evo-hal` no se ha tocado** (instrucción explícita) y **no se ha avanzado a la Fase 1B**.

---

## 1. Qué se ha entregado

| Crate | Contenido | Pruebas |
| --- | --- | --- |
| `evo-core` | Identidad, botones lógicos, ejes/gatillos crudos y normalizados, capacidades, frames, `DeviceDescriptor`, traits de E/S y de protocolo, `EvoError` | 37 |
| `evo-signal` | Normalización con polaridad declarada, Welford, mínimos cuadrados, percentiles, intervalos y huecos, tasa efectiva | 31 |
| `evo-protocols` | DS4 (USB), DualSense (USB), XInput, HID genérico guiado por descriptor, lista blanca de escritura, tabla de soporte real | 47 |
| `evo-registry` | Lector validado del registro, resolución por VID:PID y canal, recuento por estado | 14 |

Además:

- **ADR-0007**: `evo-hal` contiene la lectura de descriptores HID (la desviación de la Fase 0,
  formalizada con alternativas y verificación).
- **Dos verificadores nuevos** ejecutables sin compilar nada: integridad de la especificación
  maestra y procedencia de fixtures. Ambos añadidos al CI.
- **Registro de compatibilidad coherente con el código**: 8 entradas pasan a `pending_validation`
  porque ya existe decodificador escrito desde documentación; **ninguna** a `implemented`.
- **Matriz de validación y `PROGRESS.md`** actualizados al estado real.

## 2. Commits de la fase

| Commit | Contenido |
| --- | --- |
| `a632357` | `chore(tools)`: verificadores de integridad de la especificación y de fixtures + pasos de CI |
| `8a99853` | `docs(adr)`: ADR-0007, `evo-hal` y la lectura de descriptores HID |
| `76dbc20` | `feat(core)`: tipos de dominio, capacidades y traits |
| `a7692d1` | `feat(signal)`: normalización con polaridad y estadística propia |
| `d42f277` | `feat(protocols)`: adaptadores de lectura + lista blanca + tabla de soporte |
| `efa68be` | `feat(registry)`: lector validado del registro y coherencia con el código |
| `(este informe)` | `docs(progress)`: informe de Fase 1A, `PROGRESS.md` y matriz de validación |

Commits pequeños y separados por crate, como se pidió: cada uno se puede revisar y revertir solo.

## 3. Correcciones solicitadas sobre la Fase 0

| # | Petición | Estado | Detalle |
| --- | --- | --- | --- |
| a | Corregir los defectos listados con su salida literal de `cargo`/`clippy`/`pnpm` | **No aplicable, y se explica** | El bloque de salida de errores llegó como marcador (`[...]`), no como texto de un fallo real. No se ha inventado ninguna salida ni se ha "corregido" un fallo inexistente. Lo que sí se ha hecho es buscar defectos propios y corregir los cuatro encontrados (abajo). |
| b | ADR-0007: `evo-hal` contiene la lectura HID | **Hecho** | `docs/architecture/adr/ADR-0007-evo-hal-descriptor-hid.md`, commit `8a99853`. |
| c | Verificar que `docs/ARENA_MASTER_SPEC.md` es copia completa y correcta | **Hecho, con herramienta** | 164 anclas comprobadas: 20 secciones, R1–R15, módulos A–H, fases 0–8, riesgos 1–19 y 143 afirmaciones de contenido (comandos, rutas, cifras, nombres de crate, reglas). Están todas. Las 11 que parecían faltar eran diferencias tipográficas (negritas, backticks, prefijos de árbol `├─`); el verificador normaliza marcas y puntuación. No hay ninguna omisión de contenido. Script: `tools/docs/check_spec_integrity.py`, ejecutado en CI. |
| d | Incorporar los resultados de los spikes S1–S3 "adjuntos" | **Imposible: no llegaron** | En `docs/architecture/spikes/` solo están los seis documentos escritos en la Fase 0 (sin resultados nuevos). No se ha inventado ningún resultado. El ADR-0007 y el riesgo 20 quedan redactados para absorber S1 en cuanto exista; `docs/project-inputs.md` registra qué desbloquea cada dato. |
| e | Guardar los JSON de `evo-probe` en `fixtures/probe/` con `meta.json` | **Imposible aquí; preparado para que sea un solo paso** | Ejecutar `evo-probe` exige compilar en Windows **y** un mando físico. En este entorno no hay ni una cosa ni la otra. Se ha hecho lo que sí depende de mí: (1) `fixtures/README.md` documenta el volcado y el `meta.json` exigido; (2) `tools/docs/check_fixtures.py` **rechaza** cualquier fixture sin procedencia completa, con `synthetic: true` o de más de 5 MB, también en CI. Hoy informa de que no hay fixtures: ese es el estado real. |
| f | Una prueba de regresión por defecto, batería reemitida, `phase-0-report.md` reemitido | **Parcial y declarado** | Hay prueba para cada defecto **corregible en código** (§3.1). La batería **no se puede ejecutar** aquí (`cargo test` no existe en este entorno) y el informe de la Fase 0 **no se reescribe**: es un snapshot histórico fechado y falsearlo sería peor que dejarlo. Lo que cambió se corrige en los documentos vivos (`PROGRESS.md`, `matrix.md`) y se documenta en este informe. |

### 3.1 Defectos propios corregidos en esta entrega

| # | Defecto | Dónde estaba | Corrección | Prueba |
| --- | --- | --- | --- | --- |
| 1 | `matrix.md` afirmaba "no hay ni un adaptador escrito todavía" | `docs/validation/matrix.md` | Estado real por dispositivo: `P` para las 8 entradas con decodificador, y el aviso de que ninguna está validada físicamente | Verificación de datos (§5) |
| 2 | Cabecera de `registry.toml` decía que `evo-protocols` estaba vacío | `data/compat/registry.toml` | Cabecera reescrita con el estado tras 1A y la regla "`implemented` exige evidencia humana" | `no_shipped_entry_claims_physical_validation` |
| 3 | 8 entradas clasificadas como `detected` con adaptador ya escrito | `data/compat/registry.toml` | Pasan a `pending_validation` y declaran su `adapter` | `shipped_registry_parses_and_has_the_documented_size`, `no_shipped_entry_claims_physical_validation` |
| 4 | `PROGRESS.md` decía "6 ADR" y "Fase 0 pendiente de aprobación" | `docs/progress/PROGRESS.md` | 7 ADR, Fase 0 aprobada, filas de 1A/1B y deuda D6–D8 | Verificación de datos (§5) |

Las entradas del registro ahora se validan con reglas que **impiden repetir el defecto 3**: una
entrada con `adapter` que siga en `detected` hace fallar `evo-registry` (`adapter_without_pending_status_is_flagged`)
y `xtask check-compat` no cambia.

## 4. Decisiones técnicas tomadas en la Fase 1A

Cuatro decisiones no estaban cerradas en la especificación. Se documentan aquí y en el código, porque
cambiarlas después toca a varios crates:

1. **La polaridad de un eje no se aplica al byte crudo.** El DS4 y el DualSense reportan Y hacia
   abajo. En vez de invertir el valor al decodificar (lo que falsearía el volcado y el grabador), el
   adaptador **declara** `AxisPolarity::Inverted` y `evo-signal::normalize_axis` la aplica al
   normalizar. Se conserva la fidelidad del reporte y se obtiene la convención Y→arriba+ en todo lo
   que se muestra. Consecuencia: cualquier consumidor debe normalizar con `normalize_axis`, no a mano.
2. **XInput se decodifica desde una forma canónica de 12 bytes.** XInput no entrega reportes HID, así
   que `XinputGamepad::to_bytes/from_bytes` fija el contrato que la HAL serializará en la Fase 1B. De
   este modo el adaptador sigue siendo una función pura y se puede probar con bytes.
3. **El HID genérico se guía por el descriptor y nunca adivina por fuera de él.** El mapeo es
   posicional (convención habitual de gamepads HID) y el dispositivo arrastra
   `Limitacion::GenericLabelsOnly`. No se inventa polaridad que el descriptor no demuestre: si un
   mando genérico resulta invertido, hará falta su captura real (Fase 1B).
4. **`MAX_PULSE_MS = 2000` es provisional.** §5 exige un máximo de pulso y un watchdog, pero no fija
   la cifra. Se elige un valor conservador y se marca en el código y en `PROGRESS.md` (D8) para que la
   Fase 5 lo confirme con el mando en la mano. No es un dato medido: es una constante de seguridad.

Y una decisión de más alcance: **`evo-registry` no toca disco**. Valida esquema e integridad desde un
`&str`; la comprobación de evidencia física sigue siendo de `xtask check-compat`, que sí necesita el
sistema de archivos. Así el runtime no puede promocionar nada ni por accidente.

## 5. Verificación realmente ejecutada

Lo que **sí** se ha podido ejecutar en este entorno, con su resultado:

| Comprobación | Herramienta | Resultado |
| --- | --- | --- |
| Sintaxis de los 42 ficheros `.rs` del repositorio | tree-sitter + gramática Rust | **42/42 sin nodos de error** (parse, no compilación: no valida tipos ni préstamos) |
| Todos los símbolos importados desde `evo-core` existen | script propio sobre `lib.rs` (36 exportaciones) | **OK**, ningún import fantasma |
| Módulos declarados existen como fichero; sin definiciones duplicadas por error | script propio | **OK** |
| Registro de compatibilidad | `tomllib` | 15 entradas, `schema_version = 1`, ids y VID:PID únicos, 8 `pending_validation`, 4 `detected`, 3 `unsupported`, **0 `implemented`** |
| Integridad de la especificación maestra | `tools/docs/check_spec_integrity.py` | **OK**: 20 secciones, R1–R15, A–H, fases 0–8, 19 riesgos, 143 anclas |
| Procedencia de fixtures | `tools/docs/check_fixtures.py` | **OK**: no hay fixtures (y las sintéticas se rechazan; probado con dos casos negativos) |
| Frontend | no se ha tocado en esta fase | los resultados de la Fase 0 siguen vigentes (typecheck, lint, formato, 10 pruebas y build) |

Lo que **no** se ha ejecutado y no se puede declarar:

- `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, `cargo run -p xtask`, `cargo deny`,
  el build de Tauri y cualquier ejecución en Windows. **Ninguna**.
- Consecuencia honesta: puede haber errores de compilación en las 5.814 líneas nuevas. Se ha revisado
  a mano el código con especial atención a propiedad/prepréstamos, `const fn`, igualdad derivada
  (`EvoError: PartialEq`, necesaria para las pruebas de `FromStr`), coerciones a `dyn Trait` y
  préstamos en los `filter_map` de `evo-signal`; pero una revisión manual **no es** un compilador.

## 6. Requisitos → estado (R5)

| Requisito | Estado | Nota |
| --- | --- | --- |
| R1 (sin simulación ni datos inventados) | **Cumplido por diseño, PC** | Todos los buffers de prueba están etiquetados "sintético" en el comentario del código; ninguna fixture real; ningún estado promocionado |
| R2 (alcance cerrado a la fase) | **Cumplido** | Solo los 4 crates de 1A + ADR + verificadores. `evo-hal`, UI, historial, API local: intactos |
| R3 (procedencia de datos) | **Cumplido, PC** | Chequeo de fixtures en CI; `meta.json` obligatorio |
| R4 (documentación de hechos no verificados) | **Cumplido, PC** | Cada módulo declara "escrito desde documentación, sin validación física" |
| R5 (etiquetas honestas de estado) | **Cumplido** | Todo lo Rust con etiqueta PC; ninguna afirmación de "probado" |
| R6 (español en docs/UI, inglés en código) | **Cumplido** | Código y comentarios de código en inglés donde corresponde; documentos, mensajes de error y claves de i18n en español |
| R7 (nada se promociona sin evidencia) | **Cumplido por construcción** | `implemented` no se puede alcanzar sin evidencia; `evo-registry` y `xtask` lo comprueban |
| R8 (escaparate cerrado a lo verificado) | **Parcial, PC** | `Capabilities` y tabla `SUPPORT` ya distinguen "lectura escrita" de "validado" |
| R9–R15 | **Sin regresión de Fase 0** | No se ha tocado stack, licencias, CI ni política de escritura (§5 se refuerza: `WRITE_PATH_IMPLEMENTED = false`) |

## 7. Lo que NO se ha hecho (y por qué)

| No hecho | Motivo |
| --- | --- |
| `evo-hal` (enumeración, `CreateFileW`, hilo de lectura, hotplug) | Instrucción explícita: "No escribas evo-hal todavía". Es la Fase 1B |
| Cualquier escritura a un mando (vibración, LED) | §5: lista blanca declarada, ruta de salida inexistente, `ensure_write_path()` la rechaza |
| Capturas de `evo-probe` en `fixtures/probe/` | Requiere Windows + toolchain + mando físico |
| Resultados de los spikes S1–S3 | No llegaron adjuntos; no se inventan |
| Conexión de las capas nuevas a la UI | Fase 2; además exigiría tocar `evo-hal`/`evo-app` |
| Batería de pruebas Rust ejecutada | No hay `cargo` en este entorno |
| Reescritura del informe de la Fase 0 | Es un snapshot fechado; lo vivo se corrige en `PROGRESS.md` y `matrix.md` |

## 8. Qué tiene que pasar para cerrar el gate de esta fase

Por orden. Sin el paso 1, nada más cuenta:

1. **Compilar y ejecutar** en Windows (`windows-latest` o el PC del taller):
   ```bat
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace --all-targets
   cargo run -p xtask -- check-compat
   cargo run -p xtask -- check-no-testkit
   cargo run -p xtask -- gen-types --check
   ```
   Si algo falla, es información nueva y útil: pásala tal cual (salida literal) y se corrige.
2. **Ejecutar los verificadores de documentos** (funcionan en cualquier sistema con Python 3.11+):
   ```bash
   python tools/docs/check_spec_integrity.py
   python tools/docs/check_fixtures.py
   ```
3. **Validar los decodificadores con hardware** (esto ya es gate humano, no del agente): un DS4 por
   USB, un DualSense por USB y un mando Xbox, con `evo-probe` y el Live Tester. Con eso se confirman
   los desplazamientos de bytes, la polaridad del Y y se puede pasar alguna entrada a `implemented`
   con evidencia firmada.
4. **Decidir las dos incógnitas de la fase**: `MAX_PULSE_MS` (D8) y el estado de DualSense Edge
   (hoy `detected`, porque sus palancas traseras no se decodifican).

## 9. Riesgos abiertos que esta fase añade

| Riesgo | Por qué importa | Mitigación actual |
| --- | --- | --- |
| Los desplazamientos de byte de DS4/DualSense vienen de documentación, no de capturas | Un desplazamiento equivocado produce botones cruzados y un diagnóstico falso | Longitud mínima validada, Report ID comprobado, prueba por byte con buffers sintéticos, estado `pending_validation` y contador de descartes previsto en 1B |
| La polaridad del Y podría no ser la misma en todas las revisiones de firmware | Un eje invertido cambia el signo del drift | Declarada por adaptador y por eje, no escondida en el parser; es un ajuste de una línea si la captura lo contradice |
| El descriptor HID genérico puede declarar más controles de los que el mando expone de verdad | Prometería capacidades inexistentes | `GenericLabelsOnly` + mapeo posicional + se muestra solo lo que el descriptor declara |
| 5.814 líneas sin compilar | Errores de compilación en el primer CI | Revisión estática, parse de sintaxis y pruebas escritas; el primer CI es el juez |

## 10. Autoevaluación de los criterios de aceptación de la Fase 1A

| Criterio | Veredicto |
| --- | --- |
| Existen los cuatro crates de la 1A con su contenido | **Cumplido** (escrito) |
| `evo-protocols` es solo lectura y no tiene ruta de escritura | **Cumplido** (`WRITE_PATH_IMPLEMENTED = false`, probado) |
| Todo buffer de prueba no capturado está etiquetado "sintético" | **Cumplido** (revisado en los 129 casos) |
| `evo-hal` sin tocar | **Cumplido** |
| Registro coherente con el código, sin promociones sin evidencia | **Cumplido** (0 `implemented`; 8 `pending_validation` con adaptador) |
| Verificable en CI | **Parcial**: los verificadores de documentos corren ya; el código espera al primer CI de Windows |
| Commits pequeños | **Cumplido** (7 commits, uno por crate/documento) |
| Gate automático verde | **NO**: imposible en este entorno (sin toolchain). Etiqueta PC en todo lo Rust |

**Conclusión**: Fase 1A **entregada para revisión**, no "completada y verificada". La diferencia es
exactamente la que este proyecto no debe difuminar.

**Aquí se detiene el trabajo.** No se ha iniciado la Fase 1B ni ninguna otra.
