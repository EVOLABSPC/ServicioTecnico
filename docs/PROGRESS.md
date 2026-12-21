# Progreso — Taller Pro

## Estado actual de Fase 01

| Entregable | Estado | Evidencia |
|---|---|---|
| Inspección y arquitectura | ✅ | [REPO_AUDIT](REPO_AUDIT.md), [ARCHITECTURE](architecture/ARCHITECTURE.md), [ADR-0001](adr/0001-stack-y-estructura.md) |
| Monorepo/tooling, CI y Compose | 🟡 | `pnpm install --frozen-lockfile`, typecheck, lint y build pasan; Compose y CI definidos pero no ejecutados en este entorno |
| Prisma schema/client y migración | ⚠️ | `prisma validate` y `prisma generate` pasan; migración versionada, `migrate deploy` terminó con `External error id#0`; no hay PostgreSQL ni Docker local |
| Bootstrap seed | ⚠️ | Roles, permisos, 12 estados y categorías en `apps/api/prisma/seed.ts`; no pudo correrse contra una base |
| API base, errores, logging, health e idempotencia | ⚠️ | Implementación en `apps/api/src`, typecheck pasa; health y persistencia requieren PostgreSQL; sin integración DB ejecutada |
| Auth, sesiones, rate limit, CSRF, RBAC aplicado, gestión de usuarios/auditoría | ⬜ | No implementado |
| Dashboard, búsqueda, actividad y configuración API | ⬜ | No implementado |
| UI de login/setup, layout, búsqueda real, dashboard y configuración | ⬜ | No implementado; shell web indica explícitamente que la fundación sigue en progreso |
| Sistema visual | 🟡 | Tokens Tailwind y shell inicial en `apps/web`; componentes accesibles requeridos aún no existen |
| PWA app shell | ⚠️ | Manifest, iconos y service worker creados; instalación/offline shell no comprobados en navegador |
| Pruebas unitarias | ✅ | `pnpm test`: 7/7 pasando (Metric, permisos, Zod, env, calidad visual) |
| Integración con PostgreSQL y recorrido de aceptación | ⬜ | No ejecutado; no hay servidor DB disponible |
| E2E | ⚠️ | Smoke test Playwright definido; `pnpm test:e2e` no inicia porque falta Chromium |
| Fuente maestra Anexo A | 🟡 | El prompt solo incluyó marcador de posición; ver [MASTER_SPEC](MASTER_SPEC.md) |

## Hoja de ruta (fases 01–09)
| Fase | Alcance | Estado |
|---|---|---|
| 01 | Fundación, seguridad, dashboard y configuración | 🟡 En progreso; no cumple DoD |
| 02 | Clientes, equipos y órdenes | ⬜ Pendiente |
| 03 | Diagnóstico, presupuestos y reparaciones | ⬜ Pendiente |
| 04 | Finanzas, caja y movimientos | ⬜ Pendiente |
| 05 | Inventario y compras | ⬜ Pendiente |
| 06 | Comunicación y seguimiento | ⬜ Pendiente |
| 07 | Productividad y técnicos | ⬜ Pendiente |
| 08 | Informes y analítica | ⬜ Pendiente |
| 09 | IA e integraciones | ⬜ Pendiente |

## Decisiones técnicas
- Stack, comparación relacional, modelo y tradeoffs: [ADR-0001](adr/0001-stack-y-estructura.md).
- Repositorio original casi vacío; no había legado. No se eliminó ni movió código original.
- Prisma está configurado con adaptador PostgreSQL/engine client y schema engine JS experimental. La generación funciona; migrar requiere probar una PostgreSQL real (ver ADR).

## Comandos útiles
```bash
corepack enable pnpm
cp .env.example .env                  # reemplazar ACCESS_TOKEN_SECRET por secreto local aleatorio
# con Docker disponible:
docker compose up -d postgres
pnpm install
pnpm --filter @taller-pro/api prisma generate
pnpm --filter @taller-pro/api prisma migrate deploy
pnpm --filter @taller-pro/api seed:bootstrap
pnpm dev
pnpm typecheck && pnpm lint && pnpm test && pnpm build
pnpm test:e2e                           # requiere Chromium de Playwright
```

## Deuda técnica / problemas conocidos
- No hay autenticación, autorización aplicada, dashboard, búsqueda ni configuración funcional. No usar este estado como aplicación de taller.
- Migración versionada no aplicada en PostgreSQL. En el sandbox `pnpm ... migrate:deploy` devolvió `External error id#0`; `docker`, `psql` y servidor PostgreSQL no existen.
- E2E no ejecutado: el runner carece del binario Chromium. Unit tests no son integración.
- El middleware de idempotencia está preparado, pero no hay rutas de escritura ni pruebas de concurrencia/replay.
- PWA no tiene cola offline; no se sirve contenido de negocio offline.
- No se implementó seed demo/purge; la base bootstrap no crea usuarios.
- Anexo A fuente no suministrado.

## Próximos pendientes priorizados
1. Con PostgreSQL y Chromium: comprobar migración limpia, bootstrap seed, probar el server y ejecutar E2E; corregir la cadena `engine = js` si falla.
2. Auth CLI del primer propietario, login/logout/refresh rotativo, CSRF, rate limit, middleware RBAC y auditoría; integrar contra PostgreSQL.
3. APIs dashboard `Metric<T>`, catálogos, búsqueda, actividad y configuración con permisos backend.
4. Tests Supertest/PostgreSQL para auth, permisos, dashboard, idempotencia, búsqueda y auditoría.
5. UI funcional Fase 01 con componentes accesibles, estados vacíos y flujo de login/dashboard/configuración.
6. `seed:demo`/purge, flujo E2E aceptación, manual recorrido, revisión DoD y documentación final.

## Decisiones que requieren al usuario
- No hay bloqueo de arquitectura. Para archivar el Anexo A literalmente hace falta el documento fuente real, no incluido en el prompt recibido.
