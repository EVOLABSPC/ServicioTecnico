//! # xtask — tareas de repositorio de EVO CONTROLLER LAB
//!
//! Sustituye a los scripts sueltos: todo lo que CI necesita se ejecuta con
//! `cargo run -p xtask -- <tarea>`, de forma portable en Windows y Linux.
//!
//! Tareas:
//! - `check-compat`: valida `data/compat/registry.toml` y exige evidencia física para
//!   cada entrada `implemented` (§3).
//! - `check-no-testkit`: falla si `evo-testkit` entra en las dependencias normales de un
//!   binario o librería de producción (R3).
//! - `gen-types`: regenera los tipos TypeScript desde `evo-core` (ts-rs) y verifica que
//!   no deriven.
//! - `release-checklist`: comprueba los artefactos exigidos para el release candidate
//!   (Fase 8). En Fase 0 informa de lo que falta.
#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

mod check_compat;

const WORKSPACE_MARKER: &str = "Cargo.toml";
const REGISTRY_PATH: &str = "data/compat/registry.toml";
const EVIDENCE_ROOT: &str = "docs/validation/evidence";
const TYPES_SOURCE_CRATE: &str = "evo-core";
const TYPES_OUTPUT_DIR: &str = "apps/desktop/ui/src/types-generated";
const TESTKIT_CRATE: &str = "evo-testkit";
const DEV_ONLY_TOOL_CRATES: [&str; 1] = ["xtask"];

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let task = args.first().map(String::as_str);

    let result = match task {
        Some("check-compat") => {
            println!("  registro: {REGISTRY_PATH}  ·  evidencia: {EVIDENCE_ROOT}/");
            check_compat::run()
        },
        Some("check-no-testkit") => check_no_testkit(),
        Some("gen-types") => gen_types(args.iter().any(|a| a == "--check")),
        Some("release-checklist") => release_checklist(),
        Some("help") | Some("--help") | Some("-h") | None => {
            print_help();
            return ExitCode::SUCCESS;
        },
        Some(other) => {
            eprintln!("Tarea desconocida: {other}");
            print_help();
            return ExitCode::from(2);
        },
    };

    match result {
        Ok(()) => {
            println!("OK: la comprobación ha pasado.");
            ExitCode::SUCCESS
        },
        Err(error) => {
            eprintln!("FALLO: {error:#}");
            ExitCode::FAILURE
        },
    }
}

fn print_help() {
    println!("Uso: cargo run -p xtask -- <tarea>");
    println!();
    println!("Tareas disponibles:");
    println!("  check-compat        Valida {REGISTRY_PATH} y la evidencia de las entradas `implemented`.");
    println!(
        "  check-no-testkit    Verifica que {TESTKIT_CRATE} no está en dependencias normales."
    );
    println!("  gen-types [--check] Regenera (o verifica) los tipos TypeScript de la UI.");
    println!("  release-checklist   Comprueba los artefactos del release candidate (Fase 8).");
}

/// Raíz del workspace (el directorio que contiene el `Cargo.toml` del workspace).
fn workspace_root() -> anyhow::Result<PathBuf> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // tools/xtask → raíz
    let root = manifest_dir
        .ancestors()
        .nth(2)
        .ok_or_else(|| anyhow::anyhow!("no se pudo resolver la raíz del workspace"))?
        .to_path_buf();

    if !root.join(WORKSPACE_MARKER).is_file() {
        anyhow::bail!(
            "{} no contiene {WORKSPACE_MARKER}; ¿estructura del repositorio inesperada?",
            root.display()
        );
    }
    Ok(root)
}

