# Spike S2 — Identidad de los mandos Xbox a través de XInput

- **Estado**: **Pendiente de ejecución humana** (requiere un mando Xbox físico y Windows).
  Decisión por defecto ya adoptada: *fallback honesto*.
- **Fecha**: 2026-12-21
- **Fase**: 0

## Pregunta

XInput es la vía oficial para leer un mando Xbox, pero **no expone VID/PID**. ¿Cómo se identifica
el dispositivo sin inventar la identidad (defecto crítico, §16)?

## Opciones evaluadas

| Opción | Descripción | Valoración |
| --- | --- | --- |
| A. `XInputGetCapabilitiesEx` | Variante no documentada públicamente que devuelve el VID/PID real | **Rechazada por defecto**: es una API no documentada. §17.2 exige ADR y aislamiento para usarla, y no se puede prometer estabilidad entre versiones de Windows. |
| B. Correlación con HID | Enumerar las interfaces HID del sistema y buscar las que Windows expone para el mando Xbox (`\\?\hid#vid_045e&pid_....&ig_00#...`, los dispositivos "IG_"), correlacionando por orden de aparición y cadenas de producto | **Candidata**, con verificación física. Depende de detalles de implementación de Windows que hay que confirmar en varios modelos. |
| C. Fallback honesto | Identificar el dispositivo como `XInput slot N`, sin VID/PID, mostrando la limitación del canal | **Obligatorio en cualquier caso** como red de seguridad. |

## Decisión

1. **Nunca** se inventa un VID/PID para un dispositivo XInput.
2. La identidad de un mando Xbox se establece **primero por HID** (si el dispositivo expone
   además una interfaz HID, cosa habitual en Xbox One/Series y en Xbox 360 con cable): el
   `evo-registry` resuelve modelo y familia a partir de esa enumeración.
3. XInput se usa como **canal de lectura** para esos dispositivos (más fiable para botones/ejes
   en mandos Xbox) y como **canal único** cuando no haya interfaz HID explotable.
4. Si solo se dispone de XInput, la identificación visible es `XInput slot N` con
   `identity_stable = false` y la nota "el canal XInput no informa VID/PID". La UI y el informe
   lo dicen explícitamente.
5. La opción B (correlación por rutas `IG_`) queda **condicionada a evidencia**: solo se
   implementará si el spike muestra que es estable en al menos 3 modelos distintos; en caso
   contrario, se descarta y se documenta en este mismo archivo.

## Consecuencias

- El diagnóstico de un mando Xbox sin interfaz HID es posible, pero con identidad de canal (no
  de producto). Es lo máximo que se puede afirmar con API documentada.
- Las limitaciones de XInput (4 mandos, gatillos de 8 bits, sin botón Guide en la API pública) se
  declaran en `Capabilities.limitations` y nunca se atribuyen al mando.

## Procedimiento de ejecución humana

En Windows 11 con **al menos un mando Xbox** (idealmente Xbox 360 con cable, Xbox One y Xbox
Series, uno por uno):

1. Conecta el mando y ejecuta:
   ```powershell
   cargo run -p evo-probe -- list --pretty --output fixtures\probe\<fecha>-xbox-<modelo>.json
   ```
   Anota: ¿aparece una interfaz HID con VID `045E`? ¿Qué `product`/`usage` reporta?
2. Abre `joy.cpl` (Propiedades del juego) y comprueba el slot XInput asignado (0–3).
3. Rellena esta tabla (se añadirá al final de este documento):

   | Modelo | VID/PID por HID | Slot XInput | Interfaz `IG_` presente | ¿Identidad estable? |
   | --- | --- | --- | --- | --- |
   | Xbox 360 con cable | | | | |
   | Xbox One | | | | |
   | Xbox Series | | | | |

4. Si el modelo **no** expone interfaz HID: confirma que la app puede seguir leyéndolo por
   XInput y que la UI muestra `XInput slot N`.
5. Guarda los JSON en `fixtures/probe/` y actualiza `data/compat/registry.toml` con lo observado
   (el humano es quien decide los estados).

### Criterios de aceptación

- [ ] Al menos un modelo Xbox se lee correctamente por uno de los dos caminos.
- [ ] Cuando no hay VID/PID, la UI **no** muestra un modelo inventado.
- [ ] Las limitaciones del canal aparecen en el informe.

## Riesgos relacionados

1 (XInput sin VID/PID) y 2 (límites de la API). Sin resolver hasta la ejecución física; el
fallback ya está diseñado, de modo que el producto es honesto desde el primer día.
