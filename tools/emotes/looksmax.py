#!/usr/bin/env python3
"""Looksmaxxing and bodybuilding poses, hand-keyed: held shapes with small,
deliberate motion (a jaw trace, a slow profile turn, a squeeze and shake),
which keying does better than tracking. Hands that must land on the body
(jaw, hips, the other wrist) are placed with ik.reach, so they touch instead
of floating or sinking in.

Usage: python3 tools/emotes/looksmax.py OUT_DIR [id ...]
"""
import json
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from choreo import ELBOW, KNEE, clip, clip_intro, hold, pose  # noqa: E402
from flow import flow  # noqa: E402
from ik import reach  # noqa: E402


def _unbend(p, spine):
    """A point given in the body's frame, seen from a chest bent `spine`
    degrees forward at the waist (models.rs body_bend, axis 0)."""
    if p is None or not spine:
        return p
    t = -math.radians(spine)
    x, y, z = p[0], p[1] - 7.0, p[2]
    return (x, 7.0 + y * math.cos(t) - z * math.sin(t), y * math.sin(t) + z * math.cos(t))


def arm(side, target, elbow=None, spine=0.0):
    rot, bend, _ = reach(f'{side}_arm', _unbend(target, spine), elbow=_unbend(elbow, spine))
    return {f'{side}_arm': rot, f'{side}_arm_bend': bend}


def mewing():
    # Chin up, a finger tracing the jawline from chin to ear while the head
    # turns to show the profile; the other hand in a pocket.
    pocket = dict(left_arm=[10, 0, -6], left_arm_bend=[34, ELBOW])
    chin = pose(**pocket, **arm('right', (-1.5, -0.2, -5.4)), head=[-12, 0, 4], root=[-3, 0, 0],
                right_leg_bend=[6, KNEE], left_leg_bend=[10, KNEE])
    jaw = pose(**pocket, **arm('right', (-4.6, -1.2, -2.6)), head=[-15, 34, 6], root=[-4, -6, 0],
               right_leg_bend=[6, KNEE], left_leg_bend=[10, KNEE])
    held = hold(jaw, head=[-16, 38, 7])
    return 'Mewing Streak', clip(84, 4, [(0, chin), (1.2, jaw), (2.6, held), (3.4, chin)])


def jawline():
    # Both hands frame the jaw (a V under the chin); profile left, then right.
    frame = {**arm('right', (-3.6, -0.6, -4.4), elbow=(-8, 7, -3)), **arm('left', (3.6, -0.6, -4.4), elbow=(8, 7, -3))}
    front = pose(**frame, head=[-10, 0, 0], root=[-3, 0, 0])
    left = pose(**frame, head=[-12, 42, 4], root=[-3, -8, 0])
    right = pose(**frame, head=[-12, -42, -4], root=[-3, 8, 0])
    return 'Jawline Check', clip(90, 8, [(0, front), (1.5, left), (3, left), (4, front), (5.5, right), (7, right)])


def mog_stance():
    # Chest out, shoulders back, a slow look down the nose, a nod.
    base = dict(root=[-7, 0, 0], right_arm=[16, 0, 16], left_arm=[16, 0, -16], right_arm_bend=[12, ELBOW],
                left_arm_bend=[12, ELBOW], right_leg=[0, 0, 7], left_leg=[0, 0, -7],
                right_leg_bend=[4, KNEE], left_leg_bend=[4, KNEE])
    a = pose(**base, head=[14, 10, 0])
    b = pose(**base, head=[22, 6, 0], root_pos=[0, 0.4, 0])
    c = hold(a, root=[-9, 0, 0], head=[12, 14, 0])
    return 'Mog Stance', clip(64, 4, [(0, a), (1, b), (2, c), (3, a)])