/// `evo-testkit` solo puede ser dev-dependency (R3).
///
/// Se usa `cargo metadata` en lugar de analizar texto de `cargo tree`: la
/// información de `dep_kinds` distingue dependencias normales de `dev`/`build`
/// sin ambigüedad, y además permite excluir el propio crate de pruebas.
/// Ejecuta `cargo metadata` y devuelve su salida, con reintento sin red.
///
/// El primer intento va con `--offline` porque basta cuando la caché local ya tiene
/// todos los crates del `Cargo.lock`, y así el gate no depende de la red. No siempre
/// basta: en un runner recién creado puede faltar un crate que solo aparece como
/// dependencia opcional de otra plataforma, y entonces `--offline` aborta con
/// «attempting to make an HTTP request, but --offline was specified». Ese fallo no es
/// una violación de R3, es un defecto del verificador: por eso se reintenta sin
/// `--offline` antes de declarar el fallo.
fn metadata_output(root: &Path) -> anyhow::Result<std::process::Output> {
    let intento = |offline: bool| -> std::io::Result<std::process::Output> {
        let mut command = Command::new(cargo());
        command
            .current_dir(root)
            .args(["metadata", "--format-version", "1"]);
        if offline {
            command.arg("--offline");
        }
        command.output().and_then(|output| {
            if output.status.success() {
                Ok(output)
            } else {
                Err(std::io::Error::other(format!(
                    "cargo metadata (offline={offline}) falló:\n{}",
                    String::from_utf8_lossy(&output.stderr)
                )))
            }
        })
    };

    con_reintento(intento).map_err(|error| anyhow::anyhow!("{error}"))
}

/// Política de reintento de `cargo metadata`: primero `--offline`, y solo si falla,
/// sin `--offline`. Se aísla para poder probarla sin ejecutar cargo.
fn con_reintento<T, E, F>(mut intento: F) -> Result<T, E>
where
    F: FnMut(bool) -> Result<T, E>,
{
    match intento(true) {
        Ok(value) => Ok(value),
        Err(_) => intento(false),
    }
}

fn check_no_testkit() -> anyhow::Result<()> {
    let root = workspace_root()?;
    let output = metadata_output(&root)?;

    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout)?;

    let workspace_members: Vec<String> = metadata["workspace_members"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("cargo metadata sin workspace_members"))?
        .iter()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect();

    let nodes = metadata["resolve"]["nodes"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("cargo metadata sin resolve.nodes"))?;

    // id del paquete → nombre
    let mut names = std::collections::HashMap::new();
    for pkg in metadata["packages"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("cargo metadata sin packages"))?
    {
        if let (Some(id), Some(name)) = (pkg["id"].as_str(), pkg["name"].as_str()) {
            names.insert(id.to_string(), name.to_string());
        }
    }

    // Grafo de dependencias NORMALES (sin dev, sin build).
    let mut normal_edges: std::collections::HashMap<&str, Vec<&str>> =
        std::collections::HashMap::new();
    for node in nodes {
        let Some(id) = node["id"].as_str() else {
            continue;
        };
        let mut targets = Vec::new();
        if let Some(deps) = node["deps"].as_array() {
            for dep in deps {
                let is_normal = dep["dep_kinds"]
                    .as_array()
                    .is_none_or(|kinds| kinds.iter().any(|kind| kind["kind"].is_null()));
                if !is_normal {
                    continue;
                }
                if let Some(pkg) = dep["pkg"].as_str() {
                    targets.push(pkg);
                }
            }
        }
        normal_edges.insert(id, targets);
    }

    let testkit_id = names
        .iter()
        .find(|(_, name)| name.as_str() == TESTKIT_CRATE)
        .map(|(id, _)| id.clone())
        .ok_or_else(|| anyhow::anyhow!("{TESTKIT_CRATE} no está en el workspace"))?;

    let mut violations = Vec::new();
    for member in &workspace_members {
        let Some(name) = names.get(member) else {
            continue;
        };
        if name == TESTKIT_CRATE || DEV_ONLY_TOOL_CRATES.contains(&name.as_str()) {
            continue; // el propio crate de pruebas y las herramientas de repositorio
        }
        if reaches(&normal_edges, member, &testkit_id) {
            violations.push(name.clone());
        }
    }

    if violations.is_empty() {
        println!(
            "  {} paquetes de producción sin dependencia normal de {TESTKIT_CRATE}.",
            workspace_members.len().saturating_sub(2)
        );
        return Ok(());
    }

    violations.sort();
    anyhow::bail!(
        "estos paquetes de producción dependen de {TESTKIT_CRATE} en dependencias NORMALES: {}\n\
         Muévela a [dev-dependencies] (R3).",
        violations.join(", ")
    );
}

