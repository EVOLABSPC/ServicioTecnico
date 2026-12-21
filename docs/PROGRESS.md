# Progreso — Taller Pro

## Estado actual de Fase 01

| Entregable | Estado | Evidencia |
|---|---|---|
| Inspección y decisión arquitectónica | ✅ | [REPO_AUDIT](REPO_AUDIT.md), [ARCHITECTURE](architecture/ARCHITECTURE.md), [ADR-0001](adr/0001-stack-y-estructura.md) |
| Fuente maestra (Anexo A) | 🟡 | Solo se recibió el marcador; ver [MASTER_SPEC](MASTER_SPEC.md) |
| Monorepo, CI, contenedores y tooling | ⬜ | Próximo bloque |
| Prisma, migraciones y seed | ⬜ | Próximo bloque |
| API, autenticación, RBAC, auditoría e idempotencia | ⬜ | Próximo bloque |
| Dashboard, búsqueda y configuración | ⬜ | Próximo bloque |
| Frontend/PWA/E2E/demo | ⬜ | Pendiente |

## Hoja de ruta (fases 01–09)
| Fase | Alcance | Estado |
|---|---|---|
| 01 | Fundación, seguridad, dashboard y configuración | 🟡 En progreso |
| 02 | Clientes, equipos y órdenes | ⬜ Pendiente |
| 03 | Diagnóstico, presupuestos y reparaciones | ⬜ Pendiente |
| 04 | Finanzas, caja y movimientos | ⬜ Pendiente |
| 05 | Inventario y compras | ⬜ Pendiente |
| 06 | Comunicación y seguimiento | ⬜ Pendiente |
| 07 | Productividad y técnicos | ⬜ Pendiente |
| 08 | Informes y analítica | ⬜ Pendiente |
| 09 | IA e integraciones | ⬜ Pendiente |

## Decisiones técnicas
- Stack objetivo, capas, PostgreSQL frente a Firebase, contratos y convenciones: [ADR-0001](adr/0001-stack-y-estructura.md).
- No se detectó código previo funcional que migrar.

## Comandos útiles
Aún no existen scripts de workspace. Entorno observado: Node v22.22.3/npm 10.9.8; `pnpm` y `docker` no están instalados. Cuando se cree el monorepo, actualizar con comandos exactos de reproducción.

## Deuda técnica / problemas conocidos
- Falta el texto completo del Anexo A; no se debe completar por inferencia.
- Falta confirmar disponibilidad de PostgreSQL local o Docker para pruebas reales.

## Próximos pendientes priorizados
1. Crear workspace, tooling, CI y compose; ejecutar instalación/typecheck/lint.
2. Definir esquema Prisma, migración SQL, seed y documentación ER.
3. API `/health`, errores estructurados y persistencia idempotente.
4. Auth/RBAC y sus pruebas con PostgreSQL real; después dashboard y búsqueda.
5. Frontend, PWA, E2E, demo marcada, seguridad y documentación final.

## Decisiones que requieren al usuario
Ninguna bloqueante para continuar. Se requiere el Anexo A completo para archivarlo literalmente.
