"""Turn a tracked clip into an animator's clip: key poses on the beat grid,
pushed a little past life, eased between, the way hand-made Minecraft emotes
(Emotecraft and the clients built on it) are keyed.

Tracked motion is literal: every wobble of a real body, timed a few frames
either side of the music. On the blocky model that reads as noise. Here each
half-beat gets one key, taken where the dancer actually holds a pose inside
that slot (the stillest moment), so hits land on the beat; limbs are
exaggerated, the head and spine are calmed, and the keys are joined with an
in-out sine so moves snap and settle instead of drifting.
"""
import math

import numpy as np

from preview_emote import LIMBS, bend_point, zyx

# Gain about each channel's average pose: arms and legs read bigger, the
# head and torso calmer (big head rolls and waist folds look broken on a box).
GAIN = {
    'right_arm': 1.2, 'left_arm': 1.2, 'right_leg': 1.1, 'left_leg': 1.1,
    'head': 0.7, 'body': 1.0, 'body_bend': 0.9, 'root': 0.9,
    'right_arm_bend': 1.15, 'left_arm_bend': 1.15, 'right_leg_bend': 1.05, 'left_leg_bend': 1.05,
}
# Hard limits, degrees, on (bone, channel) after the gain.
LIMIT = {
    ('head', 0): 30.0, ('head', 1): 45.0, ('head', 2): 10.0,
    ('root', 0): 18.0, ('root', 2): 14.0,
    ('body', 1): 45.0, ('body_bend', 0): 30.0,
}
# How far an eased segment is from linear: 1 stops dead on every key (robotic),
# 0 never settles (floaty). Hand-keyed emotes sit near 0.7.
SNAP = 0.7
# On-the-beat accents, degrees: the head nods and the chest drops into the count.
ACCENT_NOD = 6.0
ACCENT_CHEST = 3.0


def _lerp_keys(keys, t, length):
    """Linear sample of dense keys [[t, [x, y, z]], ...] at t (looping)."""
    t %= length
    if t <= keys[0][0]:
        return list(keys[0][1])
    for (t0, a), (t1, b) in zip(keys, keys[1:]):
        if t0 <= t <= t1:
            u = (t - t0) / max(t1 - t0, 1e-9)
            return [x + (y - x) * u for x, y in zip(a, b)]
    return list(keys[-1][1])


def _angles(bone, kind):
    return kind == 'rotation'


def limb_points(p, bone):
    """Centre line of a limb, model pixels before the root turn (x left, y down)."""
    pivot, cx, joint, end = LIMBS[bone]
    rot = p.get((bone, 'rotation'), [0.0, 0.0, 0.0])
    r = zyx(rot)
    bend = p.get((bone + '_bend', 'rotation'))
    top = -1.0 if 'arm' in bone else 1.0
    out = []
    for y in np.linspace(top, end, 7):
        q = np.array([cx, y, 0.0])
        if bend and bend[0] > 1e-3 and y > joint:
            q = bend_point(q, math.radians(bend[0]), math.radians(bend[1]), np.array([cx, joint, 0.0]))
        out.append(np.array(pivot) + r @ q)
    return out


def _arm_inside(p, bone):
    """How deep the arm's box sinks into the torso (0 when clear)."""
    depth = 0.0
    for q in limb_points(p, bone)[2:]:
        x, y, z = q
        if 0.5 < y < 12.5:
            dx = 5.6 - abs(x)
            dz = 3.6 - abs(z)
            if dx > 0 and dz > 0:
                depth += min(dx, dz)
    return depth


def _legs_overlap(p):
    a, b = limb_points(p, 'right_leg'), limb_points(p, 'left_leg')
    depth = 0.0
    for qa, qb in zip(a[2:], b[2:]):
        if abs(qa[1] - qb[1]) < 3.0:
            dx = 3.6 - (qb[0] - qa[0])
            dz = 3.6 - abs(qa[2] - qb[2])
            if dx > 0 and dz > 0:
                depth += min(dx, dz)
    return depth


def unclip(p):
    """Turn limbs out of the body: arms out of the torso, legs off each other,
    by the smallest turn that clears them (forward or outward)."""
    for bone in ('right_arm', 'left_arm'):
        key = (bone, 'rotation')
        if key not in p:
            continue
        for _ in range(24):
            now = _arm_inside(p, bone)
            if now <= 0.0:
                break
            best = None
            for axis, step in ((0, -4.0), (2, 4.0), (2, -4.0), (0, 4.0)):
                p[key][axis] += step
                after = _arm_inside(p, bone)
                p[key][axis] -= step
                if best is None or after < best[0]:
                    best = (after, axis, step)
            if best[0] >= now:
                break
            p[key][best[1]] += best[2]
    if ('right_leg', 'rotation') in p and ('left_leg', 'rotation') in p:
        for _ in range(16):
            if _legs_overlap(p) <= 0.0:
                break
            # Splay both legs a little; right leg's outward is +z here.
            p[('right_leg', 'rotation')][2] += 2.0
            p[('left_leg', 'rotation')][2] -= 2.0
            if _legs_overlap(p) > 0.0:
                continue


