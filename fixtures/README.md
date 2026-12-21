# fixtures/

Datos **reales** de hardware, con procedencia verificable. Nunca datos inventados,
nunca "ejemplos" que puedan confundirse con lecturas reales (R3).

## `probe/`

Volcados de `evo-probe list` / `evo-probe descriptor` sobre mandos físicos.

Nombre recomendado: `<AAAA-MM-DD>-<modelo>-<vidpid>.json`, por ejemplo
`2026-12-21-dualshock4-v2-054C-09CC.json`.

Cada volcado ya incluye su bloque `header` (herramienta, versión, fecha de
generación, sistema). Añade junto a él un `meta.json` con:

```json
{
  "capturedBy": "Nombre del técnico",
  "deviceModel": "DualShock 4 (v2)",
  "deviceCondition": "sano | con falla conocida: <descripción>",
  "connection": "usb",
  "notes": "Cable original, Steam cerrado",
  "tool": "evo-probe 0.1.0"
}
```

## `captures/`

Grabaciones de reportes reales de `evo-capture` (Fase 1) en
`fixtures/captures/<modelo>/<fecha>/` con `meta.json` de procedencia.

## Reglas

- Solo `evo-testkit` (dev-dependency) lee estas fixtures. Nunca el producto.
- Una fixture sin `meta.json` se considera inválida y debe borrarse o completarse.
- Los ficheros de más de 5 MB se archivan fuera del repositorio (documentar la
  ubicación en `docs/progress/PROGRESS.md`).
