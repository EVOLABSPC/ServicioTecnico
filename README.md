# Taller Pro

Plataforma de gestión para talleres de reparación electrónica, iniciando por consolas. La fundación del monorepo usa TypeScript estricto, React/Tailwind, Express, PostgreSQL/Prisma y pnpm. La interfaz actual es deliberadamente informativa: autenticación, órdenes, dashboard y configuración aún no se presentan como implementados.

## Requisitos
- Node.js 22 y pnpm 10.34.1 (Corepack recomendado).
- Docker Compose para PostgreSQL local.

## Inicio local
```bash
corepack enable pnpm
cp .env.example .env
# Cambiar ACCESS_TOKEN_SECRET por una cadena aleatoria de al menos 32 caracteres
# (no versionar .env)
docker compose up -d postgres
pnpm install
pnpm --filter @taller-pro/api prisma generate
pnpm --filter @taller-pro/api prisma migrate deploy
pnpm --filter @taller-pro/api seed:bootstrap
pnpm dev
```
Web: http://localhost:5173. API health: http://localhost:4000/health. La API valida variables al arrancar. El seed es de bootstrap (catálogos/roles), no crea usuarios ni contraseñas por defecto.

## Verificación
```bash
pnpm typecheck
pnpm lint
pnpm test
pnpm build
pnpm test:e2e
```
Las pruebas actuales son unitarias de contratos compartidos y configuración. Todavía faltan las pruebas de integración PostgreSQL/auth/dashboard y los flujos E2E requeridos. Las migraciones deben aplicarse en PostgreSQL limpio; ver [progreso](docs/PROGRESS.md) para resultados concretos del entorno.

## Variables
`.env.example` lista variables documentadas. `DATABASE_URL` debe apuntar a PostgreSQL, `NODE_ENV` elige desarrollo/test/producción, `API_PORT` configura Express, `WEB_ORIGIN` limita CORS y `ACCESS_TOKEN_SECRET` se reserva para autenticación pendiente. No se versionan credenciales reales.

## Estructura
```text
apps/api       Express, Prisma y capas http/application/domain/infrastructure
apps/web       React, Tailwind, Vite y contratos UI
packages/shared Zod, permisos y contratos compartidos
 docs/          Auditoría, arquitectura, ADR y progreso
```

Arquitectura: [ARCHITECTURE](docs/architecture/ARCHITECTURE.md), modelo: [DATA_MODEL](docs/architecture/DATA_MODEL.md), seguridad: [SECURITY](docs/architecture/SECURITY.md), offline: [OFFLINE](docs/architecture/OFFLINE.md), auditoría inicial: [REPO_AUDIT](docs/REPO_AUDIT.md).
