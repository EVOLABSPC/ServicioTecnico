# Progreso — Taller Pro

## Estado actual de Fase 01

| Entregable | Estado | Evidencia |
|---|---|---|
| Inspección y arquitectura | ✅ | [REPO_AUDIT](REPO_AUDIT.md), [ARCHITECTURE](architecture/ARCHITECTURE.md), [ADR-0001](adr/0001-stack-y-estructura.md) |
| Monorepo, tooling, CI, Compose | ✅ | `pnpm install`, `pnpm typecheck`, `pnpm lint`, `pnpm build` ejecutados; workflows y `docker-compose.yml` creados (Compose aún no ejecutado) |
| Prisma schema/client y migración | ⚠️ | `prisma validate` y `prisma generate` pasan; migración SQL versionada, `migrate deploy` devuelve `External error id#0`, sin PostgreSQL/Docker instalado |
| Bootstrap seed | ⚠️ | roles, permisos, 12 estados y categorías implementados en `apps/api/prisma/seed.ts`, pendiente ejecución en PostgreSQL |
| API base / errores / logging / health / idempotencia | ⚠️ | Código en `apps/api/src`; typecheck pasa, health depende de DB y no se pudo ejecutar |
| Auth, sesiones, rate limit, CSRF, RBAC aplicado, usuarios/auditoría | ⬜ | No implementado |
| Dashboard, búsqueda, actividad y config API | ⬜ | No implementado |
| UI de login/setup, layout, dashboard, configuración y componentes accesibles | ⬜ | Solo shell informativo; sin rutas funcionales ni controles muertos |
| PWA app shell | 🟡 | manifest, iconos y SW; no probado en navegador |
| Pruebas unitarias | ✅ | `pnpm test`: 6 tests aprobados (contrato Metric/permisos, config y etiqueta de calidad) |
| Integración PostgreSQL y flujo manual requerido | ⬜ | Sin servicio PostgreSQL local; no hay tests de integración |
| E2E | ⚠️ | Smoke test Playwright definido; `pnpm test:e2e` no inicia por falta de Chromium en el entorno |
| Fuente maestra Anexo A | 🟡 | El prompt solo incluyó un marcador de posición; ver [MASTER_SPEC](MASTER_SPEC.md) |

## Hoja de ruta (fases 01–09)
| Fase | Alcance | Estado |
|---|---|---|
| 01 | Fundación, seguridad, dashboard y configuración | 🟡 En progreso; bloques base parciales |
| 02 | Clientes, equipos y órdenes | ⬜ Pendiente |
| 03 | Diagnóstico, presupuestos y reparaciones | ⬜ Pendiente |
| 04 | Finanzas, caja y movimientos | ⬜ Pendiente |
| 05 | Inventario y compras | ⬜ Pendiente |
| 06 | Comunicación y seguimiento | ⬜ Pendiente |
| 07 | Productividad y técnicos | ⬜ Pendiente |
| 08 | Informes y analítica | ⬜ Pendiente |
| 09 | IA e integraciones | ⬜ Pendiente |

## Decisiones técnicas
- Stack, comparación relacional y convención de modelo: [ADR-0001](adr/0001-stack-y-estructura.md).
- Repositorio original casi vacío; no existía legado que mover. No se eliminó ningún archivo original.
- Prisma usa adaptador PostgreSQL/engine client y schema engine JS experimental; la migración requiere validación posterior con PostgreSQL (detalle/limitación en ADR-0001).

## Comandos útiles
```bash
corepack enable pnpm
cp .env.example .env                   # reemplazar ACCESS_TOKEN_SECRET local
# iniciar PostgreSQL cuando Docker esté disponible:
docker compose up -d postgres
pnpm install
pnpm --filter @taller-pro/api prisma generate
pnpm --filter @taller-pro/api prisma migrate deploy
pnpm --filter @taller-pro/api seed:bootstrap
pnpm dev
pnpm typecheck && pnpm lint && pnpm test && pnpm build
pnpm test:e2e                            # requiere Chromium de Playwright
```

## Deuda técnica / problemas conocidos
- No existe autenticación, autorización aplicada, dashboard ni endpoints de producto. La app visible es solo fundación honesta, no un ERP funcional.
- El SQL de migración se versionó, pero no se aplicó/validó sobre PostgreSQL. El CLI retorna `External error id#0`; además `docker` y `psql` no están instalados en el sandbox.
- E2E no se ejecutó: falta el binario Chromium requerido por Playwright.
- No hay integración real de `Idempotency-Key` con rutas de escritura ni prueba de concurrencia; los endpoints de escritura todavía no existen.
- PWA solo cachea la shell; sin offline queue.
- Anexo A fuente no fue suministrado.

## Próximos pendientes priorizados
1. Proporcionar/instalar PostgreSQL y validar migration deploy + seed; corregir lo que falle.
2. Auth CLI de primer propietario, login/logout/refresh con rotación, CSRF, rate limit, middleware RBAC y auditoría, con integración DB real.
3. API dashboard (contrato `Metric<T>` y `INSUFFICIENT`), catálogos, búsqueda global, actividad y configuración con permisos.
4. Tests Supertest/DB: auth, reutilización refresh, permisos, dashboard, idempotencia, búsqueda y auditoría.
5. UI funcional completa de Fase 01; ampliar PWA y completar Playwright login/setup → búsqueda → logout.
6. `seed:demo` y purge seguros, documentación y revisión final DoD.

## Decisiones que requieren al usuario
- No hay bloqueante de arquitectura. Se necesita el Anexo A completo si debe archivarse literalmente; su contenido no estaba en el prompt.
