//! Análisis de tiempos de captura: intervalos, huecos y tasa efectiva.
//!
//! Todas las marcas son monótonas y en nanosegundos (§4.3). Aquí **no** se corrige nada:
//! si la captura tiene un hueco de 300 ms, se reporta; no se interpola.

/// Hueco entre dos lecturas consecutivas, según el umbral de la captura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gap {
    /// Índice de la marca **posterior** al hueco (la primera después del salto).
    pub index: usize,
    /// Marca anterior al hueco.
    pub previous_ns: u64,
    /// Marca posterior al hueco.
    pub next_ns: u64,
    /// Duración del intervalo, en nanosegundos.
    pub duration_ns: u64,
}

/// Intervalos positivos entre marcas consecutivas, en nanosegundos.
///
/// Las marcas repetidas o fuera de orden se descartan del cálculo de intervalos (no
/// pueden ser intervalos), pero quien necesite contarlas use `frame.delta_ms()`.
#[must_use]
pub fn intervals_ns(timestamps_ns: &[u64]) -> Vec<u64> {
    timestamps_ns
        .windows(2)
        .filter_map(|pair| {
            let [previous, next] = pair else {
                return None;
            };
            // `then(|| ...)`, NO `then_some(...)`: `then_some` evalúa su argumento
            // siempre, así que la resta se calculaba también para marcas repetidas o
            // fuera de orden y desbordaba (panic en modo debug). Con `then` la resta solo
            // ocurre cuando el intervalo es positivo.
            (next > previous).then(|| *next - *previous)
        })
        .collect()
}

/// Detecta huecos: intervalos que superan `factor` veces la mediana.
///
/// `factor` menor que 1 se eleva a 1 (nunca se marca un intervalo por debajo de la
/// mediana). Una captura con menos de un intervalo no tiene huecos.
#[must_use]
pub fn detect_gaps(timestamps_ns: &[u64], factor: f64) -> Vec<Gap> {
    if timestamps_ns.len() < 2 {
        return Vec::new();
    }
    let intervals = intervals_ns(timestamps_ns);
    if intervals.is_empty() {
        return Vec::new();
    }
    let Some(median_ns) = crate::stats::median_u64(&intervals) else {
        return Vec::new();
    };
    if median_ns == 0 {
        return Vec::new();
    }
    let effective_factor = if factor.is_finite() && factor >= 1.0 {
        factor
    } else {
        1.0
    };
    let threshold = (median_ns as f64) * effective_factor;

    timestamps_ns
        .windows(2)
        .enumerate()
        .filter_map(|(index, pair)| {
            let [previous, next] = pair else {
                return None;
            };
            if next <= previous {
                return None;
            }
            let duration = *next - *previous;
            (duration as f64 > threshold).then_some(Gap {
                index: index + 1,
                previous_ns: *previous,
                next_ns: *next,
                duration_ns: duration,
            })
        })
        .collect()
}

/// Resumen de la cadencia de una captura.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IntervalStats {
    /// Número de marcas analizadas.
    pub samples: usize,
    /// Número de intervalos válidos.
    pub intervals: usize,
    /// Intervalos descartados por no avanzar el tiempo (repetidos o fuera de orden).
    pub discarded: usize,
    /// Mediana del intervalo, en nanosegundos.
    pub median_ns: u64,
    /// Percentil 95 del intervalo, en nanosegundos.
    pub p95_ns: u64,
    /// Intervalo máximo observado, en nanosegundos.
    pub max_ns: u64,
    /// Media del intervalo, en nanosegundos.
    pub mean_ns: f64,
    /// Tasa efectiva en Hz derivada de la mediana (no del intervalo máximo).
    pub rate_hz: f64,
}