def hunter_eyes():
    # Lean in towards whoever is looking, slow, chin down, hands in pockets.
    pockets = {**arm('right', (-5.2, 10.5, 1.0)), **arm('left', (5.2, 10.5, 1.0))}
    back = pose(**pockets, head=[6, 0, 0])
    lean = pose(**pockets, root=[12, 0, 0], root_pos=[0, 0.6, -2.5], head=[10, -6, 0],
                right_leg_bend=[10, KNEE], left_leg_bend=[10, KNEE])
    scan = hold(lean, head=[10, 8, 0])
    return 'Hunter Eyes', clip(60, 4, [(0, back), (1.2, lean), (2.4, scan), (3.3, lean)])


def got_mogged():
    # Somebody walked in: shrink, shoulders in, arms hugging, glance away,
    # a small nervous shiver.
    stand = pose(head=[0, 0, 0])
    hug = {**arm('right', (3.5, 5, -4.5)), **arm('left', (-3.5, 6, -4.5))}
    shrink = pose(**hug, root=[16, 0, 0], root_pos=[0, 3.0, 0], head=[26, -24, 0],
                  right_leg=[-14, 0, -4], left_leg=[-14, 0, 4], right_leg_bend=[34, KNEE], left_leg_bend=[34, KNEE])
    shiver = hold(shrink, root=[16, 0, 3], head=[28, -28, 2])
    shiver2 = hold(shrink, root=[16, 0, -3], head=[26, -20, -2])
    keys = [(0, stand), (0.5, shrink), (0.9, shiver), (1.1, shiver2), (1.3, shiver), (1.5, shiver2)]
    return 'Got Mogged', clip_intro(1.7, keys, 0.9)


def double_bi():
    # Front double biceps: upper arms level, forearms up, chest high, a
    # squeeze and shake on the beat.
    hit = pose(right_arm=[-8, 0, 84], right_arm_bend=[104, 90.0], left_arm=[-8, 0, -84], left_arm_bend=[104, -90.0],
               root=[-6, 0, 0], head=[-6, 0, 0], right_leg=[0, 0, 9], left_leg=[0, 0, -9],
               right_leg_bend=[10, KNEE], left_leg_bend=[10, KNEE])
    squeeze = hold(hit, right_arm=[-8, 0, 88], left_arm=[-8, 0, -88], right_arm_bend=[120, 90.0],
                   left_arm_bend=[120, -90.0], root_pos=[0, 0.7, 0], head=[-4, 0, 2])
    shake = hold(squeeze, head=[-4, 0, -2], root=[-6, 0, 1])
    return 'Double Bi', clip(96, 2, [(0, hit), (0.8, squeeze), (1.1, shake), (1.4, squeeze)])


def side_chest():
    # Turned three-quarters, front arm across, back hand gripping the wrist,
    # front leg bent on its toes, chest up; squeeze.
    grip = {**arm('right', (0.5, 6.0, -5.5)), **arm('left', (-1.0, 7.0, -6.5))}
    a = pose(**grip, root=[-4, 34, 0], head=[-4, -30, 0], left_leg=[-12, 0, 0], left_leg_bend=[28, KNEE],
             right_leg_bend=[6, KNEE])
    b = hold(a, root=[-6, 36, 0], root_pos=[0, 0.5, 0], head=[-5, -32, 2])
    return 'Side Chest', clip(80, 2, [(0, a), (0.9, b), (1.3, a)])


def most_muscular():
    # The crab: lean in, fists together low in front, shoulders up, head
    # forward, everything clenched and shaking.
    fists = {**arm('right', (-1.5, 10.5, -6.0), elbow=(-8, 5, -2)), **arm('left', (1.5, 10.5, -6.0), elbow=(8, 5, -2))}
    a = pose(**fists, root=[16, 0, 0], root_pos=[0, 1.6, 0], head=[8, 0, 0],
             right_leg=[0, 0, 8], left_leg=[0, 0, -8], right_leg_bend=[22, KNEE], left_leg_bend=[22, KNEE])
    b = hold(a, root=[18, 0, 1.5], root_pos=[0, 1.9, 0], head=[10, 0, 2])
    c = hold(a, root=[18, 0, -1.5], root_pos=[0, 1.9, 0], head=[10, 0, -2])
    return 'Most Muscular', clip(110, 2, [(0, a), (0.6, b), (0.9, c), (1.2, b), (1.5, a)])


