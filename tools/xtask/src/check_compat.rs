//! `xtask check-compat` — validación del registro de compatibilidad y de la
//! evidencia física asociada (§3, R4).
//!
//! El registro (`data/compat/registry.toml`) es la única fuente de verdad sobre
//! qué dispositivos se reconocen y en qué grado. Este chequeo impone dos cosas:
//!
//! 1. **Integridad del esquema**: ids únicos, (VID, PID) únicos, valores dentro de
//!    rango, familias/adaptadores/estados conocidos.
//! 2. **Honestidad**: ninguna entrada puede estar en `implemented` sin una carpeta
//!    de evidencia fechada en `docs/validation/evidence/<id>/<AAAA-MM-DD>/` con
//!    notas que incluyan el nombre del técnico.
//!
//! Deliberadamente **no** existe la operación contraria (promover a `implemented`
//! desde el código): eso solo lo hace una persona aportando evidencia (§3).
#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::Deserialize;

const REGISTRY_PATH: &str = "data/compat/registry.toml";
const EVIDENCE_ROOT: &str = "docs/validation/evidence";
const SUPPORTED_SCHEMA_VERSION: u32 = 1;

/// Estados admitidos por la especificación §3. No se aceptan variantes.
const VALID_STATUSES: [&str; 4] = [
    "implemented",
    "detected",
    "pending_validation",
    "unsupported",
];

/// Familias de dispositivo conocidas por el motor. Un typo aquí produciría
/// identificación errónea (defecto crítico), así que se valida explícitamente.
const VALID_FAMILIES: [&str; 8] = [
    "ds3",
    "ds4",
    "dualsense",
    "dualsense_edge",
    "switch_pro",
    "switch_joycon",
    "xinput",
    "generic_hid",
];

/// Adaptadores implementables (uno por protocolo, §4.2).
const VALID_ADAPTERS: [&str; 6] = [
    "ds3",
    "ds4",
    "dualsense",
    "switch_pro",
    "xinput",
    "generic_hid",
];

const VALID_CONNECTIONS: [&str; 3] = ["usb", "bluetooth", "unknown"];

#[derive(Debug, Deserialize)]
struct Registry {
    schema_version: u32,
    #[serde(default)]
    device: Vec<Device>,
}

#[derive(Debug, Deserialize)]
struct Device {
    id: String,
    vendor: String,
    model: String,
    vid: u32,
    pid: u32,
    family: String,
    #[serde(default)]
    connection: Vec<String>,
    #[serde(default)]
    adapter: Option<String>,
    status: String,
    // `notes` se deserializa a propósito aunque `run()` no lo consulte: es el campo donde
    // el registro guarda la justificación de estado de cada entrada (hoy las 15 entradas
    // lo traen). Se declara para que el esquema quede escrito en el tipo y para que una
    // futura validación de notas lo encuentre ya deserializado. `expect` (y no `allow`)
    // para que, si algún día deja de estar muerto, el propio lint lo avise.
    #[serde(default)]
    #[expect(
        dead_code,
        reason = "campo documental del registro; check-compat no valida su contenido"
    )]
    notes: Option<String>,
}

pub fn run() -> anyhow::Result<()> {
    let root = crate::workspace_root()?;
    let registry_path = root.join(REGISTRY_PATH);
    let raw = fs::read_to_string(&registry_path)
        .map_err(|error| anyhow::anyhow!("no se pudo leer {}: {error}", registry_path.display()))?;

    let registry: Registry = toml::from_str(&raw)
        .map_err(|error| anyhow::anyhow!("{} no es TOML válido: {error}", REGISTRY_PATH))?;

    let mut errors: Vec<String> = Vec::new();

    if registry.schema_version != SUPPORTED_SCHEMA_VERSION {
        errors.push(format!(
            "schema_version {} no soportada (esperada {SUPPORTED_SCHEMA_VERSION})",
            registry.schema_version
        ));
    }

    if registry.device.is_empty() {
        errors.push("el registro no contiene ninguna entrada [[device]]".to_string());
    }

    let mut seen_ids: BTreeSet<&str> = BTreeSet::new();
    let mut seen_pairs: BTreeMap<(u32, u32), &str> = BTreeMap::new();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();

    for device in &registry.device {
        let label = device.id.as_str();

        if device.id.trim().is_empty() || !device.id.chars().all(is_slug_char) {
            errors.push(format!(
                "id inválido `{label}`: usa minúsculas, dígitos y guiones (slug estable)"
            ));
        }
        if !seen_ids.insert(device.id.as_str()) {
            errors.push(format!("id duplicado: `{label}`"));
        }
        if device.vendor.trim().is_empty() {
            errors.push(format!("`{label}`: vendor vacío"));
        }
        if device.model.trim().is_empty() {
            errors.push(format!("`{label}`: model vacío"));
        }
        if device.vid > 0xFFFF {
            errors.push(format!("`{label}`: vid 0x{:X} fuera de rango", device.vid));
        }
        if device.pid > 0xFFFF {
            errors.push(format!("`{label}`: pid 0x{:X} fuera de rango", device.pid));
        }
        if let Some(previous) = seen_pairs.insert((device.vid, device.pid), device.id.as_str()) {
            errors.push(format!(
                "VID:PID {:04X}:{:04X} declarado dos veces (`{previous}` y `{label}`)",
                device.vid, device.pid
            ));
        }
        if !VALID_FAMILIES.contains(&device.family.as_str()) {
            errors.push(format!(
                "`{label}`: familia desconocida `{}` (válidas: {})",
                device.family,
                VALID_FAMILIES.join(", ")
            ));
        }
        if let Some(adapter) = device.adapter.as_deref() {
            if !VALID_ADAPTERS.contains(&adapter) {
                errors.push(format!(
                    "`{label}`: adaptador desconocido `{adapter}` (válidos: {})",
                    VALID_ADAPTERS.join(", ")
                ));
            }
        }
        if device.connection.is_empty() {
            errors.push(format!(
                "`{label}`: connection vacío (usa usb / bluetooth / unknown)"
            ));
        }
        for connection in &device.connection {
            if !VALID_CONNECTIONS.contains(&connection.as_str()) {
                errors.push(format!(
                    "`{label}`: conexión desconocida `{connection}` (válidas: {})",
                    VALID_CONNECTIONS.join(", ")
                ));
            }
        }

        if !VALID_STATUSES.contains(&device.status.as_str()) {
            errors.push(format!(
                "`{label}`: estado desconocido `{}` (válidos: {})",
                device.status,
                VALID_STATUSES.join(", ")
            ));
            continue;
        }
        *counts.entry(device.status.as_str()).or_insert(0) += 1;

        if device.status == "implemented" {
            if device.adapter.is_none() {
                errors.push(format!(
                    "`{label}`: `implemented` exige declarar el adaptador usado"
                ));
            }
            if let Err(error) = check_evidence(&root, device) {
                errors.push(format!("`{label}`: {error}"));
            }
        }
    }

    println!(
        "  {} entradas — {}",
        registry.device.len(),
        counts
            .iter()
            .map(|(status, count)| format!("{status}: {count}"))
            .collect::<Vec<_>>()
            .join(", ")
    );

    if errors.is_empty() {
        return Ok(());
    }

    anyhow::bail!(
        "{} problema(s) en {REGISTRY_PATH}:\n  - {}",
        errors.len(),
        errors.join("\n  - ")
    )
}

