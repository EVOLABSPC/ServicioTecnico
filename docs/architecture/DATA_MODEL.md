# Modelo de datos — Fase 01

Los IDs son `cuid()` generados en aplicación; PostgreSQL los almacena como texto. `updatedAt` lo mantiene Prisma. Todas las FK tienen acción de borrado declarada. Las entidades de negocio conservan registros con `deletedAt`; tablas de historial y auditoría son append-only desde la capa de aplicación. No se crearon tablas financieras o de inventario.

```mermaid
erDiagram
  Workshop ||--o{ User : contains
  Workshop ||--o{ Customer : contains
  Workshop ||--o{ DeviceCategory : configures
  DeviceCategory ||--o{ DeviceCategory : parent
  Workshop ||--o{ Brand : configures
  Customer ||--o{ Device : owns
  DeviceCategory ||--o{ Device : classifies
  Brand o|--o{ Device : brands
  Workshop ||--o{ OrderStatus : configures
  Customer ||--o{ WorkOrder : requests
  Device ||--o{ WorkOrder : serviced
  OrderStatus ||--o{ WorkOrder : current
  WorkOrder ||--o{ WorkOrderStatusHistory : history
  OrderStatus ||--o{ WorkOrderStatusHistory : selected
  User o|--o{ WorkOrder : assigned
  User ||--o{ UserRole : has
  Role ||--o{ UserRole : grants
  Role ||--o{ RolePermission : maps
  Permission ||--o{ RolePermission : defines
  User ||--o{ RefreshToken : session
  Workshop ||--o{ AuditLog : records
  User o|--o{ AuditLog : actor
```

- `Workshop`: moneda, zona horaria, datos del negocio, impuestos como JSON configurable.
- `User`, `Role`, `Permission`, `RolePermission`, `UserRole`: RBAC por permisos exactos `modulo:accion`. Los códigos y roles base se cargan por seed, sin usuario ni contraseña predefinida.
- `RefreshToken`: guarda hash del refresh token, familia, vencimiento, revocación, sustitución y detección de reutilización.
- `AuditLog`: actor nullable para preservar eventos ante desactivación, acción, entidad/id, before/after, IP, requestId y timestamp.
- `IdempotencyKey`: clave y scope únicos, hash de solicitud, respuesta/código y expiración.
- `Customer`, `Device`, `WorkOrder`: `isDemo` defaults false; `clientOperationId` único por taller y nullable. Soft delete disponible.
- `DeviceCategory`: jerarquía extensible con FK `parentId`; categorías no son enum.
- `OrderStatus.kind`: enum semántico acotado; el texto y códigos de estado son configurables por taller. Historial y estado actual se guardan separados.
- `WorkOrder.code` es único por taller; su asignador secuencial todavía no está implementado.

Importes futuros deben usar `Decimal(12,2)` (nunca float); esta fase no introduce valores de dinero. Migración inicial: `apps/api/prisma/migrations/20261221000000_phase01_foundation/migration.sql`. Debe verificarse con `prisma migrate deploy` sobre PostgreSQL antes de considerarse aplicada.
