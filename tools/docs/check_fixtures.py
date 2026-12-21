#!/usr/bin/env python3
"""Comprueba la procedencia de las fixtures de hardware (R3).

Reglas que impone este chequeo:

1. Todo directorio de `fixtures/probe/` o `fixtures/captures/` que contenga volcados lleva
   al lado un `meta.json` con los campos obligatorios de procedencia (quién, qué mando, en
   qué estado, por qué canal, con qué herramienta).
2. Ninguna fixture puede declarar `"synthetic": true`: los datos sintéticos viven en las
   pruebas unitarias, **nunca** en `fixtures/`.
3. Todo JSON del repositorio tiene que ser JSON válido.
4. Los ficheros de más de 5 MB no se admiten en el repositorio (van archivados fuera).

No comprueba que el contenido sea correcto: eso exige un mando y manos humanas. Solo
impide que una fixture entre sin procedencia, que es el fallo que R3 prohíbe.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FIXTURE_ROOTS = (ROOT / "fixtures" / "probe", ROOT / "fixtures" / "captures")
META_NAME = "meta.json"
REQUIRED_META_KEYS = ("capturedBy", "deviceModel", "deviceCondition", "connection", "tool")
MAX_BYTES = 5 * 1024 * 1024
SKIP_DIRS = {".git", "node_modules", "target", "dist", "src-tauri"}


def relative(path: Path) -> str:
    return str(path.relative_to(ROOT))


def iter_json(root: Path):
    for path in sorted(root.rglob("*.json")):
        if any(part in SKIP_DIRS for part in path.relative_to(ROOT).parts):
            continue
        yield path


def check_meta(directory: Path) -> list[str]:
    meta_path = directory / META_NAME
    if not meta_path.is_file():
        return [f"{relative(directory)}: falta {META_NAME} de procedencia"]

    try:
        meta = json.loads(meta_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        return [f"{relative(meta_path)}: JSON inválido ({error})"]

    if not isinstance(meta, dict):
        return [f"{relative(meta_path)}: debe ser un objeto JSON"]

    problems = [
        f"{relative(meta_path)}: campo «{key}» ausente o vacío"
        for key in REQUIRED_META_KEYS
        if not isinstance(meta.get(key), str) or not meta.get(key, "").strip()
    ]
    if "synthetic" in meta:
        problems.append(
            f"{relative(meta_path)}: un meta de procedencia no declara «synthetic»; "
            "los datos sintéticos no van en fixtures/"
        )
    return problems


def main() -> int:
    problems: list[str] = []
    validated_dirs = 0

    for path in iter_json(ROOT):
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            problems.append(f"{relative(path)}: JSON inválido ({error})")
            continue

        size = path.stat().st_size
        if size > MAX_BYTES:
            problems.append(
                f"{relative(path)}: {size / 1_048_576:.1f} MB supera el límite de 5 MB; "
                "archívalo fuera del repositorio (fixtures/README.md)"
            )
        if isinstance(data, dict) and data.get("synthetic") is True:
            problems.append(
                f"{relative(path)}: declara «synthetic: true»; los datos sintéticos van en "
                "las pruebas unitarias, no en fixtures/"
            )

    for root in FIXTURE_ROOTS:
        if not root.is_dir():
            continue
        directories = {path.parent for path in root.rglob("*.json")}
        for directory in sorted(directories):
            if directory == root:
                continue
            validated_dirs += 1
            problems.extend(check_meta(directory))

    if problems:
        print(f"FALLO: {len(problems)} problema(s) de fixtures")
        for problem in problems:
            print(f"  - {problem}")
        return 1

    if validated_dirs == 0:
        print(
            "OK: no hay fixtures de hardware todavía (carpetas de volcados vacías). "
            "El chequeo se activa solo en cuanto se añada la primera con su meta.json."
        )
    else:
        print(f"OK: {validated_dirs} directorio(s) de fixtures con procedencia completa.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
