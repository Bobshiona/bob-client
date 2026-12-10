"""Reach: arm angles that put a hand on a point (model pixels: x to the
player's left, y down, z back; the face is at z = -4, the chin at y = 0).
A coarse search then a fine one over the arm's x/z swing, its y twist and the
elbow bend, with the bend axis kept to natural directions (forward, inward,
or up for a flexed arm out to the side). Uses the same limb math as models.rs
via keypose.limb_points."""
import itertools

import numpy as np

from keypose import limb_points

AXES = {'right_arm': [180.0, -135.0, -160.0, 90.0, -90.0], 'left_arm': [180.0, 135.0, 160.0, -90.0, 90.0]}


def _hand(bone, rot, bend):
    p = {(bone, 'rotation'): list(rot), (bone + '_bend', 'rotation'): [bend[0], bend[1], 0.0]}
    pts = limb_points(p, bone)
    return pts[-1], pts[3]


def reach(bone, target, elbow=None, axis=None, prefer=None):
    """-> (rotation [x, y, z], bend [deg, axis]) whose hand is nearest `target`.
    `elbow` optionally a point the elbow should be near (weighted less);
    `axis` fixes the bend axis; `prefer` a rotation to stay close to."""
    target = np.asarray(target, float)
    axes = [axis] if axis is not None else AXES[bone]

    def cost(x, y, z, b, a):
        hand, mid = _hand(bone, (x, y, z), (b, a))
        c = np.linalg.norm(hand - target)
        if elbow is not None:
            c += 0.35 * np.linalg.norm(mid - np.asarray(elbow, float))
        if prefer is not None:
            c += 0.01 * (abs(x - prefer[0]) + abs(z - prefer[2]))
        return c + 0.004 * abs(y) + 0.002 * b

    best = None
    # A shoulder's real range: no swinging over the head and round.
    zs = range(-40, 121, 10) if bone == 'right_arm' else range(-120, 41, 10)
    for x, y, z, b, a in itertools.product(range(-150, 41, 10), (-30, 0, 30), zs, range(0, 131, 10), axes):
        c = cost(x, y, z, b, a)
        if best is None or c < best[0]:
            best = (c, x, y, z, b, a)
    _, x, y, z, b, a = best
    for step in (6, 3, 1):
        improved = True
        while improved:
            improved = False
            for dx, dy, dz, db in itertools.product((-step, 0, step), repeat=4):
                if not (dx or dy or dz or db):
                    continue
                nb = min(130, max(0, b + db))
                if not -160 <= x + dx <= 50 or abs(y + dy) > 45:
                    continue
                c = cost(x + dx, y + dy, z + dz, nb, a)
                if c < best[0] - 1e-6:
                    best = (c, x + dx, y + dy, z + dz, nb, a)
                    _, x, y, z, b, a = best
                    improved = True
    return [round(x, 1), round(y, 1), round(z, 1)], [round(b, 1), a], round(best[0], 2)
