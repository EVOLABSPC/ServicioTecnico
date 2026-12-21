# ADR-0001: Stack y estructura base

- Estado: Aceptado
- Contexto: repositorio casi vacío, solo `README.md`; no hay stack heredado que preservar. Objetivo de plataforma de gestión con integridad relacional y evolución incremental.

## Decisión
Adoptar TypeScript `strict`, pnpm workspaces, React + Tailwind para web, Node.js + Express con capas HTTP/aplicación/dominio/infraestructura, PostgreSQL + Prisma, Zod compartido, Vitest/Supertest y Playwright. CI en GitHub Actions y PostgreSQL local únicamente para desarrollo/pruebas. No introducir motores duplicados.

## Comparación de persistencia
No existe Firebase/Firestore en el repositorio. PostgreSQL relacional ofrece restricciones FK/únicas y transacciones adecuadas para órdenes, sesiones, auditoría y futuros libros financieros; su costo de operación y escalabilidad horizontal exigen administración, pero permiten integridad fuerte y SQL ampliamente mantenido. Firestore aceleraría prototipos y escalado administrado, pero agrega dependencia de proveedor y hace más difíciles relaciones, transacciones de dominio y consultas/reportes relacionales de taller. No hay código que justifique conservar ese stack.

## Criterios / justificación
- Express: ecosistema maduro, simple de alojar y explícitamente requerido; no se propone alternativa.
- Prisma 6.19: esquema versionado y migraciones explícitas. Se eligió `engineType = "client"` con el adaptador PostgreSQL y el schema engine JS experimental para evitar Rust engine binaries; `prisma validate` y `generate` sí se ejecutan. Riesgo: `migrate deploy` no pudo verificarse aquí (no hay PostgreSQL/Docker y el motor JS devolvió `External error id#0`), por lo que CI y una base real deben confirmar este camino antes de tratarlo como listo. Producción aplica `migrate deploy`, nunca `db push`.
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
