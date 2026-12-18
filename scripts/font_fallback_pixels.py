#!/usr/bin/env python3
"""Pixel verification for P-03 font fallback at 1x and 2x scale.

Inspects a Lux `--snapshot` PNG of the 8-line fallback fixture:
  Line 1: ASCII: abcdefghij 0123456789
  Line 2: BOX1:  ┌─┬─┐ ╔═╦═╗
  Line 3: BOX2:  │ │ │ ║ ║ ║
  Line 4: BOX3:  ├─┼─┤ ╠═╬═╣
  Line 5: BOX4:  └─┴─┘ ╚═╩═╝
  Line 6: CJK:   日本語テスト 漢字ひらがなカタカナ 한글테스트
  Line 7: EMOJI: 🚀 🔥 ✅ 🎉 🦀 💻 ☀️ ❤️
  Line 8: DYN:   สวัสดี مرحبا नमस्ते שלום ∮

Checks each category's real rendered pixels (past the ASCII prefix):
- Box drawing: ink spans both single and double boxes across all 4 rows.
- CJK: ink spans Han, Hiragana, Katakana, and Hangul without collapse.
- Emoji: polychrome (saturated red, green, and warm/yellow pixels) and
  vertically bounded to the line height (scaled properly at 1x and 2x).
- Dynamic fallback: CoreText-resolved non-coverage scripts paint real ink.
- When given both 1x and 2x captures, verifies exact 2x geometry scaling.
"""

from __future__ import annotations

import struct
import sys
import zlib
from pathlib import Path


def load_png(path: Path) -> tuple[int, int, list[bytes]]:
    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise SystemExit(f"{path} is not a PNG")
    pos = 8
    width = height = 0
    idat = b""
    while pos + 8 <= len(data):
        (length,) = struct.unpack(">I", data[pos : pos + 4])
        kind = data[pos + 4 : pos + 8]
        chunk = data[pos + 8 : pos + 8 + length]
        pos += 12 + length
        if kind == b"IHDR":
            width, height = struct.unpack(">II", chunk[:8])
            if chunk[8:13] != b"\x08\x06\x00\x00\x00":
                raise SystemExit(f"{path} is not 8-bit RGBA")
        elif kind == b"IDAT":
            idat += chunk
        elif kind == b"IEND":
            break
    if width == 0 or height == 0:
        raise SystemExit(f"{path} missing IHDR")
    raw = zlib.decompress(idat)
    stride = width * 4
    rows: list[bytes] = []
    src = 0
    for _ in range(height):
        if raw[src] != 0:
            raise SystemExit(f"{path} uses unsupported PNG filter {raw[src]}")
        src += 1
        rows.append(raw[src : src + stride])
        src += stride
    return width, height, rows


def pixel_diff(a: tuple[int, int, int], b: tuple[int, int, int]) -> int:
    return abs(a[0] - b[0]) + abs(a[1] - b[1]) + abs(a[2] - b[2])


def find_editor_bg(width: int, height: int, rows: list[bytes], scale: int) -> tuple[int, int, int]:
    # Sample empty editor well below the 8 fixture lines.
    sy = min(height - 10 * scale, 220 * scale)
    sx = min(width - 20 * scale, 500 * scale)
    row = rows[sy]
    return (row[sx * 4], row[sx * 4 + 1], row[sx * 4 + 2])


def locate_gutter_lines(
    rows: list[bytes],
    bg: tuple[int, int, int],
    scale: int,
    max_y: int,
) -> list[tuple[int, int]]:
    """Find the vertical y-bands of line numbers 1..8 in the gutter."""
    x0, x1 = 4 * scale, 30 * scale
    bands: list[tuple[int, int]] = []
    in_band = False
    start = 0
    for y in range(32 * scale, max_y):
        row = rows[y]
        ink = 0
        for x in range(x0, x1):
            px = (row[x * 4], row[x * 4 + 1], row[x * 4 + 2])
            if pixel_diff(px, bg) > 25:
                ink += 1
        if ink >= scale and not in_band:
            in_band = True
            start = y
        elif ink < scale and in_band:
            in_band = False
            if y - start >= 6 * scale:
                bands.append((start, y - 1))
    return bands


def inspect_region(
    rows: list[bytes],
    bg: tuple[int, int, int],
    y0: int,
    y1: int,
    x0: int,
    x1: int,
) -> dict[str, int]:
    ink = 0
    colorful = 0
    red_dom = 0
    green_dom = 0
    warm_dom = 0
    min_x, max_x = x1, x0
    min_y, max_y = y1, y0
    for y in range(y0, y1 + 1):
        row = rows[y]
        for x in range(x0, x1):
            r, g, b = row[x * 4], row[x * 4 + 1], row[x * 4 + 2]
            if pixel_diff((r, g, b), bg) > 25:
                ink += 1
                if x < min_x:
                    min_x = x
                if x > max_x:
                    max_x = x
                if y < min_y:
                    min_y = y
                if y > max_y:
                    max_y = y
                sat = max(r, g, b) - min(r, g, b)
                if sat > 40:
                    colorful += 1
                    if r > g + 45 and r > b + 45:
                        red_dom += 1
                    if g > r + 45 and g > b + 45:
                        green_dom += 1
                    if r > b + 50 and g > b + 35:
                        warm_dom += 1
    span_x = (max_x - min_x + 1) if ink > 0 else 0
    span_y = (max_y - min_y + 1) if ink > 0 else 0
    return {
        "ink": ink,
        "colorful": colorful,
        "red_dom": red_dom,
        "green_dom": green_dom,
        "warm_dom": warm_dom,
        "span_x": span_x,
        "span_y": span_y,
    }


