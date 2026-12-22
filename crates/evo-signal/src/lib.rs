//! # evo-signal
//!
//! Normalización de señal y estadística propia de EVO CONTROLLER LAB (§4.2, §4.4).
//!
//! Reglas de este crate:
//! - **Sin I/O** y sin dependencias de terceros más allá de `evo-core`.
//! - Una sola implementación de la normalización para todos los adaptadores.
//! - Estadística escrita a mano (Welford, mínimos cuadrados, percentiles, huecos),
//!   determinista y comprobable con series sintéticas.
//!
//! Módulos:
//! - [`normalize`]: crudo → normalizado (bipolar y unipolar), con convención Y→arriba+.
//! - [`stats`]: media/varianza en una pasada y percentiles.
//! - [`fit`]: regresión lineal para el drift (pendiente en unidades/s).
//! - [`timing`]: intervalos, huecos y tasa efectiva de una captura.
#![forbid(unsafe_code)]

pub mod fit;
pub mod normalize;
pub mod stats;
pub mod timing;

pub use fit::LinearFit;
pub use normalize::{
    invert_bipolar, is_normalized, normalize_axis, normalize_bipolar, normalize_trigger,
    normalize_unipolar,
};
pub use stats::{median, median_u64, percentile, percentile_sorted, Welford};
pub use timing::{detect_gaps, interval_stats, intervals_ns, Gap, IntervalStats};

/// Nombre del crate, útil en diagnósticos y logs.
pub const CRATE_NAME: &str = "evo-signal";

#[cfg(test)]
mod tests {
    use super::*;

    /// Cadena completa: reporte crudo de 8 bits → normalización → estadística, con
    /// datos **sintéticos**. Es la prueba de integración mínima del crate.
    #[test]
    fn normalisation_feeds_the_statistics() {
        // Buffer sintético: barrido suave del eje X alrededor del centro (128).
        let raw_values: Vec<i32> = vec![126, 128, 130, 128, 126, 128];

        let mut noise = Welford::new();
        for raw in &raw_values {
            let normalized = normalize_bipolar(*raw, 0, 255);
            noise.push(f64::from(normalized));
        }

        let mean = noise.mean().expect("hay muestras");
        assert!(
            mean.abs() < 0.02,
            "la media debería quedar cerca del centro: {mean}"
        );
        let sigma = noise.std_dev().expect("hay muestras");
        assert!(
            sigma > 0.0 && sigma < 0.02,
            "sigma fuera de lo esperado: {sigma}"
        );
    }

    /// Guardia de arquitectura (§4.2): esta capa es pura. Si alguien añade una
    /// dependencia de plataforma, la prueba falla antes del `cargo deny`.
    #[test]
    fn crate_stays_platform_free() {
        let manifest = include_str!("../Cargo.toml");
        for forbidden in ["evo-hal", "tauri", "windows", "hidapi", "tokio"] {
            assert!(
                !manifest.contains(forbidden),
                "dependencia prohibida en evo-signal: {forbidden}"
            );
        }
    }
}
