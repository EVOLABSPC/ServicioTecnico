# Protocolo — HID genérico

- **Adaptador**: `generic_hid`
- **Estado en el registro**: se aplica a cualquier dispositivo HID de juego no reconocido por
  VID/PID
- **Fase de implementación**: Fase 1 (lectura)

## Objetivo

Leer **cualquier** mando HID sin inventar etiquetas. Si el dispositivo no está en el registro de
compatibilidad, se muestra "Botón 1..N / Eje 1..N" construido **a partir de su descriptor de
reporte**, nunca a partir de suposiciones.

## Cómo se construyen las capacidades

1. Leer el descriptor de reporte con `evo_hal::report_descriptor` (copia en el registro de
   Windows; si el sistema no la tiene, `NotExposed` y no hay capacidades que declarar).
2. Parsear los *items* HID (colecciones de uso, report IDs, campos de entrada).
3. Contar botones (report size 1) y ejes (report size > 1) por report ID.
4. Declarar en `Capabilities` exactamente eso, con `limitations` = "controles identificados por
   descriptor HID; etiquetas genéricas".

Fuente de la especificación de descriptores: **Device Class Definition for HID 1.11**, USB
Implementers Forum (<https://www.usb.org/sites/default/files/hid1_11.pdf>). Se implementa a partir
de los hechos de la especificación, sin copiar código de ningún driver.

## Estado de números de reporte

Un mando puede emitir varios reportes de entrada (p. ej. report 1 = botones/ejes, report 2 = algo
propietario). El adaptador:

- escucha el report ID 0 o el primero declarado con datos útiles;
- si hay varios, expone los controles del reporte principal y registra en `limitations` que otros
  reportes no se interpretan;
- **nunca** adivina el significado de un reporte propietario.

## Escritura

**Ninguna.** La lista blanca de `generic_hid` está vacía: no sabemos el significado de ningún
output report de un dispositivo desconocido, y escribir a ciegas violaría §5.

## Qué NO hace

- No mapea botones a nombres de PlayStation/Xbox/Switch: eso solo lo hacen los adaptadores
  específicos, con documentación.
- No interpreta touchpads, IMU ni batería sin documentación del fabricante.

## Pruebas previstas (Fase 1)

- Parser de descriptores con descriptores sintéticos etiquetados `synthetic` (Fase 0/1) y con
  descriptores **reales** obtenidos con `evo-probe descriptor` (fixtures).
- Proptest: el parser de descriptor no debe entrar en pánico con bytes arbitrarios ni leer fuera
  del búfer (requisito §14.2).

## Preguntas abiertas

- ¿Hay mandos HID que declaren los mismos controles en varios reportes con duplicación? Se
  resolverá con capturas reales.
- ¿Merece la pena un mapeo heurístico (usage page 0x01 / usage 0x05) para ordenar botones? Solo si
  se documenta como heurística visible, nunca como etiqueta real.
