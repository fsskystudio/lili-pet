"""Generate LiliKey art assets & Lili app icons from the rigged Lili parts.

* src/assets/lili-full.png     — clean full-body Lili cutout (composited from rigged parts)
* src-tauri/icons/*            — LiliKey glass-lavender icon with a Lili face + keycap strip
Run from the lili-pet-rigged/ folder:  python tools/gen_assets.py
"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
PARTS = ROOT / "src" / "assets" / "parts"
ICONS = ROOT / "src-tauri" / "icons"

Z_ORDER = ["tail", "body", "ear_left", "ear_right", "head", "arm_left", "arm_right"]


def compose(parts):
    canvas = Image.new("RGBA", (1086, 1448), (0, 0, 0, 0))
    for name in parts:
        layer = Image.open(PARTS / f"{name}.png").convert("RGBA")
        canvas = Image.alpha_composite(canvas, layer)
    return canvas


def make_full():
    full = compose(Z_ORDER)
    full = full.crop(full.getbbox())
    h = 960
    w = round(full.width * h / full.height)
    full.resize((w, h), Image.LANCZOS).save(ROOT / "src" / "assets" / "lili-full.png", optimize=True)
    return full


def rounded_mask(size, radius):
    m = Image.new("L", (size, size), 0)
    d = ImageDraw.Draw(m)
    d.rounded_rectangle((0, 0, size - 1, size - 1), radius=radius, fill=255)
    return m


def vertical_gradient(size, top, bottom):
    img = Image.new("RGB", (1, size))
    px = img.load()
    for y in range(size):
        t = y / max(1, size - 1)
        px[0, y] = tuple(round(top[i] + (bottom[i] - top[i]) * t) for i in range(3))
    return img.resize((size, size))


def make_icon(size=256):
    S = 512
    # lavender → violet glass gradient
    bg = vertical_gradient(S, (183, 155, 255), (96, 62, 220)).convert("RGBA")
    # soft top-left light bloom
    glow = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    gd.ellipse((-90, -140, 400, 320), fill=(255, 255, 255, 92))
    glow = glow.filter(ImageFilter.GaussianBlur(60))
    bg = Image.alpha_composite(bg, glow)

    # Lili head cutout (ears + head)
    head_canvas = Image.new("RGBA", (1086, 1448), (0, 0, 0, 0))
    for name in ["ear_left", "ear_right", "head"]:
        head_canvas = Image.alpha_composite(head_canvas, Image.open(PARTS / f"{name}.png").convert("RGBA"))
    head = head_canvas.crop((330, 0, 780, 380))
    head = head.crop(head.getbbox())
    tw = int(S * 0.78)
    th = round(head.height * tw / head.width)
    head = head.resize((tw, th), Image.LANCZOS)
    hx = (S - tw) // 2
    hy = int(S * 0.06)
    # gentle drop shadow/rim glow behind Lili
    rim = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    rim.paste(Image.new("RGBA", head.size, (255, 255, 255, 90)), (hx, hy), head)
    rim = rim.filter(ImageFilter.GaussianBlur(16))
    bg = Image.alpha_composite(bg, rim)
    bg.alpha_composite(head, (hx, hy))

    # frosty mini keycap strip along the bottom
    d = ImageDraw.Draw(bg, "RGBA")
    cols, rows = 5, 2
    pad_x, pad_y = 50, 48
    gap = 14
    kw = (S - pad_x * 2 - gap * (cols - 1)) / cols
    kh = 40
    y0 = S - pad_y - rows * kh - gap
    for r in range(rows):
        for c in range(cols):
            x = pad_x + c * (kw + gap)
            y = y0 + r * (kh + gap)
            d.rounded_rectangle((x, y, x + kw, y + kh), radius=11,
                                fill=(255, 255, 255, 128), outline=(255, 255, 255, 190), width=3)
            d.rounded_rectangle((x + 8, y + 5, x + kw - 8, y + 11), radius=4, fill=(255, 255, 255, 110))

    mask = rounded_mask(S, 110)
    out = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    out.paste(bg, (0, 0), mask)
    return out.resize((size, size), Image.LANCZOS)


def main():
    make_full()
    ICONS.mkdir(parents=True, exist_ok=True)
    base = make_icon(256)
    base.save(ICONS / "icon.png")
    base.save(ICONS / "256x256.png")
    base.resize((128, 128), Image.LANCZOS).save(ICONS / "128x128.png")
    base.save(ICONS / "128x128@2x.png")
    base.resize((64, 64), Image.LANCZOS).save(ICONS / "64x64.png")
    base.save(ICONS / "32x32@2x.png")
    base.resize((32, 32), Image.LANCZOS).save(ICONS / "32x32.png")
    ico_sizes = [16, 24, 32, 48, 64, 128, 256]
    base.save(ICONS / "icon.ico", sizes=[(s, s) for s in ico_sizes])
    print("done:", ICONS)


if __name__ == "__main__":
    main()
