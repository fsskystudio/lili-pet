#!/usr/bin/env python3
"""Turn the 4 raw Bongo-Cat Lili illustrations into aligned, transparent 640x480 sprites.

Steps
 1. Find the desk top edge line (the first non-white row at the left/right border) so the
    flood fill only starts in the true outer background ABOVE the desk (the white desk top
    surface touches the image sides below that line and must stay 100% opaque).
 2. Border flood-fill strict near-white background (4-connected) -> exterior background.
 3. Catch enclosed near-white pockets above the desk line:
      - strict pure-white pockets anywhere outside the refined KEEP zones,
      - looser neutral-white pockets inside the hair zone (above neck / ears) so gaps
        between fine strands and pale fringe are cleared, while the face (eye whites &
        highlights), the white hair-shine streak, the flower clip and both fin-ear
        membranes stay protected by pixel-accurate keep masks.
 4. Soft alpha matting + white-matte decontamination (unmixing) on the boundary band
    (2px around body, 4px around hair): every boundary pixel whose colour lies on the
    white<->foreground blend line gets a smooth alpha a and its colour unmixed with
    C_fg = clip((C_obs - (1 - a) * 255) / max(a, 0.08), 0, 255), so purple hair wisps
    keep their rich purple colour with zero whitish halo on dark backgrounds.
 5. Normalise all 4 sprites to a 640x480 canvas (shared union bbox, fit height, bottom
    aligned, premultiplied-alpha resize so downscaling adds no fringe).
 6. Emit the transparent PNGs, docs/preview.png, work/bongo_preview.png and a zoomed
    hair verification crop work/bongo_hair_zoom.png on dark #1e1a2b.
"""
from __future__ import annotations

import sys
from pathlib import Path

import cv2
import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[3]  # /workspace
WORK = ROOT / "work"
PROJECT = WORK / "lili-pet-bongo"
OUT = PROJECT / "src" / "assets"
DOCS = PROJECT / "docs"

CANVAS_W, CANVAS_H = 640, 480
NAMES = ["idle", "left", "right", "both"]

# --- matting tunables ---------------------------------------------------------------
MATTE_BAND_BODY = 2      # px band around foreground for body / tail / desk edges
MATTE_BAND_HAIR = 4      # px band around hair wisps (thin strands need a little more)
HAIR_ZONE = (110, 60, 750, 660)  # x0, y0, x1, y1: head + hair curls above the shoulders

# Pixel-accurate protection for genuine character whites (raw 864x1152 coordinates).
# Rectangles are (x0, y0, x1, y1) inclusive; polygons are traced just inside the outline.
KEEP_RECTS = [
    (320, 295, 528, 568),   # face/forehead interior: skin highlights between bangs,
                            #   eye whites + highlights, teeth, nose shine, mouth
    (305, 204, 386, 322),   # white hair-shine streak on the left bang
]
KEEP_POLYS = [
    # flower hair clip (white-pink petals, traced inside its outline so the white
    # background pocket left of the clip is still cleared)
    [(244, 292), (250, 295), (256, 298), (261, 304), (259, 310), (253, 316),
     (251, 322), (248, 327), (250, 332), (244, 336), (236, 334), (232, 330),
     (229, 326), (228, 321), (229, 314), (231, 307), (233, 302), (238, 298),
     (240, 294)],
    # left fin ear white membrane (traced inside its outline)
    [(144, 474), (200, 452), (240, 426), (272, 414), (286, 430),
     (283, 462), (266, 470), (240, 476), (220, 477), (200, 476), (170, 475), (150, 474)],
    # right fin ear white membrane (traced inside its outline)
    [(566, 404), (600, 413), (630, 421), (660, 427), (690, 433), (716, 438),
     (710, 440), (690, 442), (670, 445), (660, 447), (650, 449), (640, 447),
     (620, 445), (600, 445), (580, 441), (570, 438), (566, 432)],
]


def channel_stats(rgb: np.ndarray) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    r = rgb[..., 0].astype(np.int16)
    g = rgb[..., 1].astype(np.int16)
    b = rgb[..., 2].astype(np.int16)
    mn = np.minimum(np.minimum(r, g), b)
    mx = np.maximum(np.maximum(r, g), b)
    return mn, mx, mx - mn


def is_near_white(rgb: np.ndarray) -> np.ndarray:
    """True for flat pure-white background pixels (246-255, no hue)."""
    mn, _, sat = channel_stats(rgb)
    return (mn >= 246) & (sat <= 8)


