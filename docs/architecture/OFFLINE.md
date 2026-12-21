# Estrategia offline (parcial; no hay sincronización de negocio)

## Disponible hoy

1. El API conserva claves de idempotencia en PostgreSQL con scope por usuario/método/ruta, request digest HMAC y respuesta para reintentos exactos. La ruta de alta de usuario lo usa. No es una cola offline del navegador.
2. Entidades del modelo incluyen `clientOperationId` único por taller para futuras escrituras idempotentes.
3. Manifest, iconos y service worker cache-first/fallback del app shell están presentes. El worker excluye `/api/*`, health y solicitudes que no son GET; no guarda credenciales ni respuestas de negocio.

## Aún pendiente

- Cola local y sincronización `pending`/`synced`/`failed`.
- Resolución de conflictos por versión/`updatedAt`.
- Garantías de no duplicar operaciones financieras offline.
- Verificación manual de instalación PWA y recorrido sin conexión.

No se debe presentar la aplicación como operativa offline: solo hay fallback del shell, no datos ni mutaciones de negocio disponibles sin red.
