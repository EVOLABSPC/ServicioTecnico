//! # evo-probe — herramienta de campo de EVO CONTROLLER LAB
//!
//! Vuelca **hardware real**. No genera datos, no simula dispositivos y no tiene
//! modo demostración (R3): si un mando no está conectado, simplemente no aparece.
//!
//! Subcomandos:
//! - `list`        Enumera los dispositivos HID presentes y vuelca JSON con su
//!                 identidad (VID/PID, fabricante, producto, serie, usage page…).
//!                 Es la herramienta con la que el técnico archiva los volcados en
//!                 `fixtures/probe/` y valida las semillas de VID/PID de §3.
//! - `descriptor`  Obtiene el descriptor de reporte HID de un dispositivo (bytes
//!                 crudos). En Windows se lee con `HidP_GetReportDescriptor`
//!                 (decisión del spike S1).
//! - `monitor`     Flujo de frames en consola. **Pendiente: Fase 1** (requiere
//!                 `evo-hal` + `evo-protocols`).
#![forbid(unsafe_code)]

use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde::Serialize;

/// Identificación de la herramienta, incluida en cada volcado para que la
/// procedencia de una captura sea verificable años después.
const TOOL_NAME: &str = "evo-probe";
const TOOL_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Parser)]
#[command(
    name = "evo-probe",
    version,
    about = "Volcado de dispositivos HID reales para EVO CONTROLLER LAB",
    long_about = "Herramienta de campo de EVO CONTROLLER LAB. Solo lee: nunca escribe en el \
                  dispositivo. Los volcados JSON se archivan en fixtures/probe/ con su procedencia."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Enumera los dispositivos HID presentes y vuelca su identidad en JSON.
    List {
        /// Salida JSON con indentación (legible y diffeable).
        #[arg(long)]
        pretty: bool,
        /// Escribe el volcado en este fichero en lugar de la salida estándar.
        #[arg(long, value_name = "FICHERO")]
        output: Option<PathBuf>,
    },
    /// Obtiene el descriptor de reporte HID (bytes crudos) de un dispositivo.
    Descriptor {
        /// Ruta del dispositivo tal como la devuelve `evo-probe list`.
        #[arg(long, value_name = "RUTA")]
        path: String,
        /// Salida JSON con indentación.
        #[arg(long)]
        pretty: bool,
    },
    /// Flujo de frames en consola (pendiente de implementación: Fase 1).
    Monitor,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let result = match cli.command {
        Command::List { pretty, output } => list(pretty, output.as_deref()),
        Command::Descriptor { path, pretty } => descriptor(&path, pretty),
        Command::Monitor => monitor(),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        },
    }
}

/// Metadatos de procedencia comunes a todos los volcados.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProbeHeader {
    tool: &'static str,
    tool_version: &'static str,
    /// Segundos desde la época UNIX (reloj de pared, solo para registro de fecha).
    generated_at_unix: u64,
    host_os: &'static str,
    host_arch: &'static str,
}

impl ProbeHeader {
    fn now() -> Self {
        let generated_at_unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs())
            .unwrap_or(0);

