#!/usr/bin/env python3
"""Imports downloaded Nano Banana artwork into Bob Client's cosmetics and poster.

Usage:
    python3 import_nanobanana.py <SOURCE_DIR>

Matches files in SOURCE_DIR by stem name (e.g. cosmetics.png, angel_wings.png,
cape_aurora.jpg, pet_slime.png, etc.) and:
  1. Converts the Cosmetics poster to exact 720x1040 RGBA with the matching
     deckle-edge alpha mask from art/posters/own_nametag.png.
  2. Converts cape images into smooth 8-frame animated 20x32 cape atlases
     (126x99, fitting inside 128x128) while preserving the Nano Banana art.
  3. Maps sprite images cleanly onto each cosmetic's exact JSON box-UV layout
     (<= 128x128), projecting front/side/top/back faces for 3D box models.
"""
import json
import math
import os
import sys
from pathlib import Path
from PIL import Image, ImageChops, ImageEnhance

CRATE = Path(__file__).resolve().parent.parent
COSMETICS_DIR = CRATE / "cosmetics"
POSTER_OUT = CRATE / "art" / "posters" / "cosmetics.png"
POSTER_REF = CRATE / "art" / "posters" / "own_nametag.png"

CAPE_IDS = {"cape_aurora", "cape_ember", "cape_void", "cape_ocean", "cape_sakura"}
WING_IDS = {"angel_wings", "dragon_wings", "butterfly_wings", "fairy_wings"}


def faces(u, v, dx, dy, dz):
    return {
        "top": (u + dz, v, dx, dz),
        "bottom": (u + dz + dx, v, dx, dz),
        "east": (u, v + dz, dz, dy),
        "front": (u + dz, v + dz, dx, dy),
        "west": (u + dz + dx, v + dz, dz, dy),
        "back": (u + dz + dx + dz, v + dz, dx, dy),
    }


def trim_and_clean(img: Image.Image) -> Image.Image:
    """Trim transparent or pure-white background padding from a Nano Banana sprite."""
    im = img.convert("RGBA")
    px = im.load()
    w, h = im.size
    # If corners are opaque near-white, key out connected near-white background
    corners = [px[0, 0], px[w - 1, 0], px[0, h - 1], px[w - 1, h - 1]]
    if all(c[3] > 240 and c[0] > 242 and c[1] > 242 and c[2] > 242 for c in corners):
        # Flood fill from edges
        visited = bytearray(w * h)
        stack = [(0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)]
        while stack:
            x, y = stack.pop()
            idx = y * w + x
            if visited[idx]:
                continue
            visited[idx] = 1
            r, g, b, a = px[x, y]
            if r > 235 and g > 235 and b > 235:
                px[x, y] = (0, 0, 0, 0)
                if x > 0:
                    stack.append((x - 1, y))
                if x + 1 < w:
                    stack.append((x + 1, y))
                if y > 0:
                    stack.append((x, y - 1))
                if y + 1 < h:
                    stack.append((x, y + 1))
    bbox = im.getbbox()
    return im.crop(bbox) if bbox else im


def import_poster(src: Path):
    ref = Image.open(POSTER_REF).convert("RGBA")
    ref_alpha = ref.split()[3]
    im = Image.open(src).convert("RGBA")
    # Center-crop to 720:1040 aspect ratio, then resize cleanly
    tw, th = ref.size
    target_ar = tw / th
    sw, sh = im.size
    src_ar = sw / sh
    if src_ar > target_ar:
        nw = int(sh * target_ar)
        x0 = (sw - nw) // 2
        im = im.crop((x0, 0, x0 + nw, sh))
    else:
        nh = int(sw / target_ar)
        y0 = (sh - nh) // 2
        im = im.crop((0, y0, sw, y0 + nh))
    im = im.resize((tw, th), Image.Resampling.LANCZOS)
    im.putalpha(ref_alpha)
    im.save(POSTER_OUT, "PNG")
    print(f"  [poster] {src.name} -> {POSTER_OUT} ({im.size})")


