# Protocolo — DualShock 3 (DS3)

- **Adaptador**: `ds3` (`054C:0268` — semilla sin verificar)
- **Estado previsto en el registro**: `detected` y, **solo si hay mando físico disponible para
  probar en la Fase 5**, `pending_validation`
- **Canales**: USB (Bluetooth no soportado en v1)

> ## Estado de verificación: NINGUNO, y con una advertencia importante
> El DS3 es el dispositivo **más problemático** del inventario: en Windows no siempre enumera como
> mando HID de juego sin un driver de terceros, y es habitual que necesite un *feature report* de
> activación antes de emitir datos útiles. Por eso el registro lo mantiene en `detected` y **no**
> se implementa ningún adaptador hasta tener el mando delante.

## Por qué no se escribe el adaptador "a ciegas"

Escribir el adaptador desde documentación sin mando físico produciría:

- un adaptador potencialmente incorrecto, que daría lecturas plausibles pero falsas (el peor
  escenario: un diagnóstico falso, severidad crítica);
- una tentación de escribir el feature report de activación sin poder comprobar que el mando
  queda en estado normal después.

La política de la Fase 1 es explícita: adaptadores de DS3 y Switch Pro se escriben como
`pending_validation` **solo si hay mando físico para probarlos en la Fase 5**; si no, quedan en
`detected`.

## Estructura esperada (a confirmar, solo referencia)

| Aspecto | Referencia no verificada |
| --- | --- |
| Reporte de entrada | Report ID `0x01`, 49 bytes |
| Sticks | `u8` ×4 en los offsets altos del bloque de botones (LX, LY, RX, RY) |
| Botones | Dos bytes de bitfield (cruceta + acciones) + byte del botón PS |
| Presión analógica | El DS3 reporta **presión** en botones (no solo digital): a confirmar y, si se
  confirma, se declara como capacidad específica |
| Activación | Posible *feature report* de habilitación; su contenido exacto **no** se implementará
  sin evidencia |

Nada de esta tabla se implementa hasta confirmarlo. Si al confirmarlo resulta que los offsets
difieren, manda la captura real, no este documento.

## Escritura

- **Lista blanca vacía** hasta la Fase 5.
- Si el handshake de activación se confirma necesario: entra en la lista blanca con
  `rationale` documentado, bytes exactos verificados contra la captura, y una comprobación
  posterior de que el dispositivo sigue respondiendo con normalidad.
- Prohibido: calibración, MAC/emparejamiento, firmware.

## Riesgos específicos

- **Riesgo 3** (driver de terceros): si el mando no enumera, el mensaje al técnico debe explicar
  que el sistema no lo expone como HID de juego y que puede requerir un driver; nunca "mando no
  compatible" sin matizar.
- **Riesgo 19** (clones): los DS3 clónicos abundan y suelen declarar `054C:0268`.

## Procedimiento para desbloquearlo (humano)

1. Conectar el DS3 por USB en Windows 11 **sin** drivers de terceros y ejecutar `evo-probe list`.
   - Si aparece: anotar `usage_page`/`usage` y guardar el JSON en `fixtures/probe/`.
   - Si no aparece: probar con el driver que use el taller y documentar el resultado.
2. Si aparece, ejecutar `evo-probe descriptor` y archivar el hex.
3. Grabar 30 s pulsando cada botón y moviendo cada stick con `evo-capture` (Fase 1).
4. Con esas capturas, escribir el adaptador y marcar la entrada como `pending_validation`.

## Fuentes

Se citarán **cuando exista implementación**, con licencia verificada. Como referencia de
contraste se valorará SDL (Zlib). **No** se usará el driver `hid-sony` del kernel de Linux (GPL)
como fuente de código; a lo sumo, hechos ya documentados en fuentes permisivas.
