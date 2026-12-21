# Progreso — Taller Pro

## Estado de Fase 01 · ejecución 2

| Entregable | Estado | Evidencia / límite actual |
|---|---|---|
| Auditoría y arquitectura | ✅ | [REPO_AUDIT](REPO_AUDIT.md), arquitectura, modelo y ADR existentes; no se repitió la auditoría. |
| PostgreSQL real de desarrollo | ✅ | PostgreSQL 17.12 embebido en `.local/postgres-dev`, puerto 5432, base `taller_pro`; health check API previamente respondió `database: ok`. |
| Migración y seed bootstrap | 🟡 | La migración versionada `20261221000000_phase01_foundation` está aplicada por runner SQL loopback; bootstrap se ejecutó dos veces y después se volvió a sembrar con permisos Fase 01. `migrate:local` informó “Already applied”; comparación del catálogo contra una DB limpia sin deriva (columnas, constraints, índices, enums). `prisma migrate deploy/status` nativos no se pudieron verificar localmente: Prisma schema engine no pudo descargarse por TLS. CI sí contiene `migrate deploy` + `migrate status`, pero el workflow remoto no se ejecutó desde esta sesión. |
| API base/errores/health | ✅ | Health, versionado y 404 comprobados previamente; respuesta de error JSON común, logging con cookies/Authorization redacted. |
| Auth y propietario inicial | ✅ | Setup de primer propietario, login con errores indistinguibles, contraseña bcrypt, access JWT de corta duración, cookies refresh HttpOnly, refresh rotativo persistido como hash, detección/revocación de reutilización, logout, cambio de contraseña y CLI interactivo. |
| Controles de auth | ✅ | Validación de Origin (incluye proxy de Vite en entornos no productivos solo desde loopback; producción estricta), doble cookie/header CSRF, rate limit por IP/cuenta y setup, secretos mínimos, auditoría y protección del último propietario. Test PostgreSQL comprueba origen proxy de preview y rechazo de origen ausente/no confiable. |
| RBAC/usuarios/idempotencia | ✅ | Middleware valida estado actual del usuario y permisos en PostgreSQL; listado/alta/edición/activación, revocación inmediata, cambio obligatorio de contraseña e idempotencia con request HMAC. La gestión es tenant-scoped. |
| Dashboard/métricas | ✅ | Contadores calculados de órdenes abiertas, ingresos del día según zona horaria del taller y vencidas; estados y últimas recepciones consultados de PostgreSQL. Todas las tarjetas incluyen `Metric<T>`/calidad/fuente; los ceros proceden de conteos reales, no de defaults de UI. |
| Búsqueda global | 🟡 | Búsqueda real por cliente/equipo/orden y filtros por permisos/taller. Resultados son informativos, no enlazan a pantallas CRUD de fases posteriores que aún no existen. |
| Actividad y configuración | ✅ | Feed de auditoría legible; ajustes de nombre/moneda/zona horaria transaccionales y auditados. Impuestos/logo no tienen editor; la UI lo declara y no expone acciones ficticias. |
| UI auth/dashboard/usuarios/settings | ✅ | Flujos es-AR responsive, accesibles, sin pantallas de módulos futuros. Cambio obligatorio de contraseña, carga/errores/vacíos y búsqueda funcional. |
| PWA/offline | 🟡 | Manifest, iconos y service worker app-shell existen; no se verificó instalación/offline en navegador. No hay sincronización ni cola offline. |
| Demo seed/purge | ✅ | Idempotentes, producción bloqueada y loopback-only; datos marcados `isDemo`, purge conserva registros referenciados. Se ejecutó seed dos veces y purge sobre PostgreSQL temporal; también se verificó rechazo con `NODE_ENV=production`. |
| Integración PostgreSQL/auth/RBAC/dashboard/settings/búsqueda | ✅ | `pnpm test`: 13 tests API (incluye PostgreSQL real temporal) + 4 shared + 1 web; cobertura de Origin/CSRF, rate limit, refresh reuse, guard de DB, RBAC, último propietario, aislamiento tenant, auditoría, métricas, búsqueda y settings. Exige `TEST_DATABASE_URL` a la DB administrativa `postgres` y rechaza cualquier `DATABASE_URL` heredado. |
| E2E Chromium | ✅ | `pnpm test:e2e`: recorrido real sobre DB PostgreSQL temporal: setup, dashboard, búsqueda, alta de usuario, cambio obligatorio de clave, RBAC, desactivación/revocación, actividad, settings y logout mobile; 1 test aprobado. El runner requiere `TEST_DATABASE_URL` en la DB administrativa `postgres`, falla si `DATABASE_URL` está definido, crea/borra DB `taller_e2e_*` aislada; Playwright rechaza conexiones no temporales o fuera del runner. |
| CI | 🟡 | Workflow contiene migración/status, seed, typecheck, lint, tests, build y E2E con PostgreSQL; no se ejecutó un workflow remoto en GitHub durante esta sesión. |
| Anexo A | ⚠️ | Solo se recibió el marcador de posición; no se reconstruyó ni inventó contenido. Ver [MASTER_SPEC](MASTER_SPEC.md). |