fn reaches(edges: &std::collections::HashMap<&str, Vec<&str>>, from: &str, target: &str) -> bool {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut stack = vec![from];

    while let Some(current) = stack.pop() {
        if !seen.insert(current) {
            continue;
        }
        for next in edges.get(current).into_iter().flatten() {
            if *next == target {
                return true;
            }
            stack.push(*next);
        }
    }
    false
}

/// Regenera los tipos TypeScript desde `evo-core` y (con `--check`) falla si hay
/// deriva respecto a lo comprometido en `apps/desktop/ui/src/types-generated`.
fn gen_types(check_only: bool) -> anyhow::Result<()> {
    let root = workspace_root()?;
    let output_dir = root.join(TYPES_OUTPUT_DIR);
    let staging = root.join("target").join("ts-rs-staging");

    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    fs::create_dir_all(&staging)?;

    // ts-rs escribe los ficheros al ejecutarse los tests de exportación. Se fuerza
    // el directorio de salida por variable de entorno para que la generación sea
    // reproducible y no ensucie el crate.
    let status = Command::new(cargo())
        .current_dir(&root)
        .args(["test", "-p", TYPES_SOURCE_CRATE, "--lib", "--quiet"])
        .env("TS_RS_EXPORT_DIR", &staging)
        .status()?;

    if !status.success() {
        anyhow::bail!("la generación de tipos falló (cargo test -p {TYPES_SOURCE_CRATE})");
    }

    let mut generated = collect_ts_files(&staging)?;
    if generated.is_empty() {
        // Respaldo: algunas versiones de ts-rs escriben en <crate>/bindings.
        let fallback = root
            .join("crates")
            .join(TYPES_SOURCE_CRATE)
            .join("bindings");
        generated = collect_ts_files(&fallback)?;
    }
    if generated.is_empty() {
        anyhow::bail!(
            "no se generó ningún .ts. Revisa la versión de ts-rs y el atributo #[ts(export)] \
             en crates/{TYPES_SOURCE_CRATE}/src."
        );
    }

    fs::create_dir_all(&output_dir)?;
    let mut problems = Vec::new();

    for source in &generated {
        let file_name = source
            .file_name()
            .ok_or_else(|| anyhow::anyhow!("fichero sin nombre: {}", source.display()))?;
        let destination = output_dir.join(file_name);
        let new_content = fs::read_to_string(source)?;

        if check_only {
            match fs::read_to_string(&destination) {
                Ok(current) if current == new_content => {},
                Ok(_) => problems.push(format!("{} está desactualizado", destination.display())),
                Err(_) => problems.push(format!("falta {}", destination.display())),
            }
        } else {
            fs::write(&destination, &new_content)?;
            println!("  generado {}", destination.display());
        }
    }

    if check_only {
        let expected: BTreeSet<String> = generated
            .iter()
            .filter_map(|p| {
                p.file_name()
                    .map(OsStr::to_string_lossy)
                    .map(|s| s.to_string())
            })
            .collect();
        for entry in fs::read_dir(&output_dir)?.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".ts") && !expected.contains(&name) {
                problems.push(format!(
                    "{TYPES_OUTPUT_DIR}/{name} ya no se genera desde {TYPES_SOURCE_CRATE}"
                ));
            }
        }

        if !problems.is_empty() {
            anyhow::bail!(
                "deriva de tipos detectada:\n  - {}\nEjecuta `cargo run -p xtask -- gen-types` y \
                 revisa el resultado.",
                problems.join("\n  - ")
            );
        }
        println!(
            "  tipos TypeScript sin deriva ({} ficheros).",
            generated.len()
        );
    }

    Ok(())
}