def is_hair_loose_white(rgb: np.ndarray) -> np.ndarray:
    """Looser neutral/near-white test for enclosed pockets in the hair region:
    slightly off-white is caught, while lavender hair (b >> r), warm skin / pink curls
    (r >> b) and bluish fin membranes (b > r by 10+) are left alone."""
    mn, _, sat = channel_stats(rgb)
    r = rgb[..., 0].astype(np.int16)
    b = rgb[..., 2].astype(np.int16)
    return (mn >= 234) & (sat <= 13) & (np.abs(b - r) <= 6)


def desk_line_y(rgb: np.ndarray) -> int:
    """First row (from top) where either border pixel is clearly not white -> desk edge line."""
    h, w, _ = rgb.shape
    nw = ~is_near_white(rgb)
    for y in range(h):
        if nw[y, 0] or nw[y, w - 1]:
            return y
    return h


def keep_mask(h: int, w: int) -> np.ndarray:
    """Boolean mask of genuine character whites that must stay 100% opaque."""
    m = np.zeros((h, w), np.uint8)
    for x0, y0, x1, y1 in KEEP_RECTS:
        m[max(0, y0):min(h, y1 + 1), max(0, x0):min(w, x1 + 1)] = 1
    for poly in KEEP_POLYS:
        cv2.fillPoly(m, [np.array(poly, np.int32)], 1)
    return m.astype(bool)


def flood_background(rgb: np.ndarray, keep: np.ndarray) -> np.ndarray:
    """Return bool mask of background: exterior flood from the top edge and the left/right
    borders above the desk line, PLUS enclosed near-white pockets above the desk line
    (strict white everywhere, loose neutral-white inside the hair zone) that are not in
    a keep zone."""
    h, w, _ = rgb.shape
    dy = desk_line_y(rgb)
    nw = is_near_white(rgb).astype(np.uint8)

    # 1) Exterior background: near-white components touching the top edge or the side
    #    borders above the desk line (4-connected, same behaviour as a BFS flood).
    n_lbl, lbl = cv2.connectedComponents(nw, connectivity=4)
    ext_labels = np.unique(lbl[0, :])
    if dy > 0:
        ext_labels = np.concatenate([ext_labels, np.unique(lbl[:dy, 0]), np.unique(lbl[:dy, w - 1])])
    ext_labels = ext_labels[ext_labels > 0]
    bg = np.isin(lbl, ext_labels)

    # 2) Enclosed strict pure-white pockets above the desk line (outside keep zones).
    def absorb(candidate: np.ndarray, min_size: int, connectivity: int = 4) -> int:
        cand = candidate.copy()
        cand[dy:, :] = False
        cand[bg] = False
        cand[keep] = False
        n_c, c_lbl, stats, _ = cv2.connectedComponentsWithStats(
            cand.astype(np.uint8), connectivity=connectivity
        )
        removed = 0
        for i in range(1, n_c):
            if int(stats[i, cv2.CC_STAT_AREA]) >= min_size:
                bg[c_lbl == i] = True
                removed += int(stats[i, cv2.CC_STAT_AREA])
        return removed

    removed_strict = absorb((nw > 0), min_size=4)

    # 3) Looser neutral near-white pockets inside the hair zone (gaps between strands).
    loose = is_hair_loose_white(rgb)
    hair_zone = np.zeros((h, w), bool)
    x0, y0, x1, y1 = HAIR_ZONE
    hair_zone[max(0, y0):min(h, y1), max(0, x0):min(w, x1)] = True
    removed_loose = absorb(loose & hair_zone, min_size=3, connectivity=8)

    return bg, {"pockets_strict_px": removed_strict, "pockets_loose_px": removed_loose}


