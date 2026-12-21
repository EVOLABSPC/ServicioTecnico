# Sistema visual inicial

Tokens disponibles en `apps/web/tailwind.config.ts`:

| Token | Uso | Valor |
|---|---|---|
| `canvas` | Fondo principal | `#11151c` |
| `panel` | Superficies elevadas | `#1b222c` |
| `line` | Bordes/divisores | `#303a47` |
| `muted` | Texto secundario | `#98a5b5` |
| `accent` | Acción/estado positivo | `#43d9bd` |
| `warning` / `danger` | Atención / error | `#f3b85b` / `#ef7474` |
| `font-sans` | UI | Inter, system-ui |
| `rounded-card` / `shadow-panel` | Superficies | 14px / elevación oscura |

Base oscura tecnológica; foco visible en navegación por teclado. Debe validarse AA en componentes y estados interactivos al implementar el sistema de componentes accesibles en el siguiente bloque UI. En esta etapa no se declaran componentes reutilizables que aún no existen.