def keypose(clip, length, slots, fps=30, accent_every=None):
    """`clip`: a baked clip whose length is about `length` seconds and that
    loops; `slots`: key poses per loop. Returns a new clip of exactly `length`
    seconds with keys at `fps`. With `accent_every` (keys per beat), every
    beat's key gets a performer's accent: a small head nod and chest drop,
    the way a dancer hits the count."""
    src_len = clip['length']
    scale = src_len / length
    step = length / slots
    tracks = clip['tracks']
    channels = [(bone, kind) for bone, kinds in tracks.items() for kind in kinds
                if len(kinds[kind]) > 1]

    def pose(t):
        return {c: _lerp_keys(tracks[c[0]][c[1]], t * scale, src_len) for c in channels}

    def busy(t, dt=1.0 / 60):
        a, b = pose(t - dt), pose(t + dt)
        total = 0.0
        for c in channels:
            if c[0].endswith('_bend'):
                total += abs(b[c][0] - a[c][0])
            elif c[1] == 'rotation' and c[0] != 'root':
                total += sum(abs(y - x) for x, y in zip(a[c], b[c]))
        return total

    keys = []
    for k in range(slots):
        centre = k * step
        # The stillest moment within a third of a slot of the grid point.
        best_t, best_v = centre, None
        for j in range(-6, 7):
            t = centre + j * step * 0.3 / 6
            v = busy(t)
            # Prefer the grid itself when moments tie.
            v *= 1.0 + 0.04 * abs(j)
            if best_v is None or v < best_v:
                best_t, best_v = t, v
        keys.append(pose(best_t))

    # Exaggerate about each channel's mean, then clamp.
    for c in channels:
        bone, kind = c
        gain = GAIN.get(bone, 1.0)
        if bone == 'root' and kind == 'position':
            gain = 1.0
        width = len(keys[0][c])
        for i in range(width):
            if bone.endswith('_bend') and i != 0:
                continue  # the bend's axis and spare channel stay as tracked
            mean = sum(p[c][i] for p in keys) / len(keys)
            for p in keys:
                v = mean + (p[c][i] - mean) * gain
                lim = LIMIT.get((bone, i))
                if lim is not None and kind == 'rotation':
                    v = max(-lim, min(lim, v))
                if bone.endswith('_bend') and i == 0:
                    # Past this a box limb folds flat onto itself.
                    v = max(0.0, min(130.0, v))
                p[c][i] = v

    if accent_every:
        for k, p in enumerate(keys):
            if k % accent_every == 0:
                if ('head', 'rotation') in p:
                    p[('head', 'rotation')][0] += ACCENT_NOD
                if ('body_bend', 'rotation') in p:
                    p[('body_bend', 'rotation')][0] = min(LIMIT[('body_bend', 0)],
                                                          p[('body_bend', 'rotation')][0] + ACCENT_CHEST)
    for p in keys:
        unclip(p)

    # Join the keys: eased, looping. Bend axes take the short way round.
    out = {}
    count = int(round(length * fps))
    for c in channels:
        bone, kind = c
        dense = []
        for f in range(count + 1):
            t = min(length, f / fps)
            k = min(int(t / step), slots - 1)
            u = (t - k * step) / step
            e = (1 - SNAP) * u + SNAP * (0.5 - 0.5 * math.cos(math.pi * u))
            a, b = keys[k][c], keys[(k + 1) % slots][c]
            v = []
            for i, (x, y) in enumerate(zip(a, b)):
                if bone.endswith('_bend') and i == 1:
                    y = x + (y - x + 180) % 360 - 180
                v.append(round(x + (y - x) * e, 2))
            dense.append([round(t, 4), v])
        out.setdefault(bone, {})[kind] = dense
    for bone, kinds in tracks.items():
        for kind, ks in kinds.items():
            if len(ks) <= 1:
                out.setdefault(bone, {})[kind] = ks
    new = dict(clip)
    new['tracks'] = out
    new['length'] = round(length, 4)
    if new.get('loop_from'):
        new['loop_from'] = round(new['loop_from'] / scale, 4)
    return new
