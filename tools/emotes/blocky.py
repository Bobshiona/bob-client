"""Blocky preview: the posed player drawn as shaded boxes from a three-quarter
front camera, so a review sees what the game shows, not a stick figure.
Uses preview_emote's posing (the same math as models.rs)."""
import math

import numpy as np
from PIL import Image, ImageDraw

from preview_emote import LIMBS, bend_point, clip_time, pose, zyx

SKIN = (198, 150, 110)
SHIRT = (40, 160, 160)
PANTS = (60, 60, 170)
HAIR = (60, 40, 25)
SHOE = (90, 90, 100)


def _box(lo, hi):
    x0, y0, z0 = lo
    x1, y1, z1 = hi
    c = np.array([[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0],
                  [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], float)
    faces = [(0, 1, 2, 3), (5, 4, 7, 6), (4, 0, 3, 7), (1, 5, 6, 2), (4, 5, 1, 0), (3, 2, 6, 7)]
    return c, faces


def _bend(p, angle, axis, pivot):
    """models.rs Bend::apply: below the joint stays, past it turns by `angle`,
    the crease ring turns half and widens so the halves meet."""
    d = p - pivot
    if d[1] < -1e-3:
        return p
    a = np.array([math.cos(axis), 0.0, math.sin(axis)])

    def turn(v, ang):
        c, s = math.cos(ang), math.sin(ang)
        return v * c + np.cross(a, v) * s + a * np.dot(a, v) * (1 - c)

    if d[1] > 1e-3:
        return pivot + turn(d, angle)
    half = angle * 0.5
    along = a * np.dot(d, a)
    across = (d - along) / max(abs(math.cos(half)), 0.5)
    return pivot + turn(along + across, half)


def posed_boxes(clip, t):
    """[(corners (8,3) in model pixels, faces, colour)] for the posed player."""
    t = clip_time(clip, t)
    root_rot, root_pos = pose(clip, 'root', t)
    middle = np.array([0.0, 12.0, 0.0])
    root_r = zyx(root_rot) if root_rot is not None else np.eye(3)
    offset = root_pos if root_pos is not None else np.zeros(3)
    waist = np.array([0.0, 7.0, 0.0])
    spine, _ = pose(clip, 'body_bend', t)
    sr = np.eye(3)
    if spine is not None and abs(spine[0]) > 1e-3:
        ax = math.radians(spine[1])
        axis = np.array([math.cos(ax), 0.0, math.sin(ax)])
        ang = math.radians(spine[0])
        k = np.array([[0, -axis[2], axis[1]], [axis[2], 0, -axis[0]], [-axis[1], axis[0], 0]])
        sr = np.eye(3) + math.sin(ang) * k + (1 - math.cos(ang)) * (k @ k)

    def chest(p):
        return waist + sr @ (np.asarray(p, float) - waist)

    def place(p):
        return offset + middle + root_r @ (np.asarray(p, float) - middle)

    out = []
    # Torso: upper half on the chest, lower half with the hips.
    c, f = _box((-4, 0, -2), (4, 7, 2))
    out.append((np.array([place(chest(p)) for p in c]), f, SHIRT))
    c, f = _box((-4, 7, -2), (4, 12, 2))
    out.append((np.array([place(p) for p in c]), f, SHIRT))
    head_rot, _ = pose(clip, 'head', t)
    hr = zyx(head_rot) if head_rot is not None else np.eye(3)
    c, f = _box((-4, -8, -4), (4, 0, 4))
    out.append((np.array([place(chest(hr @ p)) for p in c]), f, SKIN))
    c, f = _box((-4.2, -8.4, -4.2), (4.2, -6.5, 4.2))
    out.append((np.array([place(chest(hr @ p)) for p in c]), f, HAIR))
    for bone, (pivot, cx, joint, end) in LIMBS.items():
        arm = 'arm' in bone
        rot, _ = pose(clip, bone, t)
        r = zyx(rot) if rot is not None else np.eye(3)
        b, _ = pose(clip, bone + '_bend', t)
        top = -2.0 if arm else 0.0
        on = chest if arm else (lambda q: np.asarray(q, float))
        colour = SKIN if arm else PANTS
        piv = np.array([cx, joint, 0.0])
        for lo_y, hi_y, lower in ((top, joint, False), (joint, end + (2 if arm else 0), True)):
            c, f = _box((cx - 2, lo_y, -2), (cx + 2, hi_y, 2))
            if b is not None and abs(b[0]) > 1e-3:
                c = np.array([_bend(q, math.radians(b[0]), math.radians(b[1]), piv) for q in c])
            col = colour if not (lower and arm) else SKIN
            if lower and not arm:
                col = PANTS
            out.append((np.array([place(on(np.array(pivot) + r @ p)) for p in c]), f, col))
    return out


def draw_blocky(clip, t, size=(220, 300), yaw=-30.0, pitch=12.0):
    """Model space is x left, y down, z back; the player faces -z."""
    img = Image.new('RGB', size, (214, 224, 236))
    g = ImageDraw.Draw(img)
    cy, sy = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
    cp, sp = math.cos(math.radians(pitch)), math.sin(math.radians(pitch))
    # Camera in front (at -z), turned by yaw, looking down by pitch.
    view = np.array([[cp, 0, 0], [0, 1, 0], [0, 0, 1]], float)
    turn = np.array([[cy, 0, -sy], [0, 1, 0], [sy, 0, cy]])
    tilt = np.array([[1, 0, 0], [0, cp, -sp], [0, sp, cp]])
    m = tilt @ turn
    scale = size[1] / 44.0
    ox, oy = size[0] / 2, size[1] * 0.3
    light = np.array([0.4, -0.8, -0.45])
    light /= np.linalg.norm(light)
    polys = []
    ground = oy + 24 * scale
    g.rectangle([0, ground, size[0], size[1]], fill=(120, 150, 90))
    for corners, faces, colour in posed_boxes(clip, t):
        cam = corners @ m.T
        for face in faces:
            p = cam[list(face)]
            n = np.cross(p[1] - p[0], p[2] - p[0])
            if np.linalg.norm(n) == 0 or n[2] > 0:
                continue  # facing away (camera looks along +z)
            wn = np.cross(corners[face[1]] - corners[face[0]], corners[face[2]] - corners[face[0]])
            wn = wn / (np.linalg.norm(wn) or 1)
            shade = 0.55 + 0.45 * max(0.0, float(-np.dot(wn, light)))
            depth = p[:, 2].mean()
            pts = [(ox - q[0] * scale, oy + q[1] * scale) for q in p]
            polys.append((depth, pts, tuple(int(ch * shade) for ch in colour)))
    for _, pts, col in sorted(polys, key=lambda x: -x[0]):
        g.polygon(pts, fill=col, outline=(30, 30, 30))
    del view
    return img
