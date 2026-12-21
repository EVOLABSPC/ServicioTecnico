# EVO CONTROLLER LAB

Laboratorio de diagnóstico de mandos de videojuegos para **Windows 11 x64**, con calidad de
producto comercial, pensado para un servicio técnico. Funciona 100 % sin internet, sin telemetría
y sin servicios externos.

> **Estado del proyecto: Fase 0 completada (esqueleto, arquitectura y decisiones).**
> No hay lógica de producto implementada todavía. Consulta
> [`docs/progress/PROGRESS.md`](docs/progress/PROGRESS.md).

## Qué hace (objetivo del producto)

1. El técnico conecta un mando por USB.
2. La aplicación lo detecta automáticamente.
3. Identifica fabricante, modelo, VID y PID.
4. Reconoce capacidades y protocolo.
5. Muestra una representación visual del mando.
6. Lee botones y ejes en tiempo real.
7. Ejecuta pruebas de diagnóstico guiadas.
8. Detecta posibles anomalías (con evidencia, no con opiniones).
9. Genera un informe técnico en PDF.
10. Guarda el historial localmente (SQLite).

Diferencial frente a un "gamepad tester" web: diagnóstico técnico medido, análisis de señal,
pruebas guiadas, evidencia verificable, informes y comparación antes/después de una reparación.

## Documentos de referencia

| Documento | Contenido |
| --- | --- |
| [`docs/ARENA_MASTER_SPEC.md`](docs/ARENA_MASTER_SPEC.md) | Especificación maestra (fuente de verdad). |
| [`AGENTS.md`](AGENTS.md) | Reglas de trabajo para cualquier persona o agente que toque el repositorio. |
| [`docs/00-vision.md`](docs/00-vision.md) | Visión, alcance y no-objetivos. |
| [`docs/architecture/overview.md`](docs/architecture/overview.md) | Arquitectura por capas y crates. |
| [`docs/architecture/adr/`](docs/architecture/adr/) | Decisiones de arquitectura registradas (ADR). |
| [`docs/architecture/spikes/`](docs/architecture/spikes/) | Incógnitas técnicas resueltas o pendientes. |
| [`docs/progress/PROGRESS.md`](docs/progress/PROGRESS.md) | Estado por fases. |
| [`docs/project-inputs.md`](docs/project-inputs.md) | Datos del proyecto aportados por el usuario (§19) y qué bloquea cada dato ausente. |
| [`data/compat/registry.toml`](data/compat/registry.toml) | Registro de compatibilidad honesto por VID/PID. |
| [`docs/validation/matrix.md`](docs/validation/matrix.md) | Matriz de validación física. |

## Requisitos de desarrollo

- **Windows 11 x64** (el motor nativo usa HID/XInput/PnP de Win32; el desarrollo de los crates
  puros es posible en otros sistemas, la app no).
- Rust estable (ver `rust-toolchain.toml`) + `rustfmt` + `clippy`.
- Node.js 20+ y **pnpm 9**.
- WebView2 (incluido en Windows 11).
- Dependencias del sistema para Tauri 2 en Windows: MSVC Build Tools + Windows SDK.

## Puesta en marcha

```powershell
pnpm install                                  # dependencias del frontend
pnpm --filter evo-controller-lab-ui typecheck # TypeScript estricto
pnpm --filter evo-controller-lab-ui test      # Vitest
cargo fmt --all -- --check                    # formato Rust
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p xtask -- check-compat            # data/compat coherente con la evidencia
cargo run -p xtask -- check-no-testkit        # evo-testkit fuera de producción
cargo run -p xtask -- gen-types --check       # tipos TS sin deriva
pnpm --filter evo-controller-lab-ui tauri dev # ventana Tauri (solo Windows)
```

## Herramientas de campo

```powershell
# Volcado de dispositivos HID reales detectados (JSON), para archivar en fixtures/probe/
cargo run -p evo-probe -- list --pretty

# Descriptor de reporte HID de un dispositivo concreto
cargo run -p evo-probe -- descriptor --path "\\?\hid#vid_054c&pid_09cc..."
```

`evo-probe` **nunca inventa datos**: si un mando no está conectado, no aparece en la salida. Las
capturas reales se archivan en `fixtures/` con su `meta.json` de procedencia y solo se usan en
pruebas.

## Estructura

```
crates/        workspace Rust (evo-core … evo-testkit)
tools/         evo-probe, evo-capture, xtask
apps/desktop/  src-tauri (Tauri 2) + ui (React + TypeScript + Vite)
data/compat/   registro de compatibilidad versionado
docs/          especificación, arquitectura, protocolos, diagnóstico, validación, progreso
fixtures/      capturas y volcados REALES de hardware (evidencia, nunca datos de ejemplo)
```

## Licencia y terceros

Código propio bajo licencia MIT (ver `LICENSE`). Las dependencias y sus licencias, con sus
obligaciones de atribución, están en [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).

## Aviso de alcance

EVO CONTROLLER LAB **mide y describe** lo que el mando reporta. No certifica autenticidad de
fabricante, no afirma compatibilidad universal y no puede medir latencia física extremo a extremo
sin hardware externo. Los veredictos siempre citan la evidencia y el umbral utilizados.
