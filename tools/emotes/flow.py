#!/usr/bin/env python3
"""Make an emote clip move like a body instead of a set of hinges.

The hips, thighs and upper arms keep their keyed timing exactly (they carry
the rhythm). What hangs off them (forearms, shins, the head, the chest)
follows through a damped spring, so it trails a little, overshoots and
settles, the way loose limbs do. Part of every lean is handed to the spine
(`body_bend`, which curls the chest over the hips in the client), and an
upper arm swinging fast drags its forearm into a deeper bend.

Loops are run several times and the last pass kept, so they join seamlessly;
a clip with an intro (`loop_from`) keeps its first pass for the intro.

Usage as a module: `flow(clip, style)` with style 'keyed' (hand-keyed poses,
the full treatment) or 'tracked' (motion that is already natural: only the
spine split and a light follow-through).
"""
import math

from preview_emote import clip_time, sample

FPS = 30
# Spring frequency (Hz) per channel: lower is softer and later.
STIFF = {
    'keyed': {'root': 4.5, 'body': 3.5, 'right_leg': 4.0, 'left_leg': 4.0, 'right_arm': 3.2,
              'left_arm': 3.2, 'head': 2.2, 'bend': 2.6, 'arm_bend': 2.2, 'spine': 2.8},
    'tracked': {'root': 9.0, 'body': 8.0, 'right_leg': 9.0, 'left_leg': 9.0, 'right_arm': 7.0,
                'left_arm': 7.0, 'head': 5.0, 'bend': 6.0, 'arm_bend': 5.0, 'spine': 5.0},
}
DAMPING = {'keyed': 0.55, 'tracked': 0.8}
SPINE_SHARE = {'keyed': 0.4, 'tracked': 0.35}
DRAG = {'keyed': 0.045, 'tracked': 0.02}  # degrees of elbow bend per deg/s of swing


def stiffness(style, name):
    """Spring frequency for a channel, or None to pass it through untouched:
    the hips, thighs and upper arms carry the rhythm and must land exactly
    on the beat; only what hangs off them (forearms, shins, head, chest)
    follows through."""
    table = STIFF[style]
    if name == 'body_bend':
        return table['spine']
    if name.endswith('_arm_bend'):
        return table['arm_bend']
    if name.endswith('_bend'):
        return table['bend']
    if name == 'head':
        return table['head']
    return None


def spring(targets, hz, zeta, dt):
    """Critically-ish damped follower of `targets` (a list of floats)."""
    w = 2 * math.pi * hz
    x, v = targets[0], 0.0
    out = []
    # Sub-steps keep stiff springs stable.
    steps = 4
    h = dt / steps
    for target in targets:
        for _ in range(steps):
            a = w * w * (target - x) - 2 * zeta * w * v
            v += a * h
            x += v * h
        out.append(x)
    return out


def flow(clip, style='keyed'):
    length = clip['length']
    looping = bool(clip.get('loop'))
    loop_from = clip.get('loop_from')
    tracks = clip['tracks']
    if length <= 0.05:
        return clip
    span = length if looping else max(length - (loop_from or 0.0), 1e-3)
    passes = 3 if (looping or loop_from is not None) else 1
    total = (0.0 if looping else (loop_from or 0.0)) + span * passes
    if not looping and loop_from is None:
        total = length
    n = max(2, int(round(total * FPS)) + 1)
    dt = total / (n - 1)
    times = [k * dt for k in range(n)]

    def series(name, kind):
        keys = tracks.get(name, {}).get(kind)
        if not keys:
            return None
        return [sample(keys, clip_time(clip, t), length, looping) for t in times]

    zeta = DAMPING[style]
    share = SPINE_SHARE[style]
    raw = {}
    for name, kinds in tracks.items():
        for kind in kinds:
            s = series(name, kind)
            if s is not None:
                raw[(name, kind)] = [list(map(float, v)) for v in s]

    # Hand part of the root's lean (x forward, z sideways) to the spine.
    if ('root', 'rotation') in raw and ('body_bend', 'rotation') not in raw:
        root = raw[('root', 'rotation')]
        bend = []
        for r in root:
            bx, bz = r[0] * share, r[2] * share
            r[0] -= bx
            r[2] -= bz
            bend.append([math.hypot(bx, bz), math.degrees(math.atan2(bz, bx)) if (bx or bz) else 0.0, 0.0])
        # Keep the bend axis steady where the bend is tiny.
        for k in range(1, len(bend)):
            if bend[k][0] < 0.5:
                bend[k][1] = bend[k - 1][1]
        raw[('body_bend', 'rotation')] = bend

    # Upper arms swinging fast drag their forearms into a deeper bend.
    for side in ('right', 'left'):
        arm = raw.get((f'{side}_arm', 'rotation'))
        b = raw.get((f'{side}_arm_bend', 'rotation'))
        if not arm or not b:
            continue
        for k in range(len(arm)):
            j = min(k + 1, len(arm) - 1)
            i = max(k - 1, 0)
            speed = math.dist(arm[j], arm[i]) / max((j - i) * dt, 1e-6)
            b[k][0] = min(165.0, b[k][0] + min(40.0, DRAG[style] * speed))

    smoothed = {}
    for (name, kind), values in raw.items():
        hz = stiffness(style, name)
        channels = list(zip(*values))
        out = []
        for c, column in enumerate(channels):
            column = list(column)
            # The bend axis is an angle on a circle: follow it unwrapped.
            if name.endswith('_bend') and c == 1:
                for k in range(1, len(column)):
                    column[k] = column[k - 1] + (column[k] - column[k - 1] + 180) % 360 - 180
            if (name.endswith('_bend') and c == 2) or hz is None:
                out.append(column)
                continue
            out.append(spring(column, hz, zeta, dt))
        smoothed[(name, kind)] = [list(v) for v in zip(*out)]

    # Back to keys over the clip's own timeline: the intro from the first
    # pass, the loop from the last (settled) pass.
    def pick(values, t):
        if looping:
            u = (passes - 1) * span + t
        elif loop_from is not None and t >= loop_from:
            u = loop_from + (passes - 1) * span + (t - loop_from)
        else:
            u = t
        k = min(n - 1, int(round(u / dt)))
        return values[k]

    count = max(2, int(round(length * FPS)) + (0 if looping else 1))
    key_times = [length * k / count for k in range(count)] if looping else \
        [length * k / (count - 1) for k in range(count)]
    new_tracks = {}
    for (name, kind), values in smoothed.items():
        new_tracks.setdefault(name, {})[kind] = [
            [round(t, 4), [round(v, 2) for v in pick(values, t)]] for t in key_times]
    for name, kinds in tracks.items():
        for kind, keys in kinds.items():
            new_tracks.setdefault(name, {}).setdefault(kind, keys)
    out = dict(clip)
    out['tracks'] = new_tracks
    return out