        Self {
            tool: TOOL_NAME,
            tool_version: TOOL_VERSION,
            generated_at_unix,
            host_os: std::env::consts::OS,
            host_arch: std::env::consts::ARCH,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DeviceDump {
    /// Ruta de sistema del dispositivo HID (identificador de esta sesión).
    path: String,
    vendor_id: u16,
    product_id: u16,
    /// Forma legible `VVVV:PPPP` (hexadecimal en mayúsculas, como en la
    /// especificación).
    vid_pid: String,
    release_number: u16,
    manufacturer: Option<String>,
    product: Option<String>,
    serial_number: Option<String>,
    /// Page/usage del descriptor HID; sirven para reconocer un mando genérico
    /// (usage page 0x01, usage 0x04/0x05) sin inventar etiquetas.
    usage_page: Option<u16>,
    usage: Option<u16>,
    interface_number: i32,
    bus_type: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ListDump {
    header: ProbeHeader,
    device_count: usize,
    devices: Vec<DeviceDump>,
}

fn list(pretty: bool, output: Option<&std::path::Path>) -> Result<()> {
    let api = hidapi::HidApi::new().context(
        "no se pudo inicializar HID. Comprueba que la plataforma soporta HID y que no hay un \
         servicio bloqueando el acceso.",
    )?;

    let mut devices = Vec::new();
    for info in api.device_list() {
        devices.push(DeviceDump {
            path: info.path().to_string_lossy().into_owned(),
            vendor_id: info.vendor_id(),
            product_id: info.product_id(),
            vid_pid: format!("{:04X}:{:04X}", info.vendor_id(), info.product_id()),
            release_number: info.release_number(),
            manufacturer: info.manufacturer_string().map(str::to_string),
            product: info.product_string().map(str::to_string),
            serial_number: info.serial_number().map(str::to_string),
            usage_page: Some(info.usage_page()),
            usage: Some(info.usage()),
            interface_number: info.interface_number(),
            bus_type: format!("{:?}", info.bus_type()),
        });
    }

    devices.sort_by(|a, b| a.vid_pid.cmp(&b.vid_pid).then(a.path.cmp(&b.path)));

    let dump = ListDump {
        header: ProbeHeader::now(),
        device_count: devices.len(),
        devices,
    };

    if dump.device_count == 0 {
        eprintln!(
            "aviso: no se ha detectado ningún dispositivo HID. Conecta el mando por USB y \
             vuelve a ejecutar `evo-probe list`."
        );
    }

    emit(&dump, pretty, output)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DescriptorDump {
    header: ProbeHeader,
    path: String,
    /// Método usado para obtener el descriptor (trazabilidad del spike S1).
    source: &'static str,
    size_bytes: usize,
    data_hex: String,
}

fn descriptor(path: &str, pretty: bool) -> Result<()> {
    let (source, bytes) = read_report_descriptor(path)?;

    if bytes.is_empty() {
        anyhow::bail!(
            "el descriptor de reporte de `{path}` está vacío; el dispositivo no lo expone o el \
             acceso fue denegado."
        );
    }

    let dump = DescriptorDump {
        header: ProbeHeader::now(),
        path: path.to_string(),
        source,
        size_bytes: bytes.len(),
        data_hex: to_hex(&bytes),
    };

    emit(&dump, pretty, None)
}

fn read_report_descriptor(path: &str) -> Result<(&'static str, Vec<u8>)> {
    evo_hal::report_descriptor(path)
        // Trazabilidad del spike S1: la fuente real es la copia del descriptor que
        // Windows guarda en el registro del dispositivo, no `hid.dll`.
        .map(|bytes| ("registro de Windows: Device Parameters\\Report Descriptor", bytes))
        .map_err(|error| anyhow::anyhow!("{error}"))
}

fn monitor() -> Result<()> {
    anyhow::bail!(
        "`evo-probe monitor` todavía no está implementado: requiere el motor de lectura \
         (evo-hal + evo-protocols), que corresponde a la Fase 1. No se muestran datos \
         simulados."
    )
}

fn emit<T: Serialize>(value: &T, pretty: bool, output: Option<&std::path::Path>) -> Result<()> {
    let json = if pretty {
        serde_json::to_string_pretty(value)?
    } else {
        serde_json::to_string(value)?
    };

    match output {
        Some(path) => {
            if let Some(parent) = path.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent).with_context(|| {
                        format!("no se pudo crear el directorio {}", parent.display())
                    })?;
                }
            }
            fs::write(path, json + "\n")
                .with_context(|| format!("no se pudo escribir {}", path.display()))?;
            println!("volcado escrito en {}", path.display());
        },
        None => println!("{json}"),
    }
    Ok(())
}

fn to_hex(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        // `write!` a un String no falla; el Result se ignora explícitamente.
        let _ = write!(hex, "{byte:02X}");
    }
    hex
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_is_uppercase_and_padded() {
        assert_eq!(to_hex(&[0x00, 0x0f, 0xa5, 0xff]), "000FA5FF");
        assert_eq!(to_hex(&[]), "");
    }

    #[test]
    fn vid_pid_format_matches_specification_style() {
        let dump = DeviceDump {
            path: "test".to_string(),
            vendor_id: 0x054C,
            product_id: 0x09CC,
            vid_pid: format!("{:04X}:{:04X}", 0x054Cu16, 0x09CCu16),
            release_number: 0x0100,
            manufacturer: None,
            product: None,
            serial_number: None,
            usage_page: Some(0x01),
            usage: Some(0x05),
            interface_number: 0,
            bus_type: "Usb".to_string(),
        };
        assert_eq!(dump.vid_pid, "054C:09CC");
    }

    #[test]
    fn header_reports_the_running_tool() {
        let header = ProbeHeader::now();
        assert_eq!(header.tool, TOOL_NAME);
        assert_eq!(header.tool_version, env!("CARGO_PKG_VERSION"));
        assert!(!header.host_os.is_empty());
    }
}
