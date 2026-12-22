//! Estadística propia: media/varianza en una pasada (Welford) y percentiles.
//!
//! No se usa ninguna caja de estadística (§4.2): es poco código, auditables y sin
//! dependencias, y así el cálculo es idéntico en la aplicación y en las pruebas.

/// Acumulador de media y varianza en **una pasada** (Welford, §4.4).
///
/// Se usa para millones de muestras sin acumular error de cancelación. La varianza que
/// expone es la **poblacional** `σ² = M2 / n`, que es la que define
/// `docs/diagnostics/metrics-definitions.md` §2.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Welford {
    count: u64,
    mean: f64,
    m2: f64,
}

impl Welford {
    /// Acumulador vacío.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            count: 0,
            mean: 0.0,
            m2: 0.0,
        }
    }

    /// Añade una muestra.
    pub fn push(&mut self, value: f64) {
        if !value.is_finite() {
            return;
        }
        self.count += 1;
        let delta = value - self.mean;
        self.mean += delta / self.count as f64;
        self.m2 += delta * (value - self.mean);
    }

    /// Añade un lote de muestras.
    pub fn extend(&mut self, values: impl IntoIterator<Item = f64>) {
        for value in values {
            self.push(value);
        }
    }

    /// Número de muestras aceptadas.
    #[must_use]
    pub const fn count(&self) -> u64 {
        self.count
    }

    /// Media aritmética, o `None` si no hay muestras.
    #[must_use]
    pub fn mean(&self) -> Option<f64> {
        (self.count > 0).then_some(self.mean)
    }

    /// Media poblacional, con `fallback` cuando aún no hay muestras.
    #[must_use]
    pub fn mean_or(&self, fallback: f64) -> f64 {
        self.mean().unwrap_or(fallback)
    }

    /// Varianza poblacional `M2 / n`, o `None` si no hay muestras.
    #[must_use]
    pub fn variance(&self) -> Option<f64> {
        (self.count > 0).then(|| self.m2 / self.count as f64)
    }

    /// Varianza muestral `M2 / (n − 1)`, o `None` con menos de 2 muestras.
    #[must_use]
    pub fn sample_variance(&self) -> Option<f64> {
        (self.count > 1).then(|| self.m2 / (self.count - 1) as f64)
    }

    /// Desviación estándar poblacional `√(M2 / n)`.
    #[must_use]
    pub fn std_dev(&self) -> Option<f64> {
        self.variance().map(f64::sqrt)
    }

    /// Suma de cuadrados de las desviaciones (`M2`).
    #[must_use]
    pub fn m2(&self) -> f64 {
        self.m2
    }
}

/// Percentil por **rango más cercano** (`nearest-rank`) sobre datos ya ordenados.
///
/// `p` va en `[0.0, 1.0]`. Se eligió rango más cercano, y no interpolación, porque
/// devuelve siempre un valor **observado** (útil cuando se reporta "el peor intervalo
/// medido"). Devuelve `None` si la lista está vacía o `p` no es finito.
#[must_use]
pub fn percentile_sorted(sorted: &[f64], p: f64) -> Option<f64> {
    if sorted.is_empty() || !p.is_finite() {
        return None;
    }
    let clamped = p.clamp(0.0, 1.0);
    let count = sorted.len();
    // rank = ceil(p · n), acotado a [1, n]; índice = rank − 1.
    let mut rank = (clamped * count as f64).ceil();
    if rank < 1.0 {
        rank = 1.0;
    }
    if rank > count as f64 {
        rank = count as f64;
    }
    let index = (rank as usize).saturating_sub(1).min(count - 1);
    Some(sorted[index])
}

/// Percentil de una lista sin ordenar (la copia y ordena).
#[must_use]
pub fn percentile(values: &[f64], p: f64) -> Option<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    percentile_sorted(&sorted, p)
}

/// Mediana (percentil 50) de una lista sin ordenar.
#[must_use]
pub fn median(values: &[f64]) -> Option<f64> {
    percentile(values, 0.5)
}

