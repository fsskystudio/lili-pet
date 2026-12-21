#!/usr/bin/env python3
"""Build Lili face icons (512 master PNG, multi-size ICO, Tauri bundle PNGs)."""
from __future__ import annotations

from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[3]
WORK = ROOT / "work"
ICONS = ROOT / "work" / "lili-pet-bongo" / "src-tauri" / "icons"
ICONS.mkdir(parents=True, exist_ok=True)

SRC = WORK / "bongo_cut_idle.png"  # transparent 864x1152 cut-out

MASTER = 512
RADIUS = 112


def rounded_mask(size: int, radius: int) -> Image.Image:
    m = Image.new("L", (size * 4, size * 4), 0)
    d = ImageDraw.Draw(m)
    d.rounded_rectangle([0, 0, size * 4 - 1, size * 4 - 1], radius=radius * 4, fill=255)
    return m.resize((size, size), Image.LANCZOS)


def gradient_bg(size: int) -> Image.Image:
    """Soft lavender → periwinkle vertical gradient with a light glow at the top-left."""
    bg = Image.new("RGBA", (size, size))
    px = bg.load()
    for y in range(size):
        t = y / (size - 1)
        r = round(196 + (118 - 196) * t)
        g = round(174 + (104 - 174) * t)
        b = round(255 + (238 - 255) * t)
        for x in range(size):
            # top-left radial glow
            dx = (x - size * 0.28) / (size * 0.75)
            dy = (y - size * 0.18) / (size * 0.75)
            glow = max(0.0, 1.0 - (dx * dx + dy * dy)) * 0.22
            px[x, y] = (
                min(255, round(r + (255 - r) * glow)),
                min(255, round(g + (255 - g) * glow)),
                min(255, round(b + (255 - b) * glow)),
                255,
            )
    return bg


def main() -> None:
    face = Image.open(SRC).convert("RGBA")
    # Square crop centred on Lili's face: raw hair top ≈ y118, eyes ≈ y410, chin ≈ y545
    box = (142, 104, 708, 670)
    crop = face.crop(box)
    crop = crop.resize((int(MASTER * 0.96), int(MASTER * 0.96)), Image.LANCZOS)

    master = gradient_bg(MASTER)
    # place the face slightly lower so hair top has breathing room
    ox = (MASTER - crop.width) // 2 + 6
    oy = MASTER - crop.height + 26
    master.alpha_composite(crop, (ox, oy))
    master.putalpha(rounded_mask(MASTER, RADIUS))

    master.save(ICONS / "icon.png")
    master.save(
        ICONS / "icon.ico",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    for name, size in [
        ("32x32.png", 32),
        ("128x128.png", 128),
        ("128x128@2x.png", 256),
        ("Square256x256Logo.png", 256),
    ]:
        master.resize((size, size), Image.LANCZOS).save(ICONS / name)
    print("icons written to", ICONS)


if __name__ == "__main__":
    main()
