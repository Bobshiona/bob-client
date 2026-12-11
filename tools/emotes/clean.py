#!/usr/bin/env python3
"""Clean a tracked emote the way an animator's cleanup pass does: a
zero-phase Butterworth low-pass on every channel (tracking jitter out, the
hits kept), then keyframe reduction (keys a smooth curve does not need are
dropped, so the motion reads as poses and arcs instead of buzz).

The same two steps as Blender's Graph Editor Smooth (Butterworth) and
Decimate (allowed error); here in numpy so a batch needs no UI.

Usage: clean.py IN.json OUT.json [--cutoff HZ] [--error DEG]
"""
import argparse
import json

import numpy as np
from scipy.signal import butter, filtfilt


def smooth(times, values, cutoff, periodic):
    n = len(times)
    if n < 12:
        return values
    rate = 1.0 / float(np.median(np.diff(times)))
    if cutoff >= rate / 2:
        return values
    b, a = butter(2, cutoff / (rate / 2))
    v = np.degrees(np.unwrap(np.radians(values), axis=0))
    if periodic:
        # A looping dance is filtered round the loop, so the seam stays clean.
        pad = min(n - 1, int(rate))
        ext = np.concatenate([v[-pad:] - v[-1] + v[0], v, v[:pad] - v[0] + v[-1]])
        return filtfilt(b, a, ext, axis=0)[pad:pad + n]
    return filtfilt(b, a, v, axis=0)


def decimate(times, values, error):
    """Ramer-Douglas-Peucker over time: keep a key where the line between its
    neighbours misses it by more than `error`."""
    keep = np.zeros(len(times), bool)
    keep[0] = keep[-1] = True
    stack = [(0, len(times) - 1)]
    while stack:
        i, j = stack.pop()
        if j <= i + 1:
            continue
        u = (times[i + 1:j] - times[i]) / max(times[j] - times[i], 1e-9)
        line = values[i] + (values[j] - values[i]) * u[:, None]
        miss = np.abs(values[i + 1:j] - line).max(axis=1)
        k = int(np.argmax(miss))
        if miss[k] > error:
            m = i + 1 + k
            keep[m] = True
            stack += [(i, m), (m, j)]
    return keep


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('inp')
    ap.add_argument('out')
    ap.add_argument('--cutoff', type=float, default=5.0)
    ap.add_argument('--error', type=float, default=0.6)
    args = ap.parse_args()
    data = json.load(open(args.inp))
    clip = data['clips']['emote']
    periodic = bool(clip.get('loop')) or clip.get('loop_from') is not None
    before = after = 0
    for track in clip['tracks'].values():
        for prop, keys in track.items():
            if not isinstance(keys, list) or len(keys) < 3:
                continue
            t = np.array([k[0] for k in keys], float)
            v = np.array([k[1] for k in keys], float)
            v = smooth(t, v, args.cutoff, periodic)
            err = args.error if prop != 'position' else args.error / 4
            keep = decimate(t, v, err)
            before += len(keys)
            track[prop] = [[round(float(t[i]), 4), [round(float(x), 2) for x in v[i]]]
                           for i in range(len(t)) if keep[i]]
            after += int(keep.sum())
    with open(args.out, 'w') as f:
        json.dump(data, f, separators=(',', ':'))
        f.write('\n')
    print(f'CLEAN keys {before} -> {after}')


if __name__ == '__main__':
    main()