def nearest_colour(rgb_f: np.ndarray, seed: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """For every pixel, colour of the nearest seed pixel (and its distance)."""
    h, w = seed.shape
    cost = np.where(seed, 0, 1).astype(np.uint8)
    if not seed.any():
        return rgb_f.copy(), np.full((h, w), 1e9, np.float32)
    dist, labels = cv2.distanceTransformWithLabels(
        cost, cv2.DIST_L2, 5, labelType=cv2.DIST_LABEL_PIXEL
    )
    lut = np.zeros((int(labels.max()) + 1, 3), np.float32)
    lut[labels[seed]] = rgb_f[seed]
    return lut[labels], dist


def make_rgba(raw_path: Path) -> tuple[Image.Image, dict]:
    rgb = np.array(Image.open(raw_path).convert("RGB"))
    h, w, _ = rgb.shape
    keep = keep_mask(h, w)
    bg, pocket_info = flood_background(rgb, keep)
    dy = desk_line_y(rgb)
    fg = ~bg

    mn, _, sat = channel_stats(rgb)
    C = rgb.astype(np.float32)

    # Boundary band: foreground pixels within 2px (body) / 4px (hair) of background.
    dist_bg = cv2.distanceTransform(fg.astype(np.uint8), cv2.DIST_L2, 5)
    hair_zone = np.zeros((h, w), bool)
    x0, y0, x1, y1 = HAIR_ZONE
    hair_zone[max(0, y0):min(h, y1), max(0, x0):min(w, x1)] = True
    radius = np.where(hair_zone, MATTE_BAND_HAIR, MATTE_BAND_BODY)
    band = fg & (dist_bg <= radius) & ~keep

    # Estimate the local solid foreground colour F from the nearest non-white foreground
    # pixel (solid ink: min channel <= 195). Everything lighter than that is treated as a
    # candidate white-matte blend pixel C = a*F + (1-a)*255.
    seed = fg & (mn <= 195)
    F, d_seed = nearest_colour(C, seed)
    v = 255.0 - F                      # ink vector
    x = 255.0 - C                      # observed ink vector
    denom = (v * v).sum(axis=2)
    proj = (x * v).sum(axis=2)
    a = np.clip(proj / np.maximum(denom, 1e-3), 0.0, 1.0)
    resid = np.sqrt(((x - a[..., None] * v) ** 2).sum(axis=2)) / np.sqrt(np.maximum(denom, 1e-3))

    # A band pixel is matted only when it truly lies on the white<->F blend line
    # (small perpendicular residual). Solid colours that merely sit near the boundary
    # (skin, fin membrane, pink curl, dark line art) fail the test and stay opaque.
    valid = band & (denom > 2000.0) & (d_seed <= 18.0) & (a < 0.985) & (resid < 0.20)

    alpha = np.where(fg, 255.0, 0.0).astype(np.float32)
    out_rgb = C.copy()

    a_smooth = np.clip((a - 0.03) / 0.97, 0.0, 1.0)
    a_safe = np.maximum(a, 0.08)[..., None]
    unmix = np.clip((C - (1.0 - a[..., None]) * 255.0) / a_safe, 0.0, 255.0)
    # At low alpha the unmix amplifies JPEG noise, so lean on the local solid colour F.
    w_unmix = np.clip((a - 0.25) / 0.50, 0.0, 1.0)[..., None]
    new_col = w_unmix * unmix + (1.0 - w_unmix) * F

    out_rgb = np.where(valid[..., None], new_col, out_rgb)
    alpha = np.where(valid, a_smooth * 255.0, alpha)

    # Bleed foreground colours into fully transparent pixels (nearest opaque colour) so
    # downstream resampling / blurring can never pull white background back in as a halo.
    src = alpha > 24.0
    filled, _ = nearest_colour(out_rgb, src)
    out_rgb = np.where((alpha > 0)[..., None], out_rgb, filled)

    rgba = np.dstack([np.clip(out_rgb, 0, 255), np.clip(alpha, 0, 255)])
    rgba = np.round(rgba).astype(np.uint8)
    img = Image.fromarray(rgba, "RGBA")

    stats = {
        "size": (w, h),
        "desk_line": dy,
        "bg_ratio": float(bg.mean()),
        **pocket_info,
        "matted_px": int(valid.sum()),
        "fg_bbox": img.getbbox(),
    }
    return img, stats


def resize_premultiplied(arr: np.ndarray, size: tuple[int, int]) -> np.ndarray:
    """Resize straight-alpha RGBA uint8 array in premultiplied space (no white/black fringe)."""
    nw, nh = size
    f = arr.astype(np.float32)
    a = f[..., 3:4] / 255.0
    pm = np.concatenate([f[..., :3] * a, f[..., 3:4]], axis=2)
    interp = cv2.INTER_AREA if (nw < arr.shape[1] or nh < arr.shape[0]) else cv2.INTER_LANCZOS4
    res = cv2.resize(pm, (nw, nh), interpolation=interp)
    a_res = res[..., 3:4] / 255.0
    rgb_res = np.where(a_res > 1e-4, res[..., :3] / np.maximum(a_res, 1e-4), res[..., :3])
    out = np.concatenate([np.clip(rgb_res, 0, 255), np.clip(res[..., 3:4], 0, 255)], axis=2)
    return np.round(out).astype(np.uint8)


def make_preview(frames: list[Image.Image], out_path: Path, docs_path: Path | None = None) -> None:
    cw, ch = CANVAS_W, CANVAS_H
    pad = 24
    pw = cw * 2 + pad * 3
    ph = ch * 2 + pad * 3
    # Dark charcoal + checkerboard two-panel backdrop per cell to expose halos.
    prev = Image.new("RGB", (pw, ph), (24, 24, 32))
    draw = ImageDraw.Draw(prev)
    for idx, im in enumerate(frames):
        col, row = idx % 2, idx // 2
        x0 = pad + col * (cw + pad)
        y0 = pad + row * (ch + pad)
        cell = Image.new("RGB", (cw, ch), (30, 30, 40))
        d = ImageDraw.Draw(cell)
        sq = 32
        for cy in range(0, ch, sq):
            for cx in range(0, cw, sq):
                if ((cx // sq) + (cy // sq)) % 2 == 0:
                    d.rectangle([cx, cy, cx + sq - 1, cy + sq - 1], fill=(44, 44, 58))
        # Left half dark glass gradient, right half stays checker
        grad = Image.new("RGBA", (cw // 2, ch))
        gp = grad.load()
        for gx in range(cw // 2):
            for gy in range(ch):
                t = gy / ch
                gp[gx, gy] = (56 + int(18 * t), 46 + int(16 * t), 82 + int(26 * t), 255)
        cell.paste(grad, (0, 0), grad)
        cell.paste(im, (0, 0), im)
        prev.paste(cell, (x0, y0))
        draw.rectangle([x0 - 1, y0 - 1, x0 + cw, y0 + ch], outline=(120, 120, 150))
        draw.text((x0 + 10, y0 + 8), f"{NAMES[idx]}  (640x480)", fill=(235, 235, 250))
    prev.save(out_path)
    if docs_path is not None:
        prev.save(docs_path)


def make_hair_zoom(frames: list[Image.Image], out_path: Path) -> None:
    """2x2 zoomed hair crop of every frame on dark #1e1a2b to verify cutout cleanliness."""
    crop_box = (150, 0, 510, 255)   # head / hair region on the 640x480 sprite
    zoom = 2
    cw = (crop_box[2] - crop_box[0]) * zoom
    ch = (crop_box[3] - crop_box[1]) * zoom
    pad = 16
    canvas = Image.new("RGB", (cw * 2 + pad * 3, ch * 2 + pad * 3 + 26), (30, 26, 43))  # #1e1a2b
    d = ImageDraw.Draw(canvas)
    d.text((pad, 8), "hair cutout check on #1e1a2b (2x zoom)", fill=(230, 225, 245))
    for idx, im in enumerate(frames):
        col, row = idx % 2, idx // 2
        crop = im.crop(crop_box)
        # Composite on #1e1a2b then upscale with NEAREST/LANCZOS to inspect real pixels.
        base = Image.new("RGBA", crop.size, (30, 26, 43, 255))
        base.alpha_composite(crop)
        big = base.convert("RGB").resize((cw, ch), Image.LANCZOS)
        px = pad + col * (cw + pad)
        py = 26 + pad + row * (ch + pad)
        canvas.paste(big, (px, py))
        d.rectangle([px - 1, py - 1, px + cw, py + ch], outline=(110, 100, 140))
        d.text((px + 8, py + 6), NAMES[idx], fill=(235, 235, 250))
    canvas.save(out_path)


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    DOCS.mkdir(parents=True, exist_ok=True)
    imgs = []
    for name in NAMES:
        raw = WORK / f"bongo_raw_{name}.png"
        img, stats = make_rgba(raw)
        img.save(WORK / f"bongo_cut_{name}.png")
        imgs.append((name, img))
        print(f"[cut] {name}: {stats}")

    # Shared transform: compute one crop box across all frames so poses share the same
    # scale & placement (union of bboxes).
    boxes = [im.getbbox() for _, im in imgs]
    ux0 = min(b[0] for b in boxes)
    uy0 = min(b[1] for b in boxes)
    ux1 = max(b[2] for b in boxes)
    uy1 = max(b[3] for b in boxes)
    print("union bbox:", (ux0, uy0, ux1, uy1))

    frames = []
    for name, img in imgs:
        crop = np.array(img.crop((ux0, uy0, ux1, uy1)))
        scale = min(CANVAS_W / crop.shape[1], CANVAS_H / crop.shape[0])
        nw, nh = round(crop.shape[1] * scale), round(crop.shape[0] * scale)
        res = resize_premultiplied(crop, (nw, nh))
        canvas = np.zeros((CANVAS_H, CANVAS_W, 4), np.uint8)
        ox = (CANVAS_W - nw) // 2
        oy = CANVAS_H - nh  # bottom aligned
        canvas[oy:oy + nh, ox:ox + nw] = res
        canvas_img = Image.fromarray(canvas, "RGBA")
        canvas_img.save(OUT / f"{name}.png")
        frames.append(canvas_img)
        print(f"[out] {OUT / (name + '.png')} {canvas_img.size} scale={scale:.4f} offset=({ox},{oy})")

    make_preview(frames, WORK / "bongo_preview.png", DOCS / "preview.png")
    print("[preview]", WORK / "bongo_preview.png", "&", DOCS / "preview.png")
    make_hair_zoom(frames, WORK / "bongo_hair_zoom.png")
    print("[hair zoom]", WORK / "bongo_hair_zoom.png")
    return 0


if __name__ == "__main__":
    sys.exit(main())
