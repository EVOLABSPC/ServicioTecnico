# THIRD_PARTY_NOTICES

Atribuciones de software de terceros usado por EVO CONTROLLER LAB. Este archivo debe
actualizarse en la misma fase en que se añade una dependencia nueva (R12). La auditoría
automática se hace con `cargo deny check licenses` (configuración en `deny.toml`).

Política de licencias permitidas: MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib,
Unicode-3.0, MPL-2.0, CC0-1.0, Unlicense, BSL-1.0 (Boost). **Prohibido** GPL/LGPL/AGPL y
licencias comerciales incompatibles. Ninguna dependencia se copia dentro del repositorio:
se consume desde el gestor de paquetes.

## Fase 0 — dependencias declaradas

Las dependencias de Rust se declaran en el `[workspace.dependencies]` de `Cargo.toml`; en la
Fase 0 solo `evo-probe` usa `hidapi` y `tools/xtask` usa `toml`. El resto del árbol se activará
en las fases 1 y 2. Las licencias indicadas son las publicadas por cada proyecto; la fuente
verificable es `Cargo.lock` + `cargo deny check licenses` en CI.

### Rust (runtime)

| Crate | Versión | Licencia | Uso |
| --- | --- | --- | --- |
| hidapi | 2.x | MIT | Enumeración y lectura HID (Win32 nativo). Enumeración de dispositivos en `evo-probe` v0. |
| windows | 0.58.x (a fijar en S1) | MIT OR Apache-2.0 | API Win32 (HID, XInput, CfgMgr32, QPC). |
| serde / serde_json | 1.x | MIT OR Apache-2.0 | Serialización de DTOs y volcados JSON. |
| toml | 0.8.x | MIT OR Apache-2.0 | Lectura de `data/compat/registry.toml`. |
| thiserror | 2.x | MIT OR Apache-2.0 | Errores tipados. |
| anyhow | 1.x | MIT OR Apache-2.0 | Errores en los bordes (CLIs). |
| clap | 4.x | MIT OR Apache-2.0 | CLI de `evo-probe` / `evo-capture`. |
| ts-rs | 10.x | MIT | Generación de tipos TypeScript desde `evo-core`. |
| tauri / tauri-build | 2.x | MIT OR Apache-2.0 | Contenedor de escritorio (WebView2). |
| tracing / tracing-appender | 0.1.x / 0.2.x | MIT | Logs locales rotativos. |
| crossbeam-channel | 0.5.x | MIT OR Apache-2.0 | Canales de frames y del Recorder. |
| parking_lot | 0.12.x | MIT OR Apache-2.0 | Sincronización de bajo coste. |
| rusqlite (bundled) / rusqlite_migration | 0.3x / 1.x | MIT | SQLite embebido y migraciones. |
| uuid / time / sha2 | 1.x / 0.3.x / 0.10.x | MIT OR Apache-2.0 | Identidad, fechas, hash de informes. |
| printpdf o genpdf (+ plotters) | según S4 | MIT | Informes PDF y gráficas (decisión en S4). |

### Rust (solo desarrollo, nunca en producción)

| Crate | Licencia | Uso |
| --- | --- | --- |
| proptest | MIT OR Apache-2.0 | Pruebas de propiedades. |
| insta | Apache-2.0 | Snapshots / golden tests. |
| criterion | MIT OR Apache-2.0 | Benchmarks. |

### Frontend

| Paquete | Licencia | Uso |
| --- | --- | --- |
| react / react-dom | MIT | UI. |
| @tauri-apps/api | MIT OR Apache-2.0 | IPC con el backend. |
| zustand | MIT | Estado global mínimo. |
| uplot | MIT | Series temporales (a partir de Fase 3). |
| @fontsource/inter, @fontsource/jetbrains-mono | OFL-1.1 / Apache-2.0 (SIL OFL 1.1 para Inter) | Tipografías **locales** (sin CDN). |
| vite / typescript / vitest / @testing-library/* / eslint / prettier | MIT (typescript: Apache-2.0) | Cadena de desarrollo. |

## Créditos y referencias de protocolo

Las descripciones de protocolos de `docs/protocols/*.md` se basan en documentación pública
citada en cada archivo (con nombre, URL y licencia). **No se copia código GPL/LGPL** (por
ejemplo de drivers de Linux); solo se extraen hechos documentados (identificadores, offsets,
comandos) y se implementan de forma independiente.

- HID (Human Interface Device) 1.11 — USB Implementers Forum. Uso de hechos de especificación.
- XInput — documentación pública de Microsoft (API documentada; sin código).
- Descripciones de reportes DualShock 3/4, DualSense y Switch Pro — ver fuentes en cada
  documento de `docs/protocols/`.

## Marcas

Sony, DualShock, DualSense, PlayStation, Microsoft, Xbox, Nintendo, Switch y Joy-Con son marcas
de sus titulares. Se usan solo con fines de identificación de compatibilidad. Este proyecto no
está afiliado ni respaldado por ellos.
