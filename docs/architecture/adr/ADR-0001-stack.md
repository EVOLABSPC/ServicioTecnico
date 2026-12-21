# ADR-0001 — Stack tecnológico y ubicación del proyecto

- **Estado**: Aceptado
- **Fecha**: 2026-12-21
- **Fase**: 0

## Contexto

Hay que construir un laboratorio de diagnóstico de mandos para Windows 11 x64, con lectura en
tiempo real a frecuencia nativa, análisis de señal medido, informes PDF y persistencia local,
funcionando sin internet. El repositorio estaba vacío (solo un `README.md` de dos líneas), por
lo que no hay restricciones heredadas.

El stack viene **cerrado por la especificación** (§7). Este ADR lo registra, justifica por qué
es adecuado y documenta dónde se ubica el proyecto dentro del repositorio.

## Decisión

### 1. Ubicación

EVO CONTROLLER LAB ocupa la **raíz del repositorio** `EVOLABSPC/ServicioTecnico`, con la
estructura de §6. No se usa el subdirectorio `evo-controller-lab/` del esquema porque no hay
código previo con el que colisionar: añadir un nivel extra solo complicaría las rutas de CI,
Tauri y las herramientas. (El árbol de §6 se interpreta como el contenido de la raíz.)

### 2. Stack

| Capa | Elección | Motivo |
| --- | --- | --- |
| Contenedor | Tauri 2 | WebView2 ya presente en Windows 11; binario pequeño; IPC tipado; CSP y capabilities controlables. |
| Motor | Rust estable, edición 2021 | Seguridad de memoria en código que habla con APIs del sistema; `unsafe` confinable en un crate. |
| HID | `hidapi` (backend nativo de Windows) | Enumeración y lectura bloqueante con timeout; API estable. El descriptor de reporte se obtiene por `HidP_*` (S1). |
| Win32 | crate `windows` | Bindings oficiales generados de Microsoft; XInput, CfgMgr32, QPC, temporizadores. |
| Persistencia | `rusqlite` (bundled) + `rusqlite_migration` | SQLite embebido sin dependencias externas; migraciones versionadas. |
| Serialización | `serde` / `toml` / `serde_json` | Estándar de facto; el registro de compatibilidad es un TOML legible y auditable. |
| Tipos TS | `ts-rs` | Una sola fuente de verdad para DTOs; CI detecta deriva. |
| Logs | `tracing` + `tracing-appender` | Logs locales rotativos, sin red. |
| Canales | `crossbeam-channel` | Colas acotadas de alto rendimiento entre hilos. |
| Frontend | React + TypeScript estricto + Vite | Ecosistema maduro; Vite da arranque instantáneo y build estático (sin CDN). |
| Gráficas | Canvas 2D propio + `uplot` | Fluidez sin GPU; `uplot` es pequeño y dibuja canvas, no WebGL. |
| PDF | `printpdf` o `genpdf` + `plotters` | Decidido en el spike S4. |

### 3. Decisiones de configuración relevantes

- **No se usa `panic = "abort"`** en release: la política de vibración (§5) depende de que los
  *drop guards* y el *panic hook* puedan ejecutarse para detener los motores.
- **Rust fijado por `rust-toolchain.toml`** con `components = ["rustfmt", "clippy"]` y target
  `x86_64-pc-windows-msvc`, para que CI y desarrollo local coincidan.
- **`forbid(unsafe_code)`** en todos los crates salvo `evo-hal`, que usa `deny` + `allow`
  localizado.

## Consecuencias

- **Positivas**: stack probado, binario pequeño, sin runtime de red, `unsafe` confinado,
  tipos sincronizados entre Rust y TS, todo el producto compila en Windows sin dependencias
  externas en tiempo de ejecución.
- **Negativas / costes**: hay que mantener `ts-rs` (y su comprobación de deriva) en cada
  cambio de DTO; Tauri exige que el frontend esté construido antes de compilar `src-tauri`;
  el desarrollo del motor requiere una máquina Windows (no se puede probar el hardware en
  Linux).
- **Riesgos asociados**: 20 y 21 (versiones no verificadas por falta de acceso al registro de
  crates en el entorno del agente).

## Alternativas descartadas

- **Electron**: binario mucho mayor, más memoria, y no aporta nada frente a Tauri en
  Windows 11 (WebView2 ya está).
- **WinUI 3 / WPF**: excelente integración con Windows, pero obliga a C#/XAML y a duplicar el
  motor o a usar P/Invoke desde .NET; el análisis numérico y los parsers son más seguros y
  rápidos en Rust.
- **Aplicación web + WebHID/Gamepad API**: prohibido por R13 y técnicamente insuficiente
  (sin acceso a descriptores ni a la frecuencia nativa con las garantías necesarias).
