#!/usr/bin/env python3
"""Draw an emote clip without the game: the player's skeleton, posed with the
client's own interpolation and bone maths, from the front and the side,
optionally beside the source video's frames.

Usage:
  python3 tools/emotes/preview_emote.py EMOTE.json OUT.png [--frames 8]
      [--gif OUT.gif] [--video VIDEO --video-start SECONDS]

It opens no window and needs only Pillow (and OpenCV with --video), so it can
run while the computer is in use. It mirrors models.rs: `part()` turns
Rz·Ry·Rx about each bone's pivot, the root turns about the hips, and a bend
turns the lower half of a limb about the joint (`Bend::apply`).
"""
import argparse
import json
import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw


def sample(keys, t, length, looping):
    """cosmetics.rs `sample`: Catmull-Rom through the keys, wrapping on a loop."""
    if not keys:
        return None
    if len(keys) == 1 or (t <= keys[0][0] and not looping):
        return np.array(keys[0][1], dtype=float)
    if t >= keys[-1][0] and not looping:
        return np.array(keys[-1][1], dtype=float)
    n = len(keys)
    i = max([k for k in range(n) if keys[k][0] <= t], default=n - 1)
    j = i + 1 if i + 1 < n else (0 if looping else i)
    t0 = keys[i][0]
    t1 = keys[j][0] if j > i else keys[j][0] + length
    span = max(t1 - t0, 1e-4)
    u = min(1.0, max(0.0, ((t + length if t < t0 else t) - t0) / span))

    def at(k):
        idx = (i + k) % n if looping else min(n - 1, max(0, i + k))
        return np.array(keys[idx][1], dtype=float)

    p0, p1, p2, p3 = at(-1), at(0), at(1), at(2)
    u2, u3 = u * u, u * u * u
    return 0.5 * (2 * p1 + (-p0 + p2) * u + (2 * p0 - 5 * p1 + 4 * p2 - p3) * u2
                  + (-p0 + 3 * p1 - 3 * p2 + p3) * u3)


def clip_time(clip, t):
    """Clip::at: intro once, then the loop from `loop_from`."""
    length = clip['length']
    if clip.get('loop'):
        return t % max(length, 1e-3)
    loop_from = clip.get('loop_from')
    if loop_from is not None and t > length:
        span = max(length - loop_from, 1e-3)
        return loop_from + (t - loop_from) % span
    return min(t, length)


def pose(clip, name, t):
    track = clip['tracks'].get(name)
    if not track:
        return None, None
    looping = bool(clip.get('loop'))
    rot = sample(track.get('rotation', []), t, clip['length'], looping)
    pos = sample(track.get('position', []), t, clip['length'], looping)
    return rot, pos


def rx(a):
    c, s = math.cos(a), math.sin(a)
    return np.array([[1, 0, 0], [0, c, -s], [0, s, c]])


def ry(a):
    c, s = math.cos(a), math.sin(a)
    return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])


def rz(a):
    c, s = math.cos(a), math.sin(a)
    return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]])


def zyx(deg):
    x, y, z = (math.radians(v) for v in deg)
    return rz(z) @ ry(y) @ rx(x)


def bend_point(p, angle, axis, pivot):
    """Bend::apply for a point below the joint."""
    d = p - pivot
    if d[1] <= 0:
        return p
    a = np.array([math.cos(axis), 0.0, math.sin(axis)])
    c, s = math.cos(angle), math.sin(angle)
    return pivot + d * c + np.cross(a, d) * s + a * np.dot(a, d) * (1 - c)


# Bone: (pivot, box x centre, joint y, end y), all in model pixels
# (x left, y down, z back). Arms and legs as models.rs draws them.
LIMBS = {
    'right_arm': ((-5.0, 2.0, 0.0), -1.0, 4.0, 10.0),
    'left_arm': ((5.0, 2.0, 0.0), 1.0, 4.0, 10.0),
    'right_leg': ((-1.9, 12.0, 0.0), 0.0, 6.0, 12.0),
    'left_leg': ((1.9, 12.0, 0.0), 0.0, 6.0, 12.0),
}