## Verificaciones ejecutadas en esta ejecución

- `pnpm typecheck` ✅
- `pnpm lint` ✅
- `env -u DATABASE_URL TEST_DATABASE_URL=postgresql://…/postgres pnpm test` ✅ — API 13/13; shared 4/4; web 1/1.
- `pnpm build` ✅ — API, shared y web.
- `env -u DATABASE_URL TEST_DATABASE_URL=postgresql://…/postgres pnpm test:e2e` ✅ — 1/1, Chromium empaquetado; el runner crea una DB PostgreSQL temporal aislada.
- `pnpm db:migrate:local` ✅ — historia local coincide y migration aparece aplicada.
- `pnpm db:verify:drift` ✅ — catálogo PostgreSQL coincide con la aplicación limpia de la migración.
- `pnpm seed:bootstrap` ✅ — ejecutado contra PostgreSQL local; no crea usuarios.
- `prisma migrate deploy` y `prisma migrate status` nativos ⚠️ — intentados previamente; engine externo no descargable desde el sandbox por TLS. No se presentan como verificados localmente.

## Uso local y guardas

```bash
pnpm db:dev:start
pnpm db:migrate:local
pnpm --filter @taller-pro/api seed:bootstrap
pnpm dev
# Primer propietario: setup en UI o CLI interactivo
pnpm --filter @taller-pro/api create-owner

# Solo PostgreSQL de desarrollo loopback; el opt-in es obligatorio
ENABLE_DEMO_DATA=1 pnpm demo:seed
ENABLE_DEMO_DATA=1 pnpm demo:purge
```

`demo:seed`/`demo:purge` rechazan producción y destinos no-loopback. El seed no fabrica usuarios ni contraseñas. El purge afecta exclusivamente filas `isDemo=true` sin relaciones restantes.

## Preservación Git y verificación desde clon limpio

- Rama `arena/8e9aaf6c-serviciotecnico` subida a `origin`; el árbol de trabajo quedó limpio tras los commits atómicos.
- Commits de entrega: `f8f8c6c` (migración/tooling PostgreSQL), `60ebdb4` (auth/sesiones), `150a492` (usuarios/RBAC/auditoría), `62b7437` (dashboard/búsqueda/actividad/configuración), `9cbe270` (frontend), `b1de053` (demo/E2E/aislamiento de DB) y `e70089d` (documentación/ignore).
- Clon remoto fresco en `/tmp/verify`: `pnpm install --frozen-lockfile` ✅; `pnpm lint` ✅.
- Verificación completa desde cero **no aprobada**: `pnpm typecheck` y `pnpm build` se detienen durante `prisma generate`, porque este entorno no puede establecer TLS con `https://binaries.prisma.sh` para descargar el engine (`Client network socket disconnected before secure TLS connection was established`). No se marca el criterio clean-clone como ✅; requiere reintentar en un entorno con acceso al host de Prisma o engines ya provisionados.
- Verificación local previa al commit (con PostgreSQL real temporal y `TEST_DATABASE_URL`): typecheck/lint/test/build/E2E/migración local/drift y `git diff --check` terminaron con exit 0.

## Deuda / fuera de alcance aún

- El estado nativo Prisma `migrate deploy/status` debe confirmarse en un entorno con acceso al schema engine; CI se configuró para esa comprobación, pero falta evidencia de ejecución remota.
- La instalación PWA y el comportamiento offline no se comprobaron; no existe sincronización offline.
- La búsqueda informa coincidencias, pero las páginas de detalle y CRUD de clientes/equipos/órdenes pertenecen a fases posteriores y no se simulan aquí.
- Configuración fiscal/logo no es editable desde la UI; solo nombre, moneda y zona horaria.
- No hay datos demo cargados en la base principal; el E2E y la prueba del demo seed/purge usan bases temporales y descartables.
- Fase 02 y posteriores no iniciadas.
- Anexo A fuente original no suministrado; se conserva el marcador sin reconstrucción.
