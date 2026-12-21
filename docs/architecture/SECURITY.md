# Seguridad (base y amenazas)

## Amenazas consideradas
Robo/reutilización de sesión, abuso de login, acceso por roles incorrectos, XSS/CSRF, filtración de datos personales, inyección y repetición de escritura. Esta fundación aún no entrega endpoints de autenticación ni gestión; controles de interfaz no sustituyen autorización del backend.

## Controles previstos / estado
- Helmet, CORS restringido por `WEB_ORIGIN`, límite JSON y logs HTTP con redacción de Authorization/Cookie: implementados en app Express.
- `ACCESS_TOKEN_SECRET` validado como mínimo 32 caracteres; no se incluye secreto real en repositorio. `.env.example` solo contiene placeholders.
- Zod valida configuración al arrancar. Contratos exigen variables esenciales y fallan con errores enumerados.
- Persistencia preparada para hashes de contraseña (User.passwordHash), refresh tokens almacenados como hash, familias/revocación y `reuseDetectedAt`.
- Cookie refresh `httpOnly + Secure + SameSite`, CSRF, hashing argon2id/bcrypt, rate limiting, auth endpoints y RBAC en middleware: pendientes; no afirmar que ya protegen rutas.
- AuditLog guarda IP y requestId; evitar incluir credenciales, hashes o contenido sensible de autenticación en logs.
- Entornos de desarrollo y test usan únicamente PostgreSQL local descrito en Compose. No se cambian secretos ni despliegues.

## Sesiones futuras
Access tokens breves; refresh token rotado por transacción. Reutilización de un token revocado invalida su familia y genera auditoría. Logout revoca la sesión. Cookie secure se activa en HTTPS; protección CSRF requiere Origin/CSRF token coherente con cookie. Secretos se inyectan mediante entorno/secret manager, nunca en bundle web.
