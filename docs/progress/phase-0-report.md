# Informe de fase — FASE 0

**Proyecto**: EVO CONTROLLER LAB · **Fase**: 0 (inspección, arquitectura, estructura y decisiones)
· **Fecha**: 2026-12-21 · **Rama**: `arena/5dee3068-serviciotecnico`

**Estado global de la fase**: **Ejecutada, gate automático PARCIAL.** La parte de frontend está
verificada con ejecución real; la parte Rust **no se ha podido compilar ni ejecutar** en este
entorno (no hay toolchain ni acceso al registro de crates). Todo lo no ejecutado se declara como
tal y se asigna al humano/CI. **No se solicita aprobación de la Fase 1**: se entrega la Fase 0
para revisión.

---

## 1. Resumen

Se ha creado desde cero la base del producto sobre un repositorio que solo contenía un `README.md`
de dos líneas:

- Especificación maestra archivada íntegra en `docs/ARENA_MASTER_SPEC.md` y reglas operativas en
  `AGENTS.md`.
- Workspace Rust con los **11 crates** de la arquitectura, sus reglas de dependencia y
  `deny(unsafe_code)` generalizado salvo en el módulo Win32 de `evo-hal`.
- Tres herramientas: `evo-probe` (`list`, `descriptor`, `monitor` declarado), `evo-capture`
  (esqueleto que se niega a inventar grabaciones) y `xtask` con los cuatro gates.
- Aplicación Tauri 2 con ventana mínima, CSP estricta, capabilities mínimas y comando IPC
  `app_info`; interfaz React + TypeScript estricto con tokens de diseño, i18n tipado y estado
  vacío funcional (sin datos de ejemplo).
- Registro de compatibilidad con **15 semillas honestas** (12 `detected`, 3 `unsupported`, ninguna
  `implemented` ni `pending_validation`).
- **6 ADR** y **6 informes de spike**, 6 documentos de protocolo, 4 de diagnóstico, matriz de
  validación + 2 plantillas, contrato de API local futura y sistema de diseño: **37 documentos**.
- CI para `windows-latest` con todos los chequeos de §6.

## 2. Commits de la fase

| Commit | Contenido |
| --- | --- |
| `a4924e6` | `chore(repo)`: estructura raíz, toolchain y configuración de calidad |
| `7288491` | `feat(crates)`: esqueleto de los 11 crates con reglas de dependencia |
| `9dd5d42` | `feat(tools)`: `evo-probe`, `evo-capture` y `xtask` |
| `c029e10` | `feat(desktop)`: ventana mínima Tauri 2 y UI React con IPC tipado |
| `a13ad4d` | `feat(compat)`: registro de compatibilidad con estados honestos |
| `87f0a09` | `docs(spec)`: especificación maestra íntegra, reglas y visión |
| `b747ec6` | `docs(arch)`: arquitectura, 6 ADR y 6 informes de spike |
| `9ae892b` | `docs(protocols)`: protocolos con fuentes, licencias y estado de verificación |
| `40ad70c` | `docs(diagnostics)`: métricas, umbrales provisionales, veredictos y evidencia |
| `1026e96` | `docs(validation,api,design)`: matriz honesta, plantillas, contrato futuro y diseño |
| `0bddc59` | `ci`: gate automático en `windows-latest` |
| *(este informe)* | `docs(progress)`: inspección, estado y informe de la fase 0 |

Sin `force-push`, sin reescritura de historial, sin tags (el tag `phase-0-complete` se creará
**solo** si el usuario aprueba). Rama: se ha trabajado en la rama de la sesión
(`arena/5dee3068-serviciotecnico`) en lugar de `phase/0-…` porque la plataforma asocia el trabajo
a esa rama; se registra aquí como desviación consciente de R8.

## 3. Comandos ejecutados y resultados reales

### 3.1 Lo que SÍ se ha ejecutado

| Comando (en `apps/desktop/ui`) | Resultado real |
| --- | --- |
| `pnpm install` (raíz) | 291 paquetes instalados; `prettier` en raíz; lockfile generado |
| `pnpm typecheck` (`tsc --noEmit`) | **OK, sin errores** (strict + `noUncheckedIndexedAccess` + `exactOptionalPropertyTypes`) |
| `pnpm lint` (`eslint .`) | **OK** tras corregir 1 error inicial: `consistent-type-definitions` sobre el fichero generado por ts-rs → se excluye `src/types-generated/**` del lint (es código generado) |
| `pnpm format:check` (`prettier --check .`) | **OK** (se añadió `src/types-generated/` a `.prettierignore` para no reescribir el fichero generado) |
| `pnpm test:run` (`vitest run`) | **10 pruebas, 3 ficheros, todas en verde** |
| `pnpm build` (`tsc && vite build`) | **OK**: `index-*.js` 147.08 kB (gzip 47.38 kB), CSS 21.08 kB; fuentes Inter/JetBrains Mono empaquetadas localmente |
| Script de verificación de datos (Python) | **OK**: `registry.toml` (15 entradas, ids y VID:PID únicos, estados/familias válidos, ninguna `implemented`), 7 ficheros JSON parsean, 6 ADR y 6 spikes presentes, 11 crates con `Cargo.toml` + `lib.rs`, 3 herramientas completas |

