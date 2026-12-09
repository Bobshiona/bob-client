#!/usr/bin/env python3
"""Builds Bob's cosmetics: box models (vanilla ModelPlayer numbers: pixels,
y down, face toward -z) with box-UV pixel-art textures, plus emotes.

Usage: build_cosmetics.py OUT_DIR
Writes OUT_DIR/<id>.json and OUT_DIR/<texture>.png for every model.
"""
import json, math, os, sys
from PIL import Image

OUT = sys.argv[1] if len(sys.argv) > 1 else 'out'
os.makedirs(OUT, exist_ok=True)

# ---------------------------------------------------------------- colour --

def hexc(h):
    h = h.lstrip('#')
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))

def mix(a, b, t):
    t = max(0.0, min(1.0, t))
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))

def ramp(stops, t):
    """Sample a list of colours at t in 0..1."""
    t = max(0.0, min(1.0, t))
    x = t * (len(stops) - 1)
    i = min(int(x), len(stops) - 2)
    return mix(stops[i], stops[i + 1], x - i)

def pal(hexes):
    return [hexc(x) for x in hexes]

def quant(stops, t):
    """Crisp pixel-art palette lookup (snaps to the limited palette)."""
    t = max(0.0, min(1.0, t))
    idx = min(len(stops) - 1, int(round(t * (len(stops) - 1))))
    return stops[idx]

def noise(x, y, seed=0):
    n = (x * 374761393 + y * 668265263 + seed * 2147483647) & 0xFFFFFFFF
    n = (n ^ (n >> 13)) * 1274126177 & 0xFFFFFFFF
    return ((n ^ (n >> 16)) & 0xFFFF) / 65535.0

# ----------------------------------------------------------------- faces --
# Box-UV faces of a cube (dx, dy, dz) at (u, v), as ModelBox lays them out.
# Each face: name -> (x, y, w, h). "side" faces run top (row 0) to bottom.

def faces(u, v, dx, dy, dz):
    return {
        'top': (u + dz, v, dx, dz),
        'bottom': (u + dz + dx, v, dx, dz),
        'east': (u, v + dz, dz, dy),          # x-min side
        'front': (u + dz, v + dz, dx, dy),    # z-min (the face's side)
        'west': (u + dz + dx, v + dz, dz, dy),  # x-max side
        'back': (u + dz + dx + dz, v + dz, dx, dy),
    }

class Paint:
    """What a painter gets: the face, pixel position in it, and its size."""
    def __init__(self, face, x, y, w, h, frame=0, frames=1, cube=None):
        self.face, self.x, self.y, self.w, self.h = face, x, y, w, h
        self.frame, self.frames, self.cube = frame, frames, cube

    @property
    def fx(self):  # 0..1 across
        return (self.x + 0.5) / self.w

    @property
    def fy(self):  # 0..1 down
        return (self.y + 0.5) / self.h

    @property
    def edge(self):
        return self.x == 0 or self.y == 0 or self.x == self.w - 1 or self.y == self.h - 1

# --------------------------------------------------------------- palettes --

GOLD = pal(('4a2c04', '87540b', 'c98c16', 'f2c94c', 'fff2ad'))
IRON = pal(('1b2029', '394252', '66748a', '9fb0c7', 'dce6f2'))
RUBY = pal(('3d0410', '8e0b24', 'd9234a', 'ff7f9a', 'ffd6e0'))
SAPPHIRE = pal(('071a4a', '1446a8', '3d8cff', '99ccff', 'e6f4ff'))
EMERALD = pal(('053a20', '0b7a3e', '23c46a', '88f5b4', 'd9ffea'))
WHITE = pal(('6f7e96', '9aa9c2', 'cdd7e6', 'eef3fa', 'ffffff'))
BLACK = pal(('0a0a10', '1a1c26', '2d3042', '484c66', '6d7291'))
RED = pal(('380408', '7a0e16', 'c42129', 'f25546', 'ff9e8a'))
WOOD = pal(('2b170a', '542e14', '854c22', 'b5733b', 'd99e62'))
IVORY = pal(('4f4335', '8c7a62', 'c9b89b', 'ebe0c7', 'fff9eb'))

# --------------------------------------------------------------- painters --
# A painter is f(p: Paint) -> (r, g, b, a) or None for transparent.

def shaded(stops, seed=1, grain=0.05, outline=0.45, top_light=0.18, crisp=True):
    """Crisp pixel-art material: top-lit shading, 1px darker outline, subtle texture."""
    def f(p):
        if p.face == 'top':
            t = 0.85
        elif p.face == 'bottom':
            t = 0.18
        else:
            t = 0.88 - 0.58 * p.fy
        if grain:
            t += (noise(p.x, p.y, seed) - 0.5) * grain * 2
        c = quant(stops, t) if crisp else ramp(stops, t)
        if p.edge and outline:
            c = mix(c, stops[0], outline)
        if p.y == 0 and p.face not in ('top', 'bottom') and top_light:
            c = mix(c, stops[-1], top_light)
        return c + (255,)
    return f

def solid(c):
    c = hexc(c) if isinstance(c, str) else c
    return lambda p: c + (255,)

def engraved_gold(seed=3):
    """Engraved royal gold with 1px dark bronze outline, top-lit rim, and filigree."""
    def f(p):
        if p.face == 'top':
            c = GOLD[3] if not p.edge else GOLD[2]
            if (p.x + p.y) % 4 == 0:
                c = GOLD[4]
            return c + (255,)
        if p.face == 'bottom':
            return (GOLD[0] if p.edge else GOLD[1]) + (255,)
        # Vertical 3px+ band: top specular rim, engraved middle row, dark bronze base
        if p.h >= 3:
            if p.y == 0:
                c = GOLD[4] if (p.x % 2 == 0) else GOLD[3]
            elif p.y == p.h - 1:
                c = GOLD[0] if (p.x == 0 or p.x == p.w - 1) else GOLD[1]
            else:
                # Filigree scroll / diamond engraving on interior band
                pat = (p.x + p.y) % 4
                if pat == 0:
                    c = GOLD[1]  # recessed engraved groove
                elif pat == 1:
                    c = GOLD[4]  # raised bright bevel
                elif pat == 2:
                    c = GOLD[3]
                else:
                    c = GOLD[2]
            if p.x == 0 or p.x == p.w - 1:
                c = mix(c, GOLD[0], 0.55)
        else:
            # Prongs / small gold details
            t = 0.9 - 0.5 * p.fy
            c = quant(GOLD, t)
            if p.y == 0:
                c = GOLD[4]
            elif p.edge:
                c = mix(c, GOLD[0], 0.4)
        return c + (255,)
    return f

def gem(stops):
    """Faceted jewel with crisp dark setting and bright top-left specular pixel."""
    def f(p):
        if p.x == 0 and p.y == 0:
            return (255, 255, 255, 255)
        if p.w >= 2 and p.h >= 2:
            if p.x == p.w - 1 and p.y == p.h - 1:
                return stops[0] + (255,)
            if p.x == 0 or p.y == 0:
                return stops[3] + (255,)
            return stops[2] + (255,)
        return stops[3 if p.face in ('top', 'front') else 2] + (255,)
    return f

def angel_feather(col_idx, total_cols, seed=5):
    """Layered angel wing feathers: scalloped coverts over long primaries with
    soft blue-grey cast shadows and crisp central feather shafts."""
    # Soft ivory-white to cool blue-grey shadow palette
    P = pal(('586985', '7c8fab', 'a4b4cf', 'cfd9eb', 'eef3fa', 'ffffff'))
    def f(p):
        if p.face == 'top':
            return P[5] + (255,)
        if p.face == 'bottom':
            return P[1] + (255,)
        if p.face in ('east', 'west'):
            return (P[3] if p.fy < 0.45 else P[2]) + (255,)

        # Covert boundary curves slightly lower on inner wing columns
        covert_end = max(2, int(round(p.h * (0.42 - 0.06 * (col_idx / max(total_cols - 1, 1))))))
        # Scallop arch for each covert feather (3px wide column: center lower than edges)
        scallop = covert_end + (1 if p.x == 1 else 0)

        if p.y < scallop:
            # Upper covert feather layer (bright top-lit white)
            if p.y == 0:
                c = P[5]
            elif p.y == scallop - 1:
                c = P[2] if p.x == 1 else P[1]  # soft blue-grey covert rim
            elif p.x == 1:
                c = P[5] if p.y <= 1 else P[4]
            else:
                c = P[4] if p.y <= 1 else P[3]
            return c + (255,)

        if p.y == scallop:
            # Soft blue-grey cast shadow cast by coverts onto primaries
            c = P[1] if p.x != 1 else P[2]
            return c + (255,)

        # Primary feather vane below coverts
        rel = (p.y - scallop) / max(1, p.h - 1 - scallop)
        if p.y == p.h - 1:
            # Tapered feather tip with soft blue-grey outline
            if p.x == 0 and col_idx >= 3:
                return P[1] + (255,)
            c = P[0] if p.x == 1 else P[1]
            return c + (255,)

        if p.x == 1:
            # Crisp central quill shaft (brighter near top, cools at tip)
            c = P[5] if rel < 0.45 else (P[4] if rel < 0.8 else P[3])
        else:
            # Feather barbs with subtle diagonal notch rhythm
            notch = ((p.y + (0 if p.x == 0 else 1)) % 3 == 0)
            if rel > 0.72:
                c = P[1] if notch else P[2]
            elif rel > 0.35:
                c = P[2] if notch else P[3]
            else:
                c = P[3] if notch else P[4]
        return c + (255,)
    return f

def dragon_membrane(col_idx, total_cols):
    """Dragon wing: bony finger struts on peak columns + veined plum-violet membrane."""
    MEM = pal(('14051c', '290b3b', '4b1569', '732499', 'a248c9'))
    VEIN = hexc('12031a')
    BONE = pal(('120d17', '2e2436', '544761', '877896', 'bfb3cc'))
    is_finger = (col_idx % 2 == 0)  # tall scallop peaks carry bony finger struts

    def f(p):
        if p.face in ('top', 'bottom'):
            return BONE[2] + (255,)
        if p.face in ('east', 'west'):
            return MEM[1] + (255,)

        # Bony finger strut running down the right/outer edge of peak columns
        if is_finger and p.x == 0:
            knuckle = (p.y % 4 == 0)
            if p.y == p.h - 1:
                return BONE[0] + (255,)
            c = BONE[4] if knuckle else (BONE[3] if p.y < p.h * 0.4 else BONE[2])
            return c + (255,)

        # Dark 1px outline at bottom scallop edge
        if p.y == p.h - 1:
            return MEM[0] + (255,)

        # Membrane base shading: warmer highlight near top bone, darker toward scallop
        t = 0.85 - 0.65 * p.fy
        c = quant(MEM, t)

        # Organic branching veins radiating downward & diagonally from finger joints
        if (p.y - p.x * 2) % 5 == 0 and p.y > 1:
            c = mix(c, VEIN, 0.72)
        elif (p.y + p.x) % 7 == 0 and p.y > 3:
            c = mix(c, VEIN, 0.45)

        # Shadow right beside the bony finger
        if is_finger and p.x == 1:
            c = mix(c, MEM[0], 0.35)
        if p.y == 0:
            c = mix(c, MEM[0], 0.45)  # under-bone crease shadow
        return c + (255,)
    return f

def butterfly_forewing():
    """Clean, symmetrical 11x10 pixel-art butterfly forewing with crisp veins and ringed eyespot."""
    OUTLINE = hexc('180d26')
    VEIN = hexc('25133d')
    INDIGO = hexc('391c78')
    VIOLET = hexc('6e2ee0')
    AZURE = hexc('2e86ff')
    CYAN = hexc('57e6ff')
    AMBER = hexc('ffbe2e')
    CREAM = hexc('fff7d6')

    # Hand-crafted 11x10 pixel grid (x=0 outer tip, x=10 body root; y=0 top, y=9 bottom)
    # Mirrored automatically for the left wing via cube mirror=True.
    GRID = [
        "OOOOOOOOOOO",
        "OVVVVVIIIIO",
        "WVVCVVVVIIO",
        "OVCEEEVVIIO",
        "OVCEAEVVIIO",
        "WVCEGEVVIIO",
        "OVCEEEVVVVO",
        "OVVAAAVVAAO",
        "WVAAAAVAAAO",
        "OOOOOOOOOOO",
    ]
    LUT = {
        'O': OUTLINE,
        'V': VIOLET,
        'I': INDIGO,
        'A': AZURE,
        'C': CYAN,
        'E': VEIN,
        'G': AMBER,
        'W': CREAM,
    }
    def f(p):
        if p.face in ('top', 'bottom', 'east', 'west'):
            return OUTLINE + (255,)
        x = min(p.x, 10)
        y = min(p.y, 9)
        ch = GRID[y][x]
        # Crisp ringed eyespot centered at (4, 4)
        if (x, y) == (4, 4):
            return OUTLINE + (255,)
        if (x, y) == (3, 3):
            return CREAM + (255,)  # eyespot specular glint
        if (x, y) in ((4, 3), (5, 3), (3, 4), (5, 4), (3, 5), (4, 5), (5, 5)):
            return AMBER + (255,)
        if (x, y) in ((2, 3), (2, 4), (2, 5), (6, 3), (6, 4), (6, 5),
                      (3, 2), (4, 2), (5, 2), (3, 6), (4, 6), (5, 6)):
            return VEIN + (255,)
        # Diagonal main vein toward body root
        if y == 5 and x in (7, 8, 9):
            return VEIN + (255,)
        if y == 2 and x in (7, 8, 9):
            return AZURE + (255,)
        return LUT[ch] + (255,)
    return f

