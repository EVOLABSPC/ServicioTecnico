#!/usr/bin/env python3
"""Comprueba que docs/ARENA_MASTER_SPEC.md sigue siendo copia íntegra del prompt maestro.

Por qué existe: la especificación maestra es la fuente de verdad del proyecto. Si una
sesión futura la resume, la "mejora" o la recorta sin querer, todas las decisiones
posteriores quedan sin ancla. Este script detecta ese fallo de forma barata.

Qué comprueba (comparación insensible a formato: mayúsculas, `backticks`, negritas y
saltos de línea):

1. Estructura: secciones §0–§19, reglas R1–R15, módulos A–H, fases 0–8 y los 19 riesgos.
2. Contenido semántico: anclas textuales que representan decisiones concretas
   (umbrales, rutas, requisitos, prohibiciones).

Uso:  python3 tools/docs/check_spec_integrity.py
Sale con código 1 y lista las anclas ausentes si algo falta.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

SPEC = Path(__file__).resolve().parents[2] / "docs" / "ARENA_MASTER_SPEC.md"

# Anclas de contenido: frases o datos que NO pueden perderse en una copia.
ANCHORS = [
    # §0 marco de trabajo
    "Actúas como un equipo profesional de desarrollo integrado por",
    "El desarrollo es POR FASES (0 a 8)",
    "espera aprobación explícita",
    "AGENTS.md raíz con un resumen de reglas",
    "Código e identificadores en inglés. Interfaz, documentación y mensajes al usuario en español.",
    # §1 producto
    "Inspiración funcional: Gamepad Tester de Hardware Tester.",
    "Guarda el historial localmente (SQLite)",
    # §2 reglas
    "ANTES de modificar nada",
    "PROHIBIDO simular hardware en el producto",
    "--simulate",
    "evo-testkit",
    "No inventes mediciones, umbrales sin fuente",
    "No afirmes que algo está terminado sin haberlo probado",
    "No modifiques archivos ajenos al alcance de la fase",
    "Conventional Commits",
    "No realices despliegues de producción",
    "No implementes funcionalidades de fases futuras",
    "Licencias: dependencias permisivas",
    "Gamepad API, WebHID, WebUSB",
    "No gastes esfuerzo en tareas cosméticas repetitivas",
    "Las ilustraciones de mandos son vectores propios",
    # §3 compatibilidad
    "implemented: adaptador completo Y validado físicamente",
    "pending_validation: existe adaptador escrito desde documentación, sin evidencia física",
    "Solo el humano puede promover un estado a",
    "Nunca se declara",
    "054C",
    "045E",
    "057E",
    "Estado inicial de todos",
    # §4 arquitectura
    "RawReport",
    "RawInputState",
    "CONSERVA el valor crudo",
    "Recorder sin pérdidas",
    "hz, jitter, huecos",
    "evo-local-api",
    "forbid(unsafe_code)",
    "std::thread",
    "1 Hz",
    "coalescido ≤60 Hz",
    "QPC",
    "Interrumpida",
    "8 direcciones + 4 booleanos",
    "raw_min",
    "HidP_*",
    "Botón 1..N / Eje 1..N",
    "ConnectionKind",
    # §5 seguridad del dispositivo
    "Por defecto TODO es solo lectura",
    "LISTA BLANCA",
    "escritura de calibración, actualización de firmware",
    "panic hook",
    "modo compartido",
    "HidHide",
    # §6/§7 estructura y stack
    "check-compat",
    "check-no-testkit-in-prod",
    "no lo muevas ni lo modifiques",
    "Tauri 2",
    "rusqlite",
    "printpdf o genpdf",
    "NO USAR: SDL3, Windows Raw Input, DirectInput",
    "alternativa descartada",
    "noUncheckedIndexedAccess",
    "CSP estricta",
    # §8 módulos
    "MÓDULO A — DEVICE CENTER",
    "MÓDULO B — LIVE TESTER",
    "MÓDULO C — ANALOG LAB",
    "MÓDULO D — BUTTON LAB",
    "MÓDULO E — TRIGGER LAB",
    "MÓDULO F — VIBRATION LAB",
    "MÓDULO G — AUTOMATIC DIAGNOSTIC",
    "MÓDULO H — REPORT CENTER",
    "36 sectores de 10°",
    "linealidad relativa",
    "No se detectaron fallos en N pulsaciones",
    # §9 veredictos
    "≥3% de escala completa",
    "≥1%",
    "<20 ms",
    "reporte congelado",
    "Redacción orientada a observaciones",
    # §10 diseño
    "#FFE500",
    "#1F6FFF",
    "#FF9F0A",
    "1100×680",
    "prefers-reduced-motion",
    "JetBrains Mono",
    "no dashboard",
    # §11 almacenamiento
    "LOCALAPPDATA",
    "external_links",
    "audit_log",
    "transacciones protegen cada escritura",
    # §12 api local
    "127.0.0.1",
    "sin CORS abierto",
    "openapi.draft.yaml",
    # §13 objetivos
    "≤2 s",
    "<60 MB",
    "30 fps",
    "<3 s",
    "soak de 30 min",
    "paquete de diagnóstico",
    # §14 pruebas
    "proptest",
    "insta",
    "synthetic",
    "tauri-driver",
    "criterion",
    "Pendiente de validación física",
    # §15 fases
    "FASE 0 — Inspección",
    "FASE 1 — Motor nativo",
    "FASE 2 — Interfaz principal",
    "FASE 3 — Analog Lab",
    "FASE 4 — Button Lab y Trigger Lab",
    "FASE 5 — Vibration Lab",
    "FASE 6 — Automatic Diagnostic",
    "FASE 7 — Historial, SQLite",
    "FASE 8 — Optimización",
    "XInputGetCapabilitiesEx",
    "CM_Register_Notification",
    "embedBootstrapper",
    "offlineInstaller",
    # §16 gates
    "Severidad CRÍTICA (bloquea el avance)",
    "fixture presentado como lectura real",
    "APROBADA FASE N",
    "x86_64-pc-windows-msvc",
    # §17 riesgos
    "XInput no expone VID/PID",
    "sin botón Guide",
    "feature report de activación",
    "Switch Pro por USB requiere handshake",
    "Steam Input",
    "Umbrales de diagnóstico sin base",
    "Jitter por temporizador de Windows",
    "Pérdida de muestras en carga",
    "UI lenta sin GPU",
    "Hotplug inestable",
    "Latencia física no medible",
    "WebView2 ausente sin internet",
    "Contaminación de licencias",
    "Identidad de dispositivo sin número de serie",
    "Instalador sin firma de código",
    "no verificado como original",
    # §18/§19
    "EJECUTA ÚNICAMENTE LA FASE 0",
    "phase-0-report.md",
    "Máquina de referencia (CPU/RAM/GPU)",
    "Inventario de mandos físicos disponibles",
    "Nombre del taller y del técnico",
    "Puede Arena compilar para Windows",
]


def normalize(text: str) -> str:
    """Compara contenido, no formato: sin mayúsculas, sin markdown y sin prefijos de árbol."""
    lowered = text.lower()
    # Las marcas de markdown pasan a espacio (no se borran): así `**texto**:` y
    # `texto:` quedan iguales, y luego se elimina el espacio que sobra antes de
    # la puntuación.
    without_marks = re.sub(r"[`*_|│├└─]", " ", lowered)
    collapsed = re.sub(r"\s+", " ", without_marks).strip()
    return re.sub(r"\s+([:,.;])", r"\1", collapsed)


def main() -> int:
    if not SPEC.is_file():
        print(f"FALLO: no existe {SPEC}")
        return 1

    raw = SPEC.read_text(encoding="utf-8")
    flat = normalize(raw)
    problems: list[str] = []

    # 1) Estructura
    structural = (
        [f"## {i}." for i in range(20)]
        + [f"r{i}." for i in range(1, 16)]
        + [f"mÓDULO {c}" for c in "ABCDEFGH"]
        + [f"fASE {i} —" for i in range(9)]
    )
    for marker in structural:
        if normalize(marker) not in flat:
            problems.append(f"estructura ausente: {marker}")

    # 2) Riesgos numerados 1..19
    for number in range(1, 20):
        if not re.search(rf"(^|\n)\s*{number}\.\s+\S", raw):
            problems.append(f"riesgo numerado ausente en §17: {number}")

    # 3) Anclas de contenido
    problems += [f"ancla ausente: {a}" for a in ANCHORS if normalize(a) not in flat]

    if problems:
        print(f"FALLO: {len(problems)} problema(s) en {SPEC.name}")
        for problem in problems:
            print(f"  - {problem}")
        return 1

    print(
        f"OK: {SPEC.name} conserva las 20 secciones, 15 reglas, 8 módulos, 9 fases, "
        f"19 riesgos y {len(ANCHORS)} anclas de contenido."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
