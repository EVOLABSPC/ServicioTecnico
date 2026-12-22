use evo_core::AppInfo;

/// Nombre comercial del producto tal como debe verse en la interfaz.
pub const PRODUCT_NAME: &str = "EVO CONTROLLER LAB";

/// Devuelve la identidad de la aplicación para la ventana mínima de la Fase 0.
///
/// No hay datos simulados: el valor sale del propio binario en tiempo de
/// compilación.
#[must_use]
pub fn app_info() -> AppInfo {
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };

    AppInfo {
        name: PRODUCT_NAME.to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        target: std::env::consts::ARCH.to_string() + "-" + std::env::consts::OS,
        profile: profile.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_info_reports_real_build_identity() {
        let info = app_info();

        assert_eq!(info.name, PRODUCT_NAME);
        assert!(!info.version.is_empty(), "la versión no puede estar vacía");
        assert!(
            info.version
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_digit()),
            "la versión debe empezar por un dígito: {}",
            info.version
        );
        assert!(!info.target.is_empty(), "el target no puede estar vacío");
        assert!(
            info.profile == "debug" || info.profile == "release",
            "perfil inesperado: {}",
            info.profile
        );
    }
}