def butterfly_hindwing():
    """Clean, symmetrical 7x7 pixel-art butterfly hindwing with matching eyespot."""
    OUTLINE = hexc('180d26')
    VEIN = hexc('25133d')
    AZURE = hexc('2673e6')
    TEAL = hexc('29c7d9')
    AMBER = hexc('ffbe2e')
    CREAM = hexc('fff7d6')

    def f(p):
        if p.face in ('top', 'bottom', 'east', 'west'):
            return OUTLINE + (255,)
        x, y = p.x, p.y
        # 1px outline with pearl marginal dots on outer edge
        if x == 0 and y in (2, 4):
            return CREAM + (255,)
        if p.edge:
            return OUTLINE + (255,)
        # Eyespot at (3, 3)
        if (x, y) == (3, 3):
            return OUTLINE + (255,)
        if (x, y) == (2, 2):
            return CREAM + (255,)
        if (x, y) in ((3, 2), (4, 2), (2, 3), (4, 3), (2, 4), (3, 4), (4, 4)):
            return AMBER + (255,)
        # Vein line
        if x == 5 and y in (2, 3, 4):
            return VEIN + (255,)
        return (TEAL if y <= 2 else AZURE) + (255,)
    return f

def glow(stops, seed=13):
    def f(p):
        t = 0.65 + 0.35 * math.sin((p.x + p.y) * 0.9 + seed)
        c = quant(stops, t)
        if p.edge:
            c = mix(c, stops[-1], 0.35)
        return c + (255,)
    return f

def faced(default, **overrides):
    """Per-face painters: overrides by face name."""
    def f(p):
        g = overrides.get(p.face, default)
        return g(p)
    return f

# ----------------------------------------------------------------- models --

class Part:
    def __init__(self, model, name, attach='root', parent=None, pivot=(0, 0, 0),
                 rotation=(0, 0, 0), scale=1.0, glow=False, pulse=False, only_in=None):
        self.model, self.name = model, name
        self.d = {'name': name, 'pivot': list(pivot), 'rotation': list(rotation), 'cubes': []}
        if parent:
            self.d['parent'] = parent
        else:
            self.d['attach'] = attach
        if scale != 1.0:
            self.d['scale'] = scale
        if glow:
            self.d['glow'] = True
        if pulse:
            self.d['pulse'] = True
        if only_in:
            self.d['only_in'] = only_in

    def box(self, origin, size, paint, inflate=0.0, mirror=False):
        size = [int(s) for s in size]
        u, v = self.model.alloc(size)
        cube = {'uv': [u, v], 'origin': list(origin), 'size': size}
        if inflate:
            cube['inflate'] = inflate
        if mirror:
            cube['mirror'] = True
        self.d['cubes'].append(cube)
        self.model.jobs.append((u, v, size, paint))
        return self

