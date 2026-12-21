# Arquitectura — Taller Pro

## Estado y adaptación al repositorio
El repositorio de partida era casi vacío: solo un README, sin framework ni módulos funcionales que reutilizar. Esta estructura se crea de forma aditiva y adopta el stack obligatorio. API y web se mantienen separadas dentro de un workspace pnpm. Las funcionalidades futuras no se exponen como pantallas vacías.

## Componentes
```mermaid
flowchart LR
  Browser[React PWA] -->|HTTPS /api/v1| Express[Express HTTP]
  Browser --> Shared[packages/shared: contratos y Zod]
  Express --> App[Aplicación]
  App --> Domain[Dominio]
  App --> Infra[Infraestructura]
  Infra --> Prisma[Prisma Client]
  Prisma --> PG[(PostgreSQL)]
  Express --> Shared
  App -. futura abstracción .-> AI[AiProvider]
```

## Estructura
```text
apps/api/src/{http,application,domain,infrastructure}
apps/api/prisma/{schema.prisma,migrations,seed.ts}
apps/web/src/{app,components,features,lib}
apps/web/public/{manifest.json,icons,service-worker.js}
packages/shared/src/{contracts,schemas,permissions}
docs/{architecture,adr}
```

## Decisiones principales
- TypeScript estricto, React, Tailwind, Node/Express, PostgreSQL/Prisma, pnpm workspaces y PWA.
- Contratos Zod compartidos al borde HTTP; acceso a datos encapsulado tras infraestructura; errores HTTP centralizados y request IDs.
- Persistencia monetaria como Decimal, moneda/horario/impuestos como configuración del taller.
- Estados de orden con `kind` estable y catálogo editable; categorías jerárquicas; soft delete y auditoría transversal.
- Seguridad por permisos `modulo:accion`; sesiones con refresh rotativo; secretos solo en servidor.
- Escrituras repetibles con `Idempotency-Key`; inventario/caja futuros usarán asientos inmutables y contraasientos.
- Indicadores siguen `Metric<T>` y nunca inventan ceros ante falta de fuente.
- Recharts solo con series basadas en registros persistidos; IA solo tras interfaz `AiProvider` en servidor.

Detalles de selección y tradeoffs en [ADR-0001](../adr/0001-stack-y-estructura.md). Modelo en [DATA_MODEL.md](DATA_MODEL.md), tokens UI en [DESIGN_SYSTEM.md](DESIGN_SYSTEM.md). Sin conexión offline todavía; ver [OFFLINE.md](OFFLINE.md).
