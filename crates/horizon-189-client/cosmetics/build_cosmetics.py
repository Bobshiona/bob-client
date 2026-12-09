#!/usr/bin/env python3
"""Builds Bob's cosmetics: box models (vanilla ModelPlayer numbers: pixels,
y down, face toward -z) with box-UV pixel-art textures, plus emotes.

Usage: build_cosmetics.py OUT_DIR
Writes OUT_DIR/<id>.json and OUT_DIR/<texture>.png for every model.
"""
import json, math, os, sys, random
from PIL import Image

OUT = sys.argv[1] if len(sys.argv) > 1 else 'out'
os.makedirs(OUT, exist_ok=True)

# ---------------------------------------------------------------- colour --

def hexc(h):
    h = h.lstrip('#')
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))

def mix(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))

def ramp(stops, t):
    """Sample a list of colours at t in 0..1."""
    t = max(0.0, min(1.0, t))
    x = t * (len(stops) - 1)
    i = min(int(x), len(stops) - 2)
    return mix(stops[i], stops[i + 1], x - i)

def hsv(h, s, v):
    import colorsys
    r, g, b = colorsys.hsv_to_rgb(h % 1.0, s, v)
    return (round(r * 255), round(g * 255), round(b * 255))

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

# --------------------------------------------------------------- painters --
# A painter is f(p: Paint) -> (r, g, b, a) or None for transparent.

def shaded(stops, seed=1, grain=0.10, outline=0.25, top_light=0.12):
    """A material: vertical ramp on sides, flat light on top, darker bottom,
    a soft 1px outline and some grain."""
    def f(p):
        if p.face == 'top':
            t = 0.78
        elif p.face == 'bottom':
            t = 0.25
        else:
            t = 0.85 - 0.55 * p.fy
        t += (noise(p.x, p.y, seed) - 0.5) * grain * 2
        c = ramp(stops, t)
        if p.edge and outline:
            c = mix(c, stops[0], outline)
        if p.y == 0 and p.face not in ('top', 'bottom') and top_light:
            c = mix(c, (255, 255, 255), top_light)
        return c + (255,)
    return f

def solid(c):
    c = hexc(c) if isinstance(c, str) else c
    return lambda p: c + (255,)

GOLD = [hexc(x) for x in ('5a3a06', '9a6b12', 'd8a21e', 'f5d55a', 'fff3b8')]
RUBY = [hexc(x) for x in ('3d0410', '8e0b24', 'd9234a', 'ff7f9a')]
SAPPHIRE = [hexc(x) for x in ('071a4a', '1446a8', '3d8cff', 'a8d4ff')]
EMERALD = [hexc(x) for x in ('053a20', '0b7a3e', '23c46a', '9cffc5')]
WHITE = [hexc(x) for x in ('8c97a8', 'c9d1dc', 'eef2f7', 'ffffff')]
BLACK = [hexc(x) for x in ('0b0b10', '1c1d26', '2e3040', '4a4d63')]
RED = [hexc(x) for x in ('3a0505', '7a1010', 'c42222', 'ff5a3c')]

def gold_metal(seed=3):
    base = shaded(GOLD, seed, grain=0.12, outline=0.3)
    def f(p):
        c = base(p)
        # Diagonal glints.
        if (p.x + p.y * 2 + seed) % 9 == 0 and not p.edge:
            c = mix(c[:3], (255, 255, 230), 0.7) + (255,)
        return c
    return f

def gem(stops):
    def f(p):
        t = 0.9 - 0.6 * (p.fx * 0.5 + p.fy * 0.5)
        c = ramp(stops, t)
        if p.x == 0 and p.y == 0:
            c = (255, 255, 255)
        elif p.edge:
            c = mix(c, stops[0], 0.35)
        return c + (255,)
    return f

def feather(stops, tip, rows=3, seed=5):
    """White feathers: separations every few pixels, darker tips at the
    far end (fx near 0 for the right wing; painter flips for the left)."""
    def f(p):
        if p.face in ('top', 'bottom'):
            return ramp(stops, 0.6) + (255,)
        t = 0.95 - 0.35 * p.fy
        c = ramp(stops, t + (noise(p.x, p.y, seed) - 0.5) * 0.12)
        if p.x % 3 == 0:
            c = mix(c, stops[0], 0.25)  # feather shafts
        if p.fy > 0.78:
            c = mix(c, tip, 0.35 + 0.4 * (p.fy - 0.78) / 0.22)
        if p.edge:
            c = mix(c, stops[0], 0.3)
        return c + (255,)
    return f

