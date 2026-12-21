# Taller Pro

Plataforma de gestión para talleres de reparación electrónica, comenzando por consolas. Monorepo TypeScript con React/Vite, Express, PostgreSQL/Prisma y pnpm. La Fase 01 habilita setup/login, sesiones seguras, permisos, usuarios, dashboard, búsqueda global de solo lectura, actividad y configuración básica del taller. No incluye CRUD ni pantallas de clientes/órdenes de fases posteriores.

## Requisitos
- Node.js 22 y pnpm 10.34.1 (Corepack recomendado).
- PostgreSQL 17 recomendado. La API no usa SQLite ni mocks como sustituto.

## Inicio local
```bash
corepack enable pnpm
cp .env.example .env
# Usar un ACCESS_TOKEN_SECRET aleatorio local de al menos 32 caracteres.
pnpm install
# Alternativa cuando no hay un PostgreSQL de desarrollo instalado:
pnpm db:dev:start
pnpm db:migrate:local
pnpm --filter @taller-pro/api seed:bootstrap
pnpm dev
```

También puede usarse Docker Compose y la migración nativa Prisma:
```bash
docker compose up -d postgres
pnpm --filter @taller-pro/api prisma generate
pnpm --filter @taller-pro/api prisma migrate deploy
pnpm --filter @taller-pro/api seed:bootstrap
pnpm dev
```
La app web está en http://localhost:5173 y el API health check en http://localhost:4000/health. El bootstrap instala catálogos/roles, pero no usuarios ni contraseñas por defecto. El primer propietario se crea desde el setup inicial o el CLI interactivo `pnpm --filter @taller-pro/api create-owner`; el CLI no recibe ni imprime la contraseña.

## Desarrollo, pruebas y datos demo
```bash
pnpm typecheck
pnpm lint
# Para los tests PostgreSQL, indicar admin DB `postgres` y no heredar DATABASE_URL:
env -u DATABASE_URL TEST_DATABASE_URL='postgresql://taller:<clave-local>@localhost:5432/postgres' pnpm test
env -u DATABASE_URL TEST_DATABASE_URL='postgresql://taller:<clave-local>@localhost:5432/postgres' pnpm test:e2e
pnpm build
pnpm db:verify:drift             # compara el catálogo con una migración limpia; solo loopback
pnpm verify:migrations:native     # requiere Docker y engines Prisma accesibles
ENABLE_DEMO_DATA=1 pnpm demo:seed
ENABLE_DEMO_DATA=1 pnpm demo:purge
```
Los runners de integración y E2E requieren `TEST_DATABASE_URL` apuntando a la base administrativa `postgres`; crean bases temporales con nombre aleatorio y las eliminan al terminar. Se niegan a iniciar si `DATABASE_URL` está definido, si el URL de test no apunta a `postgres` o si falta `TEST_DATABASE_URL`. La cuenta PostgreSQL debe poder crear y borrar bases. Demo seed/purge requieren `ENABLE_DEMO_DATA=1`, bloquean `NODE_ENV=production` y solo aceptan host loopback. Las filas generadas se marcan `isDemo=true`; el purge solo borra demo sin referencias y deja intactas las filas vinculadas a otra información.

## Verificación nativa de migraciones

`pnpm verify:migrations:native` inicia el servicio PostgreSQL `postgres` de Docker Compose si hace falta, crea dos bases efímeras (`taller_native_*` y `taller_shadow_*`), ejecuta `prisma migrate deploy`, `prisma migrate status`, `prisma migrate diff` contra el datamodel y corre el seed bootstrap dos veces. Al finalizar elimina solamente esas dos bases temporales; deja PostgreSQL en ejecución y no altera la base de desarrollo existente. Requiere permiso para crear/eliminar bases y engines Prisma disponibles. CI ejecuta la misma verificación en el job `prisma-native` sobre un servicio PostgreSQL limpio.

Prisma CLI y `@prisma/engines` están fijados en 6.19.3; lockfile apunta a engines-version `7.1.1-3.c2990dca591cba766e3b7ef5d9e8a84796e47ab7`. El cliente de aplicación mantiene `engineType = "client"` y `PrismaPg`; las migraciones CLI se configuran con el schema engine Rust estable (`engine: "classic"`), no con el camino JS experimental.

El runner SQL local calcula SHA-256 hexadecimal del contenido completo de `migration.sql`; en una migración exitosa inserta UUID, `started_at` por default y actualiza `finished_at` más `applied_steps_count=1`, con `logs` y `rolled_back_at` nulos. Es compatible con los campos/valores de éxito que Prisma espera, pero **no replica completamente el historial nativo de fallo**: su transacción revierte también la fila al fallar, mientras el motor nativo conserva la fila de migración fallida y sus logs. Por eso ese runner es solo fallback loopback, y no sustituye el gate nativo.

El error local `Column type 'name' could not be deserialized from the database` no está confirmado. Hipótesis de revisión: incompatibilidad en el camino experimental del schema engine JS al deserializar el tipo interno PostgreSQL `pg_catalog.name` (o metadata asociada); no hay evidencia suficiente para atribuirlo a `engineType = "client"`, que afecta al cliente runtime, no al motor CLI de migraciones. La configuración cambia migraciones a `classic`, pero no se pudo probar localmente por el bloqueo TLS de `binaries.prisma.sh`. A1 permanece ⚠️ hasta evidencia de CI verde. Ver [progreso](docs/PROGRESS.md).

## Variables
`.env.example` contiene solo placeholders. `DATABASE_URL` debe apuntar a PostgreSQL; `NODE_ENV` selecciona el entorno; `API_PORT` configura Express; `WEB_ORIGIN` limita CORS y las mutaciones de auth; `ACCESS_TOKEN_SECRET` debe ser secreto, aleatorio y propio del entorno. Nunca incluir secretos reales en Git ni en bundles web.

## Estructura
```text
apps/api       Express, Prisma, seguridad, aplicación y rutas Fase 01
apps/web       React, Vite, flujos funcionales y diseño responsive es-AR
packages/shared Zod, permisos, métricas y contratos compartidos
docs/          Auditoría, arquitectura, ADR, progreso y seguridad
```

Arquitectura: [ARCHITECTURE](docs/architecture/ARCHITECTURE.md), modelo: [DATA_MODEL](docs/architecture/DATA_MODEL.md), seguridad: [SECURITY](docs/architecture/SECURITY.md), offline: [OFFLINE](docs/architecture/OFFLINE.md), auditoría inicial: [REPO_AUDIT](docs/REPO_AUDIT.md).
