# Inspección del repositorio (R1) — Fase 0

Fecha de la inspección: 2026-12-21. Rama de trabajo:
`arena/5dee3068-serviciotecnico`, creada desde `b6932fdb3584fd59a74de7290c36ad78959d8a63`
(`main`). Remoto: `https://github.com/EVOLABSPC/ServicioTecnico.git`.

## 1. Estado de Git

```text
$ git status
On branch arena/5dee3068-serviciotecnico
nothing to commit, working tree clean

$ git log --oneline -10
b6932fd Initial commit

$ git branch -a
* arena/5dee3068-serviciotecnico
  main
  remotes/origin/HEAD -> origin/main
  remotes/origin/main
```

- Un único commit en el historial (`Initial commit`), sin ramas de trabajo previas.
- Árbol limpio antes de empezar: todo lo que aparece a partir de ahora es trabajo de esta
  fase.

## 2. Contenido encontrado

```text
$ ls -la
-rw-r--r-- 1 user user 26 Dec 21 03:56 README.md
```

Contenido íntegro del `README.md` encontrado:

```markdown
# ServicioTecnico
Service
```

- **No hay código**: ni Rust, ni JavaScript, ni configuración de build, ni CI.
- **No hay documentación** previa, ni `.gitignore`, ni licencia, ni avisos de terceros.
- **No hay fixtures ni datos** que preservar (R6 no aplica: no existe código funcional que
  respetar).

## 3. Decisiones derivadas de la inspección

| Hallazgo | Decisión |
| --- | --- |
| El repositorio está vacío salvo un `README.md` de dos líneas | EVO CONTROLLER LAB se ubica en la **raíz del repositorio** tal como describe §6. No hay colisión de rutas, así que no hace falta reubicar nada ni crear un subdirectorio `evo-controller-lab/`. Queda registrado en ADR-0001. |
| El `README.md` existente describe el repositorio, no el producto | Se **reescribe** como README del producto, conservando su función de punto de entrada. No se pierde información relevante (contenido original citado arriba). |
| No hay `.gitignore` | Se crea con reglas para Rust, Node, Tauri, artefactos de la app y secretos. |
| No hay historial que preservar | Se puede fijar el stack sin restricciones heredadas. |
| El remoto está en GitHub (`EVOLABSPC/ServicioTecnico`) | R10 sigue vigente: en esta fase no se publica nada, no se crean releases ni deployments. |

## 4. Entorno de ejecución del agente (limitación importante)

La especificación (§16) obliga a declarar lo que **no** se ha podido ejecutar. Comprobado
en este entorno:

| Comprobación | Resultado real |
| --- | --- |
| `rustc --version` / `cargo --version` | **No instalado** (`command not found`). |
| `rustup` | **No instalado**. |
| Acceso a `static.rust-lang.org` (toolchain) | **Bloqueado** (SSL_ERROR_SYSCALL). |
| Acceso a `index.crates.io` / `static.crates.io` | **Bloqueado**. |
| `node --version` / `npm --version` | v22.22.3 / 10.9.8 (funciona). |
| `registry.npmjs.org` | **Accesible** (`HTTP 200`). |
| `pnpm` | Instalado (`9.15.9`) desde npm. |
| Sistema operativo del entorno | Linux (no Windows). |

Consecuencias, que se reflejan en el informe de fase:

1. **El workspace Rust no se ha podido compilar ni testear aquí.** No hay toolchain y no
   hay acceso al registro de crates. Todo el código Rust de esta fase está escrito y
   revisado a mano, y queda como **"Pendiente de compilación y ejecución en Windows"** hasta
   que se ejecute el CI o el propio equipo del taller.
2. **No se ha podido ejecutar `tauri build --debug`** (requiere Windows/WebView2 y,
   además, el toolchain Rust).
3. **La parte de frontend sí se ha ejecutado de verdad**: `pnpm install`, `tsc --noEmit`,
   `eslint`, `vitest run` y `vite build` se han ejecutado en este entorno con resultados
   reales (ver `docs/progress/phase-0-report.md`, que cita la salida).
4. No se ha podido ejecutar `evo-probe` contra hardware real: no hay mandos conectados a
   este entorno y no es Windows.

## 5. Comprobaciones que quedan asignadas al humano/CI

- `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`.
- `cargo run -p xtask -- check-compat`, `check-no-testkit`, `gen-types --check`.
- `tauri build --debug` y apertura de la ventana.
- `evo-probe list` / `descriptor` con cada mando del inventario.
