# Sistema de diseño

Concepto: **mesa de laboratorio**, no dashboard. La interfaz debe parecer instrumentación técnica:
líneas de 1 px, retículas, marcas de esquina, números en monoespaciada y un único elemento visual
dominante. Sin tarjetas flotantes, sin degradados, sin sombras grandes, sin animaciones decorativas.

Implementación en la Fase 0: `apps/desktop/ui/src/design/tokens.css` (tokens) y
`apps/desktop/ui/src/design/base.css` (ventana mínima). El resto de componentes llega en la Fase 2.

## Tokens (fuente única)

| Token | Valor | Uso |
| --- | --- | --- |
| `--evo-bg` | `#07080A` | Fondo de la mesa |
| `--evo-surface` | `#0D0F12` | Barra superior, línea de estado |
| `--evo-panel` | `#12151A` | Paneles de contenido |
| `--evo-panel-alt` | `#16191F` | Filas alternas, cabeceras de tabla |
| `--evo-line` | `#232830` | Líneas de 1 px, retícula |
| `--evo-line-strong` | `#2F3540` | Bordes de foco/estructura |
| `--evo-text` | `#E8EAED` | Texto principal |
| `--evo-text-muted` | `#8B93A1` | Etiquetas y texto secundario |
| `--evo-accent` | `#FFE500` | Activo, pulsado, foco |
| `--evo-data` | `#1F6FFF` | Datos, trazas, series |
| `--evo-ok` | `#3DDC84` | Resultado correcto |
| `--evo-anomaly` | `#FF453A` | Anomalía |
| `--evo-review` | `#FF9F0A` | Requiere revisión (**nunca** el amarillo de marca) |
| `--evo-unavailable` / `--evo-unsupported` | `#6B7280` | No disponible / no compatible |

Reglas:

1. **Ningún color se escribe a mano en un componente**: siempre `var(--evo-…)`.
2. **El color nunca es la única señal**. Todo estado lleva además forma o icono:
   - correcto: círculo relleno;
   - anomalía: triángulo;
   - revisión: rombo;
   - no disponible: círculo hueco;
   - no compatible: cuadrado con barra (tachado).
3. **Contraste AA**: `#E8EAED` sobre `#07080A` cumple holgadamente; `--evo-text-muted` se usa solo
   para texto secundario ≥ 13 px. Los estados (`ok`, `review`) se usan como acento o icono, no como
   relleno de texto largo.

## Tipografía

- **Inter** para interfaz (400/600); **JetBrains Mono** para valores numéricos, rutas, hex y
  versiones.
- Ambas se empaquetan **localmente** (`@fontsource/*`), sin CDN.
- Escala: `--evo-text-xs` (11 px) a `--evo-text-xl` (24 px). Los valores numéricos de telemetría
  siempre en monoespaciada para que no "bailen" al cambiar.
- Cifras tabulares en la telemetría (evita el temblor de dígitos en vivo).

## Espaciado y retícula

- Escala de 4 px (`--evo-space-1` … `--evo-space-6`).
- Retícula con `display: grid`; las medidas de panel se definen con tokens
  (`--evo-rail-width`, `--evo-telemetry-width`, `--evo-topbar-height`).
- Marcas de esquina de 18 px con bordes de 1 px (implementadas con pseudo-elementos).

## Movimiento

- Solo funcional: resaltado de pulsación ≤ 80 ms (`--evo-transition-fast`), transición de panel
  ≤ 180 ms (`--evo-transition-panel`).
- Se anima **solo** `transform` y `opacity`.
- `prefers-reduced-motion: reduce` ⇒ transiciones a 0 ms (ya implementado en los tokens).
- Prohibidos: bucles decorativos, `backdrop-filter`, `blur`, sombras grandes.

## Accesibilidad

- Navegación completa por teclado; foco visible con `outline: 2px solid var(--evo-accent)`.
- Los textos alternativos de las ilustraciones de mando describen la **familia**, no el arte.
- `aria-live="polite"` en los mensajes de estado (conexión, desconexión, resultado).
- No se depende de arrastrar: toda prueba tiene versión por teclado/botones.

## Ilustraciones de mandos (R15)

- Vectores **propios** por familia (DS4, DualSense/Edge, Xbox, Switch Pro) y layout genérico por
  descriptor. No se copia arte oficial ni se trazan siluetas de producto.
- Nombres de fabricante/modelo solo para identificar compatibilidad.

## i18n

- Diccionario tipado en `src/i18n/es.ts`; el tipo `Dictionary` se deriva del español, de modo que
  un idioma futuro debe cubrir exactamente las mismas claves (el compilador lo exige).
- Prohibidas las cadenas literales en componentes.
