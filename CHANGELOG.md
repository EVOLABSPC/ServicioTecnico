# Changelog

Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y versionado
semántico. Las versiones aún no son públicas: el proyecto está en desarrollo por fases.

## [Unreleased]

### Added — Fase 0 (esqueleto, arquitectura y decisiones)

- Especificación maestra archivada en `docs/ARENA_MASTER_SPEC.md` y reglas operativas en
  `AGENTS.md`.
- Workspace Rust con los 11 crates de la arquitectura (`evo-core` … `evo-testkit`), reglas de
  dependencia y `#![forbid(unsafe_code)]` salvo en `evo-hal`.
- Herramientas: `evo-probe` (v0: `list`, `descriptor`), esqueleto de `evo-capture`, `xtask`
  (`check-compat`, `check-no-testkit`, `gen-types`, `release-checklist`).
- Registro de compatibilidad inicial `data/compat/registry.toml` con estados honestos
  (`detected` / `pending_validation` / `unsupported`); ninguna entrada `implemented`.
- Aplicación de escritorio Tauri 2 con ventana mínima y comando IPC `app_info` (pipeline
  Rust↔UI verificado).
- Frontend React + TypeScript estricto + Vite con tokens de diseño, i18n base y pruebas Vitest.
- CI para `windows-latest`: fmt, clippy `-D warnings`, tests, typecheck, lint, `check-compat`,
  `check-no-testkit`, deriva de tipos y auditoría de dependencias.
- Documentación: visión, arquitectura, flujo de datos, hilos, riesgos, 6 ADR, 6 informes de
  spike, protocolos (fuentes y licencias), diagnóstico (métricas, umbrales, veredictos,
  evidencia), validación (matriz y plantillas), contrato de API local futura, diseño.
