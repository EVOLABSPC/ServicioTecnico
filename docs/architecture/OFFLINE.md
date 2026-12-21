# Estrategia offline (futura; no implementada)

La Fase 01 solo prepara el contrato. No hay cola en navegador ni sincronización offline activa.

1. Cada escritura idempotente enviada por cliente incluye `Idempotency-Key`; el servidor guarda clave, scope, hash de request y respuesta persistida para reconocer repetición.
2. Entidades offline-creables aceptan un `clientOperationId` UUID estable único por taller. Una reintento conserva la misma clave.
3. La UI futura reflejará `pending`, `synced` y `failed`, manteniendo un identificador local de operación.
4. Los conflictos de edición se detectarán por versión/`updatedAt`; se detiene el overwrite silencioso y se presenta resolución/recarga.
5. Operaciones financieras no se sincronizan como mutaciones destructivas: se aplican append-only con clave única y transacción; duplicados se rechazan/reconocen y correcciones se expresan con contraasientos. Garantía de no duplicar debe ser probada con PostgreSQL antes de habilitar finanzas offline.
6. El service worker podrá cachear app shell y assets, pero nunca credenciales, respuestas sensibles ni mutaciones.

Estado actual: middleware de clave y campos nullable únicos definidos; el motor offline sigue pendiente.