def skeleton(clip, t):
    """Model-pixel line segments for the posed player at clip time t."""
    t = clip_time(clip, t)
    root_rot, root_pos = pose(clip, 'root', t)
    middle = np.array([0.0, 12.0, 0.0])
    root_r = zyx(root_rot) if root_rot is not None else np.eye(3)
    offset = root_pos if root_pos is not None else np.zeros(3)

    def place(p):
        return offset + middle + root_r @ (np.asarray(p, float) - middle)

    # The spine (models.rs): the chest turns about the waist; head and arms
    # ride on it, the hips stay.
    waist = np.array([0.0, 7.0, 0.0])
    spine, _ = pose(clip, 'body_bend', t)
    if spine is not None and abs(spine[0]) > 1e-3:
        ax = math.radians(spine[1])
        axis = np.array([math.cos(ax), 0.0, math.sin(ax)])
        ang = math.radians(spine[0])

        def chest(p):
            d = np.asarray(p, float) - waist
            c, s = math.cos(ang), math.sin(ang)
            return waist + d * c + np.cross(axis, d) * s + axis * np.dot(axis, d) * (1 - c)
    else:
        def chest(p):
            return np.asarray(p, float)

    lines = []
    body = [chest((-4, 0, 0)), chest((4, 0, 0)), chest((4, 7, 0)), (4, 12, 0), (-4, 12, 0),
            chest((-4, 7, 0)), chest((-4, 0, 0))]
    lines.append(('body', [place(p) for p in body]))
    head_rot, _ = pose(clip, 'head', t)
    hr = zyx(head_rot) if head_rot is not None else np.eye(3)
    cube = [(-4, -8, -4), (4, -8, -4), (4, 0, -4), (-4, 0, -4), (-4, -8, -4)]
    lines.append(('head', [place(chest(hr @ np.array(p, float))) for p in cube]))
    nose = [(0, -4, -4), (0, -4, -6)]
    lines.append(('nose', [place(chest(hr @ np.array(p, float))) for p in nose]))
    for bone, (pivot, cx, joint, end) in LIMBS.items():
        rot, _ = pose(clip, bone, t)
        r = zyx(rot) if rot is not None else np.eye(3)
        b, _ = pose(clip, bone + '_bend', t)
        pts = [np.array([cx, -2.0 if 'arm' in bone else 0.0, 0.0]), np.array([cx, joint, 0.0]),
               np.array([cx, end, 0.0])]
        if b is not None and abs(b[0]) > 1e-3:
            piv = np.array([cx, joint, 0.0])
            pts[2] = bend_point(pts[2], math.radians(b[0]), math.radians(b[1]), piv)
        on = chest if 'arm' in bone else (lambda q: np.asarray(q, float))
        lines.append((bone, [place(on(np.array(pivot) + r @ p)) for p in pts]))
    return lines


COLOURS = {'body': (60, 170, 170), 'head': (90, 60, 40), 'nose': (200, 40, 40),
           'right_arm': (40, 90, 220), 'right_leg': (40, 90, 220),
           'left_arm': (230, 130, 30), 'left_leg': (230, 130, 30)}


def draw(lines, size, view):
    """Front: the player faces you (their right on your left). Side: seen
    from their right, facing right."""
    img = Image.new('RGB', size, (235, 240, 245))
    g = ImageDraw.Draw(img)
    scale = size[1] / 40.0
    ox, oy = size[0] / 2, size[1] * 0.25

    def screen(p):
        x = p[0] if view == 'front' else -p[2]
        return (ox + x * scale, oy + p[1] * scale)

    g.line([(0, oy + 24 * scale), (size[0], oy + 24 * scale)], fill=(150, 150, 150), width=1)
    order = ['left_leg', 'left_arm', 'body', 'head', 'nose', 'right_leg', 'right_arm']
    if view == 'side':
        order = ['left_leg', 'left_arm', 'body', 'head', 'right_leg', 'right_arm', 'nose']
    by = dict(lines)
    for name in order:
        pts = [screen(p) for p in by[name]]
        width = max(2, int(scale * (4 if name.endswith(('arm', 'leg')) else 1)))
        g.line(pts, fill=COLOURS[name], width=width, joint='curve')
    g.text((4, 4), view, fill=(0, 0, 0))
    return img


