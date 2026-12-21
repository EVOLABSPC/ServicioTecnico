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

### Chequeo automático

```bash
python tools/docs/check_fixtures.py   # también se ejecuta en CI
```

Valida: `meta.json` presente y completo en cada directorio con volcados, ausencia de
`synthetic: true`, JSON válido y límite de 5 MB por fichero. Hoy informa de que no hay
ninguna fixture, que es el estado **real**: no se ha podido ejecutar `evo-probe` contra
hardware (ver `docs/progress/phase-1a-report.md` §7).

## `captures/`

Grabaciones de reportes reales de `evo-capture` (Fase 1) en
`fixtures/captures/<modelo>/<fecha>/` con `meta.json` de procedencia.

## Reglas

- Solo `evo-testkit` (dev-dependency) lee estas fixtures. Nunca el producto.
- Una fixture sin `meta.json` se considera inválida y debe borrarse o completarse.
- **Datos sintéticos: nunca aquí.** Los buffers inventados para las pruebas unitarias viven
  en el código de cada crate y van etiquetados como sintéticos en el comentario. Un JSON con
  `"synthetic": true` dentro de `fixtures/` hace fallar el chequeo.
- Los ficheros de más de 5 MB se archivan fuera del repositorio (documentar la
  ubicación en `docs/progress/PROGRESS.md`).
