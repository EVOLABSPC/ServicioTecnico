//! Regresión lineal por mínimos cuadrados, en una pasada.
//!
//! Se usa para el **drift** (§`docs/diagnostics/metrics-definitions.md` §1): pendiente de
//! la posición frente al tiempo, en unidades de escala completa por segundo. La `x` la
//! pone quien llama (segundos desde el inicio de la captura), así la unidad del
//! resultado es explícita y no un accidente de la implementación.

/// Acumulador de regresión lineal `y = a + b·x`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LinearFit {
    count: u64,
    sum_x: f64,
    sum_y: f64,
    sum_xx: f64,
    sum_xy: f64,
    sum_yy: f64,
}

impl LinearFit {
    /// Acumulador vacío.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            count: 0,
            sum_x: 0.0,
            sum_y: 0.0,
            sum_xx: 0.0,
            sum_xy: 0.0,
            sum_yy: 0.0,
        }
    }

    /// Añade un par `(x, y)`.
    pub fn push(&mut self, x: f64, y: f64) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        self.count += 1;
        self.sum_x += x;
        self.sum_y += y;
        self.sum_xx += x * x;
        self.sum_xy += x * y;
        self.sum_yy += y * y;
    }

    /// Añade una serie de pares.
    pub fn extend(&mut self, pairs: impl IntoIterator<Item = (f64, f64)>) {
        for (x, y) in pairs {
            self.push(x, y);
        }
    }

    /// Número de pares aceptados.
    #[must_use]
    pub const fn count(&self) -> u64 {
        self.count
    }

    /// Pendiente `b`, o `None` si hay menos de 2 puntos o la `x` no varía.
    #[must_use]
    pub fn slope(&self) -> Option<f64> {
        let n = self.count as f64;
        if self.count < 2 {
            return None;
        }
        let denominator = n * self.sum_xx - self.sum_x * self.sum_x;
        if denominator.abs() < f64::EPSILON {
            return None;
        }
        Some((n * self.sum_xy - self.sum_x * self.sum_y) / denominator)
    }

    /// Ordenada en el origen `a`.
    #[must_use]
    pub fn intercept(&self) -> Option<f64> {
        let slope = self.slope()?;
        let n = self.count as f64;
        Some((self.sum_y - slope * self.sum_x) / n)
    }

    /// Coeficiente de determinación `R²` en `[0, 1]`.
    ///
    /// Devuelve `None` si no hay variación en `y` (una recta plana explica todo o nada,
    /// y el cociente sería indeterminado).
    #[must_use]
    pub fn r_squared(&self) -> Option<f64> {
        if self.count < 2 {
            return None;
        }
        let n = self.count as f64;
        let var_x = n * self.sum_xx - self.sum_x * self.sum_x;
        let var_y = n * self.sum_yy - self.sum_y * self.sum_y;
        if var_y.abs() < f64::EPSILON {
            return None;
        }
        let covariance = n * self.sum_xy - self.sum_x * self.sum_y;
        Some((covariance * covariance) / (var_x * var_y))
    }

    /// Valor previsto por el modelo en `x`.
    #[must_use]
    pub fn predict(&self, x: f64) -> Option<f64> {
        let slope = self.slope()?;
        let intercept = self.intercept()?;
        Some(intercept + slope * x)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perfect_line_recovers_slope_and_intercept() {
        let mut fit = LinearFit::new();
        for step in 0..10 {
            let x = f64::from(step);
            fit.push(x, 2.0 * x + 1.0);
        }
        assert_eq!(fit.count(), 10);
        let slope = fit.slope().expect("la recta existe");
        assert!((slope - 2.0).abs() < 1e-12, "pendiente {slope}");
        assert!((fit.intercept().expect("hay ordenada") - 1.0).abs() < 1e-12);
        assert!((fit.r_squared().expect("hay R²") - 1.0).abs() < 1e-12);
        assert!((fit.predict(10.0).expect("predice") - 21.0).abs() < 1e-12);
    }

    #[test]
    fn drift_slope_has_units_per_second() {
        // Deriva sintética de 0.01 de escala completa por segundo durante 2 s.
        let mut fit = LinearFit::new();
        for millis in (0..=2000).step_by(100) {
            let seconds = f64::from(millis) / 1000.0;
            fit.push(seconds, 0.5 + 0.01 * seconds);
        }
        let slope = fit.slope().expect("hay pendiente");
        assert!((slope - 0.01).abs() < 1e-9, "pendiente {slope}");
    }

    #[test]
    fn flat_signal_has_no_explained_variance() {
        let mut fit = LinearFit::new();
        for step in 0..5 {
            fit.push(f64::from(step), 0.25);
        }
        assert!(
            fit.r_squared().is_none(),
            "sin variación en y el R² no se define"
        );
        assert_eq!(fit.slope(), Some(0.0));
    }

    #[test]
    fn less_than_two_points_yields_none() {
        let mut fit = LinearFit::new();
        assert!(fit.slope().is_none());
        fit.push(1.0, 1.0);
        assert!(fit.slope().is_none());
        assert!(fit.intercept().is_none());
    }

    #[test]
    fn non_finite_pairs_are_ignored() {
        let mut fit = LinearFit::new();
        fit.push(f64::NAN, 1.0);
        fit.push(1.0, f64::INFINITY);
        assert_eq!(fit.count(), 0);
    }

    #[test]
    fn repeated_x_has_no_slope() {
        let mut fit = LinearFit::new();
        fit.push(1.0, 2.0);
        fit.push(1.0, 3.0);
        assert!(fit.slope().is_none());
    }
}