fn collect_ts_files(dir: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    if !dir.is_dir() {
        return Ok(files);
    }
    for entry in fs::read_dir(dir)?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(collect_ts_files(&path)?);
        } else if path.extension().and_then(OsStr::to_str) == Some("ts") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// Artefactos exigidos para el release candidate (Fase 8). En Fase 0 informa de
/// lo que falta: se espera que la tarea falle hasta que esas fases existan.
fn release_checklist() -> anyhow::Result<()> {
    let root = workspace_root()?;
    let required = [
        ("docs/progress/PROGRESS.md", "estado por fases"),
        (
            "docs/validation/matrix.md",
            "matriz de compatibilidad/validación",
        ),
        ("docs/diagnostics/thresholds.md", "umbrales versionados"),
        ("THIRD_PARTY_NOTICES.md", "atribuciones de terceros"),
        ("docs/architecture/risks.md", "registro de riesgos"),
        ("docs/user-manual.md", "manual de usuario (Fase 8)"),
        (
            "docs/maintenance-manual.md",
            "manual de mantenimiento (Fase 8)",
        ),
        (
            "docs/release-checklist.md",
            "checklist de release firmada (Fase 8)",
        ),
    ];

    let mut missing = Vec::new();
    for (path, description) in required {
        if root.join(path).is_file() {
            println!("  [OK]         {path} — {description}");
        } else {
            println!("  [PENDIENTE]  {path} — {description}");
            missing.push(path);
        }
    }

    if missing.is_empty() {
        return Ok(());
    }
    anyhow::bail!(
        "el release candidate no está listo: faltan {} artefactos",
        missing.len()
    );
}

/// Ruta al binario de cargo (respeta CARGO si está definido).
fn cargo() -> PathBuf {
    env::var_os("CARGO")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("cargo"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_root_exists_and_has_the_registry() {
        let root = workspace_root().expect("raíz del workspace");
        assert!(root.join(REGISTRY_PATH).is_file(), "falta {REGISTRY_PATH}");
        assert!(root.join(EVIDENCE_ROOT).is_dir(), "falta {EVIDENCE_ROOT}");
    }

    #[test]
    fn el_reintento_de_cargo_metadata_usa_el_segundo_modo_solo_si_falla_el_primero() {
        let mut modos = Vec::new();
        let resultado = con_reintento(|offline: bool| {
            modos.push(offline);
            if offline {
                Err("sin caché local")
            } else {
                Ok("metadata")
            }
        });

        assert_eq!(resultado, Ok("metadata"));
        assert_eq!(modos, vec![true, false]);
    }

    #[test]
    fn el_reintento_de_cargo_metadata_no_repite_si_el_primer_modo_basta() {
        let mut modos = Vec::new();
        let resultado = con_reintento(|offline: bool| {
            modos.push(offline);
            Ok::<_, &str>("metadata")
        });

        assert_eq!(resultado, Ok("metadata"));
        assert_eq!(modos, vec![true]);
    }

    #[test]
    fn el_reintento_propaga_el_error_del_segundo_modo() {
        let resultado = con_reintento(|offline: bool| -> Result<(), &'static str> {
            if offline {
                Err("offline")
            } else {
                Err("en línea")
            }
        });

        assert_eq!(resultado, Err("en línea"));
    }

    #[test]
    fn reachability_detects_transitive_normal_dependency() {
        let mut edges: std::collections::HashMap<&str, Vec<&str>> =
            std::collections::HashMap::new();
        edges.insert("a", vec!["b"]);
        edges.insert("b", vec!["c"]);

        assert!(reaches(&edges, "a", "c"));
        assert!(!reaches(&edges, "b", "z"));
    }
}