Pruebas de frontend ejecutadas (10): `ipc/app-info` (4) — fuera de Tauri, respuesta válida, payload
inesperado, error de canal; ventana (3) — valores reales con IPC, estado vacío sin backend, estado
de compatibilidad visible; i18n (3) — idioma por defecto, sin textos vacíos, claves cubiertas.

### 3.2 Lo que NO se ha podido ejecutar (y por qué)

| Comprobación | Estado | Motivo |
| --- | --- | --- |
| `cargo build/test/clippy/fmt` | **No ejecutado** | `rustc`/`cargo` no instalados; `static.rust-lang.org`, `index.crates.io` y `static.crates.io` inaccesibles desde este entorno (comprobado con `curl`, errores de conexión) |
| `cargo run -p xtask -- …` | **No ejecutado** | Igual que arriba |
| `cargo run -p evo-probe -- list/descriptor` | **No ejecutado** | Requiere Windows + hardware + toolchain |
| `tauri build --debug` / ventana | **No ejecutado** | Requiere Windows + WebView2 + toolchain |
| Pruebas de hardware | **No ejecutado** | No hay mandos ni Windows en este entorno |
| `pnpm install --frozen-lockfile` (CI) | No ejecutado aquí | Se ejecutó `pnpm install`; el lockfile está comprometido |

Comandos de diagnóstico del entorno (reales):

```text
$ rustc --version   → bash: rustc: command not found
$ cargo --version   → bash: cargo: command not found
$ curl https://static.rust-lang.org/... → SSL_ERROR_SYSCALL (bloqueado)
$ curl https://index.crates.io/config.json → SSL_ERROR_SYSCALL (bloqueado)
$ curl https://registry.npmjs.org/react → 200
$ node --version → v22.22.3 · $ pnpm --version → 9.15.9
```

## 4. Requisitos → estado (R5)

Estados permitidos: **IA** = "Implementado y probado automáticamente" · **PVF** = "Pendiente de
validación física" · **VF** = "Validado físicamente (con evidencia)" · **NI** = "No implementado".
Se añade **PC** = "Pendiente de compilación/ejecución en Windows (no verificable en este entorno)"
porque R5 no contempla el caso y ocultarlo sería deshonesto.

| Requisito de la Fase 0 | Estado |
| --- | --- |
| Inspección del repositorio documentada (R1) | IA — `docs/progress/PHASE-0-inspection.md` |
| Especificación íntegra en `docs/ARENA_MASTER_SPEC.md` + `AGENTS.md` | IA |
| `README`, `CHANGELOG`, `LICENSE`, `THIRD_PARTY_NOTICES` | IA |
| Workspace Rust con 11 crates y reglas de dependencia | PC |
| `evo-core`: tipos mínimos + DTO `AppInfo` exportado a TS | PC (2 pruebas escritas, no ejecutadas) |
| `evo-app`: caso de uso `app_info()` | PC (1 prueba escrita) |
| `evo-hal`: lectura de descriptor HID (Win32, `unsafe` aislado) | PC + PVF |
| `evo-probe list` | PC |
| `evo-probe descriptor` | PC + PVF |
| `evo-probe monitor` | NI (Fase 1), declarado explícitamente en la CLI |
| `evo-capture` | NI como grabador; esqueleto que valida argumentos y se niega a grabar |
| `xtask check-compat` | PC (lógica implementada; datos validados con script equivalente) |
| `xtask check-no-testkit` | PC (usa `cargo metadata`, no analiza texto de `cargo tree`) |
| `xtask gen-types` + `--check` | PC |
| `xtask release-checklist` | PC (falla a propósito hasta Fase 8) |
| Ventana Tauri 2 con comando IPC de versión | PC |
| Frontend: tokens, i18n tipado, IPC, ventana mínima | **IA** (typecheck, lint, 10 tests, build) |
| Tipos TS generados sin deriva | PC — fichero escrito a mano en esta fase; CI lo regenera y compara |
| CI `windows-latest` con todos los gates de §6 | PC (no ejecutado: requiere GitHub Actions) |
| 6 ADR (0001–0006) | IA (documentación revisada a mano) |
| 6 informes de spike | IA como documentos; S1 y S2 quedan **PVF / pendientes de ejecución humana**; S3–S6 requieren verificación en fases posteriores |
| Documentación de protocolos (6) con fuentes y licencias | IA como documento de **hechos no verificados** |
| Documentación de diagnóstico (4) | IA como especificación |
| Matriz de validación + plantillas | IA (matriz sin ningún dispositivo validado) |
| Contrato de API local futura | IA (solo diseño) |
| Sistema de diseño + layouts | IA (tokens implementados y compilados en el build de Vite) |
| `cargo build/clippy/fmt/test` en verde | **No ejecutado** — no verificable aquí |
| `tauri build --debug` abre la ventana | **No ejecutado** — no verificable aquí |
| Volcados de `evo-probe` de hardware real | **No ejecutado** — requiere el humano (§6) |
| "Ningún código de producto fuera del alcance" | Cumplido: no hay parsers, ni motor, ni diagnóstico, ni persistencia |