def check_capture(path: Path, scale: int, label: str) -> dict[str, int]:
    width, height, rows = load_png(path)
    bg = find_editor_bg(width, height, rows, scale)
    scan_h = min(height, 260 * scale)
    gutter = locate_gutter_lines(rows, bg, scale, scan_h)
    if len(gutter) < 8:
        raise SystemExit(f"{label} ({scale}x): expected >=8 gutter line numbers, found {len(gutter)}")

    # Compute row spacing from line 1..8 centers.
    centers = [(a + b) // 2 for a, b in gutter[:8]]
    line_step = round((centers[7] - centers[0]) / 7)
    half_band = max(line_step // 2, 8 * scale)

    # Past the 7-char ASCII prefix ("BOX1:  ", "CJK:   ", "EMOJI: ", "DYN:   ")
    # Text starts around x ~ 45*scale; 7 monospace chars is ~58*scale -> x >= 100*scale.
    content_x0 = 96 * scale
    content_x1 = min(width, 580 * scale)

    def line_stats(idx: int) -> dict[str, int]:
        cy = centers[idx]
        return inspect_region(
            rows,
            bg,
            max(0, cy - half_band),
            min(height - 1, cy + half_band),
            content_x0,
            content_x1,
        )

    # 1. Box drawing: lines 2..5 (indices 1..4)
    box_inks = [line_stats(i) for i in range(1, 5)]
    for row_idx, st in enumerate(box_inks, start=2):
        if st["ink"] < 40 * scale * scale or st["span_x"] < 70 * scale:
            raise SystemExit(
                f"{label} ({scale}x): box line {row_idx} missing ink ({st})"
            )

    # 2. CJK: line 6 (index 5)
    cjk = line_stats(5)
    if cjk["ink"] < 300 * scale * scale or cjk["span_x"] < 240 * scale:
        raise SystemExit(f"{label} ({scale}x): CJK line insufficient ink ({cjk})")

    # 3. Color emoji: line 7 (index 6)
    emoji = line_stats(6)
    if emoji["ink"] < 250 * scale * scale or emoji["span_x"] < 140 * scale:
        raise SystemExit(f"{label} ({scale}x): emoji line insufficient ink ({emoji})")
    if emoji["colorful"] < 150 * scale * scale:
        raise SystemExit(
            f"{label} ({scale}x): emoji line is not polychrome ({emoji})"
        )
    if emoji["red_dom"] < 20 * scale * scale or emoji["green_dom"] < 20 * scale * scale or emoji["warm_dom"] < 20 * scale * scale:
        raise SystemExit(
            f"{label} ({scale}x): emoji line missing expected color channels ({emoji})"
        )
    # Emoji height must stay bounded to the line box (not unscaled raw strike).
    if emoji["span_y"] > line_step + 4 * scale:
        raise SystemExit(
            f"{label} ({scale}x): emoji height {emoji['span_y']} exceeds line step {line_step}"
        )

    # 4. Dynamic fallback (Thai, Arabic, Devanagari, Hebrew, Math): line 8 (index 7)
    dyn = line_stats(7)
    if dyn["ink"] < 120 * scale * scale or dyn["span_x"] < 140 * scale:
        raise SystemExit(f"{label} ({scale}x): dynamic fallback line insufficient ink ({dyn})")

    print(
        f"PASS {label} {scale}x ({width}x{height}): "
        f"box_span={box_inks[0]['span_x']}px "
        f"cjk_span={cjk['span_x']}px "
        f"emoji_color={emoji['colorful']}px(h={emoji['span_y']}px) "
        f"dyn_span={dyn['span_x']}px"
    )
    return {
        "width": width,
        "height": height,
        "box_span": box_inks[0]["span_x"],
        "cjk_span": cjk["span_x"],
        "emoji_span": emoji["span_x"],
        "dyn_span": dyn["span_x"],
    }


def main() -> None:
    if len(sys.argv) != 4:
        raise SystemExit(
            "usage: font_fallback_pixels.py <label> <1x.png> <2x.png>"
        )
    label, p1, p2 = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
    s1 = check_capture(p1, 1, label)
    s2 = check_capture(p2, 2, label)

    # Different launches can have different native window heights.
    # Verify each complete frame against its own measured content bounds.
    for scale, path, stats in [(1, p1, s1), (2, p2, s2)]:
        size = Path(str(path) + ".size")
        w, h = map(int, size.read_text().split()) if size.exists() else (s1["width"], s1["height"])
        if (stats["width"], stats["height"]) != (w * scale, h * scale):
            raise SystemExit(f"{label}: {scale}x capture differs from {w}x{h} logical content")
    for key in ("box_span", "cjk_span", "emoji_span", "dyn_span"):
        ratio = s2[key] / max(s1[key], 1)
        if not (1.75 <= ratio <= 2.25):
            raise SystemExit(
                f"{label}: {key} did not scale ~2x (1x={s1[key]}, 2x={s2[key]}, ratio={ratio:.2f})"
            )
    print(f"PASS {label} 1x/2x scale ratio verified")


if __name__ == "__main__":
    main()
