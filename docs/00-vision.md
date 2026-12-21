# 00 — Visión, alcance y no-objetivos

## Qué es EVO CONTROLLER LAB

Un **laboratorio de diagnóstico de mandos** de escritorio para Windows 11 x64, pensado para
un servicio técnico que repara controles y necesita responder con datos a la pregunta
"¿este mando está bien, y qué le pasa exactamente?".

No es un "gamepad tester": la diferencia es que **mide**, **cita la evidencia** y **vive en
el taller** (historial por dispositivo, informes en PDF, comparación antes/después de una
reparación).

## Para quién

- **Técnico del taller** (usuario principal): conecta el mando, sigue pruebas guiadas, obtiene
  un informe que puede adjuntar a la orden de reparación.
- **Responsable del taller** (usuario secundario): configura datos del taller y del técnico,
  revisa el historial y compara reparaciones.
- **Cliente final** (destinatario indirecto): recibe un informe comprensible, con
  observaciones medidas y un aviso claro de lo que la herramienta no puede afirmar.

## Principios irrenunciables

1. **Solo datos reales.** Si no hay mando conectado, no hay datos. Sin modo demo, sin
   ejemplos, sin gráficos decorativos. La única simulación que existe son señales sintéticas
   dentro de `evo-testkit` para verificar la matemática de los algoritmos en tests.
2. **Honestidad de compatibilidad.** Cada dispositivo declara en qué grado está soportado
   (`implemented` / `detected` / `pending_validation` / `unsupported`) y la UI lo muestra
   siempre. Nunca "compatibilidad universal".
3. **Veredictos con evidencia.** Toda prueba declara nº de muestras, duración, pérdidas y
   versión de umbral. Sin evidencia suficiente no hay conclusión categórica.
4. **El mando es del cliente.** Solo lectura por defecto; escritura únicamente desde una
   lista blanca por adaptador, con watchdog y auto-parada.
5. **Offline y privado.** Sin internet, sin telemetría, sin nube. Todo local.

## Lo que el producto hace

1. Detección automática por USB (HID/PnP) y XInput, con hotplug y debounce.
2. Identificación: VID/PID, fabricante, producto, serie si existe, tipo de conexión,
   protocolo/adaptador, capacidades y limitaciones del canal.
3. Representación visual del mando y lectura en tiempo real de botones, ejes y gatillos.
4. Pruebas guiadas: sticks (drift, ruido, zona muerta, circularidad, retorno), botones
   (pulsaciones, rebotes, involuntarias), gatillos (recorrido, continuidad, comparación
   L2/R2), vibración (con confirmación del técnico).
5. Diagnóstico automático con plan derivado de capacidades y veredicto global por
   precedencia.
6. Informe técnico en PDF con gráficas de datos reales, umbrales usados y hash SHA-256.
7. Historial local SQLite, comparación antes/después y copia de seguridad.

## No-objetivos (explícitos)

- **No** mide latencia física extremo a extremo: requiere hardware externo. Solo se informa
  del intervalo de reporte y su jitter.
- **No** certifica autenticidad: un clon puede declarar el VID/PID de una marca conocida. Se
  muestra "identificado por VID/PID, no verificado como original".
- **No** soporta Bluetooth en v1 (se identifica y se declara como no soportado).
- **No** repara, calibra ni actualiza firmware de mandos: prohibido en v1.
- **No** es una plataforma de clientes/órdenes de trabajo. `external_links` queda reservado
  para una futura integración TALLER PRO, sin lógica en v1.
- **No** funciona como servicio en red. La API local HTTP es solo un contrato de diseño.

## Criterio de éxito del proyecto

Un técnico puede conectar un mando desconocido y, sin conexión a internet, obtener en pocos
minutos: identificación, estado de compatibilidad honesto, pruebas medidas con evidencia y un
informe PDF verificable que otro técnico podría auditar (incluye versiones de app, adaptador y
umbrales).