def video_frames(video, start, times, height):
    import cv2
    cap = cv2.VideoCapture(str(video))
    out = []
    for t in times:
        cap.set(cv2.CAP_PROP_POS_MSEC, (start + t) * 1000.0)
        ok, bgr = cap.read()
        if not ok:
            out.append(Image.new('RGB', (height * 9 // 16, height), (0, 0, 0)))
            continue
        img = Image.fromarray(cv2.cvtColor(bgr, cv2.COLOR_BGR2RGB))
        w, h = img.size
        img = img.resize((max(1, w * height // h), height))
        out.append(img)
    return out


def render(clip, out, frames=8, gif=None, video=None, video_start=0.0, cell=(180, 260)):
    length = clip['length']
    times = [length * k / frames for k in range(frames)]
    vids = video_frames(video, video_start, times, cell[1]) if video else None
    columns = []
    for k, t in enumerate(times):
        lines = skeleton(clip, t)
        parts = []
        if vids:
            parts.append(vids[k])
        parts += [draw(lines, cell, 'front'), draw(lines, (cell[0] * 3 // 4, cell[1]), 'side')]
        w = sum(p.size[0] for p in parts)
        col = Image.new('RGB', (w, cell[1] + 16), (255, 255, 255))
        x = 0
        for p in parts:
            col.paste(p, (x, 16))
            x += p.size[0]
        ImageDraw.Draw(col).text((4, 2), f't={t:.2f}s', fill=(0, 0, 0))
        columns.append(col)
    per_row = 2 if vids else 4
    rows = [columns[i:i + per_row] for i in range(0, len(columns), per_row)]
    W = max(sum(c.size[0] for c in r) for r in rows)
    H = sum(max(c.size[1] for c in r) for r in rows)
    sheet = Image.new('RGB', (W, H), (255, 255, 255))
    y = 0
    for r in rows:
        x = 0
        for c in r:
            sheet.paste(c, (x, y))
            x += c.size[0]
        y += max(c.size[1] for c in r)
    sheet.save(out)
    if gif:
        n = max(12, int(length * 15))
        gt = [length * k / n for k in range(n)]
        gv = video_frames(video, video_start, gt, cell[1]) if video else None
        shots = []
        for k, t in enumerate(gt):
            lines = skeleton(clip, t)
            parts = ([gv[k]] if gv else []) + [draw(lines, cell, 'front'), draw(lines, (cell[0] * 3 // 4, cell[1]), 'side')]
            frame = Image.new('RGB', (sum(p.size[0] for p in parts), cell[1]), (255, 255, 255))
            x = 0
            for p in parts:
                frame.paste(p, (x, 0))
                x += p.size[0]
            shots.append(frame)
        shots[0].save(gif, save_all=True, append_images=shots[1:], duration=int(1000 * length / n), loop=0)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('emote')
    ap.add_argument('out')
    ap.add_argument('--frames', type=int, default=8)
    ap.add_argument('--gif')
    ap.add_argument('--video')
    ap.add_argument('--video-start', type=float, default=0.0)
    args = ap.parse_args()
    clip = json.loads(Path(args.emote).read_text())['clips']['emote']
    render(clip, args.out, args.frames, args.gif, args.video, args.video_start)
    print('PREVIEW', args.out, args.gif or '')


if __name__ == '__main__':
    main()
