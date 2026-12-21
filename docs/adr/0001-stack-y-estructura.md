# ADR-0001: Stack y estructura base

- Estado: Aceptado
- Contexto: repositorio casi vacío, solo `README.md`; no hay stack heredado que preservar. Objetivo de plataforma de gestión con integridad relacional y evolución incremental.

## Decisión
Adoptar TypeScript `strict`, pnpm workspaces, React + Tailwind para web, Node.js + Express con capas HTTP/aplicación/dominio/infraestructura, PostgreSQL + Prisma, Zod compartido, Vitest/Supertest y Playwright. CI en GitHub Actions y PostgreSQL local únicamente para desarrollo/pruebas. No introducir motores duplicados.

## Comparación de persistencia
No existe Firebase/Firestore en el repositorio. PostgreSQL relacional ofrece restricciones FK/únicas y transacciones adecuadas para órdenes, sesiones, auditoría y futuros libros financieros; su costo de operación y escalabilidad horizontal exigen administración, pero permiten integridad fuerte y SQL ampliamente mantenido. Firestore aceleraría prototipos y escalado administrado, pero agrega dependencia de proveedor y hace más difíciles relaciones, transacciones de dominio y consultas/reportes relacionales de taller. No hay código que justifique conservar ese stack.

## Criterios / justificación
- Express: ecosistema maduro, simple de alojar y explícitamente requerido; no se propone alternativa.
- Prisma CLI, `@prisma/client` y `@prisma/engines` 6.19.3: esquema versionado y migraciones explícitas; lockfile fija engines-version `7.1.1-3.c2990dca591cba766e3b7ef5d9e8a84796e47ab7`. El cliente runtime usa `engineType = "client"` con el driver adapter `PrismaPg`; esto es independiente del motor CLI. `prisma.config.ts` usa el schema engine Rust estable (`engine: "classic"`) para operaciones de migración, no el engine JS experimental. El error local `Column type 'name' could not be deserialized from the database` no tiene causa confirmada. Hipótesis de revisión: el schema engine JS experimental deserializa incorrectamente el tipo interno PostgreSQL `pg_catalog.name` o metadata asociada; no se puede descartar otra causa, ni se atribuye a `engineType = "client"` runtime. Se configura el camino clásico para migraciones, pero no se pudo probar aquí porque TLS hacia `binaries.prisma.sh` impide descargar engines. A1 solo se considera verificado con CI nativo verde. Producción aplica `migrate deploy`, nunca `db push`.
- pnpm: workspaces y lock único; es el gestor solicitado al no haber otro consolidado.
- Zod en límites de API y contratos compartidos para evitar divergencia cliente/servidor.
- Recharts solo para consultas reales; Metric distingue calidad y procedencia.
- Tailwind design tokens y PWA shell; sin sincronización offline en esta fase.
- Dependencias se limitan al runtime y tooling de los requisitos; agregar cada dependencia debe justificarse por responsabilidad concreta.

## Convenciones de dominio
- Dinero en Prisma Decimal (nunca float); impuestos, moneda ARS por defecto y `America/Argentina/Buenos_Aires` son parámetros persistidos del taller, no lógica fija.
- Inventario/caja serán libros append-only; corregir mediante reversos/contraasientos.
- `OrderStatus.kind` estable y `DeviceCategory.parentId` jerárquico.
- Auditoría inmutable `AuditLog`; entidades de negocio con `deletedAt`.
- Escrituras admitidas por idempotency key; offline posterior asignará `clientOperationId` único nullable y conciliará sin duplicar asientos financieros.
- Permisos `modulo:accion`, verificados siempre en el backend.
- `AiProvider` será una interfaz de servidor; credenciales no llegan al navegador.

## Consecuencias
La arquitectura nueva se crea al lado de README, sin mover/borrar código. El Anexo A completo no fue suministrado: el prompt contiene solo un marcador de posición. `docs/MASTER_SPEC.md` documenta el límite; debe reemplazarse cuando el texto fuente real esté disponible.
