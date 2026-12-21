# Definición matemática de métricas

Documento de diseño de las métricas de diagnóstico. Cada definición es la que debe implementar
`evo-signal` / `evo-diagnostics` en las fases 3–4, y la que se citará en el informe.

> **Estado**: especificación matemática. **Ninguna métrica está implementada** todavía (Fase 0).
> Todas las fórmulas se verifican con señal **sintética etiquetada** en `evo-testkit` y con
> capturas **reales** del taller cuando existan.

## Convenciones generales

- Todo eje se analiza en su valor **normalizado** `norm ∈ [-1, 1]` (sticks) o `[0, 1]`
  (gatillos), y siempre se conserva el `raw` para trazabilidad.
- `n` = número de muestras; `T` = duración observada en ms; `Δt_i` = intervalo entre la muestra
  `i-1` y la `i` (timestamp del host, QPC).
- Notación del plano del stick: `x` = eje horizontal (derecha positivo), `y` = eje vertical
  (arriba positivo). El radio es `r_i = √(x_i² + y_i²)`.
- Todas las magnitudes se reportan con su `n` y con la versión de umbrales aplicada.

## 1. Desviación del centro y drift

**Captura**: stick suelto, sin tocar, ≥ 3 s y ≥ 200 muestras.

- Centro medido: `x̄ = (1/n)·Σ x_i`, `ȳ = (1/n)·Σ y_i`.
- Magnitud de la desviación: `d = √(x̄² + ȳ²)` (en fracción de escala completa; 0.03 = 3 %).
- Drift temporal: pendiente de la recta de mínimos cuadrados de `x_i` e `y_i` frente a `t_i`:

  `β = Σ (t_i − t̄)(v_i − v̄) / Σ (t_i − t̄)²`

  Se reporta en **unidades de escala completa por segundo** (`|β|`).
- Excursión máxima en reposo: `max_i √(x_i² + y_i²)` (pico del ruido de reposo).

Interpretación: un centro desplazado de forma estable no es drift; es centro mal calibrado. El
drift exige **tendencia** (pendiente) y se distingue de la excursión (picos).

## 2. Ruido y estabilidad

- Desviación estándar por eje: **Welford** (una pasada, numéricamente estable):
  `σ = √(M2 / n)`, con `M2 = Σ (v_i − v̄)²`.
- Pico a pico: `pp = max_i v_i − min_i v_i`.
- Se mide en dos condiciones: (a) stick en reposo, (b) stick **sostenido** en una posición (el
  técnico lo mantiene): detecta ruido de contacto del potenciómetro.

## 3. Zona muerta observada

Procedimiento: barrido **lento** desde el centro hacia fuera, en 4 direcciones (arriba, abajo,
izquierda, derecha).

- Banda de reposo: `±3σ` del ruido medido en reposo (o el mínimo declarado por el perfil).
- Zona muerta observada por dirección: la deflexión más pequeña `|v|` en la que la salida
  **abandona** la banda durante ≥ 2 muestras consecutivas.
- Se reporta el máximo y la media de las 4 direcciones.

Nota obligatoria en el informe: es la zona muerta **efectiva del dispositivo**, no la de un juego.

## 4. Circularidad

**Captura**: rotación guiada por el borde del recorrido, cubriendo el círculo completo.

- 36 sectores de 10°. Para cada sector `k` (centro `θ_k`), se toma el radio máximo observado
  `r_max,k` de las muestras cuyo ángulo cae en el sector.
- Radio medio: `r̄ = media(r_max,k)` sobre sectores **cubiertos**.
- Error de circularidad: `E_c = (max_k r_max,k − min_k r_max,k) / r̄`.
- Cobertura: `c = sectores cubiertos / 36`. Si `c < 0.90` ⇒ **evidencia insuficiente**.
- Si el modelo tiene compuerta **octogonal** por diseño (documentada), se compara con el perfil
  del modelo y no se reporta como defecto: la compuerta es una forma esperada, no un error.

## 5. Linealidad **relativa** (nunca absoluta)

Sin una referencia de posición física no se puede medir linealidad real. Se mide:

- **Monotonicidad**: en un barrido lento en una dirección, ¿el valor es monótono? Se cuentan las
  inversiones de signo de `Δv` mayores que el ruido.
- **Continuidad**: ¿existen saltos `|Δv| > umbral_salto` entre muestras consecutivas durante un
  barrido lento?
- **Saltos muertos**: intervalos de desplazamiento físico en los que la salida no cambia (posible
  desgaste del potenciómetro).

La métrica se etiqueta siempre **"linealidad relativa"** en UI, base de datos e informe.

## 6. Recorrido máximo

- `min_i v_i`, `max_i v_i` por eje, y radio máximo alcanzado `r_max` respecto al rango lógico
  (1.0). Se reporta como porcentaje del rango.

## 7. Retorno al centro

- Se suelta el stick desde 8 direcciones, ≥ 5 repeticiones por dirección.
- Para cada repetición: `t_return` = tiempo desde la última muestra con `r > 0.5` hasta la primera
  muestra dentro de la banda de reposo; residuo final `r_final`.
- Se reporta mediana y peor caso de `t_return`, y `max` de `r_final`, más la **repetibilidad**
  (dispersión entre repeticiones).

## 8. Interrupciones de señal

- Hueco: `Δt_i > 3 × mediana(Δt)`. Se cuentan huecos y se reporta el mayor.
- Salto súbito a extremo: `|v_i| ≥ 0.98` sin que el técnico lo haya provocado (se compara con la
  instrucción activa de la prueba; si la prueba no pide ir al extremo, un valor en extremo es
  sospechoso).
- Salto a cero: `v_i = 0` rodeado de valores muy distintos.
- Caída de conexión: `run_state = Interrupted`.

## 9. Métricas de botones (Módulo D)

- `press_count`: número de transiciones liberado→pulsado confirmadas.
- `duration_ms` por pulsación (pulsado→liberado).
- `interval_ms` entre pulsaciones consecutivas.
- **Rebote/chatter**: dos o más transiciones liberar→pulsar separadas por menos del umbral del
  perfil (punto de partida provisional: 20 ms).
- **Pulsaciones involuntarias**: transiciones durante una ventana de reposo declarada.
- **Intervalo de reporte y jitter**: medidos sobre la señal del dispositivo; **no** son latencia.

## 10. Métricas de gatillos (Módulo E)

- `min_rest`, `max_travel`, cobertura del rango `[min, max]` alcanzada respecto a `[0,1]`.
- Monotonicidad y continuidad durante ≥ 3 recorridos completos.
- Histéresis: diferencia entre la curva de subida y la de bajada (por tramos).
- Comparación L2 vs R2: diferencia de `min_rest`, de `max_travel` y de la curva media.
- Umbral de click digital: si el protocolo reporta el bit digital, se registra el valor analógico
  en el que cambia.

## Métodos estadísticos exigidos

| Necesidad | Método | Motivo |
| --- | --- | --- |
| Media/varianza | Welford (una pasada) | Estabilidad numérica con millones de muestras |
| Tendencia | Regresión lineal por mínimos cuadrados | Drift |
| Distribución | Percentiles (p50, p95, p99) | Ruido y outliers sin depender de la media |
| Distribución | Histograma de intervalos | Detección de huecos y de patrones de reporte |
| Detección de huecos | `Δt > 3 × mediana(Δt)` | Robusto frente a outliers |
