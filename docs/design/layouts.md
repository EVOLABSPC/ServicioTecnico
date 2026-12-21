# Layouts y adaptación

## Shell principal (todas las vistas)

```
┌───────────────────────────────────────────────────────────────────────┐
│ BARRA SUPERIOR  dispositivo · VID:PID · compatibilidad · Hz           │ 52 px
├──────┬─────────────────────────────────────────────┬──────────────────┤
│ RAÍL │  ESCENARIO (un único elemento dominante)    │  TELEMETRÍA      │
│ A–H  │  mando SVG | gráfica | resultado            │  numérica mono   │
│ 56px │                                             │  288 px          │
├──────┴─────────────────────────────────────────────┴──────────────────┤
│ LÍNEA DE ESTADO / EVENTOS (colapsable)                                │ 28 px
└───────────────────────────────────────────────────────────────────────┘
```

- **Máximo ~4 paneles por vista.** Sin rejillas de tarjetas.
- El escenario central tiene **un** protagonista: si hay dos, uno de ellos no era necesario.
- La telemetría es de solo lectura y numérica; los valores crudos y normalizados se muestran en
  pareja para que el técnico pueda comparar.

## Implementado en la Fase 0

Solo existe la ventana mínima: barra superior (marca + "sin dispositivo" + build), escenario con
estado vacío funcional, columna de telemetría del binario y línea de estado. Sin raíl de módulos
(llega en la Fase 2) y sin datos de dispositivo (no hay motor todavía).

## Adaptación (objetivos de la Fase 2)

| Resolución | Escala | Qué debe pasar |
| --- | --- | --- |
| 1100×680 | 100/125/150 % | Mínimo soportado: raíl se mantiene, telemetría se estrecha |
| 1280×720 | 100 % | Caso más habitual de taller |
| 1366×768 | 100 % | Igual, con más aire |
| 1920×1080 | 100/125/150 % | Caso principal |
| 2560×1440 | 100/125/150 % | Telemetría puede crecer; el escenario manda |
| 3840×2160 | 150 % | Escalado por `rem`, sin "pixel hunting" |

Reglas:

1. **Fluido por defecto**: grid + `minmax()` + `clamp()`. Nada de tamaños fijos en px salvo las
   líneas de 1 px.
2. **Container queries** para los paneles que cambian de forma (la telemetría pasa de dos columnas
   a una cuando su panel es estrecho), no media queries globales.
3. **Por debajo del mínimo** (1100×680) se colapsa la telemetría debajo del escenario (ya
   implementado en `base.css`), en lugar de romper la maqueta.
4. Densidad: en 4K no se agranda el texto arbitrariamente; se gana espacio de escenario.

## Estados vacíos

Siempre **funcionales**: explican qué hacer, no decoran. Ejemplo implementado:

> "Sin mando conectado — Conecta el mando con un cable USB de datos (no solo de carga). Cierra
> Steam, DS4Windows o HidHide si el mando no aparece…"

Prohibido: estado vacío con datos de ejemplo, siluetas de mandos inventadas o gráficas sin datos.

## Verificación prevista (Fase 2)

- Capturas en las 6 combinaciones de resolución/escala para cada vista principal.
- Comprobación de navegación por teclado y de `prefers-reduced-motion`.
- Medición de fps con el contador interno (objetivo ≥ 30 fps sin GPU).
