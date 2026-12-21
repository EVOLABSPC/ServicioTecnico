# Spike S4 — Pila de generación de PDF (texto en español y gráficas)

- **Estado**: **Decisión provisional** (por documentación). **Pendiente de verificación de salida
  real** en Windows con toolchain.
- **Fecha**: 2026-12-21
- **Fase**: 0

## Pregunta

¿`printpdf` o `genpdf` para el informe técnico, y cómo se incrustan las gráficas generadas de
datos reales? Requisitos: acentos y eñes correctos, tablas legibles, imágenes nítidas y
generación **offline**.

## Comparación

| Criterio | `printpdf` | `genpdf` |
| --- | --- | --- |
| Nivel | Bajo: colocas texto en coordenadas, gestionas fuentes TTF | Alto: flujo de documento, párrafos, elementos de página |
| Texto en español | Requiere incrustar una fuente TTF con glifos Latin-1/Unicode y gestionar el ancho de línea a mano | Incrusta fuentes y reparte texto automáticamente |
| Tablas | Hay que dibujarlas | Hay que dibujarlas (tampoco las trae) |
| Mantenimiento | Muy activo | Verificar en Cargo.lock (el proyecto es más pequeño) |
| Licencia | MIT | Verificar en Cargo.lock antes de usarlo (política R12) |

**Hecho relevante**: `genpdf` está construido **sobre** `printpdf`. Usar `genpdf` no elimina a
`printpdf` del árbol; solo añade la capa de maquetación.

## Decisión provisional

1. **Maquetación**: `genpdf` (flujo de texto y fuentes) sobre `printpdf`.
2. **Gráficas**: `plotters` renderizando a PNG en memoria y se incrustan como imagen. Ventaja:
   las gráficas salen de los datos reales de la sesión, no de capturas de pantalla de la UI.
3. **Fuente**: se incrusta Inter (OFL-1.1, ya empaquetada para la UI) o una fuente con cobertura
   Latin-1 completa; se verificará que `á é í ó ú ñ ¿ ¡ ü` se dibujan correctamente.
4. **Fallback documentado**: si `genpdf` no resulta adecuado (mantenimiento/licencia/calidad),
   se usa `printpdf` directamente. Este ADR quedará actualizado en la Fase 7 con la decisión
   final y su justificación medida.
5. **Invariante**: el PDF se genera **sin red** y lleva el hash SHA-256 del contenido textual,
   además de la versión de app, adaptador y umbrales.

## Verificación pendiente (procedimiento)

En Windows, con un mando real y una sesión de prueba ya calculada:

1. Generar el informe y abrirlo en **tres visores** distintos (Adobe Reader, Edge, y un visor
   ligero tipo SumatraPDF si está disponible).
2. Comprobar: tildes, eñes, `¿¡`, símbolos `± ≥ ≤`, y que no haya texto cortado en los márgenes.
3. Comprobar que las gráficas son legibles al **100 % y al 200 %** de zoom (sin pixelado).
4. Medir el tiempo de generación y el tamaño del PDF (orientativo: < 3 s y < 2 MB por informe).
5. Verificar el hash: recalcularlo sobre el contenido y compararlo con el que muestra la app.
6. Archivar el PDF real en la carpeta de evidencia de la sesión.

### Criterios de aceptación

- [ ] Tildes y eñes correctas en los tres visores.
- [ ] Gráficas legibles a 100 % y 200 %.
- [ ] Sin dependencias de red en la generación.
- [ ] Hash verificable de extremo a extremo.

## Riesgos relacionados

16 (licencias) y la calidad del entregable al cliente. Decisión final en **Fase 7**.
