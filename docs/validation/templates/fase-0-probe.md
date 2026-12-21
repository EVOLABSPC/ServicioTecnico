# Plantilla — Fase 0: volcado de hardware real con `evo-probe`

Objetivo: obtener la **primera evidencia real** de qué mandos existen, con qué VID/PID, qué
interfaces exponen y qué descriptor de reporte tienen. Es el insumo para escribir los adaptadores
de la Fase 1.

Tiempo estimado: 10 minutos por mando.

## Antes de empezar

- Equipo con **Windows 11 x64** y toolchain Rust estable instalado (`rustup default stable`, MSVC
  Build Tools y Windows SDK).
- Un mando por USB **con cable de datos** (no solo de carga).
- Steam, DS4Windows, HidHide y cualquier software de mandos **cerrados**.
- Bloc de notas para anotar quién, cuándo y con qué mando.

## Datos a registrar

| Campo | Valor |
| --- | --- |
| Fecha y hora | |
| Técnico | |
| Equipo (CPU/RAM/GPU) | |
| Versión de la app / herramienta | `evo-probe` (la imprime el JSON) |
| Modelo exacto del mando | |
| ¿Original o clon conocido? | |
| ¿Tiene falla conocida? (descríbela) | |
| Cable utilizado | |
| Software de mandos instalado | |

## Pasos

1. Compilar y enumerar:

   ```powershell
   cargo build --workspace
   cargo run -p evo-probe -- list --pretty --output fixtures\probe\<AAAA-MM-DD>-<modelo>.json
   ```

2. Comprobar en el JSON:
   - [ ] Aparece el mando con el VID/PID esperado (compáralo con la etiqueta o la caja).
   - [ ] `usagePage`/`usage` son coherentes (lo habitual para un mando: page `1`).
   - [ ] Anota cuántas interfaces expone el mismo VID/PID.
   - [ ] `serialNumber`: ¿existe? (determina si la identidad es estable entre sesiones).

3. Leer el descriptor de la interfaz de juego:

   ```powershell
   cargo run -p evo-probe -- descriptor --path "<ruta del JSON>" --pretty
   ```

   - [ ] Devuelve un hex no vacío. Archívalo (`...-descriptor.json`).
   - [ ] No hay cuelgue ni error de acceso.

4. Añadir el `meta.json` junto a los volcados (ver `fixtures/README.md`).

5. Actualizar `docs/validation/matrix.md` con lo observado (columna "VID/PID verificado").

6. **No** cambies `data/compat/registry.toml` a `implemented`: en la Fase 0 no existe ningún
   adaptador. Solo corrige los VID/PID si tu observación contradice la semilla, y anótalo.

## Evidencia a entregar

- [ ] `fixtures/probe/<fecha>-<modelo>.json` (salida de `list`).
- [ ] `fixtures/probe/<fecha>-<modelo>-descriptor.json` (salida de `descriptor`).
- [ ] `meta.json` con procedencia.
- [ ] Captura de pantalla del listado (opcional pero recomendable).
- [ ] Esta plantilla cumplimentada, con **Técnico:** y fecha.

## Si algo no funciona

Anótalo tal cual y **no inventes** el resultado. Los fallos de la Fase 0 son información valiosa:

| Síntoma | Qué anotar |
| --- | --- |
| `cargo build` falla | El error completo (abre incidencia: es un defecto de la Fase 0) |
| `list` no muestra el mando | Qué software de mandos estaba abierto, si el mando vibra al conectarlo, qué dice el Administrador de dispositivos |
| `descriptor` da error | La ruta usada, el código de error y si otra app tenía el mando abierto |