## 5. Defectos abiertos por severidad

**CRÍTICOS**: ninguno conocido. (No se ha detectado identificación errónea, escritura no
autorizada, diagnóstico falso ni motor de vibración sin parada porque esas funciones **no existen
todavía**.)

**ALTOS (bloquean el gate, no la fase)**

| # | Defecto | Acción |
| --- | --- | --- |
| A1 | El código Rust de la fase **no se ha compilado nunca** | Ejecutar `cargo fmt --all`, `cargo build`, `cargo clippy --workspace --all-targets -D warnings`, `cargo test --workspace` en Windows. Es el primer paso obligatorio del humano. |
| A2 | El frontend **no se ha probado contra el binario Tauri real** (solo contra IPC simulado en tests) | Ejecutar `pnpm tauri dev` y comprobar que la ventana muestra versión/target reales |
| A3 | No existe evidencia física de ningún mando | Ejecutar `evo-probe` con cada mando (plantilla "Fase 0") |

**MEDIOS**

| # | Defecto | Acción |
| --- | --- | --- |
| M1 | `fmt --check` puede fallar por detalles de formato (escrito sin `rustfmt`) | `cargo fmt --all` antes del primer CI |
| M2 | `deny.toml` incluye `version = 2` en las cuatro secciones; la versión instalada de `cargo-deny` podría requerir otro formato | Ajustar si `cargo deny check` se queja; el resto de la política es estable |
| M3 | `apps/desktop/ui/src/types-generated/AppInfo.ts` está escrito a mano | `cargo run -p xtask -- gen-types` y commitear el resultado |
| M4 | Firma exacta de `CreateFileW`/`PHIDP_PREPARSED_DATA` no verificada | Si falla, el ajuste es local a `crates/evo-hal/src/windows_hid.rs` (tipos de parámetro) |

**BAJOS**

| # | Defecto |
| --- | --- |
| B1 | Las fuentes del frontend incluyen subconjuntos cirílico/griego que la app no usa (peso extra en el paquete, sin impacto en ejecución) |
| B2 | Las CSP de desarrollo incluyen orígenes de loopback (se revisará en Fase 8) |
| B3 | `xtask` duplica dos constantes de ruta con `check_compat` (cosmético) |

## 6. PRUEBAS FÍSICAS REQUERIDAS (Fase 0)

### 6.1 Compilación y gate automático (obligatorio antes de nada)

En **Windows 11 x64** con Rust estable + MSVC Build Tools + Windows SDK + Node 20 + pnpm 9:

```powershell
pnpm install --frozen-lockfile
pnpm --filter evo-controller-lab-ui build
cargo fmt --all
cargo build --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
cargo run -p xtask -- gen-types            # escribe los tipos TS reales
cargo run -p xtask -- check-compat
cargo run -p xtask -- check-no-testkit
cargo run -p xtask -- gen-types --check
pnpm --filter evo-controller-lab-ui tauri build --debug
```

Entregable: salida completa de los comandos (o simplemente "CI en verde" con el enlace a la
ejecución de GitHub Actions) + captura de la ventana abierta con la versión visible.

### 6.2 Volcado de hardware real con `evo-probe` (plantilla completa en
`docs/validation/templates/fase-0-probe.md`)

Con **cada mando del inventario**, uno por uno, con Steam/DS4Windows/HidHide cerrados:

```powershell
cargo run -p evo-probe -- list --pretty --output fixtures\probe\<AAAA-MM-DD>-<modelo>.json
cargo run -p evo-probe -- descriptor --path "<ruta del dispositivo>" --pretty
```

Por cada mando, entregar:

1. `fixtures/probe/<fecha>-<modelo>.json` (salida de `list`).
2. `fixtures/probe/<fecha>-<modelo>-descriptor.json` (salida de `descriptor`).
3. `fixtures/probe/meta.json` con procedencia (ver `fixtures/README.md`).
4. La plantilla cumplimentada con **Técnico:** y fecha.
5. Captura de pantalla del listado (recomendada).

Qué se responde con esto: si los VID/PID semilla de §3 son correctos, cuántas interfaces expone
cada mando, si hay número de serie (identidad estable), y el descriptor real con el que se
construirán las capacidades en la Fase 1.

### 6.3 Datos que el usuario debe completar (§19)

Estado vivo en `docs/project-inputs.md`.

- [ ] Máquina de referencia (CPU / RAM / GPU / Windows build) — **pendiente**.
- [ ] Inventario de mandos (modelo, revisión, ¿falla conocida?) — **pendiente**.
- [ ] Nombre del taller y del técnico para los informes — **pendiente**.
- [x] ¿Puede Arena compilar para Windows? → **No**, confirmado por el usuario el 2026-12-21
      (ver §3.2).

**Consecuencia formal**: al no compilar Arena para Windows, el estado máximo que este agente puede
declarar sobre código Rust es **PC** ("Pendiente de compilación y ejecución en Windows"), y el gate
automático real de Rust pasa a ser el CI de GitHub Actions o el equipo Windows del taller. Ningún
cambio de Rust de esta fase puede darse por verificado hasta esa ejecución.

## 7. Métricas de rendimiento medidas

Honestidad: **no se ha medido ningún objetivo de §13** (CPU, memoria, fps, arranque, soak), porque
requieren el motor y Windows. Lo único medido, del build del frontend:

| Métrica | Valor real |
| --- | --- |
| Tamaño del bundle JS de la ventana de Fase 0 | 147.08 kB (gzip 47.38 kB) |
| Tamaño del CSS | 21.08 kB (gzip 9.56 kB) |
| Tiempo de build de Vite | 800 ms |
| Duración de la suite de frontend | 10 pruebas en ~2.5 s |

Objetivos de §13: **no medidos** (ninguno es medible en Fase 0). Se empiezan a vigilar en la Fase 1.

## 8. Deuda técnica y decisiones a revisar

| # | Deuda | Prevista |
| --- | --- | --- |
| D1 | Rust sin compilar en este entorno | Primer CI / primera máquina Windows |
| D2 | Versiones de `windows`, `hidapi`, `ts-rs` sin verificar | Primer CI |
| D3 | Tipos TS escritos a mano | `xtask gen-types` |
| D4 | `Cargo.lock` no comprometido (no se pudo generar) | Se genera en el primer build y se compromete |
| D5 | CSP de desarrollo con loopback | Revisión de seguridad (Fase 8) |
| D6 | `evo-probe list` incluye `usage_page`/`usage` como `Option` siempre `Some` (simplificable) | Refactor menor en Fase 1 |

Decisiones que conviene revisar con el usuario:

1. **Ubicación en la raíz** del repositorio en lugar de un subdirectorio (ADR-0001).
2. **Rama de trabajo**: la de la sesión en lugar de `phase/0-…` (R8) — ver §2.
3. **`evo-hal` no está vacío**: contiene la lectura del descriptor HID porque `evo-probe
   descriptor` la necesitaba y porque el código Win32 debe vivir en `evo-hal` (§4.2). Se documenta
   como desviación mínima del "crates vacíos" de la Fase 0.
4. **`deny.toml` con `version = 2`**: ajustable según la versión de `cargo-deny`.

## 9. Criterios de aceptación de la Fase 0 (autoevaluación)

| Criterio | Estado |
| --- | --- |
| Build, clippy `-D warnings`, fmt, tests, typecheck, lint en verde | **Parcial**: frontend en verde; Rust **no verificado** |
| `tauri build --debug` genera la app y abre la ventana | **No ejecutado** |
| `xtask check-compat` y `check-no-testkit` funcionan | **No ejecutado** (lógica escrita; datos validados por script equivalente) |
| 6 ADR + 6 informes de spike escritos | **Sí** |
| Spike con hardware marcado "Pendiente de ejecución humana" con procedimiento exacto | **Sí** (S1 y S2; S3–S6 con procedimiento) |
| Ningún código de producto fuera del alcance | **Sí** |
| Test de deriva de tipos TS | **Implementado en `xtask`**; ejecución pendiente |
| Repositorio compilable con CI en verde | **Pendiente del humano** |

Conclusión: la fase está **entregada para revisión**, no "terminada" en el sentido de R5, porque su
gate automático principal (Rust/Windows) no se ha podido ejecutar en este entorno. No se avanza a
la Fase 1.
