#!/usr/bin/env python3
"""Genera los iconos de la aplicación (vectores propios, sin arte oficial).

Sin dependencias externas: PNG con zlib/struct y contenedor ICO a mano.
Motivo: retícula de laboratorio (anillo + marcas de esquina + traza) sobre negro
profundo, con el amarillo y el azul de la identidad de EVO CONTROLLER LAB.

Uso:  python3 tools/branding/gen_icons.py apps/desktop/src-tauri/icons
"""
from __future__ import annotations

import math
import struct
import sys
import zlib
from pathlib import Path

BACKGROUND = (0x07, 0x08, 0x0A, 0xFF)
YELLOW = (0xFF, 0xE5, 0x00, 0xFF)
BLUE = (0x1F, 0x6F, 0xFF, 0xFF)
SUPERSAMPLE = 3


def blend(base, top, alpha):
    return tuple(round(base[i] * (1 - alpha) + top[i] * alpha) for i in range(4))


def shade(u: float, v: float) -> tuple[int, int, int, int]:
    """Color de un punto normalizado (0..1) del icono."""
    du, dv = u - 0.5, v - 0.5
    distance = math.hypot(du, dv)
    color = BACKGROUND

    # Anillo de retícula.
    ring_outer, ring_inner = 0.34, 0.285
    if ring_inner <= distance <= ring_outer:
        color = blend(color, YELLOW, 1.0)

    # Cuatro marcas de esquina (ticks de cruz) fuera del anillo.
    tick = 0.055
    if (abs(du) < tick / 2 and 0.37 <= abs(dv) <= 0.45) or (
        abs(dv) < tick / 2 and 0.37 <= abs(du) <= 0.45
    ):
        color = blend(color, YELLOW, 1.0)

    # Traza de señal (azul) cruzando el centro: eje X desplazado.
    if abs(dv) < 0.022 and 0.10 <= abs(du) <= 0.26:
        color = blend(color, BLUE, 1.0)

    # Punto central.
    if distance <= 0.055:
        color = blend(color, YELLOW, 1.0)

    return color


def render(size: int) -> list[list[tuple[int, int, int, int]]]:
    rows = []
    step = 1.0 / (size * SUPERSAMPLE)
    for y in range(size):
        row = []
        for x in range(size):
            acc = [0, 0, 0, 0]
            for sy in range(SUPERSAMPLE):
                for sx in range(SUPERSAMPLE):
                    u = (x * SUPERSAMPLE + sx + 0.5) * step
                    v = (y * SUPERSAMPLE + sy + 0.5) * step
                    pixel = shade(u, v)
                    for i in range(4):
                        acc[i] += pixel[i]
            count = SUPERSAMPLE * SUPERSAMPLE
            row.append(tuple(round(c / count) for c in acc))
        rows.append(row)
    return rows


def png_bytes(rows) -> bytes:
    size = len(rows)
    raw = bytearray()
    for row in rows:
        raw.append(0)  # filtro "None"
        for pixel in row:
            raw.extend(pixel)

    def chunk(kind: bytes, payload: bytes) -> bytes:
        return (
            struct.pack(">I", len(payload))
            + kind
            + payload
            + struct.pack(">I", zlib.crc32(kind + payload) & 0xFFFFFFFF)
        )

    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(bytes(raw), 9))
        + chunk(b"IEND", b"")
    )


def ico_bytes(pngs: dict[int, bytes]) -> bytes:
    sizes = sorted(pngs)
    header = struct.pack("<HHH", 0, 1, len(sizes))
    offset = len(header) + 16 * len(sizes)
    entries, payload = b"", b""
    for size in sizes:
        data = pngs[size]
        dim = 0 if size >= 256 else size
        entries += struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(data), offset)
        payload += data
        offset += len(data)
    return header + entries + payload


def main() -> int:
    target = Path(sys.argv[1] if len(sys.argv) > 1 else "apps/desktop/src-tauri/icons")
    target.mkdir(parents=True, exist_ok=True)

    cache: dict[int, bytes] = {}
    for size in (16, 24, 32, 48, 64, 128, 256, 512):
        cache[size] = png_bytes(render(size))

    outputs = {
        "32x32.png": cache[32],
        "128x128.png": cache[128],
        "128x128@2x.png": cache[256],
        "icon.png": cache[512],
        "Square30x30Logo.png": cache[32],
        "Square44x44Logo.png": cache[48],
        "Square71x71Logo.png": cache[64],
        "Square89x89Logo.png": cache[128],
        "Square107x107Logo.png": cache[128],
        "Square142x142Logo.png": cache[128],
        "Square150x150Logo.png": cache[256],
        "Square284x284Logo.png": cache[256],
        "Square310x310Logo.png": cache[512],
        "StoreLogo.png": cache[48],
    }
    for name, data in outputs.items():
        (target / name).write_bytes(data)

    (target / "icon.ico").write_bytes(
        ico_bytes({size: cache[size] for size in (16, 32, 48, 64, 128, 256)})
    )
    print(f"iconos generados en {target}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