/// Una entrada `implemented` exige evidencia humana fechada y firmada.
fn check_evidence(root: &Path, device: &Device) -> anyhow::Result<()> {
    let device_dir = root.join(EVIDENCE_ROOT).join(&device.id);
    if !device_dir.is_dir() {
        anyhow::bail!(
            "estado `implemented` sin carpeta de evidencia ({}/{})",
            EVIDENCE_ROOT,
            device.id
        );
    }

    let mut complete_folders = 0usize;
    let mut detail: Vec<String> = Vec::new();

    for entry in fs::read_dir(&device_dir)?.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if !is_iso_date(&name) {
            detail.push(format!("{name}: el nombre debe ser una fecha AAAA-MM-DD"));
            continue;
        }
        match read_notes(&path) {
            Ok(notes) if has_technician(&notes) => complete_folders += 1,
            Ok(_) => detail.push(format!(
                "{name}: las notas no indican el técnico (línea `Técnico:` vacía o ausente)"
            )),
            Err(error) => detail.push(format!("{name}: {error}")),
        }
    }

    if complete_folders == 0 {
        anyhow::bail!(
            "estado `implemented` sin evidencia completa en {EVIDENCE_ROOT}/{} \
             (se espera <AAAA-MM-DD>/README.md con capturas, notas y `Técnico:`){}",
            device.id,
            if detail.is_empty() {
                String::new()
            } else {
                format!(". Detalle: {}", detail.join("; "))
            }
        );
    }

    Ok(())
}

fn read_notes(dir: &Path) -> anyhow::Result<String> {
    for candidate in ["README.md", "readme.md", "NOTAS.md"] {
        let path = dir.join(candidate);
        if path.is_file() {
            let content = fs::read_to_string(&path)?;
            if content.trim().is_empty() {
                anyhow::bail!("{candidate} está vacío");
            }
            return Ok(content);
        }
    }
    anyhow::bail!("falta README.md con las notas de la prueba")
}

/// Busca una firma del técnico admitiendo decoración markdown habitual
/// (`- **Técnico:** Ana`, `Técnico: Ana`).
fn has_technician(notes: &str) -> bool {
    notes.lines().any(|line| {
        let without_markdown = line.trim_start_matches(['-', '*', '#', '•', ' ', '\t']);
        let normalized = without_markdown.to_lowercase();
        let Some(rest) = normalized
            .strip_prefix("técnico:")
            .or_else(|| normalized.strip_prefix("tecnico:"))
            .or_else(|| normalized.strip_prefix("technician:"))
        else {
            return false;
        };
        !rest.trim_matches(['*', ' ', '_', '-', '.']).is_empty()
    })
}

fn is_slug_char(character: char) -> bool {
    character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
}

fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_iso_dates_only() {
        assert!(is_iso_date("2026-12-21"));
        assert!(!is_iso_date("2026-12-2"));
        assert!(!is_iso_date("21-12-2026"));
        assert!(!is_iso_date("2026-12-21-extra"));
    }

    #[test]
    fn technician_detection_requires_a_name() {
        assert!(has_technician("- **Técnico:** Ana\n"));
        assert!(has_technician("Technician: Ana"));
        assert!(!has_technician("Técnico:"));
        assert!(!has_technician("Técnico:   "));
        assert!(!has_technician("- Técnico: **\n"));
        assert!(!has_technician("sin firma"));
    }

    #[test]
    fn slugs_are_lowercase_digits_and_dashes() {
        assert!("sony-ds4-v2".chars().all(is_slug_char));
        assert!(!"Sony_DS4".chars().all(is_slug_char));
    }
}
