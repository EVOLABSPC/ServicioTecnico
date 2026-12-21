# ADR-0005 — Estados de compatibilidad y su verificación

- **Estado**: Aceptado
- **Fecha**: 2026-12-21
- **Fase**: 0

## Contexto

Un servicio técnico necesita saber, antes de prometer nada a un cliente, si EVO CONTROLLER LAB
realmente soporta ese mando. La tentación comercial es decir "sí, compatible con PlayStation,
Xbox y Switch". Esa frase sería una afirmación sin evidencia y, en la práctica, un diagnóstico
falso cuando el adaptador no exista o no esté validado (defecto de severidad crítica, §16).

## Decisión

### 1. Cuatro estados, ni uno más

| Estado | Significado | Qué puede hacer el técnico |
| --- | --- | --- |
| `implemented` | Adaptador completo **y validado físicamente** con evidencia firmada | Confiar en el diagnóstico completo |
| `pending_validation` | Existe adaptador escrito desde documentación, sin evidencia física | Ver lectura, con la advertencia de que no está validado |
| `detected` | Se identifica por VID/PID; lectura genérica HID o ninguna | Identificar el mando; no esperar diagnóstico específico |
| `unsupported` | Reconocido pero sin soporte en esta versión | Saber que no se soporta (p. ej. Bluetooth) |

El estado vive en `data/compat/registry.toml` (una entrada por VID/PID) y se muestra **siempre**
junto al dispositivo; los informes lo incluyen junto a la versión del adaptador.

### 2. Solo un humano promueve a `implemented`

- El agente **nunca** cambia un estado a `implemented`.
- La promoción exige una carpeta `docs/validation/evidence/<id>/<AAAA-MM-DD>/` con notas
  (`README.md` con línea `Técnico:`), capturas de pantalla y el volcado o grabación real.
- `cargo run -p xtask -- check-compat` falla si una entrada `implemented` no tiene esa evidencia

### 3. Regla de honestidad en la UI

- Prohibida la expresión "compatibilidad universal".
- Si el VID/PID coincide con una marca conocida, la UI dice "identificado por VID/PID, no
  verificado como original" (riesgo 19: clones).
- Las limitaciones del canal se muestran como limitaciones **del canal**, no del mando.

### 4. Estado inicial real (Fase 0)

Ningún dispositivo está en `implemented` ni en `pending_validation`, porque **no existe todavía
ningún adaptador** (`evo-protocols` está vacío en esta fase). Todas las entradas están en
`detected` o `unsupported`, con los VID/PID marcados como **semillas sin verificar**.

### 5. Validación del esquema

`check-compat` verifica además: `schema_version`, ids únicos (slug), `(VID, PID)` únicos, VID/PID
en rango, familia conocida, adaptador conocido, conexiones válidas y estados válidos. Un typo en
la familia se convertiría en identificación errónea (crítico), así que se falla en el CI en vez
de aceptarlo.

## Consecuencias

- **Positivas**: la promesa comercial nunca supera a la evidencia; el técnico puede justificar
  ante el cliente qué se probó y con qué grado de soporte; el registro es auditable por
  `git diff`.
- **Negativas**: el producto arranca con una matriz de compatibilidad "pobre" a propósito. Es
  fiel a la realidad: no se ha validado nada todavía.
- **Riesgos asociados**: 13 (falta de hardware), 19 (clones).

## Verificación

- `cargo run -p xtask -- check-compat` (CI, windows-latest y cualquier máquina con toolchain).
- Revisión manual de que ningún agente haya escrito `status = "implemented"` (regla de proceso).