/// Calcula el resumen de cadencia, o `None` si no hay ningún intervalo válido.
#[must_use]
pub fn interval_stats(timestamps_ns: &[u64]) -> Option<IntervalStats> {
    let intervals = intervals_ns(timestamps_ns);
    if intervals.is_empty() {
        return None;
    }
    let median_ns = crate::stats::median_u64(&intervals)?;
    let as_f64: Vec<f64> = intervals.iter().map(|value| *value as f64).collect();
    let p95_ns = crate::stats::percentile(&as_f64, 0.95)?;
    let mean_ns = as_f64.iter().sum::<f64>() / as_f64.len() as f64;
    let max_ns = *intervals.iter().max()?;
    let discarded = timestamps_ns
        .len()
        .saturating_sub(1)
        .saturating_sub(intervals.len());

    Some(IntervalStats {
        samples: timestamps_ns.len(),
        intervals: intervals.len(),
        discarded,
        median_ns,
        p95_ns: p95_ns.round() as u64,
        max_ns,
        mean_ns,
        rate_hz: 1_000_000_000.0 / median_ns as f64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Marcas de tiempo SINTÉTICAS (no capturadas de hardware): 125 Hz nominal → 8 ms.
    fn synthetic_125hz(count: usize) -> Vec<u64> {
        (0..count).map(|index| index as u64 * 8_000_000).collect()
    }

    #[test]
    fn steady_capture_has_no_gaps() {
        let stamps = synthetic_125hz(9);
        assert_eq!(intervals_ns(&stamps), vec![8_000_000; 8]);
        assert!(detect_gaps(&stamps, 2.0).is_empty());
        let stats = interval_stats(&stamps).expect("hay intervalos");
        assert_eq!(stats.samples, 9);
        assert_eq!(stats.intervals, 8);
        assert_eq!(stats.median_ns, 8_000_000);
        assert_eq!(stats.max_ns, 8_000_000);
        assert!((stats.rate_hz - 125.0).abs() < 1e-9);
    }

    #[test]
    fn a_single_dropout_is_reported_with_its_index() {
        let mut stamps = synthetic_125hz(5);
        // Hueco de 320 ms tras la quinta marca.
        stamps.push(stamps[4] + 320_000_000);
        stamps.push(stamps[5] + 8_000_000);

        let gaps = detect_gaps(&stamps, 3.0);
        assert_eq!(gaps.len(), 1, "solo el salto grande debe marcarse");
        assert_eq!(gaps[0].index, 5);
        assert_eq!(gaps[0].duration_ns, 320_000_000);
        assert_eq!(gaps[0].previous_ns, stamps[4]);
        assert_eq!(gaps[0].next_ns, stamps[5]);
    }

    #[test]
    fn factor_below_one_is_lifted_to_one() {
        let stamps = vec![0, 8_000_000, 16_000_000];
        assert!(detect_gaps(&stamps, 0.1).is_empty());
        assert!(detect_gaps(&stamps, f64::NAN).is_empty());
    }

    #[test]
    fn degenerate_captures_do_not_panic() {
        assert!(detect_gaps(&[], 3.0).is_empty());
        assert!(detect_gaps(&[5], 3.0).is_empty());
        assert!(interval_stats(&[]).is_none());
        assert!(interval_stats(&[5]).is_none());
        let repeated = vec![7, 7, 7];
        assert!(intervals_ns(&repeated).is_empty());
        assert!(interval_stats(&repeated).is_none());
    }

    #[test]
    fn out_of_order_stamps_are_discarded_and_counted() {
        let stamps = vec![0, 8_000_000, 8_000_000, 4_000_000, 16_000_000];
        let stats = interval_stats(&stamps).expect("quedan intervalos válidos");
        // Válidos: 0→8 (8 ms) y 4→16 (12 ms). Descartados: 0→0 y 8→4.
        assert_eq!(stats.intervals, 2);
        assert_eq!(stats.discarded, 2);
        assert_eq!(stats.max_ns, 12_000_000);
    }

    #[test]
    fn rate_comes_from_the_median_not_the_maximum() {
        let mut stamps = synthetic_125hz(6);
        stamps.push(stamps[5] + 500_000_000);
        let stats = interval_stats(&stamps).expect("hay intervalos");
        assert!(
            (stats.rate_hz - 125.0).abs() < 1e-9,
            "tasa {}",
            stats.rate_hz
        );
        assert_eq!(stats.max_ns, 500_000_000);
    }
}