def import_cape(model_id: str, src: Path):
    """Map Nano Banana cape artwork into a smooth 8-frame 20x32 animated cape atlas."""
    model = json.loads((COSMETICS_DIR / f"{model_id}.json").read_text())
    frames = model.get("frames", 8)
    fw, fh = int(model["frame_size"][0]), int(model["frame_size"][1])
    across = max(1, 128 // fw)
    W = fw * min(frames, across)
    H = fh * math.ceil(frames / across)

    base = Image.open(src).convert("RGBA")
    # Downsample cleanly to 20x32 pixel-art cape panel
    panel = base.resize((20, 32), Image.Resampling.BOX)
    # Border color from edge average
    p_px = panel.load()
    edge_col = p_px[0, 0][:3] + (255,)

    out = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    o_px = out.load()
    cube = model["parts"][0]["cubes"][0]
    u, v = int(cube["uv"][0]), int(cube["uv"][1])
    dx, dy, dz = cube["size"]
    fmap = faces(u, v, dx, dy, dz)

    for fr in range(frames):
        ox, oy = (fr % across) * fw, (fr // across) * fh
        ph = fr / frames * math.tau
        for fname, (x0, y0, w, h) in fmap.items():
            for y in range(h):
                for x in range(w):
                    if fname in ("top", "bottom", "east", "west"):
                        o_px[ox + x0 + x, oy + y0 + y] = edge_col
                        continue
                    # Smooth 8-frame living wave/shimmer modulation over the Nano Banana art
                    sx = x
                    sy = y
                    if model_id in ("cape_ember", "cape_sakura") and 1 <= x < w - 1 and 1 <= y < h - 1:
                        # Subtle vertical scroll drift on interior pixels
                        drift = int(round((fr / frames) * (h - 2)))
                        sy = 1 + ((y - 1 + (drift if model_id == "cape_ember" else -drift)) % (h - 2))
                    r, g, b, a = p_px[sx, sy]
                    shimmer = 1.0 + 0.14 * math.sin(ph + x * 0.45 + y * 0.25)
                    r = max(0, min(255, int(r * shimmer)))
                    g = max(0, min(255, int(g * shimmer)))
                    b = max(0, min(255, int(b * shimmer)))
                    o_px[ox + x0 + x, oy + y0 + y] = (r, g, b, 255)
    out_path = COSMETICS_DIR / model["texture"]
    out.save(out_path, "PNG")
    print(f"  [cape]   {src.name} -> {out_path.name} ({W}x{H}, {frames} frames)")


def import_model_texture(model_id: str, src: Path):
    """Project a Nano Banana sprite cleanly onto a model's JSON box-UV layout."""
    model_path = COSMETICS_DIR / f"{model_id}.json"
    if not model_path.exists():
        print(f"  [skip]   no model JSON for {model_id}")
        return
    model = json.loads(model_path.read_text())
    tex_name = model.get("texture")
    if not tex_name:
        return
    tex_path = COSMETICS_DIR / tex_name
    existing = Image.open(tex_path).convert("RGBA")
    W, H = existing.size
    frames = max(1, int(model.get("frames", 1)))
    fw, fh = (int(model["frame_size"][0]), int(model["frame_size"][1])) if frames > 1 else (W, H)
    across = max(1, 128 // max(fw, 1))

    sprite = trim_and_clean(Image.open(src))
    out = existing.copy()
    o_px = out.load()

    # Collect all cubes with their bounding box in model space for coherent projection
    cubes = []
    for part in model.get("parts", []):
        px0, py0, pz0 = part.get("pivot", [0, 0, 0])
        for c in part.get("cubes", []):
            ox, oy, oz = c["origin"]
            dx, dy, dz = c["size"]
            cubes.append((part["name"], c, (px0 + ox, py0 + oy, pz0 + oz), (dx, dy, dz)))

    if not cubes:
        return

    # Compute overall 2D front-projection bounds across the model (for wings, use right wing only)
    ref_cubes = [c for c in cubes if not (model_id in WING_IDS and "wing_l" in c[0])]
    min_x = min(pos[0] for _, _, pos, _ in ref_cubes)
    max_x = max(pos[0] + sz[0] for _, _, pos, sz in ref_cubes)
    min_y = min(pos[1] for _, _, pos, _ in ref_cubes)
    max_y = max(pos[1] + sz[1] for _, _, pos, sz in ref_cubes)
    span_x = max(1.0, max_x - min_x)
    span_y = max(1.0, max_y - min_y)

    s_px = sprite.load()
    sw, sh = sprite.size

    def sample_sprite(u_norm: float, v_norm: float, shade: float = 1.0):
        sx = max(0, min(sw - 1, int(u_norm * (sw - 1))))
        sy = max(0, min(sh - 1, int(v_norm * (sh - 1))))
        r, g, b, a = s_px[sx, sy]
        if a < 64:
            # Find nearest opaque pixel along horizontal scan if on an edge
            for d in range(1, 8):
                for nx in (sx - d, sx + d):
                    if 0 <= nx < sw and s_px[nx, sy][3] >= 64:
                        r, g, b, a = s_px[nx, sy]
                        break
                if a >= 64:
                    break
        if a < 64:
            return None
        return (
            max(0, min(255, int(r * shade))),
            max(0, min(255, int(g * shade))),
            max(0, min(255, int(b * shade))),
            255,
        )

    for fr in range(frames):
        fx_off, fy_off = (fr % across) * fw, (fr // across) * fh
        for pname, c, (gx, gy, gz), (dx, dy, dz) in cubes:
            u, v = int(c["uv"][0]), int(c["uv"][1])
            fmap = faces(u, v, dx, dy, dz)
            # For mirrored left wings, mirror X coordinate back into right-wing sprite space
            is_left_wing = model_id in WING_IDS and "wing_l" in pname
            for fname, (x0, y0, w, h) in fmap.items():
                shade = {"top": 1.08, "front": 1.0, "back": 0.94, "east": 0.88, "west": 0.88, "bottom": 0.72}[fname]
                for y in range(h):
                    for x in range(w):
                        if model_id == "chef_kiss" and fname in ("front", "back"):
                            # Direct full-sprite mapping onto the sticker quad
                            un = (x + 0.5) / w
                            vn = (y + 0.5) / h
                            col = sample_sprite(un, vn, shade)
                            if col is not None:
                                o_px[fx_off + x0 + x, fy_off + y0 + y] = col
                            else:
                                o_px[fx_off + x0 + x, fy_off + y0 + y] = (0, 0, 0, 0)
                            continue
                        wx = (max_x - (gx + x + 0.5)) if is_left_wing else (gx + x + 0.5)
                        wy = gy + (y + 0.5 if fname not in ("top", "bottom") else 0.5)
                        un = max(0.0, min(1.0, (wx - min_x) / span_x))
                        vn = max(0.0, min(1.0, (wy - min_y) / span_y))
                        col = sample_sprite(un, vn, shade)
                        if col is not None:
                            o_px[fx_off + x0 + x, fy_off + y0 + y] = col

    out.save(tex_path, "PNG")
    print(f"  [model]  {src.name} -> {tex_path.name} ({W}x{H})")


def main():
    if len(sys.argv) < 2:
        print("Usage: python3 import_nanobanana.py <SOURCE_DIR>")
        sys.exit(1)
    src_dir = Path(sys.argv[1]).expanduser()
    if not src_dir.is_dir():
        print(f"Not a directory: {src_dir}")
        sys.exit(1)

    imported = 0
    for p in sorted(src_dir.iterdir()):
        if p.suffix.lower() not in (".png", ".jpg", ".jpeg", ".webp"):
            continue
        stem = p.stem.lower().replace("-", "_").replace(" ", "_")
        if stem in ("cosmetics", "cosmetics_poster", "poster"):
            import_poster(p)
            imported += 1
        elif stem in CAPE_IDS:
            import_cape(stem, p)
            imported += 1
        elif (COSMETICS_DIR / f"{stem}.json").exists():
            import_model_texture(stem, p)
            imported += 1
    print(f"Imported {imported} Nano Banana asset(s) from {src_dir}")


if __name__ == "__main__":
    main()
