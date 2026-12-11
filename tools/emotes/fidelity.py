#!/usr/bin/env python3
"""Score a tracked emote against the dancer it came from.

Compares, at matching moments of the loop, where each limb segment points in
the finished clip against where it pointed in the tracked angles
(video_to_emote.py --debug): upper arms, forearms, thighs and shins, in the
body's own frame, so the score is about the limbs, not the camera.

  match  mean angle between finished and tracked segment directions (deg)
  range  how far the finished limbs travel, against the tracked ones (1 = all)
  float  how high the lowest foot sits over the ground (pixels; 16 = a block)
  video  mean angle between finished segments and the dancer's own (deg)
  convert  the same for the tracked angles alone (the conversion's error)

Usage: fidelity.py CLIP.json DEBUG.json [--plot OUT.png]
"""
import argparse
import json
import math

import numpy as np

from blocky import PANTS, posed_boxes
from preview_emote import LIMBS, bend_point, zyx

SEGMENTS = [(b, part) for b in ('right_arm', 'left_arm', 'right_leg', 'left_leg') for part in (0, 1)]


def directions(rot, bend, bone):
    """Unit directions (upper, lower) of a limb in the body frame."""
    pivot, cx, joint, end = LIMBS[bone]
    r = zyx(rot)
    top = np.array([cx, -1.0 if 'arm' in bone else 0.0, 0.0])
    knee = np.array([cx, joint, 0.0])
    tip = np.array([cx, end, 0.0])
    if bend and bend[0] > 1e-3:
        tip = bend_point(tip, math.radians(bend[0]), math.radians(bend[1]), knee)
    a, b, c = r @ top, r @ knee, r @ tip
    u, v = b - a, c - b
    return u / np.linalg.norm(u), v / np.linalg.norm(v)


def frame_pose(get):
    out = {}
    for bone in ('right_arm', 'left_arm', 'right_leg', 'left_leg'):
        up, low = directions(get(bone), get(bone + '_bend'), bone)
        out[(bone, 0)], out[(bone, 1)] = up, low
    return out


def clip_sampler(clip):
    tracks = clip['tracks']

    def at(bone, t):
        keys = tracks.get(bone, {}).get('rotation')
        if not keys:
            return [0.0, 0.0, 0.0]
        if len(keys) == 1:
            return keys[0][1]
        t %= clip['length']
        for (t0, a), (t1, b) in zip(keys, keys[1:]):
            if t0 <= t <= t1:
                u = (t - t0) / max(t1 - t0, 1e-9)
                return [x + (y - x) * u for x, y in zip(a, b)]
        return keys[-1][1]
    return at


def score(clip, debug, samples=120):
    frames = debug['frames']
    at = clip_sampler(clip)
    length = clip['length']
    errs = {s: [] for s in SEGMENTS}
    tracked = {s: [] for s in SEGMENTS}
    final = {s: [] for s in SEGMENTS}
    floats = []
    truth_final, truth_tracked = [], []
    dirs = debug.get('dirs')
    for k in range(samples):
        u = k / samples
        fr = frames[min(len(frames) - 1, int(round(u * (len(frames) - 1))))]
        tp = frame_pose(lambda b: fr[b]['rotation'] if b in fr else [0.0, 0.0, 0.0])
        fp = frame_pose(lambda b: at(b, u * length))
        for s in SEGMENTS:
            d = float(np.clip(np.dot(tp[s], fp[s]), -1.0, 1.0))
            errs[s].append(math.degrees(math.acos(d)))
            tracked[s].append(tp[s])
            final[s].append(fp[s])
        dr = dirs[min(len(dirs) - 1, int(round(u * (len(dirs) - 1))))] if dirs else None
        if dr:
            for b, part in SEGMENTS:
                v = np.array(dr[b][part])
                truth_final.append(math.degrees(math.acos(float(np.clip(np.dot(v, fp[(b, part)]), -1, 1)))))
                truth_tracked.append(math.degrees(math.acos(float(np.clip(np.dot(v, tp[(b, part)]), -1, 1)))))
        boxes = posed_boxes(clip, u * length)
        feet = max(c[:, 1].max() for c, _, col in boxes if col == PANTS)
        floats.append(24.0 - feet)

    def travel(dirs):
        d = np.array(dirs)
        m = d.mean(axis=0)
        m /= max(np.linalg.norm(m), 1e-9)
        return float(np.degrees(np.arccos(np.clip(d @ m, -1, 1))).mean())

    per = {f'{b}.{"upper" if p == 0 else "lower"}': round(float(np.mean(errs[(b, p)])), 1)
           for b, p in SEGMENTS}
    rng = np.mean([travel(final[s]) / max(travel(tracked[s]), 1.0) for s in SEGMENTS])
    return {'match': round(float(np.mean([np.mean(v) for v in errs.values()])), 1),
            'range': round(float(rng), 2),
            'float': round(float(np.mean(floats)), 2),
            'float_max': round(float(np.max(floats)), 2),
            'video': round(float(np.mean(truth_final)), 1) if truth_final else None,
            'convert': round(float(np.mean(truth_tracked)), 1) if truth_tracked else None,
            'per': per}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('clip')
    ap.add_argument('debug')
    args = ap.parse_args()
    clip = json.load(open(args.clip))
    clip = clip['clips']['emote'] if 'clips' in clip else clip
    print('FIDELITY', json.dumps(score(clip, json.load(open(args.debug)))))


if __name__ == '__main__':
    main()