class Model:
    def __init__(self, id, name, slot, texture=True, frames=1, fps=0.0, tex_size=128):
        self.id, self.name, self.slot = id, name, slot
        self.parts, self.clips, self.jobs = [], {}, []
        self.texture = f'{id}.png' if texture is True else texture
        self.frames, self.fps = frames, fps
        self.shelf = [0, 0, 0]  # x, y, row height
        self.limit = tex_size

    def alloc(self, size):
        dx, dy, dz = size
        w, h = 2 * (dx + dz), dz + dy
        x, y, rh = self.shelf
        if x + w > self.limit:
            x, y, rh = 0, y + rh, 0
        if y + h > self.limit:
            raise SystemExit(f'{self.id}: texture full')
        self.shelf = [x + w, y, max(rh, h)]
        return x, y

    def part(self, name, **kw):
        p = Part(self, name, **kw)
        self.parts.append(p)
        return p

    def clip(self, name, length, tracks, loop=True):
        self.clips[name] = {'length': length, 'loop': loop, 'tracks': tracks}

    def frame_size(self):
        x, y, rh = self.shelf
        width = max((u + 2 * (s[0] + s[2]) for u, v, s, _ in self.jobs), default=0)
        return [width, y + rh]

    def save(self):
        d = {'id': self.id, 'name': self.name, 'slot': self.slot,
             'parts': [p.d for p in self.parts], 'clips': self.clips}
        if self.texture:
            d['texture'] = self.texture
        if self.frames > 1:
            fw, fh = self.frame_size()
            d.update(frames=self.frames, frame_size=[fw, fh], fps=self.fps)
        with open(os.path.join(OUT, self.id + '.json'), 'w') as f:
            json.dump(d, f, indent=1)
            f.write('\n')
        if self.texture and self.jobs:
            self.paint()

    def paint(self):
        fw, fh = self.frame_size()
        across = max(1, 128 // max(fw, 1))
        W = fw * min(self.frames, across) if self.frames > 1 else fw
        H = fh * math.ceil(self.frames / across) if self.frames > 1 else fh
        if W > 128 or H > 128:
            raise SystemExit(f'{self.id}: {self.frames} frames of {fw}x{fh} do not fit 128')
        img = Image.new('RGBA', (max(W, 1), max(H, 1)), (0, 0, 0, 0))
        px = img.load()
        for frame in range(self.frames):
            ox, oy = (frame % across) * fw, (frame // across) * fh
            for u, v, size, paint in self.jobs:
                for face, (x0, y0, w, h) in faces(u, v, *size).items():
                    for y in range(h):
                        for x in range(w):
                            c = paint(Paint(face, x, y, w, h, frame, self.frames, size))
                            if c is not None:
                                px[ox + x0 + x, oy + y0 + y] = c
        img.save(os.path.join(OUT, self.texture))

def k(t, *xyz):
    return [round(t, 3), [round(float(a), 2) for a in xyz]]

ALL = []
def model(*a, **kw):
    m = Model(*a, **kw)
    ALL.append(m)
    return m

# ================================================================== HATS ===

# 1. Crown — engraved gold with faceted gems
m = model('crown', 'Crown', 'hat')
c = m.part('crown', attach='head', pivot=(0, -7, 0))
metal = engraved_gold()
c.box((-5, -3, -5), (10, 3, 1), metal)   # front band
c.box((-5, -3, 4), (10, 3, 1), metal)    # back band
c.box((-5, -3, -4), (1, 3, 8), metal)    # sides
c.box((4, -3, -4), (1, 3, 8), metal)
for x, z in [(-5, -5), (4, -5), (-5, 4), (4, 4), (-0.5, -5), (-0.5, 4), (-5, -0.5), (4, -0.5)]:
    tall = 3 if (x, z) == (-0.5, -5) else 2
    c.box((x, -3 - tall, z), (1, tall, 1), metal)
g = m.part('gems', parent='crown', pivot=(0, 0, 0), glow=True)
g.box((-1, -2.5, -5.6), (2, 2, 1), gem(RUBY))
g.box((-3.6, -2, -5.4), (1, 1, 1), gem(SAPPHIRE))
g.box((2.6, -2, -5.4), (1, 1, 1), gem(EMERALD))
g.box((-0.5, -6.2, -5.2), (1, 1, 1), gem(SAPPHIRE))
m.clip('idle', 4.0, {'gems': {'position': [k(0, 0, 0, 0), k(2, 0, -0.15, 0), k(4, 0, 0, 0)]}})

# 2. Halo
m = model('halo', 'Halo', 'hat')
h = m.part('halo', attach='head', pivot=(0, -12.5, 0), glow=True, pulse=True)
halo_pal = pal(('e6a82e', 'ffd659', 'fff0a6', 'ffffff'))
def halo_paint(p):
    if p.face == 'top':
        return halo_pal[3 if not p.edge else 2] + (255,)
    if p.face == 'bottom':
        return halo_pal[0] + (255,)
    return halo_pal[2 if (p.x % 2 == 0) else 1] + (255,)
h.box((-3, 0, -5), (6, 1, 1), halo_paint)
h.box((-3, 0, 4), (6, 1, 1), halo_paint)
h.box((-5, 0, -3), (1, 1, 6), halo_paint)
h.box((4, 0, -3), (1, 1, 6), halo_paint)
for x, z in [(-4, -4), (3, -4), (-4, 3), (3, 3)]:
    h.box((x, 0, z), (1, 1, 1), halo_paint)
m.clip('idle', 4.0, {'halo': {
    'position': [k(0, 0, 0, 0), k(2, 0, -0.8, 0), k(4, 0, 0, 0)],
    'rotation': [k(0, 4, 0, -3), k(1, 0, 0, 0), k(2, -4, 0, 3), k(3, 0, 0, 0), k(4, 4, 0, -3)],
}})

# 3. Headphones
m = model('headphones', 'Headphones', 'hat')
band = shaded(BLACK, 17, grain=0.03, outline=0.45)
def cup_face(p):
    # Glowing synthwave concentric ring on outer earcup
    if p.edge:
        return hexc('141221') + (255,)
    if p.x in (1, p.w - 2) and p.y in (1, p.h - 2):
        return hexc('ff7ae0') + (255,)
    return hexc('9438ff') + (255,)
cup_paint = faced(shaded(BLACK, 19, grain=0.04, outline=0.5), east=cup_face, west=cup_face)
hp = m.part('band', attach='head', pivot=(0, -8, 0))
hp.box((-5, -1.5, -1), (10, 1, 2), band)
hp.box((-5.5, -1, -1), (1, 4, 2), shaded(IRON, 21, outline=0.4))
hp.box((4.5, -1, -1), (1, 4, 2), shaded(IRON, 22, outline=0.4))
cups = m.part('cups', parent='band', pivot=(0, 0, 0), pulse=True)
cups.box((-6.5, 2, -2), (2, 4, 4), cup_paint)
cups.box((4.5, 2, -2), (2, 4, 4), cup_paint)
m.clip('idle', 1.0, {})

# 4. Top Hat
m = model('top_hat', 'Top Hat', 'hat')
th = m.part('hat', attach='head', pivot=(0, -8, 0), rotation=(0, 0, -6))
def velvet(p):
    c = shaded(BLACK, 23, grain=0.03, outline=0.45)(p)
    if p.face == 'front' and p.x == 2 and not p.edge:
        c = mix(c[:3], BLACK[4], 0.55) + (255,)  # crisp vertical silk sheen
    return c
def hat_ribbon(p):
    c = shaded(RED, 29, grain=0.03, outline=0.45)(p)
    if p.face == 'front' and p.x in (3, 4):
        return (GOLD[4] if p.y == 0 else GOLD[2]) + (255,)  # gold buckle
    return c
th.box((-6, -1, -6), (12, 1, 12), velvet)
th.box((-4, -10, -4), (8, 9, 8), velvet)
th.box((-4, -3, -4), (8, 2, 8), hat_ribbon, inflate=0.2)
m.clip('idle', 1.0, {})

# 5. Devil Horns
m = model('horns', 'Devil Horns', 'hat')
HORN_PAL = pal(('240304', '5e0a0a', 'a81d18', 'e64a24', 'ff8c42'))
def horn_ridged(p):
    c = shaded(HORN_PAL, 31, grain=0.03, outline=0.45)(p)
    if p.face not in ('top', 'bottom') and p.y % 2 == 1 and not p.edge:
        c = mix(c[:3], HORN_PAL[0], 0.35) + (255,)
    return c
tip = glow(pal(('ff7b1a', 'ffb347', 'fff2b2')))
for side, x in (('r', -3), ('l', 3)):
    s = -1 if side == 'r' else 1
    base = m.part(f'horn_{side}', attach='head', pivot=(x, -8, -1), rotation=(-10, 0, 20 * s))
    base.box((-1, -2, -1), (2, 2, 2), horn_ridged)
    mid = m.part(f'mid_{side}', parent=f'horn_{side}', pivot=(0, -2, 0), rotation=(-20, 0, 15 * s), scale=0.8)
    mid.box((-1, -2, -1), (2, 2, 2), horn_ridged)
    end = m.part(f'tip_{side}', parent=f'mid_{side}', pivot=(0, -2, 0), rotation=(-25, 0, 10 * s), scale=0.7, glow=True)
    end.box((-0.5, -2, -0.5), (1, 2, 1), tip)
m.clip('idle', 1.0, {})

# 6. Cat Ears
m = model('cat_ears', 'Cat Ears', 'hat')
fur = shaded(pal(('181621', '322e42', '534d6b', '7c7599')), 37, grain=0.04, outline=0.45)
pink_ear = shaded(pal(('9e4460', 'd96f8f', 'ffa8c2', 'ffd6e3')), 39, grain=0.03, outline=0.35)
inner = faced(fur, front=pink_ear)
for side, x in (('r', -3.5), ('l', 3.5)):
    ear = m.part(f'ear_{side}', attach='head', pivot=(x, -8, -1), rotation=(0, 0, 12 if side == 'l' else -12))
    ear.box((-1.5, -1, -0.5), (3, 1, 1), inner)
    ear.box((-1, -2, -0.5), (2, 1, 1), inner)
    ear.box((-0.5, -3, -0.5), (1, 1, 1), fur)
m.clip('idle', 5.0, {
    'ear_r': {'rotation': [k(0, 0, 0, 0), k(3.6, 0, 0, 0), k(3.75, 0, 0, -14), k(3.9, 0, 0, 0), k(5, 0, 0, 0)]},
    'ear_l': {'rotation': [k(0, 0, 0, 0), k(1.6, 0, 0, 0), k(1.75, 0, 0, 14), k(1.9, 0, 0, 0), k(5, 0, 0, 0)]},
})

# --- NEW HATS (added at the end of Hat slot) ---

# 7. Viking Helmet
m = model('viking_helmet', 'Viking Helmet', 'hat')
vh = m.part('helm', attach='head', pivot=(0, -7.5, 0))
def riveted_iron(p):
    c = shaded(IRON, 141, grain=0.04, outline=0.5)(p)
    if p.face in ('front', 'back', 'east', 'west') and p.y == 1 and p.x % 3 == 1:
        c = IRON[4] + (255,)  # bright rivet stud
    return c
vh.box((-4.5, -4, -4.5), (9, 4, 9), riveted_iron)          # iron dome
vh.box((-5, -1, -5), (10, 2, 10), engraved_gold(143))      # gold brow rim
vh.box((-1, -4.5, -4.8), (2, 4, 1), engraved_gold(145))    # center crest bar
vh.box((-0.5, 0.5, -5.2), (1, 2, 1), shaded(IRON, 147))    # nasal guard
horn_ivory = shaded(IVORY, 149, grain=0.04, outline=0.45)
horn_tip = shaded(pal(('1a1410', '3b2e24', '5c493b')), 151, outline=0.4)
for side, x in (('r', -5), ('l', 5)):
    s = -1 if side == 'r' else 1
    hb = m.part(f'vhorn_{side}', parent='helm', pivot=(x, -2.5, 0), rotation=(0, 0, 62 * s))
    hb.box((-1, -3, -1), (2, 3, 2), horn_ivory)
    hm = m.part(f'vhorn_mid_{side}', parent=f'vhorn_{side}', pivot=(0, -3, 0), rotation=(0, 0, -28 * s), scale=0.82)
    hm.box((-1, -3, -1), (2, 3, 2), horn_ivory)
    ht = m.part(f'vhorn_tip_{side}', parent=f'vhorn_mid_{side}', pivot=(0, -3, 0), rotation=(0, 0, -24 * s), scale=0.72)
    ht.box((-0.5, -2.5, -0.5), (1, 3, 1), horn_tip)
m.clip('idle', 1.0, {})

# 8. Wizard Hat
m = model('wizard_hat', 'Wizard Hat', 'hat')
WIZ = pal(('120b2e', '241759', '3b278c', '5a40bd', '826ae0'))
def starry_cloth(seed=157):
    def f(p):
        c = shaded(WIZ, seed, grain=0.04, outline=0.45)(p)
        if not p.edge and p.face not in ('bottom',) and noise(p.x, p.y, seed + 5) > 0.91:
            return GOLD[4] + (255,)
        return c
    return f
wz = m.part('brim', attach='head', pivot=(0, -8, 0), rotation=(-4, 0, -4))
wz.box((-6, -1, -6), (12, 1, 12), starry_cloth(157))
wz.box((-4, -4, -4), (8, 3, 8), starry_cloth(159))
wz.box((-4, -2, -4), (8, 1, 8), engraved_gold(161), inflate=0.25)  # gold ribbon
t1 = m.part('cone1', parent='brim', pivot=(0, -4, 0), rotation=(10, 0, -8))
t1.box((-3, -4, -3), (6, 4, 6), starry_cloth(163))
t2 = m.part('cone2', parent='cone1', pivot=(0, -4, 0), rotation=(16, 0, -12))
t2.box((-2, -4, -2), (4, 4, 4), starry_cloth(165))
t3 = m.part('tip', parent='cone2', pivot=(0, -4, 0), rotation=(22, 0, -14))
t3.box((-1, -3, -1), (2, 3, 2), starry_cloth(167))
m.clip('idle', 3.6, {
    'cone2': {'rotation': [k(0, 0, 0, -2), k(1.8, 3, 0, 2), k(3.6, 0, 0, -2)]},
    'tip': {'rotation': [k(0, 0, 0, -3), k(1.8, 5, 0, 3), k(3.6, 0, 0, -3)]},
})

# 9. Flower Crown
m = model('flower_crown', 'Flower Crown', 'hat')
LEAF = pal(('0e3b17', '1e692c', '389e44', '6bd46e'))
ROSE = pal(('70122c', 'c42b52', 'ff6b90', 'ffc2d1'))
DAISY = pal(('8a8f9e', 'd8dfeb', 'ffffff', 'fff2a6'))
SUN = pal(('8a4e08', 'd98d14', 'ffd23f', 'fff4b8'))
SKY = pal(('144482', '2b78cc', '66b8ff', 'cce8ff'))
def blossom(petal_pal, center=GOLD[3]):
    def f(p):
        if p.w >= 2 and p.h >= 2 and p.face == 'front':
            if p.x == 0 and p.y == 0:
                return petal_pal[3] + (255,)
            if p.x == 1 and p.y == 1:
                return center + (255,)
            return petal_pal[2] + (255,)
        return shaded(petal_pal, 173, outline=0.35)(p)
    return f
fc = m.part('wreath', attach='head', pivot=(0, -7, 0))
leaf = shaded(LEAF, 171, grain=0.06, outline=0.45)
fc.box((-5, -2, -5), (10, 2, 1), leaf)
fc.box((-5, -2, 4), (10, 2, 1), leaf)
fc.box((-5, -2, -4), (1, 2, 8), leaf)
fc.box((4, -2, -4), (1, 2, 8), leaf)
fl = m.part('flowers', parent='wreath', pivot=(0, 0, 0))
fl.box((-4.5, -3, -5.6), (2, 2, 1), blossom(ROSE))
fl.box((-1, -3.2, -5.7), (2, 2, 1), blossom(SUN, hexc('8a4e08')))
fl.box((2.5, -3, -5.6), (2, 2, 1), blossom(SKY))
fl.box((-5.6, -2.8, -1.5), (1, 2, 2), blossom(DAISY))
fl.box((4.6, -2.8, -1.5), (1, 2, 2), blossom(ROSE))
fl.box((-1, -2.8, 4.6), (2, 2, 1), blossom(DAISY))
m.clip('idle', 4.0, {'wreath': {'rotation': [k(0, 0, 0, -1), k(2, 0, 0, 1), k(4, 0, 0, -1)]}})

# 10. Bunny Ears
m = model('bunny_ears', 'Bunny Ears', 'hat')
BUNNY_FUR = pal(('8c8694', 'c4bec9', 'ebe6f0', 'ffffff'))
BUNNY_PINK = pal(('b35b77', 'e685a3', 'ffb8cf', 'ffe0eb'))
bfur = shaded(BUNNY_FUR, 181, grain=0.03, outline=0.4)
binner = faced(bfur, front=shaded(BUNNY_PINK, 183, grain=0.03, outline=0.3))
for side, x, bend in (('r', -2.5, 16), ('l', 2.5, 34)):
    s = -1 if side == 'r' else 1
    ear = m.part(f'bear_{side}', attach='head', pivot=(x, -8, -0.5), rotation=(-6, 0, 8 * s))
    ear.box((-1, -4, -0.5), (2, 4, 1), binner)
    tip = m.part(f'btip_{side}', parent=f'bear_{side}', pivot=(0, -4, 0), rotation=(bend, 0, 6 * s))
    tip.box((-1, -3, -0.5), (2, 3, 1), binner)
    tip.box((-0.5, -4, -0.5), (1, 1, 1), bfur)
m.clip('idle', 3.2, {
    'bear_r': {'rotation': [k(0, 0, 0, 0), k(1.6, 4, 0, -4), k(3.2, 0, 0, 0)]},
    'bear_l': {'rotation': [k(0, 0, 0, 0), k(1.6, -3, 0, 5), k(3.2, 0, 0, 0)]},
    'btip_l': {'rotation': [k(0, 0, 0, 0), k(0.8, 12, 0, 4), k(1.6, 0, 0, 0), k(2.4, 8, 0, -2), k(3.2, 0, 0, 0)]},
})

# 11. Chef Kiss — floating pixel sticker badge with bursting hearts & gold sparkles
m = model('chef_kiss', 'Chef Kiss', 'hat')
CK_LUT = {
    '.': None,
    'O': hexc('26130d'),
    'W': hexc('fffdf5'),
    'S': hexc('f7c194'),
    'M': hexc('de9466'),
    'D': hexc('a8603c'),
    'R': hexc('ff2e55'),
    'H': hexc('ff8aa0'),
    'G': hexc('ffd645'),
}
CK_GRID = [
    "....G..RR..G....",
    "...RRRHRR.RRR...",
    "...RRRRRRRRRR...",
    "....RR.RR.RR....",
    "..G..OO..OO..G..",
    "....OWWWWWWO....",
    "...OWOSSOOWWO...",
    "..OWOSSMSSOOWO..",
    "..OWOSDMSSOOWO..",
    "..OWOSSMSSOOWO..",
    "...OWSSSSSOWO...",
    "...OWSSSSMOWO...",
    "....OWWWWWWWO...",
    ".....OOOOOOO....",
]
def chef_kiss_paint(p):
    if p.face in ('top', 'bottom', 'east', 'west'):
        return hexc('fffdf5') + (255,)
    gx = min(p.x, 15)
    gy = min(p.y, 13)
    c = CK_LUT[CK_GRID[gy][gx]]
    return None if c is None else c + (255,)
ck = m.part('sticker', attach='head', pivot=(0, -13.5, -1), scale=0.65, glow=True, pulse=True)
ck.box((-8, -7, -0.5), (16, 14, 1), chef_kiss_paint)
m.clip('idle', 2.4, {'sticker': {
    'position': [k(0, 0, 0, 0), k(1.2, 0, -1.0, 0), k(2.4, 0, 0, 0)],
    'rotation': [k(0, 0, 0, -6), k(1.2, 0, 0, 6), k(2.4, 0, 0, -6)],
}})

# ================================================================== BACK ===

def shaped_wing(m, name, side, pivot, spread, lift, heights, edge_paint, col_paint_fn, arch=0.45, glow_=False):
    """A wing reaching out to the player's right (side -1) or left (+1):
    an arched leading edge with columns hanging under it, longer toward
    the tip."""
    p = m.part(name, attach='body', pivot=pivot, rotation=(0, -spread * side, -lift * side), glow=glow_)
    n = len(heights)
    for i, h in enumerate(heights):
        x = i * 3 if side > 0 else -(i + 1) * 3
        top = -i * arch * (1.6 - i / n)
        p.box((x, top - 2, -0.5), (3, 2, 2), edge_paint, mirror=side > 0)
        p.box((x, top, 0), (3, h, 1), col_paint_fn(i, n), mirror=side > 0)
    return p

# 1. Angel Wings — layered coverts over primaries with soft blue-grey shadow
m = model('angel_wings', 'Angel Wings', 'back')
angel_edge = shaded(pal(('687994', '9aaac4', 'd4deed', 'f0f5fc', 'ffffff')), 211, grain=0.03, outline=0.35)
angel = [6, 8, 9, 11, 12, 13, 14, 14, 12]
shaped_wing(m, 'wing_r', -1, (-1.5, 2, 2.5), 28, 18, angel, angel_edge, lambda i, n: angel_feather(i, n, 5 + i))
shaped_wing(m, 'wing_l', 1, (1.5, 2, 2.5), 28, 18, angel, angel_edge, lambda i, n: angel_feather(i, n, 5 + i))
m.clip('idle', 3.0, {
    'wing_r': {'rotation': [k(0, 0, 0, -6), k(1.5, 0, 16, 8), k(3, 0, 0, -6)]},
    'wing_l': {'rotation': [k(0, 0, 0, 6), k(1.5, 0, -16, -8), k(3, 0, 0, 6)]},
})
m.clip('move', 3.0, {
    'wing_r': {'rotation': [k(0, 0, -6, -14), k(0.75, 0, 28, 14), k(1.5, 0, -6, -14), k(2.25, 0, 28, 14), k(3, 0, -6, -14)]},
    'wing_l': {'rotation': [k(0, 0, 6, 14), k(0.75, 0, -28, -14), k(1.5, 0, 6, 14), k(2.25, 0, -28, -14), k(3, 0, 6, 14)]},
})

# 2. Dragon Wings — veined membranes & bony fingers
m = model('dragon_wings', 'Dragon Wings', 'back')
def dragon_bone_edge(p):
    B = pal(('120d17', '2e2436', '544761', '877896', 'bfb3cc'))
    c = shaded(B, 41, grain=0.04, outline=0.5)(p)
    if p.face in ('front', 'back', 'top') and p.x == 0:
        c = B[4] + (255,)  # knuckle ridge highlight
    return c
scallop = [9, 7, 12, 9, 15, 11, 17, 12, 18]
shaped_wing(m, 'wing_r', -1, (-1.5, 2, 2.5), 30, 22, scallop, dragon_bone_edge, dragon_membrane, arch=0.7)
shaped_wing(m, 'wing_l', 1, (1.5, 2, 2.5), 30, 22, scallop, dragon_bone_edge, dragon_membrane, arch=0.7)
for side, name in ((-1, 'wing_r'), (1, 'wing_l')):
    claw = m.part(name + '_claw', parent=name, pivot=(-27 if side < 0 else 27, -5.5, 0), glow=True)
    claw.box((-0.5, -3, -0.5), (1, 3, 1), glow(pal(('a838ff', 'e09bff', 'ffffff'))))
m.clip('idle', 4.0, {
    'wing_r': {'rotation': [k(0, 0, 0, 0), k(2, 0, 10, 8), k(4, 0, 0, 0)]},
    'wing_l': {'rotation': [k(0, 0, 0, 0), k(2, 0, -10, -8), k(4, 0, 0, 0)]},
})
m.clip('move', 4.0, {
    'wing_r': {'rotation': [k(0, 0, -5, -15), k(1, 0, 25, 15), k(2, 0, -5, -15), k(3, 0, 25, 15), k(4, 0, -5, -15)]},
    'wing_l': {'rotation': [k(0, 0, 5, 15), k(1, 0, -25, -15), k(2, 0, 5, 15), k(3, 0, -25, -15), k(4, 0, 5, 15)]},
})

# 3. Butterfly Wings — symmetrical pattern with crisp ringed eyespots
m = model('butterfly_wings', 'Butterfly Wings', 'back')
bf_fore = butterfly_forewing()
bf_hind = butterfly_hindwing()
for side, name, x in ((-1, 'wing_r', -1), (1, 'wing_l', 1)):
    up = m.part(name, attach='body', pivot=(x, 3, 2.5), rotation=(0, 30 * -side, 0))
    ux = -11 if side < 0 else 0
    up.box((ux, -9, 0), (11, 10, 1), bf_fore, mirror=side > 0)
    lo = m.part(name + '_low', parent=name, pivot=(0, 1, 0), rotation=(0, 0, -15 * side))
    lx = -7 if side < 0 else 0
    lo.box((lx, 0, 0), (7, 7, 1), bf_hind, mirror=side > 0)
m.clip('idle', 1.2, {
    'wing_r': {'rotation': [k(0, 0, 0, 0), k(0.6, 0, 35, 0), k(1.2, 0, 0, 0)]},
    'wing_l': {'rotation': [k(0, 0, 0, 0), k(0.6, 0, -35, 0), k(1.2, 0, 0, 0)]},
})

# 4. Jetpack
def flame(p):
    t = p.fy
    flick = (p.frame + p.x) % 3
    c = quant(pal(('fff7c2', 'ffd04a', 'ff7a1a', 'c42a0a')), t + 0.12 * flick)
    if p.fy > 0.55 + 0.15 * ((p.x + p.frame) % 2) and p.face not in ('top',):
        return None
    return c + (255,)

m = model('jetpack', 'Jetpack', 'back', frames=4, fps=12)
def jp_hull(p):
    c = shaded(IRON, 53, grain=0.04, outline=0.5)(p)
    if p.face == 'back' and p.x in (2, 3) and p.y in (3, 4):
        return (hexc('47e6ff') if (p.x, p.y) == (2, 3) else hexc('144a66')) + (255,)  # gauge
    return c
accent = shaded(RED, 59, grain=0.03, outline=0.45)
jp = m.part('pack', attach='body', pivot=(0, 1, 2))
jp.box((-3, 0, 0), (6, 8, 3), jp_hull)
jp.box((-3, 1, 0), (6, 1, 3), accent, inflate=0.1)
for x in (-4.5, 1.5):
    jp.box((x, 4, 0.5), (3, 6, 2), shaded(IRON, 55, grain=0.04, outline=0.5))
    jp.box((x + 0.5, 10, 1), (2, 1, 1), accent)
fl = m.part('flames', parent='pack', pivot=(0, 11, 1.5), glow=True)
for x in (-4, 2):
    fl.box((x, 0, -0.5), (2, 4, 1), flame)
m.clip('idle', 0.3, {'flames': {'position': [k(0, 0, 0, 0), k(0.15, 0, 0.3, 0), k(0.3, 0, 0, 0)]}})

# --- NEW BACK COSMETICS (added at the end of Back slot) ---

# 5. Twin Katanas
m = model('katana_pair', 'Twin Katanas', 'back')
scabbard = shaded(BLACK, 221, grain=0.03, outline=0.5)
def tsuka_wrap(p):
    # Diamond silk cord wrap on katana hilt
    c = hexc('a81828') if (p.x + p.y) % 2 == 0 else hexc('1c1926')
    if p.face in ('top', 'bottom'):
        return GOLD[2] + (255,)
    return c + (255,)
for side, rot_z, z_off in (('r', 36, 0.0), ('l', -36, 0.8)):
    kpart = m.part(f'katana_{side}', attach='body', pivot=(0, 5.5, 2.6 + z_off), rotation=(0, 0, rot_z))
    kpart.box((-0.5, -7, -0.5), (1, 16, 1), scabbard)         # lacquered scabbard
    kpart.box((-0.5, 8.5, -0.5), (1, 1, 1), engraved_gold(223), inflate=0.1)  # kojiri end-cap
    kpart.box((-1.5, -8, -1.5), (3, 1, 3), engraved_gold(225)) # gold tsuba guard
    kpart.box((-0.5, -13, -0.5), (1, 5, 1), tsuka_wrap)        # wrapped hilt
    kpart.box((-0.5, -14, -0.5), (1, 1, 1), engraved_gold(227))# gold pommel
m.clip('idle', 1.0, {})

# 6. Electric Guitar
m = model('guitar', 'Electric Guitar', 'back')
SUNBURST = pal(('3b080a', '8c1414', 'd9341e', 'f78a25', 'ffe07a'))
def guitar_body(p):
    if p.face in ('east', 'west', 'top', 'bottom'):
        return SUNBURST[0] + (255,)
    # Sunburst gradient from bright center to dark edge
    d = math.hypot((p.fx - 0.5) * 1.4, (p.fy - 0.55) * 1.3)
    c = quant(SUNBURST, 1.0 - d)
    if p.edge:
        return SUNBURST[0] + (255,)
    # Cream pickguard on lower-left + dark pickup bars
    if p.face == 'back':
        if p.x in (1, 2) and p.y in (3, 4, 5):
            return IVORY[4] + (255,)
        if p.x in (2, 3, 4) and p.y in (2, 5):
            return BLACK[0] + (255,)
    return c + (255,)
def fretboard(p):
    c = shaded(WOOD, 231, grain=0.04, outline=0.4)(p)
    if p.face == 'back' and p.y % 2 == 0:
        return IRON[4] + (255,)  # silver frets
    return c
gt = m.part('guitar', attach='body', pivot=(0, 6, 2.8), rotation=(0, 0, -34))
gt.box((-3, 0, -0.5), (6, 7, 1), guitar_body)             # main body
gt.box((-4, 1, -0.5), (1, 5, 1), shaded(SUNBURST, 233))   # left horn/bout
gt.box((3, 2, -0.5), (1, 4, 1), shaded(SUNBURST, 235))    # right bout
gt.box((-1, -9, -0.5), (2, 9, 1), fretboard)              # neck
gt.box((-1.5, -12, -0.5), (3, 3, 1), shaded(BLACK, 237))  # headstock
gt.box((-2, -11.5, -0.5), (1, 2, 1), engraved_gold(239))  # tuning pegs
m.clip('idle', 1.0, {})

# 7. Fairy Wings
m = model('fairy_wings', 'Fairy Wings', 'back')
def fairy_paint(upper=True):
    EDGE = hexc('d4f5ff')
    GOLD_V = hexc('ffe680')
    def f(p):
        if p.face in ('top', 'bottom', 'east', 'west'):
            return EDGE + (255,)
        if p.edge:
            return EDGE + (255,)
        # Luminous pastel teal -> lavender -> rose gradient with gold filigree veins
        t = p.fx * 0.55 + p.fy * 0.45
        c = ramp(pal(('6bf2e8', '8fd3ff', 'c49eff', 'ff9ee0')) if upper
                 else pal(('99f7e0', 'b0c4ff', 'f0a6ff')), t)
        if (p.x + p.y * 2) % 5 == 0 and p.y > 0 and p.y < p.h - 1:
            c = mix(c, GOLD_V, 0.7)
        return c + (255,)
    return f
for side, name, x in ((-1, 'wing_r', -1), (1, 'wing_l', 1)):
    up = m.part(name, attach='body', pivot=(x, 2.5, 2.5), rotation=(0, 26 * -side, -12 * side), glow=True)
    ux = -10 if side < 0 else 0
    up.box((ux, -8, 0), (10, 9, 1), fairy_paint(True), mirror=side > 0)
    lo = m.part(name + '_low', parent=name, pivot=(0, 1, 0), rotation=(0, 0, -18 * side), glow=True)
    lx = -6 if side < 0 else 0
    lo.box((lx, 0, 0), (6, 6, 1), fairy_paint(False), mirror=side > 0)
m.clip('idle', 0.8, {
    'wing_r': {'rotation': [k(0, 0, 0, 0), k(0.4, 0, 28, 6), k(0.8, 0, 0, 0)]},
    'wing_l': {'rotation': [k(0, 0, 0, 0), k(0.4, 0, -28, -6), k(0.8, 0, 0, 0)]},
})
m.clip('move', 0.5, {
    'wing_r': {'rotation': [k(0, 0, -4, -4), k(0.25, 0, 38, 10), k(0.5, 0, -4, -4)]},
    'wing_l': {'rotation': [k(0, 0, 4, 4), k(0.25, 0, -38, -10), k(0.5, 0, 4, 4)]},
})

# 8. Rocket Boosters — twin crimson & gold retro-futuristic thrusters with roaring flames
m = model('rocket_boosters', 'Rocket Boosters', 'back', frames=4, fps=14)
def booster_hull(p):
    c = shaded(RED, 243, grain=0.04, outline=0.5)(p)
    if p.face in ('front', 'back', 'east', 'west'):
        # Riveted brass straps + yellow-black hazard stripe near nozzle
        if p.y in (1, 5):
            return (GOLD[4] if p.x % 2 == 0 else GOLD[2]) + (255,)
        if p.y == 7:
            return (GOLD[3] if (p.x + p.y) % 2 == 0 else BLACK[0]) + (255,)
    return c
rb = m.part('boosters', attach='body', pivot=(0, 1, 2.2))
rb.box((-2.5, 2.5, 0), (5, 4, 2), shaded(IRON, 245, outline=0.5))  # central harness bridge
for x in (-4.5, 1.5):
    rb.box((x, 1, 0), (3, 8, 3), booster_hull)                     # crimson rocket tank
    rb.box((x + 0.5, -1, 0.5), (2, 2, 2), engraved_gold(247))      # brass nose cone
    rb.box((x + 0.5, 9, 0.5), (2, 1, 2), shaded(IRON, 249, outline=0.5))  # thruster bell
rfl = m.part('rflames', parent='boosters', pivot=(0, 10, 1.5), glow=True, pulse=True)
for x in (-4, 2):
    rfl.box((x, 0, -1), (2, 5, 2), flame)
m.clip('idle', 0.28, {'rflames': {'position': [k(0, 0, 0, 0), k(0.14, 0, 0.5, 0), k(0.28, 0, 0, 0)]}})
m.clip('move', 0.22, {
    'boosters': {'rotation': [k(0, -10, 0, 0), k(0.11, -14, 0, 0), k(0.22, -10, 0, 0)]},
    'rflames': {'position': [k(0, 0, 0.2, 0), k(0.11, 0, 1.0, 0), k(0.22, 0, 0.2, 0)]},
})

# ================================================================= CAPES ===
# 20x32 at half scale: twice the vanilla cape's detail, smooth 8-frame loops.
# Each frame is 42x33; 3 across x 3 down = 126x99 (fits inside 128x128).

def cape(id, name, painter, frames=8, fps=8):
    m = model(id, name, 'cape', frames=frames, fps=fps)
    p = m.part('cape', attach='body', pivot=(0, 0, 2), rotation=(0, 0, 0), scale=0.5)
    p.box((-10, 0, 0), (20, 32, 1), painter)
    m.clip('idle', 4.0, {'cape': {'rotation': [k(0, -6, 0, 0), k(2, -9, 0, 1), k(4, -6, 0, 0)]}})
    m.clip('move', 1.0, {'cape': {'rotation': [k(0, -32, 0, -2), k(0.5, -42, 0, 2), k(1, -32, 0, -2)]}})
    return m

# 1. Aurora Cape — seamless cyclic curtains, vertical light pillars, starfield & mountain hem
def aurora(p):
    if p.face in ('top', 'bottom', 'east', 'west'):
        return hexc('081026') + (255,)
    ph = p.frame / p.frames * math.tau
    sky = ramp(pal(('040714', '091330', '122552', '1b366b')), p.fy)

    # Dark mountain / pine ridge silhouette at the bottom hem
    ridge = 28 - int(2.2 * math.sin(p.fx * math.pi * 2.5 + 0.6) + 1.2 * math.cos(p.fx * math.pi * 5.0))
    if p.y >= ridge:
        c = hexc('050917') if p.y > ridge else hexc('132445')
        if p.edge:
            c = hexc('223d6b')
        return c + (255,)

    # Two flowing aurora ribbons with vertical light-pillar striations
    w1 = 0.34 + 0.10 * math.sin(p.fx * math.tau + ph) + 0.04 * math.cos(p.fx * math.tau * 2 - ph)
    w2 = 0.56 + 0.09 * math.sin(p.fx * math.tau * 1.5 - ph + 1.4)
    # Softly taller upward than downward like real aurora curtains
    d1 = (p.fy - w1) * (1.2 if p.fy > w1 else 0.7)
    d2 = (p.fy - w2) * (1.3 if p.fy > w2 else 0.75)
    b1 = math.exp(-(d1 * d1) / 0.011)
    b2 = math.exp(-(d2 * d2) / 0.013) * 0.75
    pillar = 0.78 + 0.22 * math.sin(p.x * 1.4 + ph)

    # 100% cyclic palette (no wrap seam!)
    cyc1 = 0.5 + 0.5 * math.sin(p.fx * math.tau + ph)
    cyc2 = 0.5 + 0.5 * math.cos(p.fx * math.tau - ph)
    col1 = ramp(pal(('2cff9c', '26d9ff', '7d5cff', 'f25cc8')), cyc1)
    col2 = ramp(pal(('26d9ff', '47ffa6', '9e6bff')), cyc2)

    c = mix(sky, col1, min(1.0, b1 * pillar * 1.15))
    c = mix(c, col2, min(0.85, b2 * pillar))

    # Crisp twinkling stars in the darker sky
    st = noise(p.x, p.y, 61)
    if st > 0.955 and (b1 + b2) < 0.35 and p.y < ridge - 2:
        tw = 0.5 + 0.5 * math.sin(ph + st * 40.0)
        c = mix(c, (235, 246, 255), 0.45 + 0.55 * tw)

    # Crisp 1px embroidered border + bright corner stars
    if p.edge:
        if (p.x in (0, p.w - 1)) and (p.y in (0, p.h - 1)):
            c = hexc('7efce0')
        else:
            c = mix(c, hexc('070d1f'), 0.6)
    return c + (255,)

# 2. Ember Cape — cracked volcanic basalt mantle + living rising flames & seamless sparks
def ember(p):
    if p.face in ('top', 'bottom', 'east', 'west'):
        return hexc('1c0504') + (255,)
    ph = p.frame / p.frames
    ang = ph * math.tau

    # Undulating flame height rising smoothly upward across 8 frames
    tongue = (0.12 * math.sin(p.fx * math.tau * 2.0 + ang)
              + 0.07 * math.cos(p.fx * math.tau * 3.0 - ang)
              + 0.05 * math.sin(p.fy * 8.0 + ang))
    heat = (p.fy - 0.15) * 1.18 + tongue

    if heat < 0.18:
        # Upper volcanic obsidian-basalt mantle with pulsing magma fissures
        c = hexc('170607') if (p.x + p.y) % 2 == 0 else hexc('240b0c')
        crack = math.sin(p.x * 0.9 + p.y * 0.7) * math.cos(p.x * 0.5 - p.y * 0.8)
        if crack > 0.68:
            pulse = 0.55 + 0.45 * math.sin(ang + p.x)
            c = mix(c, hexc('ff5a14'), pulse * 0.85)
    else:
        # Layered roaring flames (crimson -> orange -> gold -> white-hot core at bottom)
        f_t = max(0.0, min(1.0, (heat - 0.18) / 0.92))
        c = ramp(pal(('3b0807', '8c140a', 'd9380f', 'ff7e1a', 'ffd447', 'fff7bf')), f_t)

    # Seamlessly rising sparks wrapping cleanly over 8 frames
    for s in range(9):
        sx = 1 + int(noise(s, 1, 71) * (p.w - 2))
        sy = int((noise(s, 2, 71) - ph) % 1.0 * p.h)
        if (p.x, p.y) == (sx, sy) and p.y < 26:
            c = hexc('fff4b8')
        elif (p.x, p.y) == (sx, (sy + 1) % p.h) and p.y < 26:
            c = mix(c, hexc('ff8c24'), 0.65)

    if p.edge:
        c = mix(c, hexc('140302'), 0.55)
        if p.y == p.h - 1 and p.x % 4 == 0:
            c = hexc('ffae33')
    return c + (255,)

# 3. Void Cape — swirling cosmic vortex, rotating spiral arms, parallax stars & arcane trim
def void(p):
    if p.face in ('top', 'bottom', 'east', 'west'):
        return hexc('090414') + (255,)
    ph = p.frame / p.frames * math.tau
    dx = (p.fx - 0.5) * 1.0
    dy = (p.fy - 0.42) * 1.45
    r = math.hypot(dx, dy)
    theta = math.atan2(dy, dx)

    # Deep void nebula backdrop
    c = ramp(pal(('1c093d', '110526', '070212')), min(1.0, r * 1.6))

    # 3-arm logarithmic spiral vortex rotating smoothly across 8 frames
    spiral = math.sin(theta * 3.0 - r * 14.0 - ph)
    arm = max(0.0, spiral) * math.exp(-((r - 0.24) ** 2) / 0.045)
    c = mix(c, hexc('8d3dff'), min(1.0, arm * 0.95))
    if spiral > 0.72 and 0.08 < r < 0.44:
        c = mix(c, hexc('e0aaff'), 0.55)

    # Glowing singularity core
    if r < 0.14:
        core_t = 1.0 - r / 0.14
        c = mix(c, ramp(pal(('7b2cbf', 'c77dff', 'ffffff')), core_t), 0.92)

    # Twinkling starfield outside the core
    tw = noise(p.x, p.y, 83)
    if tw > 0.945 and r > 0.20:
        br = 0.45 + 0.55 * math.sin(ph + tw * 50.0)
        c = mix(c, (240, 232, 255), br)

    # Arcane embroidered 1px lavender-amethyst border with corner gems
    if p.edge:
        if (p.x in (0, p.w - 1)) and (p.y in (0, p.h - 1)):
            c = hexc('f0d4ff')
        elif (p.x + p.y) % 4 == 0:
            c = hexc('9d66ff')
        else:
            c = hexc('2b1354')
    return c + (255,)

cape('cape_aurora', 'Aurora Cape', aurora)
cape('cape_ember', 'Ember Cape', ember)
cape('cape_void', 'Void Cape', void)

# --- NEW CAPES (added at the end of Cape slot) ---

# 4. Tide Cape (Ocean waves & bubbles, smooth 8-frame loop)
def ocean(p):
    if p.face in ('top', 'bottom', 'east', 'west'):
        return hexc('061e36') + (255,)
    ph = p.frame / p.frames
    ang = ph * math.tau
    c = ramp(pal(('051a38', '0b3d6e', '14759e', '2bc4c9')), 1.0 - p.fy * 0.85)
    # Three layered rolling wave crests with sunlit seafoam
    for row, amp, freq, shift in ((0.28, 0.05, 2.0, 0.0), (0.54, 0.06, 2.0, 2.1), (0.78, 0.05, 3.0, 4.2)):
        wy = row + amp * math.sin(p.fx * math.tau * freq + ang + shift)
        dist = p.fy - wy
        if -0.04 < dist < 0.03:
            c = hexc('e8fcff') if dist < 0.0 else hexc('7ef0f5')
        elif 0.03 <= dist < 0.12:
            c = mix(c, hexc('0a325c'), 0.45)
    # Rising shimmering bubbles
    for s in range(7):
        bx = 1 + int(noise(s, 3, 241) * (p.w - 2))
        by = int((noise(s, 4, 241) - ph) % 1.0 * p.h)
        if (p.x, p.y) == (bx, by):
            c = hexc('d4fbff')
    if p.edge:
        c = hexc('80f2ff') if (p.x in (0, p.w - 1) and p.y in (0, p.h - 1)) else mix(c, hexc('041429'), 0.55)
    return c + (255,)

# 5. Sakura Cape (Blossom branch + drifting petals, smooth 8-frame loop)
def sakura(p):
    if p.face in ('top', 'bottom', 'east', 'west'):
        return hexc('291024') + (255,)
    ph = p.frame / p.frames
    c = ramp(pal(('260f26', '592048', 'a84574', 'f08fb3', 'ffd1e3')), p.fy)
    # Stylized dark-bark branch sweeping from top-right
    bx = p.w - 1 - p.x
    if p.y <= 11:
        by = 3 + int(bx * 0.42)
        if abs(p.y - by) <= 0 and bx < 13:
            c = hexc('2e141c')
        elif abs(p.y - by) == 1 and bx in (2, 3, 6, 7, 10, 11):
            c = hexc('ffbfd6') if (p.x + p.y) % 2 == 0 else hexc('ff85b3')
    # Drifting sakura petals wrapping seamlessly across 8 frames
    for s in range(10):
        px0 = (noise(s, 5, 251) + ph * 0.5) % 1.0
        py0 = (noise(s, 6, 251) + ph) % 1.0
        sx = 1 + int(px0 * (p.w - 2))
        sy = int(py0 * p.h)
        if (p.x, p.y) == (sx, sy):
            c = hexc('ffe6f0') if s % 2 == 0 else hexc('ff9ec2')
    if p.edge:
        c = hexc('ffd6e8') if (p.x in (0, p.w - 1) and p.y in (0, p.h - 1)) else mix(c, hexc('210b1c'), 0.55)
    return c + (255,)

cape('cape_ocean', 'Tide Cape', ocean)
cape('cape_sakura', 'Sakura Cape', sakura)

# ================================================================== PETS ===
# At the player's right shoulder (x -), bobbing.

# 1. Slime — glossy jelly highlight, big expressive eyes, rosy cheeks & happy smile
m = model('pet_slime', 'Slime', 'pet')
SLIME_PAL = pal(('164715', '2b7a27', '55bd44', '8ce66c', 'c9ffa8'))
def slime_paint(p):
    c = shaded(SLIME_PAL, 89, grain=0.04, outline=0.5)(p)
    if p.face == 'top' and (p.x, p.y) in ((1, 1), (2, 1), (1, 2)):
        return SLIME_PAL[4] + (255,)  # glossy top sheen
    if p.face == 'front':
        if (p.x, p.y) == (1, 1):
            return (240, 255, 235, 255)  # jelly highlight dot
        # Expressive eyes (1x2 each) with bright upper glint
        if (p.x, p.y) in ((1, 2), (4, 2)):
            return (255, 255, 255, 255)
        if (p.x, p.y) in ((1, 3), (4, 3)):
            return (18, 28, 20, 255)
        # Cute rosy cheeks + happy smile
        if (p.x, p.y) in ((1, 4), (4, 4)):
            return hexc('ff8fb3') + (255,)
        if (p.x, p.y) in ((2, 4), (3, 4)):
            return hexc('123812') + (255,)
    return c
sl = m.part('slime', attach='root', pivot=(-12, -2, 2))
sl.box((-3, -6, -3), (6, 6, 6), slime_paint)
core = m.part('core', parent='slime', pivot=(0, -3, 0), scale=0.6)
core.box((-1.5, -1.5, -1.5), (3, 3, 3), shaded(SLIME_PAL[:3], 97, outline=0.0))
m.clip('idle', 1.0, {'slime': {
    'position': [k(0, 0, 0, 0), k(0.35, 0, -2.5, 0), k(0.6, 0, 0, 0), k(1, 0, 0, 0)],
    'rotation': [k(0, 0, 0, 0), k(0.35, -6, 0, 0), k(0.6, 4, 0, 0), k(1, 0, 0, 0)],
}})

# 2. Ghost — adorable big eyes with glints, lavender blush & cute "o" mouth
m = model('pet_ghost', 'Ghost', 'pet')
GHOST_PAL = pal(('7f8fb8', 'b4c0de', 'dde5f7', 'f5f8ff', 'ffffff'))
def ghost_paint(p):
    c = shaded(GHOST_PAL, 101, grain=0.03, outline=0.35)(p)
    if p.face == 'front':
        # Big glossy dark-violet eyes (x=1, x=4, y=2..3)
        if (p.x, p.y) in ((1, 2), (4, 2)):
            return (255, 255, 255, 255)
        if (p.x, p.y) in ((1, 3), (4, 3)):
            return hexc('1d1638') + (255,)
        # Rosy lavender blush + cute little "o" mouth
        if (p.x, p.y) in ((0, 4), (5, 4)):
            return hexc('ffb0d4') + (255,)
        if (p.x, p.y) in ((2, 4), (3, 4)):
            return hexc('33265c') + (255,)
    return c
gh = m.part('ghost', attach='root', pivot=(-12, -4, 2), glow=True)
gh.box((-3, -7, -3), (6, 7, 6), ghost_paint)
for i, x in enumerate((-3, -1, 1)):
    gh.box((x, 0, -3), (2, 2 if i != 1 else 1, 6), shaded(GHOST_PAL, 103 + i, outline=0.3))
m.clip('idle', 3.0, {'ghost': {
    'position': [k(0, 0, 0, 0), k(1.5, 0, -1.5, 0), k(3, 0, 0, 0)],
    'rotation': [k(0, 0, -8, 4), k(1.5, 0, 8, -4), k(3, 0, -8, 4)],
}})

# 3. Bee — expressive wide-set eyes with cyan glints, rosy cheeks & cheerful smile
m = model('pet_bee', 'Bee', 'pet')
BEE_GOLD = pal(('382405', '9c6c0b', 'e0a619', 'ffd447', 'fff0a6'))
def bee_paint(p):
    if p.face == 'front':
        c = shaded(BEE_GOLD, 107, grain=0.03, outline=0.4)(p)
        if (p.x, p.y) in ((0, 1), (4, 1)):
            return hexc('9ef0ff') + (255,)  # bright eye glint
        if (p.x, p.y) in ((0, 2), (4, 2)):
            return hexc('1c140a') + (255,)  # dark pupil
        if (p.x, p.y) in ((1, 2), (3, 2)):
            return hexc('ff94a8') + (255,)  # cute blush
        if (p.x, p.y) == (2, 2):
            return hexc('382405') + (255,)  # little smile
        return c
    band = (p.x if p.face in ('east', 'west', 'top', 'bottom') else p.y) % 3 == 0
    if band:
        c = hexc('261a0a') if not p.edge else hexc('140d04')
    else:
        c = quant(BEE_GOLD, 0.9 - 0.45 * p.fy)
        if p.edge:
            c = mix(c, BEE_GOLD[0], 0.45)
    return c + (255,)
bee = m.part('bee', attach='root', pivot=(-12, -4, 2))
bee.box((-2.5, -4, -3), (5, 4, 6), bee_paint)
bee.box((-0.5, -2.5, 3), (1, 1, 1), solid('2a1d08'))
bee.box((-2, -6, -3), (1, 2, 1), solid('2a1d08'))
bee.box((1, -6, -3), (1, 2, 1), solid('2a1d08'))
glass = lambda p: (230, 245, 255, 255) if not p.edge else (145, 185, 225, 255)
for side, x in (('r', -1), ('l', 1)):
    w = m.part(f'wing_{side}', parent='bee', pivot=(x, -4, 0), glow=True)
    w.box((-1.5 if side == 'r' else -0.5, -0.5, -1), (2, 1, 3), glass)
m.clip('idle', 2.0, {
    'bee': {'position': [k(0, 0, 0, 0), k(0.5, 1, -1, 0), k(1, 0, -2, 0), k(1.5, -1, -1, 0), k(2, 0, 0, 0)]},
    'wing_r': {'rotation': [k(0, 0, 0, -30), k(0.05, 0, 0, 20), k(0.1, 0, 0, -30)]},
    'wing_l': {'rotation': [k(0, 0, 0, 30), k(0.05, 0, 0, -20), k(0.1, 0, 0, 30)]},
})

# --- NEW PETS (added at the end of Pet slot) ---

# 4. Mini Dragon — crimson & gold shoulder dragon with flapping wings and wagging tail
m = model('pet_dragon', 'Mini Dragon', 'pet')
DRAG = pal(('380814', '751328', 'bd243d', 'eb4d55', 'ff8c82'))
BELLY = pal(('7a4c12', 'c48a2b', 'f2c45a', 'fff0b3'))
def drag_head(p):
    c = shaded(DRAG, 261, grain=0.04, outline=0.45)(p)
    if p.face == 'front':
        if (p.x, p.y) in ((0, 1), (3, 1)):
            return GOLD[4] + (255,)  # fierce bright golden eyes
        if (p.x, p.y) in ((1, 1), (2, 1)):
            return DRAG[1] + (255,)
    return c
dr = m.part('dragon', attach='root', pivot=(-12, -4, 2))
dr.box((-2, -3, -2), (4, 3, 5), faced(shaded(DRAG, 263, outline=0.45), bottom=shaded(BELLY, 265)))
dr.box((-2, -6, -5), (4, 4, 4), drag_head)                 # head
dr.box((-1.5, -4, -7), (3, 2, 2), shaded(DRAG, 267))       # snout
dr.box((-2, -7.5, -3), (1, 2, 1), shaded(IVORY, 269))      # right horn
dr.box((1, -7.5, -3), (1, 2, 1), shaded(IVORY, 271))       # left horn
for side, x in (('r', -2), ('l', 2)):
    dw = m.part(f'dwing_{side}', parent='dragon', pivot=(x, -2.5, 0))
    dw.box((-4 if side == 'r' else 0, -1, -1), (4, 1, 3), shaded(pal(('290814', '5c1326', 'a62640')), 273), mirror=(side == 'l'))
dt = m.part('dtail', parent='dragon', pivot=(0, -1.5, 3))
dt.box((-1, -0.5, 0), (2, 1, 4), shaded(DRAG, 275))
dt.box((-0.5, -1, 3.5), (1, 2, 1), engraved_gold(277))
m.clip('idle', 1.6, {
    'dragon': {'position': [k(0, 0, 0, 0), k(0.8, 0, -1.8, 0), k(1.6, 0, 0, 0)]},
    'dwing_r': {'rotation': [k(0, 0, 0, -25), k(0.4, 0, 0, 30), k(0.8, 0, 0, -25), k(1.2, 0, 0, 30), k(1.6, 0, 0, -25)]},
    'dwing_l': {'rotation': [k(0, 0, 0, 25), k(0.4, 0, 0, -30), k(0.8, 0, 0, 25), k(1.2, 0, 0, -30), k(1.6, 0, 0, 25)]},
    'dtail': {'rotation': [k(0, 0, -14, 0), k(0.8, 0, 14, 0), k(1.6, 0, -14, 0)]},
})

# 5. Axolotl — pastel pink axolotl with feathery magenta gills & wide happy smile
m = model('pet_axolotl', 'Axolotl', 'pet')
AXO = pal(('994d6e', 'd47ca0', 'f5a9c7', 'ffcce0', 'ffe8f2'))
GILL = pal(('6b143b', 'b52666', 'f04f97', 'ff94c4'))
def axo_face(p):
    c = shaded(AXO, 281, grain=0.03, outline=0.4)(p)
    if p.face == 'front':
        # Big cute glossy dark eyes + wide happy smile
        if (p.x, p.y) in ((1, 1), (4, 1)):
            return (255, 255, 255, 255)
        if (p.x, p.y) in ((1, 2), (4, 2)):
            return hexc('1c1221') + (255,)
        if (p.x, p.y) in ((2, 3), (3, 3)):
            return hexc('7a284c') + (255,)
        if (p.x, p.y) in ((0, 2), (5, 2)):
            return hexc('ff80b3') + (255,)  # rosy blush
    return c
ax = m.part('axolotl', attach='root', pivot=(-12, -4, 2))
ax.box((-3, -4, -4), (6, 4, 4), axo_face)                   # wide cute head
ax.box((-2, -3.5, 0), (4, 3, 4), shaded(AXO, 283))          # chubby body
# Feathery gill fronds (3 per side)
for side, x in (('r', -5), ('l', 3)):
    ax.box((x, -4, -2), (2, 1, 1), shaded(GILL, 285))
    ax.box((x, -2.5, -2), (2, 1, 1), shaded(GILL, 287))
    ax.box((x, -1, -2), (2, 1, 1), shaded(GILL, 289))
ax.box((-1, -5, -2), (2, 1, 1), shaded(GILL, 291))          # top gill tuft
atail = m.part('atail', parent='axolotl', pivot=(0, -2, 4))
atail.box((-0.5, -1.5, 0), (1, 3, 4), shaded(GILL, 293))
m.clip('idle', 2.4, {
    'axolotl': {
        'position': [k(0, 0, 0, 0), k(1.2, 0, -1.4, 0), k(2.4, 0, 0, 0)],
        'rotation': [k(0, 0, -6, 0), k(1.2, 0, 6, 0), k(2.4, 0, -6, 0)],
    },
    'atail': {'rotation': [k(0, 0, 22, 0), k(0.6, 0, -22, 0), k(1.2, 0, 22, 0), k(1.8, 0, -22, 0), k(2.4, 0, 22, 0)]},
})

# 6. Robot Drone — hovering white/slate drone with an animated blinking cyan eye!
m = model('pet_drone', 'Robot Drone', 'pet', frames=8, fps=5)
SHELL = pal(('2b3445', '56657d', '95a7bf', 'd8e4f2', 'f5faff'))
def drone_body(p):
    c = shaded(SHELL, 301, grain=0.03, outline=0.45)(p)
    if p.face == 'front':
        # Dark glass visor recess (x=1..4, y=1..3)
        if 1 <= p.x <= 4 and 1 <= p.y <= 3:
            if p.frame == 6:
                # Blink closed: crisp horizontal cyan scan line
                return (hexc('38e8ff') if p.y == 2 else hexc('0b1321')) + (255,)
            if p.frame in (5, 7):
                # Half-blink
                if p.y == 2 and p.x in (2, 3):
                    return hexc('9ef7ff') + (255,)
                return hexc('0b1321') + (255,)
            # Open glowing cyan eye with bright specular pixel
            if (p.x, p.y) == (2, 1):
                return (240, 255, 255, 255)
            if p.x in (2, 3) and p.y in (1, 2):
                return hexc('2ee6ff') + (255,)
            return hexc('0b1321') + (255,)
    return c
drn = m.part('drone', attach='root', pivot=(-12, -4, 2))
drn.box((-3, -5, -3), (6, 5, 6), drone_body)
# Side hover thruster pods
for x in (-4, 3):
    drn.box((x, -3.5, -1.5), (1, 3, 3), shaded(IRON, 303, outline=0.45))
# Top antenna & glowing beacon
ant = m.part('beacon', parent='drone', pivot=(0, -5, 0), glow=True, pulse=True)
ant.box((-0.5, -2, -0.5), (1, 2, 1), shaded(IRON, 305))
ant.box((-0.5, -3, -0.5), (1, 1, 1), solid('47f0ff'))
m.clip('idle', 2.4, {
    'drone': {
        'position': [k(0, 0, 0, 0), k(1.2, 0, -1.6, 0), k(2.4, 0, 0, 0)],
        'rotation': [k(0, 4, -8, 0), k(1.2, -4, 8, 0), k(2.4, 4, -8, 0)],
    },
})

# ================================================================ EMOTES ===
# Bone angles in degrees, vanilla's signs: an arm's x negative swings it
# forward and up; the right arm's z positive lifts it out to the side (the
# left arm's z negative); once raised, swing across the body with y; a leg's
# x negative kicks forward; the head's x positive looks down; root y negative
# is up.

def emote(id, name, length, tracks, loop=True, props=None):
    m = model(id, name, 'emote', texture='props.png' if props else None)
    if props:
        props(m)
    m.clip('emote', length, tracks, loop=loop)
    return m

def cycle(n, *poses):
    """Keys evenly over n seconds for each pose, closing the loop."""
    step = n / len(poses)
    return [k(i * step, *p) for i, p in enumerate(poses)]

def keys(*pairs):
    return [k(t, *p) for t, p in pairs]

def snap_holds(segments, transition=0.05):
    """Build ultra-snappy robot holds: double-keyed plateaus so Catmull-Rom
    locks rock-solid during each hold and snaps sharply between poses."""
    out = []
    for i, (t_start, t_end, pose) in enumerate(segments):
        if i == 0:
            out.append(k(t_start, *pose))
            out.append(k(t_start + 0.02, *pose))
        else:
            out.append(k(t_start, *pose))
            out.append(k(t_start + 0.02, *pose))
        out.append(k(t_end - transition, *pose))
        out.append(k(t_end - transition + 0.01, *pose))
    return out

# 1. Swing (floss-style)
emote('emote_floss', 'Swing', 1.0, {
    'right_arm': {'rotation': cycle(1.0, (20, 0, 35), (-20, 0, -25), (-20, 0, 35), (20, 0, -25))},
    'left_arm': {'rotation': cycle(1.0, (-20, 0, 25), (20, 0, -35), (20, 0, 25), (-20, 0, -35))},
    'root': {'position': cycle(1.0, (1.5, 0, 0), (-1.5, 0, 0), (1.5, 0, 0), (-1.5, 0, 0)),
             'rotation': cycle(1.0, (0, 0, -4), (0, 0, 4), (0, 0, -4), (0, 0, 4))},
    'head': {'rotation': cycle(1.0, (5, 0, 4), (5, 0, -4), (5, 0, 4), (5, 0, -4))},
})

# 2. Dab — face arm cleanly crosses right in front of the face!
emote('emote_dab', 'Dab', 1.8, {
    'head': {'rotation': keys((0, (0, 0, 0)), (0.16, (34, 22, 12)), (1.45, (34, 22, 12)), (1.8, (0, 0, 0)))},
    'right_arm': {'rotation': keys((0, (0, 0, 0)), (0.16, (-118, -50, -14)), (1.45, (-118, -50, -14)), (1.8, (0, 0, 0)))},
    'left_arm': {'rotation': keys((0, (0, 0, 0)), (0.16, (-10, 0, -135)), (1.45, (-10, 0, -135)), (1.8, (0, 0, 0)))},
    'body': {'rotation': keys((0, (0, 0, 0)), (0.16, (8, 14, 0)), (1.45, (8, 14, 0)), (1.8, (0, 0, 0)))},
}, loop=False)

# 3. Strut (griddy-style)
emote('emote_griddy', 'Strut', 0.8, {
    'right_leg': {'rotation': cycle(0.8, (-35, 0, 0), (5, 0, 0), (5, 0, 0), (5, 0, 0))},
    'left_leg': {'rotation': cycle(0.8, (5, 0, 0), (5, 0, 0), (-35, 0, 0), (5, 0, 0))},
    'right_arm': {'rotation': cycle(0.8, (50, 0, 10), (-60, 0, 10), (50, 0, 10), (-60, 0, 10))},
    'left_arm': {'rotation': cycle(0.8, (-60, 0, -10), (50, 0, -10), (-60, 0, -10), (50, 0, -10))},
    'body': {'rotation': cycle(0.8, (18, 0, 0), (14, 0, 0), (18, 0, 0), (14, 0, 0))},
    'head': {'rotation': cycle(0.8, (-10, 0, 0), (-4, 0, 0), (-10, 0, 0), (-4, 0, 0))},
    'root': {'position': cycle(0.8, (0, 0, -1), (0, -1, 0), (0, 0, -1), (0, -1, 0))},
})

# 4. Whoa
emote('emote_woah', 'Whoa', 1.6, {
    'right_arm': {'rotation': keys((0, (-30, 0, -20)), (0.2, (-70, 0, 30)), (0.7, (-70, 0, 30)),
                                   (0.8, (-30, 0, -20)), (1.0, (-50, 0, 45)), (1.5, (-50, 0, 45)))},
    'left_arm': {'rotation': keys((0, (-30, 0, 20)), (0.2, (-50, 0, -45)), (0.7, (-50, 0, -45)),
                                  (0.8, (-30, 0, 20)), (1.0, (-70, 0, -30)), (1.5, (-70, 0, -30)))},
    'body': {'rotation': keys((0, (0, 0, 0)), (0.2, (8, 22, 0)), (0.7, (8, 22, 0)),
                              (0.8, (0, 0, 0)), (1.0, (8, -22, 0)), (1.5, (8, -22, 0)))},
    'head': {'rotation': keys((0, (0, 0, 0)), (0.2, (10, 30, 0)), (0.7, (10, 30, 0)),
                              (0.8, (0, 0, 0)), (1.0, (10, -30, 0)), (1.5, (10, -30, 0)))},
    'root': {'position': keys((0, (0, 0, 0)), (0.2, (0, 1, 0)), (0.7, (0, 1, 0)),
                              (0.8, (0, 0, 0)), (1.0, (0, 1, 0)), (1.5, (0, 1, 0)))},
})

# 5. Robot — ultra-snappy mechanical holds with crisp 0.05s snaps!
emote('emote_robot', 'Robot', 2.4, {
    'right_arm': {'rotation': snap_holds([
        (0.0, 0.6, (-90, 0, 0)),
        (0.6, 1.2, (0, 0, 90)),
        (1.2, 1.8, (-90, -25, 0)),
        (1.8, 2.4, (-175, 0, 10)),
    ])},
    'left_arm': {'rotation': snap_holds([
        (0.0, 0.6, (0, 0, -90)),
        (0.6, 1.2, (-90, 0, 0)),
        (1.2, 1.8, (-175, 0, -10)),
        (1.8, 2.4, (-90, 25, 0)),
    ])},
    'head': {'rotation': snap_holds([
        (0.0, 0.6, (0, 38, 0)),
        (0.6, 1.2, (0, 0, 10)),
        (1.2, 1.8, (0, -38, 0)),
        (1.8, 2.4, (-8, 0, -10)),
    ])},
    'body': {'rotation': snap_holds([
        (0.0, 0.6, (0, 14, 0)),
        (0.6, 1.2, (0, 0, 0)),
        (1.2, 1.8, (0, -14, 0)),
        (1.8, 2.4, (0, 0, 0)),
    ])},
})

# 6. Shuffle
emote('emote_shuffle', 'Shuffle', 0.6, {
    'right_leg': {'rotation': cycle(0.6, (-40, 0, 6), (15, 0, 0))},
    'left_leg': {'rotation': cycle(0.6, (15, 0, 0), (-40, 0, -6))},
    'right_arm': {'rotation': cycle(0.6, (35, 0, 15), (-45, 0, 15))},
    'left_arm': {'rotation': cycle(0.6, (-45, 0, -15), (35, 0, -15))},
    'root': {'position': cycle(0.6, (1.5, -1, 0), (-1.5, 0, 0), (-1.5, -1, 0), (1.5, 0, 0)),
             'rotation': cycle(0.6, (0, 12, 0), (0, -12, 0))},
})

# 7. Loser
emote('emote_take_l', 'Loser', 1.0, {
    'right_arm': {'rotation': cycle(1.0, (-140, -30, 0), (-136, -28, 0))},
    'left_arm': {'rotation': cycle(1.0, (0, 0, -35), (0, 0, -30))},
    'right_leg': {'rotation': cycle(1.0, (0, 0, 25), (0, 0, 0), (0, 0, 0), (0, 0, 0))},
    'left_leg': {'rotation': cycle(1.0, (0, 0, 0), (0, 0, 0), (0, 0, -25), (0, 0, 0))},
    'head': {'rotation': cycle(1.0, (-10, 10, 0), (-6, -10, 0))},
    'root': {'position': cycle(1.0, (-1, -1.5, 0), (0, 0, 0), (1, -1.5, 0), (0, 0, 0))},
})

# 8. Slow Clap
emote('emote_slow_clap', 'Slow Clap', 1.2, {
    'right_arm': {'rotation': keys((0, (-65, 0, 18)), (0.5, (-65, 0, 18)), (0.6, (-68, 0, -12)),
                                   (0.7, (-65, 0, 14)), (1.2, (-65, 0, 18)))},
    'left_arm': {'rotation': keys((0, (-65, 0, -18)), (0.5, (-65, 0, -18)), (0.6, (-68, 0, 12)),
                                  (0.7, (-65, 0, -14)), (1.2, (-65, 0, -18)))},
    'body': {'rotation': cycle(1.2, (-6, 0, 0), (-6, 0, 0))},
    'head': {'rotation': keys((0, (-8, 12, 0)), (0.6, (-2, 12, 0)), (1.2, (-8, 12, 0)))},
})

# 9. Sip
def tea_props(m):
    porcelain = shaded(WHITE, 131, outline=0.35)
    cup = m.part('cup', attach='right_arm', pivot=(-1, 10.5, -1), only_in='emote')
    cup.box((-1.5, -3, -1.5), (3, 3, 3), faced(porcelain, top=solid('6b3b1c')))
    cup.box((-1.5, -2.5, -1.5), (3, 1, 3), shaded(SAPPHIRE, 137, outline=0.0), inflate=0.05)
    cup.box((1.5, -2.5, -0.5), (1, 2, 1), porcelain)
    steam = m.part('steam', parent='cup', pivot=(0, -4, 0), glow=True, only_in='emote', scale=0.6)
    wisp = lambda p: (240, 240, 250, 255) if (p.x + p.y) % 2 == 0 else None
    steam.box((-0.5, -3, 0), (1, 3, 1), wisp)

emote('emote_tea', 'Sip', 3.4, {
    'right_arm': {'rotation': keys((0, (0, 0, 0)), (0.5, (-70, 0, -20)), (1.0, (-108, 0, -28)),
                                   (1.9, (-108, 0, -28)), (2.4, (-70, 0, -20)), (3.4, (-70, 0, -20)))},
    'cup': {'rotation': keys((0, (0, 0, 0)), (0.5, (70, 0, 0)), (1.0, (80, 0, 0)), (1.9, (80, 0, 0)),
                             (2.4, (70, 0, 0)), (3.4, (70, 0, 0)))},
    'steam': {'position': keys((0, (0, 0, 0)), (1.7, (0, -1.5, 0)), (3.4, (0, 0, 0)))},
    'left_arm': {'rotation': keys((0, (0, 0, 0)), (0.5, (-10, 0, -35)), (3.4, (-10, 0, -35)))},
    'head': {'rotation': keys((0, (0, 0, 0)), (1.0, (-18, 0, 0)), (1.9, (-18, 0, 0)), (2.4, (6, 35, 0)),
                              (3.4, (6, 35, 0)))},
}, loop=False, props=tea_props)

# 10. Point & Laugh
emote('emote_laugh', 'Point & Laugh', 0.5, {
    'right_arm': {'rotation': cycle(0.5, (-88, -8, 0), (-84, -8, 0))},
    'left_arm': {'rotation': cycle(0.5, (-30, 0, 30), (-26, 0, 28))},
    'head': {'rotation': cycle(0.5, (-22, 0, 4), (-14, 0, -4))},
    'body': {'rotation': cycle(0.5, (-8, 0, 0), (-3, 0, 0))},
    'root': {'position': cycle(0.5, (0, -1, 0), (0, 0, 0))},
})

# 11. Sit
emote('emote_sit', 'Sit', 6.0, {
    'root': {'position': cycle(6.0, (0, 10, 0), (0, 10, 0))},
    'right_leg': {'rotation': cycle(6.0, (-88, 8, 0), (-88, 8, 0))},
    'left_leg': {'rotation': cycle(6.0, (-88, -8, 0), (-88, -8, 0))},
    'right_arm': {'rotation': cycle(6.0, (35, 0, 12), (35, 0, 12))},
    'left_arm': {'rotation': cycle(6.0, (35, 0, -12), (35, 0, -12))},
    'body': {'rotation': cycle(6.0, (-12, 0, 0), (-12, 0, 0))},
    'head': {'rotation': keys((0, (0, 0, 0)), (1.5, (0, 30, 0)), (3, (5, 0, 0)), (4.5, (0, -30, 0)), (6, (0, 0, 0)))},
})

# 12. Wave
emote('emote_wave', 'Wave', 2.0, {
    'right_arm': {'rotation': keys((0, (0, 0, 0)), (0.25, (-165, 0, 25)), (0.5, (-165, 0, -5)),
                                   (0.75, (-165, 0, 25)), (1.0, (-165, 0, -5)), (1.25, (-165, 0, 25)),
                                   (1.6, (-165, 0, 15)), (2.0, (0, 0, 0)))},
    'head': {'rotation': keys((0, (0, 0, 0)), (0.3, (0, 0, -8)), (1.6, (0, 0, -8)), (2.0, (0, 0, 0)))},
}, loop=False)

# 13. Shrug
emote('emote_shrug', 'Shrug', 1.6, {
    'right_arm': {'rotation': keys((0, (0, 0, 0)), (0.25, (-35, 25, 30)), (1.2, (-35, 25, 30)), (1.6, (0, 0, 0)))},
    'left_arm': {'rotation': keys((0, (0, 0, 0)), (0.25, (-35, -25, -30)), (1.2, (-35, -25, -30)), (1.6, (0, 0, 0)))},
    'head': {'rotation': keys((0, (0, 0, 0)), (0.25, (0, 0, 14)), (1.2, (0, 0, 14)), (1.6, (0, 0, 0)))},
    'root': {'position': keys((0, (0, 0, 0)), (0.25, (0, -1, 0)), (1.2, (0, -1, 0)), (1.6, (0, 0, 0)))},
}, loop=False)

# 14. Hype
emote('emote_hype', 'Hype', 0.8, {
    'right_arm': {'rotation': cycle(0.8, (-175, 0, 15), (-110, 0, 15), (-120, 0, 15), (-110, 0, 15))},
    'left_arm': {'rotation': cycle(0.8, (-120, 0, -15), (-110, 0, -15), (-175, 0, -15), (-110, 0, -15))},
    'root': {'position': cycle(0.8, (0, -3, 0), (0, 0, 0), (0, -3, 0), (0, 0, 0))},
    'right_leg': {'rotation': cycle(0.8, (-10, 0, 8), (0, 0, 0), (-10, 0, 8), (0, 0, 0))},
    'left_leg': {'rotation': cycle(0.8, (-10, 0, -8), (0, 0, 0), (-10, 0, -8), (0, 0, 0))},
    'head': {'rotation': cycle(0.8, (-15, 0, 0), (0, 0, 0), (-15, 0, 0), (0, 0, 0))},
})

# 15. Headspin
spin = [k(t, 180, t / 4.0 * 1440, 0) for t in [i * 0.25 for i in range(17)]]
emote('emote_breakdance', 'Headspin', 4.0, {
    'root': {'position': [k(0, 0, -8, 0), k(4, 0, -8, 0)], 'rotation': spin},
    'right_leg': {'rotation': cycle(4.0, (0, 0, 32), (0, 0, 24), (0, 0, 32), (0, 0, 24))},
    'left_leg': {'rotation': cycle(4.0, (0, 0, -32), (0, 0, -24), (0, 0, -32), (0, 0, -24))},
    'right_arm': {'rotation': cycle(4.0, (0, 0, 80), (0, 0, 70))},
    'left_arm': {'rotation': cycle(4.0, (0, 0, -80), (0, 0, -70))},
}, loop=False)

# --- 5 NEW ORIGINAL TREND-INSPIRED DANCES ---

# 16. Vibe Check: smooth groove bounce with alternating cross-chest arm swoops & head tilt
emote('emote_vibe', 'Vibe Check', 1.2, {
    'right_arm': {'rotation': cycle(1.2, (-80, -35, 10), (-30, 0, 40), (-95, 10, 25), (-40, -15, 15))},
    'left_arm': {'rotation': cycle(1.2, (-40, 15, -15), (-95, -10, -25), (-30, 0, -40), (-80, 35, -10))},
    'body': {'rotation': cycle(1.2, (6, 16, 4), (0, 0, 0), (6, -16, -4), (0, 0, 0))},
    'head': {'rotation': cycle(1.2, (8, -10, 12), (-4, 0, 0), (8, 10, -12), (-4, 0, 0))},
    'right_leg': {'rotation': cycle(1.2, (-14, 0, 6), (0, 0, 0), (8, 0, 0), (0, 0, 0))},
    'left_leg': {'rotation': cycle(1.2, (8, 0, 0), (0, 0, 0), (-14, 0, -6), (0, 0, 0))},
    'root': {'position': cycle(1.2, (-1.2, 1.0, 0), (0, -0.8, 0), (1.2, 1.0, 0), (0, -0.8, 0))},
})

# 17. Two-Step: rhythmic side-step taps with crisp alternating arm pops
emote('emote_twostep', 'Two-Step', 1.0, {
    'right_leg': {'rotation': cycle(1.0, (-22, 0, 18), (0, 0, 0), (0, 0, 0), (0, 0, 0))},
    'left_leg': {'rotation': cycle(1.0, (0, 0, 0), (0, 0, 0), (-22, 0, -18), (0, 0, 0))},
    'right_arm': {'rotation': cycle(1.0, (-105, -25, 15), (-25, 0, 20), (-65, 15, 45), (-25, 0, 20))},
    'left_arm': {'rotation': cycle(1.0, (-65, -15, -45), (-25, 0, -20), (-105, 25, -15), (-25, 0, -20))},
    'body': {'rotation': cycle(1.0, (4, 14, -5), (0, 0, 0), (4, -14, 5), (0, 0, 0))},
    'head': {'rotation': cycle(1.0, (-4, -12, 8), (4, 0, 0), (-4, 12, -8), (4, 0, 0))},
    'root': {'position': cycle(1.0, (-2.0, -1.0, 0), (0, 0.5, 0), (2.0, -1.0, 0), (0, 0.5, 0))},
})

# 18. Moonwalk: smooth gliding heel-toe leg slides with tilted swagger
emote('emote_moonwalk', 'Moonwalk', 1.2, {
    'right_leg': {'rotation': cycle(1.2, (-32, 0, 0), (26, 0, 0))},
    'left_leg': {'rotation': cycle(1.2, (26, 0, 0), (-32, 0, 0))},
    'right_arm': {'rotation': cycle(1.2, (-45, -10, 18), (22, 0, 10))},
    'left_arm': {'rotation': cycle(1.2, (22, 0, -10), (-45, 10, -18))},
    'body': {'rotation': cycle(1.2, (10, -18, 0), (10, -12, 0))},
    'head': {'rotation': cycle(1.2, (12, 18, -10), (4, 14, -6))},
    'root': {'position': cycle(1.2, (0, -0.5, 1.5), (0, 0.4, -1.5))},
})

# 19. Bounce: upbeat double-hop party groove with alternating overhead waves
emote('emote_bounce', 'Bounce', 1.0, {
    'right_arm': {'rotation': cycle(1.0, (-160, 0, 28), (-135, 0, -10), (-155, 0, 32), (-130, 0, -8))},
    'left_arm': {'rotation': cycle(1.0, (-135, 0, 10), (-160, 0, -28), (-130, 0, 8), (-155, 0, -32))},
    'right_leg': {'rotation': cycle(1.0, (-16, 0, 8), (6, 0, 0), (-16, 0, 8), (6, 0, 0))},
    'left_leg': {'rotation': cycle(1.0, (-16, 0, -8), (6, 0, 0), (-16, 0, -8), (6, 0, 0))},
    'body': {'rotation': cycle(1.0, (0, 10, 6), (6, 0, 0), (0, -10, -6), (6, 0, 0))},
    'head': {'rotation': cycle(1.0, (-12, 0, -10), (6, 0, 0), (-12, 0, 10), (6, 0, 0))},
    'root': {'position': cycle(1.0, (0, -2.5, 0), (0, 0.8, 0), (0, -2.5, 0), (0, 0.8, 0))},
})

# 20. Star Spin: flashy 360 twirl into a crisp front-facing drop pose
emote('emote_star_spin', 'Star Spin', 1.8, {
    'root': {
        'rotation': keys((0, (0, 0, 0)), (0.2, (0, 90, 0)), (0.4, (0, 180, 0)),
                         (0.6, (0, 270, 0)), (0.8, (0, 360, 0)), (1.5, (0, 360, 0)), (1.8, (0, 360, 0))),
        'position': keys((0, (0, 0, 0)), (0.4, (0, -2.5, 0)), (0.8, (0, 0, 0)),
                         (0.95, (0, 1.5, 0)), (1.5, (0, 1.5, 0)), (1.8, (0, 0, 0))),
    },
    'right_arm': {'rotation': keys((0, (0, 0, 0)), (0.2, (0, 0, 95)), (0.75, (0, 0, 95)),
                                   (0.95, (-135, 0, 35)), (1.5, (-135, 0, 35)), (1.8, (0, 0, 0)))},
    'left_arm': {'rotation': keys((0, (0, 0, 0)), (0.2, (0, 0, -95)), (0.75, (0, 0, -95)),
                                  (0.95, (-55, 25, -40)), (1.5, (-55, 25, -40)), (1.8, (0, 0, 0)))},
    'head': {'rotation': keys((0, (0, 0, 0)), (0.8, (0, 0, 0)), (0.95, (12, -14, -8)),
                              (1.5, (12, -14, -8)), (1.8, (0, 0, 0)))},
    'body': {'rotation': keys((0, (0, 0, 0)), (0.8, (0, 0, 0)), (0.95, (10, 12, 0)),
                              (1.5, (10, 12, 0)), (1.8, (0, 0, 0)))},
}, loop=False)

# --- 3 NEW TAUNTS ---

# 21. Curtain Bow: theatrical sweeping victory bow
emote('emote_bow', 'Curtain Bow', 2.2, {
    'body': {'rotation': keys((0, (0, 0, 0)), (0.45, (48, 0, 0)), (1.55, (48, 0, 0)), (2.2, (0, 0, 0)))},
    'head': {'rotation': keys((0, (0, 0, 0)), (0.45, (56, 0, 0)), (1.55, (56, 0, 0)), (2.2, (0, 0, 0)))},
    'right_arm': {'rotation': keys((0, (0, 0, 0)), (0.45, (-72, -55, 0)), (1.55, (-72, -55, 0)), (2.2, (0, 0, 0)))},
    'left_arm': {'rotation': keys((0, (0, 0, 0)), (0.45, (20, 0, -78)), (1.55, (20, 0, -78)), (2.2, (0, 0, 0)))},
    'right_leg': {'rotation': keys((0, (0, 0, 0)), (0.45, (-14, 0, 0)), (1.55, (-14, 0, 0)), (2.2, (0, 0, 0)))},
    'left_leg': {'rotation': keys((0, (0, 0, 0)), (0.45, (14, 0, 0)), (1.55, (14, 0, 0)), (2.2, (0, 0, 0)))},
    'root': {'position': keys((0, (0, 0, 0)), (0.45, (0, 1.5, -1)), (1.55, (0, 1.5, -1)), (2.2, (0, 0, 0)))},
}, loop=False)

# 22. Double Flex: proud double-bicep flex turning slightly to show off
emote('emote_flex', 'Double Flex', 2.2, {
    'right_arm': {'rotation': keys((0, (0, 0, 0)), (0.25, (-95, 22, 65)), (0.9, (-105, 25, 72)),
                                   (1.5, (-95, 22, 65)), (1.85, (-105, 25, 72)), (2.2, (0, 0, 0)))},
    'left_arm': {'rotation': keys((0, (0, 0, 0)), (0.25, (-95, -22, -65)), (0.9, (-105, -25, -72)),
                                  (1.5, (-95, -22, -65)), (1.85, (-105, -25, -72)), (2.2, (0, 0, 0)))},
    'body': {'rotation': keys((0, (0, 0, 0)), (0.3, (-8, 16, 0)), (1.1, (-10, -16, 0)),
                              (1.8, (-8, 0, 0)), (2.2, (0, 0, 0)))},
    'head': {'rotation': keys((0, (0, 0, 0)), (0.3, (-10, -12, 6)), (1.1, (-10, 12, -6)),
                              (1.8, (-8, 0, 0)), (2.2, (0, 0, 0)))},
}, loop=False)

# 23. GG Salute: crisp respectful salute to the brow with a confident nod
emote('emote_salute', 'GG Salute', 1.8, {
    'right_arm': {'rotation': keys((0, (0, 0, 0)), (0.18, (-138, -28, 12)), (1.4, (-138, -28, 12)), (1.8, (0, 0, 0)))},
    'left_arm': {'rotation': keys((0, (0, 0, 0)), (0.18, (4, 0, -6)), (1.4, (4, 0, -6)), (1.8, (0, 0, 0)))},
    'head': {'rotation': keys((0, (0, 0, 0)), (0.22, (-4, 0, 0)), (0.55, (10, 0, 0)),
                              (0.85, (-4, 0, 0)), (1.4, (-4, 0, 0)), (1.8, (0, 0, 0)))},
    'body': {'rotation': keys((0, (0, 0, 0)), (0.18, (-4, 0, 0)), (1.4, (-4, 0, 0)), (1.8, (0, 0, 0)))},
}, loop=False)

# ------------------------------------------------------------------ props --
# Emotes with props share props.png; each painted by its own model, so the
# last writer would win: paint them all into one texture instead.

def save_all():
    prop_models = [m for m in ALL if m.texture == 'props.png']
    shared = Model('props', 'props', 'emote', texture='props.png')
    for pm in prop_models:
        remap = {}
        for u, v, size, paint in pm.jobs:
            nu, nv = shared.alloc(size)
            remap[(u, v)] = (nu, nv)
            shared.jobs.append((nu, nv, size, paint))
        for part in pm.parts:
            for cube in part.d['cubes']:
                cube['uv'] = list(remap[tuple(cube['uv'])])
        pm.jobs = []
    for m in ALL:
        m.save()
    shared.paint()

save_all()
print('built', len(ALL), 'models into', OUT)
