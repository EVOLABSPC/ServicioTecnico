# Seguridad (base y amenazas)

## Amenazas consideradas
Robo o reutilización de sesión, abuso de login/setup, acceso por roles incorrectos, XSS/CSRF, filtración de datos personales, inyección y repetición de escritura. La UI no sustituye autorización en el API.

## Controles implementados
- Helmet, JSON limitado, CORS limitado al `WEB_ORIGIN`, logging HTTP con redacción de Authorization, Cookie y `Set-Cookie`.
- `ACCESS_TOKEN_SECRET` validado como mínimo 32 caracteres; `.env.example` solo contiene placeholder. El secreto no se envía al cliente.
- Contraseñas con bcrypt, mínimo 12 caracteres y límite de bytes; login compara mensajes para evitar enumeración.
- Access JWT breve con HMAC y claims de usuario/taller; las rutas vuelven a consultar estado, roles y permisos actuales en PostgreSQL.
- Refresh aleatorio de alta entropía, solo hash en base, cookie `HttpOnly`, rotación por sesión/familia, revocación y auditoría al detectar reutilización. Logout, desactivación y cambio de contraseña revocan refresh sessions.
- `SameSite=Lax`, `Secure` en producción, verificación exacta de Origin en mutaciones de auth y protección CSRF con cookie/header comparados en tiempo constante. El proxy de Vite reenvía Origin (o lo repone desde Referer cuando un POST same-origin lo omite). Solo en entornos no productivos el API acepta `X-Taller-Proxy-Origin` coincidente si la conexión upstream viene de loopback; producción exige el Origin configurado y rechaza orígenes ausentes.
- Rate limiting de auth por IP/cuenta y del setup inicial por IP.
- RBAC backend por permiso; aislamiento por `workshopId`; salvaguarda transaccional del último propietario activo.
- AuditLog de alta/edición de usuarios, setup, password, reuse y configuración. No incluye contraseñas ni hashes.
- Idempotencia persistida y request digest HMAC-keyed para que el hash del payload de alta no permita ataque de diccionario sin el secreto de servidor.
- Demo seed/purge requiere `ENABLE_DEMO_DATA=1`, falla con `NODE_ENV=production`, solo acepta PostgreSQL loopback y escribe `isDemo=true`. Purge no borra filas referenciadas ni filas no demo.
- Los runners de integración/E2E requieren `TEST_DATABASE_URL` a la DB administrativa `postgres`; se niegan a arrancar si `DATABASE_URL` está definido. Crean una base temporal única, aplican la migración y la eliminan al finalizar; Playwright solo acepta una DB `taller_e2e_*` generada por el runner.

## Riesgos y límites actuales
- El rate limiter usa almacenamiento en memoria; una instalación distribuida requiere un store compartido.
- El setup público solo funciona mientras no haya ningún usuario; el rol OWNER debe existir mediante bootstrap.
- Access JWT no tiene revocación independiente hasta expirar (TTL configurado, por defecto 10 minutos); las rutas sí comprueban el estado activo y permisos actuales.
- HTTPS/TLS y gestión de secretos en secret manager pertenecen al despliegue; no se deben usar credenciales de test en producción.
- No hay cola offline ni almacenamiento local de credenciales.

## Sesiones
Access token breve en memoria del cliente; refresh token en cookie HttpOnly. La reutilización de un refresh revocado revoca los refresh activos de su familia y registra auditoría. CSRF se exige para rotación/logout con cookie/cambio de contraseña. El cambio obligatorio de contraseña bloquea la navegación hasta completar la actualización.