def membrane(stops, vein, seed=7):
    def f(p):
        t = 0.75 - 0.45 * p.fy + (noise(p.x, p.y, seed) - 0.5) * 0.1
        c = ramp(stops, t)
        if (p.x + p.y // 2) % 5 == 0:
            c = mix(c, vein, 0.55)
        if p.edge:
            c = mix(c, vein, 0.5)
        return c + (255,)
    return f

def butterfly(seed=11, hue=0.78):
    def f(p):
        if p.face in ('top', 'bottom'):
            return hsv(hue, 0.6, 0.35) + (255,)
        r = math.hypot(p.fx - 0.3, p.fy - 0.5)
        c = hsv(hue - 0.18 * r, 0.75, 0.6 + 0.4 * (1 - r))
        if 0.38 < r < 0.46:
            c = (25, 15, 35)
        if r < 0.12:
            c = hsv(hue + 0.45, 0.5, 1.0)
        if noise(p.x, p.y, seed) > 0.93:
            c = (255, 255, 255)
        if p.edge:
            c = (20, 12, 30)
        return c + (255,)
    return f

def glow(stops, seed=13):
    def f(p):
        t = 0.65 + 0.35 * math.sin((p.x + p.y) * 0.9 + seed)
        c = ramp(stops, t)
        if p.edge:
            c = mix(c, stops[-1], 0.4)
        return c + (255,)
    return f

def faced(default, **overrides):
    """Per-face painters: overrides by face name."""
    def f(p):
        g = overrides.get(p.face, default)
        return g(p)
    return f

def eyes(body, eye=(20, 20, 30), white=(250, 250, 255), at=((0.3, 0.42), (0.7, 0.42)), blush=None):
    """A front face with two little eyes (2x2 with a white glint)."""
    def f(p):
        if p.face != 'front':
            return body(p)
        for ex, ey in at:
            cx, cy = int(ex * p.w), int(ey * p.h)
            if p.x in (cx - 1, cx) and p.y in (cy - 1, cy):
                return (white if (p.x, p.y) == (cx - 1, cy - 1) else eye) + (255,)
            if blush and p.y == cy + 1 and p.x in (cx - 2, cx + 1):
                return blush + (255,)
        return body(p)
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

m = model('crown', 'Crown', 'hat')
c = m.part('crown', attach='head', pivot=(0, -7, 0))
metal = gold_metal()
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

m = model('halo', 'Halo', 'hat')
h = m.part('halo', attach='head', pivot=(0, -12.5, 0), glow=True, pulse=True)
halo = glow([hexc('fff2a8'), hexc('ffe066'), hexc('fffbe0')])
h.box((-3, 0, -5), (6, 1, 1), halo)
h.box((-3, 0, 4), (6, 1, 1), halo)
h.box((-5, 0, -3), (1, 1, 6), halo)
h.box((4, 0, -3), (1, 1, 6), halo)
for x, z in [(-4, -4), (3, -4), (-4, 3), (3, 3)]:
    h.box((x, 0, z), (1, 1, 1), halo)
m.clip('idle', 4.0, {'halo': {
    'position': [k(0, 0, 0, 0), k(2, 0, -0.8, 0), k(4, 0, 0, 0)],
    'rotation': [k(0, 4, 0, -3), k(1, 0, 0, 0), k(2, -4, 0, 3), k(3, 0, 0, 0), k(4, 4, 0, -3)],
}})

m = model('headphones', 'Headphones', 'hat')
band = shaded(BLACK, 17, outline=0.2)
cup_paint = faced(shaded(BLACK, 19, outline=0.3),
                  east=glow([hexc('7b2cff'), hexc('d14cff'), hexc('ff8be0')]),
                  west=glow([hexc('7b2cff'), hexc('d14cff'), hexc('ff8be0')]))
hp = m.part('band', attach='head', pivot=(0, -8, 0))
hp.box((-5, -1.5, -1), (10, 1, 2), band)
hp.box((-5.5, -1, -1), (1, 4, 2), band)
hp.box((4.5, -1, -1), (1, 4, 2), band)
cups = m.part('cups', parent='band', pivot=(0, 0, 0), pulse=True)
cups.box((-6.5, 2, -2), (2, 4, 4), cup_paint)
cups.box((4.5, 2, -2), (2, 4, 4), cup_paint)
m.clip('idle', 1.0, {})

m = model('top_hat', 'Top Hat', 'hat')
th = m.part('hat', attach='head', pivot=(0, -8, 0), rotation=(0, 0, -6))
felt = shaded(BLACK, 23, grain=0.06, outline=0.15)
th.box((-6, -1, -6), (12, 1, 12), felt)
th.box((-4, -10, -4), (8, 9, 8), felt)
th.box((-4, -3, -4), (8, 2, 8), shaded(RED, 29, outline=0.2), inflate=0.2)
m.clip('idle', 1.0, {})

m = model('horns', 'Devil Horns', 'hat')
horn = shaded([hexc('2a0303'), hexc('6e0b0b'), hexc('b3201a'), hexc('ff6a3d')], 31, outline=0.2)
tip = glow([hexc('ff7b1a'), hexc('ffb347'), hexc('fff0b0')])
for side, x in (('r', -3), ('l', 3)):
    s = -1 if side == 'r' else 1
    base = m.part(f'horn_{side}', attach='head', pivot=(x, -8, -1), rotation=(-10, 0, 20 * s))
    base.box((-1, -2, -1), (2, 2, 2), horn)
    mid = m.part(f'mid_{side}', parent=f'horn_{side}', pivot=(0, -2, 0), rotation=(-20, 0, 15 * s), scale=0.8)
    mid.box((-1, -2, -1), (2, 2, 2), horn)
    end = m.part(f'tip_{side}', parent=f'mid_{side}', pivot=(0, -2, 0), rotation=(-25, 0, 10 * s), scale=0.7, glow=True)
    end.box((-0.5, -2, -0.5), (1, 2, 1), tip)
m.clip('idle', 1.0, {})

m = model('cat_ears', 'Cat Ears', 'hat')
fur = shaded([hexc('1d1b22'), hexc('3a3644'), hexc('5d5870'), hexc('8a84a0')], 37, outline=0.2)
inner = faced(fur, front=shaded([hexc('b0546e'), hexc('e07a9a'), hexc('ffb3c8')], 39, outline=0.1))
for side, x in (('r', -3.5), ('l', 3.5)):
    ear = m.part(f'ear_{side}', attach='head', pivot=(x, -8, -1), rotation=(0, 0, 12 if side == 'l' else -12))
    ear.box((-1.5, -1, -0.5), (3, 1, 1), inner)
    ear.box((-1, -2, -0.5), (2, 1, 1), inner)
    ear.box((-0.5, -3, -0.5), (1, 1, 1), inner)
m.clip('idle', 5.0, {
    'ear_r': {'rotation': [k(0, 0, 0, 0), k(3.6, 0, 0, 0), k(3.75, 0, 0, -14), k(3.9, 0, 0, 0), k(5, 0, 0, 0)]},
    'ear_l': {'rotation': [k(0, 0, 0, 0), k(1.6, 0, 0, 0), k(1.75, 0, 0, 14), k(1.9, 0, 0, 0), k(5, 0, 0, 0)]},
})

# ================================================================== BACK ===

def wing(m, name, side, rows, paint, pivot, spread, scale=1.0, glow_=False):
    """A wing of stacked panels fanning out sideways from the shoulder
    blade. side -1 is the player's right (toward -x)."""
    p = m.part(name, attach='body', pivot=pivot, rotation=(0, -spread * side, 0), scale=scale, glow=glow_)
    y = 0
    for length, height, drop in rows:
        x = -length if side < 0 else 0
        p.box((x, y - height + drop, 0), (length, height, 1), paint, mirror=side > 0)
        y += height - 1
    return p

def shaped_wing(m, name, side, pivot, spread, lift, heights, edge_paint, column_paint, arch=0.45, glow_=False):
    """A wing reaching out to the player's right (side -1) or left (+1):
    an arched leading edge with columns hanging under it, longer toward
    the tip."""
    p = m.part(name, attach='body', pivot=pivot, rotation=(0, -spread * side, -lift * side), glow=glow_)
    n = len(heights)
    for i, h in enumerate(heights):
        x = i * 3 if side > 0 else -(i + 1) * 3
        top = -i * arch * (1.6 - i / n)
        p.box((x, top - 2, -0.5), (3, 2, 2), edge_paint, mirror=side > 0)
        p.box((x, top, 0), (3, h, 1), column_paint, mirror=side > 0)
    return p

m = model('angel_wings', 'Angel Wings', 'back')
quill = feather(WHITE, hexc('9fb3d1'))
edge = shaded(WHITE, 211, outline=0.2)
angel = [6, 8, 9, 11, 12, 13, 14, 14, 12]
shaped_wing(m, 'wing_r', -1, (-1.5, 2, 2.5), 28, 18, angel, edge, quill)
shaped_wing(m, 'wing_l', 1, (1.5, 2, 2.5), 28, 18, angel, edge, quill)
m.clip('idle', 3.0, {
    'wing_r': {'rotation': [k(0, 0, 0, -6), k(1.5, 0, 16, 8), k(3, 0, 0, -6)]},
    'wing_l': {'rotation': [k(0, 0, 0, 6), k(1.5, 0, -16, -8), k(3, 0, 0, 6)]},
})
m.clip('move', 3.0, {
    'wing_r': {'rotation': [k(0, 0, -6, -14), k(0.75, 0, 28, 14), k(1.5, 0, -6, -14), k(2.25, 0, 28, 14), k(3, 0, -6, -14)]},
    'wing_l': {'rotation': [k(0, 0, 6, 14), k(0.75, 0, -28, -14), k(1.5, 0, 6, 14), k(2.25, 0, -28, -14), k(3, 0, 6, 14)]},
})

m = model('dragon_wings', 'Dragon Wings', 'back')
mem = membrane([hexc('16061f'), hexc('3b0f52'), hexc('6d1b8a'), hexc('a44cc9')], hexc('0d0312'))
bone = shaded([hexc('120a14'), hexc('2b1d30'), hexc('4a3a52')], 41, outline=0.3)
scallop = [9, 7, 12, 9, 15, 11, 17, 12, 18]
shaped_wing(m, 'wing_r', -1, (-1.5, 2, 2.5), 30, 22, scallop, bone, mem, arch=0.7)
shaped_wing(m, 'wing_l', 1, (1.5, 2, 2.5), 30, 22, scallop, bone, mem, arch=0.7)
for side, name in ((-1, 'wing_r'), (1, 'wing_l')):
    claw = m.part(name + '_claw', parent=name, pivot=(-27 if side < 0 else 27, -5.5, 0), glow=True)
    claw.box((-0.5, -3, -0.5), (1, 3, 1), glow([hexc('b03cff'), hexc('e09bff'), hexc('ffffff')]))
m.clip('idle', 4.0, {
    'wing_r': {'rotation': [k(0, 0, 0, 0), k(2, 0, 10, 8), k(4, 0, 0, 0)]},
    'wing_l': {'rotation': [k(0, 0, 0, 0), k(2, 0, -10, -8), k(4, 0, 0, 0)]},
})
m.clip('move', 4.0, {
    'wing_r': {'rotation': [k(0, 0, -5, -15), k(1, 0, 25, 15), k(2, 0, -5, -15), k(3, 0, 25, 15), k(4, 0, -5, -15)]},
    'wing_l': {'rotation': [k(0, 0, 5, 15), k(1, 0, -25, -15), k(2, 0, 5, 15), k(3, 0, -25, -15), k(4, 0, 5, 15)]},
})

m = model('butterfly_wings', 'Butterfly Wings', 'back')
for side, name, x in ((-1, 'wing_r', -1), (1, 'wing_l', 1)):
    up = m.part(name, attach='body', pivot=(x, 3, 2.5), rotation=(0, 30 * -side, 0))
    ux = -11 if side < 0 else 0
    up.box((ux, -9, 0), (11, 10, 1), butterfly(43, 0.78), mirror=side > 0)
    lo = m.part(name + '_low', parent=name, pivot=(0, 1, 0), rotation=(0, 0, -15 * side))
    lx = -7 if side < 0 else 0
    lo.box((lx, 0, 0), (7, 7, 1), butterfly(47, 0.62), mirror=side > 0)
m.clip('idle', 1.2, {
    'wing_r': {'rotation': [k(0, 0, 0, 0), k(0.6, 0, 35, 0), k(1.2, 0, 0, 0)]},
    'wing_l': {'rotation': [k(0, 0, 0, 0), k(0.6, 0, -35, 0), k(1.2, 0, 0, 0)]},
})

def flame(p):
    t = p.fy
    flick = (p.frame + p.x) % 3
    c = ramp([hexc('fff7c2'), hexc('ffd04a'), hexc('ff7a1a'), hexc('c42a0a')], t + 0.12 * flick)
    if p.fy > 0.55 + 0.15 * ((p.x + p.frame) % 2) and p.face not in ('top',):
        return None
    return c + (255,)

m = model('jetpack', 'Jetpack', 'back', frames=4, fps=12)
steel = shaded([hexc('1e2530'), hexc('3c4757'), hexc('6b7a8f'), hexc('b8c4d4')], 53, outline=0.3)
accent = shaded([hexc('5a0d0d'), hexc('b81d1d'), hexc('ff4d3a')], 59, outline=0.2)
jp = m.part('pack', attach='body', pivot=(0, 1, 2))
jp.box((-3, 0, 0), (6, 8, 3), steel)
jp.box((-3, 1, 0), (6, 1, 3), accent, inflate=0.1)
for x in (-4.5, 1.5):
    jp.box((x, 4, 0.5), (3, 6, 2), steel)
    jp.box((x + 0.5, 10, 1), (2, 1, 1), accent)
fl = m.part('flames', parent='pack', pivot=(0, 11, 1.5), glow=True)
for x in (-4, 2):
    fl.box((x, 0, -0.5), (2, 4, 1), flame)
m.clip('idle', 0.3, {'flames': {'position': [k(0, 0, 0, 0), k(0.15, 0, 0.3, 0), k(0.3, 0, 0, 0)]}})

# ================================================================= CAPES ===
# 20x32 at half scale: twice the vanilla cape's detail.

def cape(id, name, painter, frames=8, fps=8):
    m = model(id, name, 'cape', frames=frames, fps=fps)
    p = m.part('cape', attach='body', pivot=(0, 0, 2), rotation=(0, 0, 0), scale=0.5)
    p.box((-10, 0, 0), (20, 32, 1), painter)
    m.clip('idle', 4.0, {'cape': {'rotation': [k(0, -6, 0, 0), k(2, -9, 0, 1), k(4, -6, 0, 0)]}})
    m.clip('move', 1.0, {'cape': {'rotation': [k(0, -32, 0, -2), k(0.5, -42, 0, 2), k(1, -32, 0, -2)]}})
    return m

def aurora(p):
    if p.face in ('top', 'bottom', 'east', 'west'):
        return (10, 14, 30, 255)
    ph = p.frame / p.frames * math.tau
    sky = ramp([hexc('050816'), hexc('0b1433'), hexc('132657')], p.fy)
    wave = math.sin(p.fx * 6.0 + ph + p.fy * 3.0) * 0.12
    band = math.exp(-((p.fy - 0.45 - wave) ** 2) / 0.02)
    col = ramp([hexc('39ffa8'), hexc('2ad4ff'), hexc('9b5cff'), hexc('ff5cd6')], (p.fx + p.frame / p.frames) % 1.0)
    c = mix(sky, col, min(1.0, band * 1.1))
    if noise(p.x, p.y, 61) > 0.965 and band < 0.3:
        c = (230, 240, 255)
    if p.edge:
        c = mix(c, (4, 6, 14), 0.5)
    return c + (255,)

def ember(p):
    if p.face in ('top', 'bottom', 'east', 'west'):
        return (30, 6, 4, 255)
    ph = p.frame / p.frames
    heat = 1.0 - p.fy + 0.15 * math.sin(p.fx * 9 + ph * math.tau)
    c = ramp([hexc('1a0303'), hexc('5c0a05'), hexc('b3260a'), hexc('ff7a1a'), hexc('ffd36b')], 1.0 - heat * 0.9)
    # Sparks rising frame by frame.
    for s in range(6):
        sx = int(noise(s, 1, 71) * p.w)
        sy = int((noise(s, 2, 71) - ph) % 1.0 * p.h)
        if (p.x, p.y) == (sx, sy):
            c = hexc('fff2b0')
    if p.edge:
        c = mix(c, (20, 2, 0), 0.5)
    return c + (255,)

def void(p):
    if p.face in ('top', 'bottom', 'east', 'west'):
        return (8, 4, 18, 255)
    r = math.hypot(p.fx - 0.5, (p.fy - 0.4) * 0.7)
    c = ramp([hexc('7a3cff'), hexc('3a1475'), hexc('140726'), hexc('05020b')], r * 2.2)
    tw = noise(p.x, p.y, 83)
    if tw > 0.94 and (p.frame + int(tw * 100)) % 4 != 0:
        c = mix(c, (255, 255, 255), 0.8)
    swirl = math.sin(r * 30 - p.frame / p.frames * math.tau + math.atan2(p.fy - 0.4, p.fx - 0.5) * 2)
    if swirl > 0.85 and r < 0.45:
        c = mix(c, hexc('c9a0ff'), 0.4)
    if p.edge:
        c = mix(c, hexc('b38cff'), 0.6)
    return c + (255,)

cape('cape_aurora', 'Aurora Cape', aurora)
cape('cape_ember', 'Ember Cape', ember)
cape('cape_void', 'Void Cape', void)

# ================================================================== PETS ===
# At the player's right shoulder (x -), bobbing.

m = model('pet_slime', 'Slime', 'pet')
goo = shaded([hexc('1f5c1a'), hexc('3fa33a'), hexc('6fdc5a'), hexc('b8ff9a')], 89, grain=0.08, outline=0.35)
sl = m.part('slime', attach='root', pivot=(-12, -2, 2))
sl.box((-3, -6, -3), (6, 6, 6), eyes(goo, blush=hexc('ff8fb3')))
core = m.part('core', parent='slime', pivot=(0, -3, 0), scale=0.6)
core.box((-1.5, -1.5, -1.5), (3, 3, 3), shaded([hexc('2f7a2a'), hexc('59c24d')], 97, outline=0.0))
m.clip('idle', 1.0, {'slime': {
    'position': [k(0, 0, 0, 0), k(0.35, 0, -2.5, 0), k(0.6, 0, 0, 0), k(1, 0, 0, 0)],
    'rotation': [k(0, 0, 0, 0), k(0.35, -6, 0, 0), k(0.6, 4, 0, 0), k(1, 0, 0, 0)],
}})

m = model('pet_ghost', 'Ghost', 'pet')
sheet = shaded([hexc('9aa6c4'), hexc('d2daf0'), hexc('f4f7ff'), hexc('ffffff')], 101, grain=0.05, outline=0.2)
gh = m.part('ghost', attach='root', pivot=(-12, -4, 2), glow=True)
gh.box((-3, -7, -3), (6, 7, 6), eyes(sheet, eye=(25, 20, 45), white=(255, 255, 255)))
for i, x in enumerate((-3, -1, 1)):
    gh.box((x, 0, -3), (2, 2 if i != 1 else 1, 6), sheet)
m.clip('idle', 3.0, {'ghost': {
    'position': [k(0, 0, 0, 0), k(1.5, 0, -1.5, 0), k(3, 0, 0, 0)],
    'rotation': [k(0, 0, -8, 4), k(1.5, 0, 8, -4), k(3, 0, -8, 4)],
}})

m = model('pet_bee', 'Bee', 'pet')
def stripes(p):
    if p.face == 'front':
        return eyes(shaded([hexc('3a2a05'), hexc('d9a11a'), hexc('ffd84a')], 107))(p)
    band = (p.x if p.face in ('east', 'west', 'top', 'bottom') else p.y) % 3 == 0
    c = (30, 22, 10) if band else ramp([hexc('b37f0b'), hexc('f2c12e'), hexc('ffe27a')], 0.9 - 0.5 * p.fy)
    if p.edge:
        c = mix(c, (30, 22, 10), 0.4)
    return c + (255,)
bee = m.part('bee', attach='root', pivot=(-12, -4, 2))
bee.box((-2.5, -4, -3), (5, 4, 6), stripes)
bee.box((-0.5, -2.5, 3), (1, 1, 1), solid('2a1d08'))
bee.box((-2, -6, -3), (1, 2, 1), solid('2a1d08'))
bee.box((1, -6, -3), (1, 2, 1), solid('2a1d08'))
glass = lambda p: (225, 240, 255, 255) if not p.edge else (160, 190, 225, 255)
for side, x in (('r', -1), ('l', 1)):
    w = m.part(f'wing_{side}', parent='bee', pivot=(x, -4, 0), glow=True)
    w.box((-1.5 if side == 'r' else -0.5, -0.5, -1), (2, 1, 3), glass)
m.clip('idle', 2.0, {
    'bee': {'position': [k(0, 0, 0, 0), k(0.5, 1, -1, 0), k(1, 0, -2, 0), k(1.5, -1, -1, 0), k(2, 0, 0, 0)]},
    'wing_r': {'rotation': [k(0, 0, 0, -30), k(0.05, 0, 0, 20), k(0.1, 0, 0, -30), k(0.15, 0, 0, 20), k(0.2, 0, 0, -30), k(2, 0, 0, -30)]},
    'wing_l': {'rotation': [k(0, 0, 0, 30), k(0.05, 0, 0, -20), k(0.1, 0, 0, 30), k(0.15, 0, 0, -20), k(0.2, 0, 0, 30), k(2, 0, 0, 30)]},
})
# The bee's wings beat continuously: a short clip of its own is better.
m.clips['idle']['tracks']['wing_r']['rotation'] = [k(0, 0, 0, -30), k(0.05, 0, 0, 20), k(0.1, 0, 0, -30)]
m.clips['idle']['tracks']['wing_l']['rotation'] = [k(0, 0, 0, 30), k(0.05, 0, 0, -20), k(0.1, 0, 0, 30)]

# ================================================================ EMOTES ===
# Bone angles in degrees, vanilla's signs: an arm's x negative swings it
# forward and up; the right arm's z positive lifts it out to the side (the
# left arm's z negative); a leg's x negative kicks it forward; the head's x
# positive looks down; root position in pixels (y negative is up).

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

# Swing (floss-style): straight arms swing across the body, hips opposite.
emote('emote_floss', 'Swing', 1.0, {
    'right_arm': {'rotation': cycle(1.0, (20, 0, 35), (-20, 0, -25), (-20, 0, 35), (20, 0, -25))},
    'left_arm': {'rotation': cycle(1.0, (-20, 0, 25), (20, 0, -35), (20, 0, 25), (-20, 0, -35))},
    'root': {'position': cycle(1.0, (1.5, 0, 0), (-1.5, 0, 0), (1.5, 0, 0), (-1.5, 0, 0)),
             'rotation': cycle(1.0, (0, 0, -4), (0, 0, 4), (0, 0, -4), (0, 0, 4))},
    'head': {'rotation': cycle(1.0, (5, 0, 4), (5, 0, -4), (5, 0, 4), (5, 0, -4))},
})

# Dab.
emote('emote_dab', 'Dab', 1.8, {
    'head': {'rotation': keys((0, (0, 0, 0)), (0.18, (38, 20, 12)), (1.5, (38, 20, 12)), (1.8, (0, 0, 0)))},
    'right_arm': {'rotation': keys((0, (0, 0, 0)), (0.18, (-112, -58, 0)), (1.5, (-112, -58, 0)), (1.8, (0, 0, 0)))},
    'left_arm': {'rotation': keys((0, (0, 0, 0)), (0.18, (0, 0, -132)), (1.5, (0, 0, -132)), (1.8, (0, 0, 0)))},
    'body': {'rotation': keys((0, (0, 0, 0)), (0.18, (10, 15, 0)), (1.5, (10, 15, 0)), (1.8, (0, 0, 0)))},
}, loop=False)

# Strut (griddy-style): heel taps, arms pumping, leaning in.
emote('emote_griddy', 'Strut', 0.8, {
    'right_leg': {'rotation': cycle(0.8, (-35, 0, 0), (5, 0, 0), (5, 0, 0), (5, 0, 0))},
    'left_leg': {'rotation': cycle(0.8, (5, 0, 0), (5, 0, 0), (-35, 0, 0), (5, 0, 0))},
    'right_arm': {'rotation': cycle(0.8, (50, 0, 10), (-60, 0, 10), (50, 0, 10), (-60, 0, 10))},
    'left_arm': {'rotation': cycle(0.8, (-60, 0, -10), (50, 0, -10), (-60, 0, -10), (50, 0, -10))},
    'body': {'rotation': cycle(0.8, (18, 0, 0), (14, 0, 0), (18, 0, 0), (14, 0, 0))},
    'head': {'rotation': cycle(0.8, (-10, 0, 0), (-4, 0, 0), (-10, 0, 0), (-4, 0, 0))},
    'root': {'position': cycle(0.8, (0, 0, -1), (0, -1, 0), (0, 0, -1), (0, -1, 0))},
})

# Whoa: arms pull in, then snap down and out to one side, then the other.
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

# Robot: stiff, snapping poses.
snap = lambda pts: [k(t, *p) for t, p in pts]
emote('emote_robot', 'Robot', 2.4, {
    'right_arm': {'rotation': snap([(0, (-90, 0, 0)), (0.5, (-90, 0, 0)), (0.6, (0, 0, 0)), (1.1, (0, 0, 0)),
                                    (1.2, (-90, 0, 0)), (1.7, (-90, 0, 0)), (1.8, (-180, 0, 0)), (2.3, (-180, 0, 0))])},
    'left_arm': {'rotation': snap([(0, (0, 0, 0)), (0.5, (0, 0, 0)), (0.6, (-90, 0, 0)), (1.1, (-90, 0, 0)),
                                   (1.2, (-180, 0, 0)), (1.7, (-180, 0, 0)), (1.8, (-90, 0, 0)), (2.3, (-90, 0, 0))])},
    'head': {'rotation': snap([(0, (0, 40, 0)), (0.5, (0, 40, 0)), (0.6, (0, 0, 0)), (1.1, (0, 0, 0)),
                               (1.2, (0, -40, 0)), (1.7, (0, -40, 0)), (1.8, (0, 0, 0)), (2.3, (0, 0, 0))])},
    'body': {'rotation': snap([(0, (0, 15, 0)), (0.5, (0, 15, 0)), (0.6, (0, 0, 0)), (1.1, (0, 0, 0)),
                               (1.2, (0, -15, 0)), (1.7, (0, -15, 0)), (1.8, (0, 0, 0)), (2.3, (0, 0, 0))])},
})

# Shuffle: running-man kicks sliding side to side.
emote('emote_shuffle', 'Shuffle', 0.6, {
    'right_leg': {'rotation': cycle(0.6, (-40, 0, 6), (15, 0, 0))},
    'left_leg': {'rotation': cycle(0.6, (15, 0, 0), (-40, 0, -6))},
    'right_arm': {'rotation': cycle(0.6, (35, 0, 15), (-45, 0, 15))},
    'left_arm': {'rotation': cycle(0.6, (-45, 0, -15), (35, 0, -15))},
    'root': {'position': cycle(0.6, (1.5, -1, 0), (-1.5, 0, 0), (-1.5, -1, 0), (1.5, 0, 0)),
             'rotation': cycle(0.6, (0, 12, 0), (0, -12, 0))},
})

# Loser: the L to the forehead and a smug little kick dance.
emote('emote_take_l', 'Loser', 1.0, {
    'right_arm': {'rotation': cycle(1.0, (-140, -30, 0), (-136, -28, 0))},
    'left_arm': {'rotation': cycle(1.0, (0, 0, -35), (0, 0, -30))},
    'right_leg': {'rotation': cycle(1.0, (0, 0, 25), (0, 0, 0), (0, 0, 0), (0, 0, 0))},
    'left_leg': {'rotation': cycle(1.0, (0, 0, 0), (0, 0, 0), (0, 0, -25), (0, 0, 0))},
    'head': {'rotation': cycle(1.0, (-10, 10, 0), (-6, -10, 0))},
    'root': {'position': cycle(1.0, (-1, -1.5, 0), (0, 0, 0), (1, -1.5, 0), (0, 0, 0))},
})

# Slow clap, leaning back, unimpressed.
emote('emote_slow_clap', 'Slow Clap', 1.2, {
    'right_arm': {'rotation': keys((0, (-65, 0, 18)), (0.5, (-65, 0, 18)), (0.6, (-68, 0, -12)),
                                   (0.7, (-65, 0, 14)), (1.2, (-65, 0, 18)))},
    'left_arm': {'rotation': keys((0, (-65, 0, -18)), (0.5, (-65, 0, -18)), (0.6, (-68, 0, 12)),
                                  (0.7, (-65, 0, -14)), (1.2, (-65, 0, -18)))},
    'body': {'rotation': cycle(1.2, (-6, 0, 0), (-6, 0, 0))},
    'head': {'rotation': keys((0, (-8, 12, 0)), (0.6, (-2, 12, 0)), (1.2, (-8, 12, 0)))},
})

def tea_props(m):
    porcelain = shaded(WHITE, 131, outline=0.25)
    cup = m.part('cup', attach='right_arm', pivot=(-1, 10.5, -1), only_in='emote')
    cup.box((-1.5, -3, -1.5), (3, 3, 3), faced(porcelain, top=solid('6b3b1c')))
    cup.box((-1.5, -2.5, -1.5), (3, 1, 3), shaded(SAPPHIRE, 137, outline=0.0), inflate=0.05)
    cup.box((1.5, -2.5, -0.5), (1, 2, 1), porcelain)
    steam = m.part('steam', parent='cup', pivot=(0, -4, 0), glow=True, only_in='emote', scale=0.6)
    wisp = lambda p: (240, 240, 250, 255) if (p.x + p.y) % 2 == 0 else None
    steam.box((-0.5, -3, 0), (1, 3, 1), wisp)

# Sip: tea up, sip, a side-eye, tea down.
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

# Point and laugh.
emote('emote_laugh', 'Point & Laugh', 0.5, {
    'right_arm': {'rotation': cycle(0.5, (-88, -8, 0), (-84, -8, 0))},
    'left_arm': {'rotation': cycle(0.5, (-30, 0, 30), (-26, 0, 28))},
    'head': {'rotation': cycle(0.5, (-22, 0, 4), (-14, 0, -4))},
    'body': {'rotation': cycle(0.5, (-8, 0, 0), (-3, 0, 0))},
    'root': {'position': cycle(0.5, (0, -1, 0), (0, 0, 0))},
})

# Sit down, lean back on the hands, look around.
emote('emote_sit', 'Sit', 6.0, {
    'root': {'position': cycle(6.0, (0, 10, 0), (0, 10, 0))},
    'right_leg': {'rotation': cycle(6.0, (-88, 8, 0), (-88, 8, 0))},
    'left_leg': {'rotation': cycle(6.0, (-88, -8, 0), (-88, -8, 0))},
    'right_arm': {'rotation': cycle(6.0, (35, 0, 12), (35, 0, 12))},
    'left_arm': {'rotation': cycle(6.0, (35, 0, -12), (35, 0, -12))},
    'body': {'rotation': cycle(6.0, (-12, 0, 0), (-12, 0, 0))},
    'head': {'rotation': keys((0, (0, 0, 0)), (1.5, (0, 30, 0)), (3, (5, 0, 0)), (4.5, (0, -30, 0)), (6, (0, 0, 0)))},
})

# Wave.
emote('emote_wave', 'Wave', 2.0, {
    'right_arm': {'rotation': keys((0, (0, 0, 0)), (0.25, (-165, 0, 25)), (0.5, (-165, 0, -5)),
                                   (0.75, (-165, 0, 25)), (1.0, (-165, 0, -5)), (1.25, (-165, 0, 25)),
                                   (1.6, (-165, 0, 15)), (2.0, (0, 0, 0)))},
    'head': {'rotation': keys((0, (0, 0, 0)), (0.3, (0, 0, -8)), (1.6, (0, 0, -8)), (2.0, (0, 0, 0)))},
}, loop=False)

# Shrug.
emote('emote_shrug', 'Shrug', 1.6, {
    'right_arm': {'rotation': keys((0, (0, 0, 0)), (0.25, (-35, 25, 30)), (1.2, (-35, 25, 30)), (1.6, (0, 0, 0)))},
    'left_arm': {'rotation': keys((0, (0, 0, 0)), (0.25, (-35, -25, -30)), (1.2, (-35, -25, -30)), (1.6, (0, 0, 0)))},
    'head': {'rotation': keys((0, (0, 0, 0)), (0.25, (0, 0, 14)), (1.2, (0, 0, 14)), (1.6, (0, 0, 0)))},
    'root': {'position': keys((0, (0, 0, 0)), (0.25, (0, -1, 0)), (1.2, (0, -1, 0)), (1.6, (0, 0, 0)))},
}, loop=False)

# Hype: alternating fist pumps with little jumps.
emote('emote_hype', 'Hype', 0.8, {
    'right_arm': {'rotation': cycle(0.8, (-175, 0, 15), (-110, 0, 15), (-120, 0, 15), (-110, 0, 15))},
    'left_arm': {'rotation': cycle(0.8, (-120, 0, -15), (-110, 0, -15), (-175, 0, -15), (-110, 0, -15))},
    'root': {'position': cycle(0.8, (0, -3, 0), (0, 0, 0), (0, -3, 0), (0, 0, 0))},
    'right_leg': {'rotation': cycle(0.8, (-10, 0, 8), (0, 0, 0), (-10, 0, 8), (0, 0, 0))},
    'left_leg': {'rotation': cycle(0.8, (-10, 0, -8), (0, 0, 0), (-10, 0, -8), (0, 0, 0))},
    'head': {'rotation': cycle(0.8, (-15, 0, 0), (0, 0, 0), (-15, 0, 0), (0, 0, 0))},
})

# Headspin: down on the head, legs in a V, spinning.
spin = [k(t, 180, t / 4.0 * 1440, 0) for t in [i * 0.25 for i in range(17)]]
emote('emote_breakdance', 'Headspin', 4.0, {
    'root': {'position': [k(0, 0, -8, 0), k(4, 0, -8, 0)], 'rotation': spin},
    'right_leg': {'rotation': cycle(4.0, (0, 0, 32), (0, 0, 24), (0, 0, 32), (0, 0, 24))},
    'left_leg': {'rotation': cycle(4.0, (0, 0, -32), (0, 0, -24), (0, 0, -32), (0, 0, -24))},
    'right_arm': {'rotation': cycle(4.0, (0, 0, 80), (0, 0, 70))},
    'left_arm': {'rotation': cycle(4.0, (0, 0, -80), (0, 0, -70))},
}, loop=False)

# ------------------------------------------------------------------ props --
# Emotes with props share props.png; each painted by its own model, so the
# last writer would win: paint them all into one texture instead.

def save_all():
    prop_models = [m for m in ALL if m.texture == 'props.png']
    shared = Model('props', 'props', 'emote', texture='props.png')
    for pm in prop_models:
        # Re-home each prop model's cubes on the shared shelf.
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