def lat_spread():
    # Fists on the waist, elbows flaring forward and out as the back opens.
    tight = {**arm('right', (-4.5, 9.0, -2.0), elbow=(-9, 5, -2)), **arm('left', (4.5, 9.0, -2.0), elbow=(9, 5, -2))}
    wide = {**arm('right', (-4.8, 9.0, -1.0), elbow=(-12, 5, -1)), **arm('left', (4.8, 9.0, -1.0), elbow=(12, 5, -1))}
    a = pose(**tight, root=[-3, 0, 0], head=[-4, 0, 0], right_leg=[0, 0, 8], left_leg=[0, 0, -8])
    b = pose(**wide, root=[-6, 0, 0], root_pos=[0, -0.6, 0], head=[-8, 0, 0], right_leg=[0, 0, 8], left_leg=[0, 0, -8])
    return 'Lat Spread', clip(72, 2, [(0, a), (1, b)])


def with_spine(c, keys, seconds):
    """Add a forward waist bend track from each key pose's 'spine' degrees."""
    c['tracks']['body_bend'] = {'rotation': [[round(t * seconds, 4), [float(p.get('spine', [0.0])[0]), 0.0, 0.0]]
                                             for t, p in keys]}
    return c


def chest_open():
    # Reach down to the lid's front edge, lift it with both hands, bend in
    # over it at the waist and look around inside; held while it is open.
    lid = {**arm('right', (-2.5, 10.0, -9.0), spine=30), **arm('left', (2.5, 10.0, -9.0), spine=30)}
    up = {**arm('right', (-3.0, -1.0, -9.0), spine=8), **arm('left', (3.0, -1.0, -9.0), spine=8)}
    rest = {**arm('right', (-3.5, 8.0, -9.0), spine=34), **arm('left', (3.5, 8.0, -9.0), spine=34)}
    stand = pose()
    reach = pose(**lid, root=[4, 0, 0], root_pos=[0, 1.6, 0], head=[18, 0, 0],
                 right_leg_bend=[22, KNEE], left_leg_bend=[22, KNEE])
    reach['spine'] = [30.0]
    lift = pose(**up, root=[0, 0, 0], root_pos=[0, 0.4, 0], head=[6, 0, 0],
                right_leg_bend=[8, KNEE], left_leg_bend=[8, KNEE])
    lift['spine'] = [8.0]
    lean = pose(**rest, root=[2, 0, 0], root_pos=[0, 1.2, 0], head=[26, 0, 0],
                right_leg_bend=[16, KNEE], left_leg_bend=[16, KNEE])
    lean['spine'] = [34.0]
    look_l = hold(lean, head=[28, 18, 0])
    look_r = hold(lean, head=[26, -18, 0])
    keys = [(0, stand), (0.28, reach), (0.62, lift), (0.95, lean), (1.8, look_l), (2.9, look_r), (3.6, lean)]
    return 'Open Chest', with_spine(clip_intro(3.6, keys, 0.95), keys, 1.0)


ACTIONS = {'action_chest_open': chest_open}

POSES = {
    'emote_mewing': mewing, 'emote_jawline': jawline, 'emote_mog_stance': mog_stance,
    'emote_hunter_eyes': hunter_eyes, 'emote_got_mogged': got_mogged, 'emote_double_bi': double_bi,
    'emote_side_chest': side_chest, 'emote_most_muscular': most_muscular, 'emote_lat_spread': lat_spread,
}


def main():
    out = Path(sys.argv[1])
    only = set(sys.argv[2:])
    for emote_id, make in {**POSES, **ACTIONS}.items():
        if only and emote_id not in only:
            continue
        name, c = make()
        c = flow(c, 'keyed')
        slot = 'action' if emote_id in ACTIONS else 'emote'
        model = {'id': emote_id, 'name': name, 'slot': slot, 'parts': [], 'clips': {'emote': c}}
        (out / f'{emote_id}.json').write_text(json.dumps(model, separators=(',', ':')) + '\n')
        print('POSE', emote_id, name, c['length'])


if __name__ == '__main__':
    main()
