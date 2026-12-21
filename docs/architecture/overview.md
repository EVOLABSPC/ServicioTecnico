# Arquitectura — visión general

## Principio rector

**Una sola dirección de dependencias, un solo dueño por responsabilidad.** La interfaz no
sabe qué es un `HIDP_CAPS`; el motor no sabe qué es un componente React. En medio, `evo-app`
expone casos de uso.

```
┌─────────────────────────────────────────────────────────────────────────────┐
│ apps/desktop/ui        React + TS (módulos A–H)     · nunca habla con evo-hal │
├─────────────────────────────────────────────────────────────────────────────┤
│ apps/desktop/src-tauri Comandos y eventos (lista blanca)                     │
├─────────────────────────────────────────────────────────────────────────────┤
│ crates/evo-app         Casos de uso + DTOs + FrameHub                        │
├───────────────┬──────────────────┬───────────────────┬──────────────────────┤
│ evo-diagnostics│ evo-storage      │ evo-reports       │ evo-local-api (solo   │
│ (pruebas)      │ (SQLite)         │ (PDF)             │  contrato, apagado)   │
├───────────────┴──────────────────┴───────────────────┴──────────────────────┤
│ evo-signal (normalización + estadística)  ·  evo-protocols (parsers puros)   │
├─────────────────────────────────────────────────────────────────────────────┤
│ evo-registry (VID/PID → modelo, familia, adaptador, compat)                  │
├─────────────────────────────────────────────────────────────────────────────┤
│ evo-hal (HID / XInput / PnP / hotplug / QPC) — ÚNICO con Windows y unsafe    │
├─────────────────────────────────────────────────────────────────────────────┤
│ evo-core (tipos, traits, errores) — raíz del grafo                           │
└─────────────────────────────────────────────────────────────────────────────┘
```

## Mapa de módulos A–I → código

| Módulo | Responsabilidad | Dónde vive |
| --- | --- | --- |
| A · Detección | Enumeración idescubrimiento, hotplug con debounce | `evo-hal` (`enumerator`, `hotplug`, Fase 1) |
| B · Identificación | VID/PID, cadenas, serie, capacidades, compat | `evo-hal` (identidad) + `evo-registry` |
| C · Lectura | Transportes y sesiones de lectura | `evo-hal` (`session`, Fase 1) |
| D · Normalización | raw → norm, conservando el crudo | `evo-signal` |
| E · Adaptadores | bytes → estado; comando → bytes | `evo-protocols` |
| F · Diagnóstico | Pruebas, métricas, veredictos, asistente | `evo-diagnostics` |
| G · UI | React/TS, SVG, gráficas | `apps/desktop/ui` |
| H · Persistencia | SQLite, migraciones, repositorios | `evo-storage` |
| I · Informes | Modelo de informe, PDF, comparación | `evo-reports` |

## Reglas de dependencia (verificadas por revisión y por CI)

1. `evo-core` no depende de ningún crate EVO.
2. `evo-hal` depende solo de `evo-core`.
3. `evo-protocols` depende solo de `evo-core` y **no hace I/O**.
4. `evo-signal` depende solo de `evo-core` (sin dependencias pesadas).
5. `evo-diagnostics` depende de `evo-core` y `evo-signal`; **nunca** de `evo-hal`.
6. `evo-app` compone; es la única capa que Tauri invoca.
7. `evo-testkit` **solo** como `dev-dependency` (chequeo `xtask check-no-testkit`).
8. `#![forbid(unsafe_code)]` en todos salvo `evo-hal`, que declara
   `#![deny(unsafe_code)]` y lo permite exclusivamente en su módulo Win32.

## Por qué estas piezas y no otras

- **Sin async en el hardware**: las APIs de HID son bloqueantes; un hilo por dispositivo con
  timeout es más simple y más robusto que un runtime async, y evita jitter añadido.
- **Adaptadores puros**: al ser funciones `bytes → estado`, se prueban con millones de
  entradas arbitrarias (proptest) sin hardware, y el hardware solo aparece en `evo-hal`.
- **Normalización separada del parseo**: permite cambiar la convención de ejes
  (X→derecha+, Y→arriba+) sin tocar ningún protocolo, y garantiza que el valor crudo nunca se
  pierde.
- **`evo-app` como único punto de entrada**: hoy Tauri, mañana una API HTTP local; los casos
  de uso no cambian (ver `docs/api/local-api-contract.md`).
- **`evo-registry` declarativo**: la verdad sobre compatibilidad está en un fichero versionado
  y auditable, no repartida en `if vid == 0x054C`.

## Estado de implementación (Fase 0)

| Pieza | Estado |
| --- | --- |
| Workspace, 11 crates, reglas | Implementado (esqueleto) |
| `evo-core`: `AppInfo` + DTO generado | Implementado y probado automáticamente |
| `evo-hal`: lectura de descriptor HID (Win32) | Pendiente de compilación y validación física |
| `evo-app`: `app_info()` | Implementado y probado automáticamente |
| Tauri + ventana mínima + comando IPC | Pendiente de ejecución en Windows |
| UI: ventana de fase, tokens, i18n, IPC tipado | Implementado y probado automáticamente (no valida contra el binario Tauri) |
| `evo-probe list` | Pendiente de ejecución en Windows |
| `evo-probe descriptor` | Pendiente de compilación y validación física |
| `xtask check-compat` / `check-no-testkit` / `gen-types` | Pendiente de compilación (sin toolchain en el entorno del agente) |
| Motor de lectura, protocolos, diagnóstico, persistencia | No implementado (fases 1–7) |

Ver `docs/progress/PROGRESS.md` para el estado vivo.
