# Contrato de la API local (futura) — `/v1`

> **NO IMPLEMENTAR EN v1.** Este documento existe para que los casos de uso de `evo-app` se
> diseñen desde hoy con la forma que necesitará el adaptador HTTP, de modo que ese adaptador sea
> trivial cuando se construya.
>
> Requisitos futuros (todos obligatorios el día que se implemente):
> - Escucha **solo** en loopback (`127.0.0.1`), nunca en `0.0.0.0`.
> - **Token** de sesión (cabecera `Authorization: Bearer <token>`), generado al arrancar y visible
>   solo en la app local.
> - **Desactivada por defecto** (feature `local-api` de `evo-local-api` + ajuste en la UI).
> - **Sin CORS abierto** (sin `Access-Control-Allow-Origin: *`).
> - Sin llamadas salientes a internet.

## Recursos previstos

| Método | Ruta | Caso de uso en `evo-app` |
| --- | --- | --- |
| `GET` | `/v1/devices` | `DeviceService::list_devices()` |
| `GET` | `/v1/devices/{id}` | `DeviceService::get_device(id)` |
| `GET` | `/v1/devices/{id}/history` | `HistoryService::history_for_device(id, limit, cursor)` |
| `POST` | `/v1/sessions` | `SessionService::start(device_id, technician)` |
| `GET` | `/v1/sessions/{id}` | `SessionService::get(id)` |
| `GET` | `/v1/sessions/{id}/results` | `DiagnosticService::results_for_session(id)` |
| `GET` | `/v1/compare?before={id}&after={id}` | `ReportService::compare(before, after)` |
| `POST` | `/v1/links` | `HistoryService::link(entity, external)` (reservado TALLER PRO) |
| `POST` | `/v1/attach-work-order` | `HistoryService::attach_work_order(session_id, reference)` (reservado) |

## Reglas de diseño del contrato

1. **DTOs versionados** en `evo-app` (`evo_core::dto::v1::*`), serializables con `serde` y
   exportados a TS cuando la UI los use. No se exponen tipos de dominio crudos: la API no es un
   espejo de las estructuras internas.
2. **Errores tipados**: `{ "error": { "code": "device_not_found", "message": "…", "details": {} } }`
   con `code` estable y `message` en español para el técnico.
3. **Sin secretos en la URL**: el token va en cabecera.
4. **Paginación por cursor** en historiales (`?limit=&cursor=`), nunca "todo de golpe".
5. **Idempotencia** en `POST` de escritura mediante `Idempotency-Key`.
6. **Sin binarios pesados** por HTTP en v1: los PDF se generan localmente; el endpoint de descarga
   queda fuera del alcance de este contrato.

## Por qué esto no es código todavía

Implementar el servidor sin necesidad añadiría: superficie de ataque local, dependencia de un
framework HTTP, y un modo de uso que el producto no necesita para el taller (la app es de
escritorio). Se documenta la forma, se dejan los servicios preparados y se decide en fases
posteriores con un ADR.

Ver `docs/api/openapi.draft.yaml` para el esbozo formal.