/// Mediana de una lista de enteros (marcas de tiempo), sin conversión a coma flotante
/// que pudiera perder precisión.
#[must_use]
pub fn median_u64(values: &[u64]) -> Option<u64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let middle = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        Some(sorted[middle])
    } else {
        // Con dos centrales se devuelve el menor: es un valor observado, no un promedio
        // que nunca se midió.
        Some(sorted[middle - 1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn welford_is_empty_until_the_first_sample() {
        let mut accumulator = Welford::new();
        assert_eq!(accumulator.count(), 0);
        assert!(accumulator.mean().is_none());
        assert!(accumulator.std_dev().is_none());
        accumulator.push(0.5);
        assert_eq!(accumulator.count(), 1);
        assert_eq!(accumulator.mean(), Some(0.5));
        assert_eq!(accumulator.std_dev(), Some(0.0));
        assert_eq!(accumulator.mean_or(-1.0), 0.5);
    }

    #[test]
    fn welford_matches_the_population_formula() {
        // Muestras sintéticas en torno a 0.02 (reposo de un stick).
        let values = [0.010, 0.020, 0.030, 0.020, 0.010];
        let mut accumulator = Welford::new();
        accumulator.extend(values);

        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / values.len() as f64;

        assert!((accumulator.mean().expect("hay muestras") - mean).abs() < 1e-12);
        assert!((accumulator.variance().expect("hay muestras") - variance).abs() < 1e-12);
        assert!((accumulator.std_dev().expect("hay muestras") - variance.sqrt()).abs() < 1e-12);
        assert_eq!(accumulator.count(), 5);
    }

    #[test]
    fn welford_ignores_non_finite_samples() {
        let mut accumulator = Welford::new();
        accumulator.push(1.0);
        accumulator.push(f64::NAN);
        accumulator.push(f64::INFINITY);
        assert_eq!(accumulator.count(), 1);
        assert_eq!(accumulator.mean(), Some(1.0));
    }

    #[test]
    fn sample_variance_needs_two_samples() {
        let mut accumulator = Welford::new();
        accumulator.push(1.0);
        assert!(accumulator.sample_variance().is_none());
        accumulator.push(3.0);
        assert_eq!(accumulator.sample_variance(), Some(2.0));
        assert_eq!(accumulator.variance(), Some(1.0));
    }

    #[test]
    fn percentiles_use_nearest_rank_on_sorted_data() {
        let values: Vec<f64> = (1..=100).map(f64::from).collect();
        assert_eq!(percentile_sorted(&values, 0.50), Some(50.0));
        assert_eq!(percentile_sorted(&values, 0.95), Some(95.0));
        assert_eq!(percentile_sorted(&values, 0.99), Some(99.0));
        assert_eq!(percentile_sorted(&values, 0.0), Some(1.0));
        assert_eq!(percentile_sorted(&values, 1.0), Some(100.0));
    }

    #[test]
    fn percentiles_reject_empty_or_non_finite_input() {
        assert!(percentile_sorted(&[], 0.5).is_none());
        assert!(percentile(&[], 0.5).is_none());
        assert!(percentile(&[1.0, 2.0], f64::NAN).is_none());
    }

    #[test]
    fn median_sorts_before_selecting() {
        assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&[4.0, 1.0, 3.0, 2.0]), Some(2.0));
    }

    #[test]
    fn median_of_intervals_keeps_observed_values() {
        assert_eq!(median_u64(&[]), None);
        assert_eq!(median_u64(&[4_000_000]), Some(4_000_000));
        assert_eq!(
            median_u64(&[5_000_000, 4_000_000, 9_000_000]),
            Some(5_000_000)
        );
        // Par: se devuelve el central inferior (4 ms), no el promedio.
        assert_eq!(
            median_u64(&[8_000_000, 4_000_000, 6_000_000, 5_000_000]),
            Some(5_000_000)
        );
    }
}
