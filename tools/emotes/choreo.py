#!/usr/bin/env python3
"""Hand-keyed viral dances for Bob's emotes, written as poses on the beat.

Usage: python3 tools/emotes/choreo.py OUT_DIR [id ...]

Each dance is a loop of poses at beat positions at its own tempo. A pose sets
the player's bones in the model's axes, in degrees:
- arms and legs `[x, y, z]`: negative x swings forward; positive z swings the
  hanging right limb out to its side, negative z the left (z turns about the
  body's axis after x, so on a raised arm the signs flip);
- `<limb>_bend` `[degrees, axis]`: elbows bend forward with axis 180, knees
  backward with axis 0 (the client draws bendy limbs);
- `root` `[x, y, z]` turns the whole body about the hips (positive x leans
  forward, y turns, positive z tilts to the player's left) and `root_pos`
  moves it in pixels (positive y is down);
- `head` and `body` as Minecraft's own model angles.
Keys interpolate with Catmull-Rom splines in the client and the loop wraps.
"""
import json
import sys
from pathlib import Path

BONES = ['head', 'body', 'right_arm', 'left_arm', 'right_leg', 'left_leg', 'root']
BENDS = ['right_arm_bend', 'left_arm_bend', 'right_leg_bend', 'left_leg_bend']
ELBOW, KNEE = 180.0, 0.0


def pose(**kw):
    p = {b: [0.0, 0.0, 0.0] for b in BONES}
    p['root_pos'] = [0.0, 0.0, 0.0]
    p['right_arm_bend'] = [8.0, ELBOW]
    p['left_arm_bend'] = [8.0, ELBOW]
    p['right_leg_bend'] = [4.0, KNEE]
    p['left_leg_bend'] = [4.0, KNEE]
    for k, v in kw.items():
        p[k] = [float(x) for x in v]
    return p


def mirror(p):
    """The same pose on the other side."""
    m = {}
    for k, v in p.items():
        if k.startswith('right_'):
            k2 = 'left_' + k[6:]
        elif k.startswith('left_'):
            k2 = 'right_' + k[5:]
        else:
            k2 = k
        if k2.endswith('_bend'):
            m[k2] = list(v)
        elif k2 in ('root', 'head', 'body'):
            m[k2] = [v[0], -v[1], -v[2]]
        elif k2 == 'root_pos':
            m[k2] = [-v[0], v[1], v[2]]
        else:
            m[k2] = [v[0], -v[1], -v[2]]
    return m


def blend(a, b, t):
    return {k: [x + (y - x) * t for x, y in zip(a[k], b[k])] for k in a}


def clip(bpm, beats, keys):
    """`keys`: (beat, pose) pairs inside one loop of `beats` beats."""
    seconds = 60.0 / bpm
    length = beats * seconds
    tracks = {}
    for name in BONES + BENDS:
        pad = [0.0] if name in BENDS else []
        kind_keys = [[round(b * seconds, 4), [round(x, 2) for x in p[name] + pad]] for b, p in keys]
        tracks.setdefault(name, {})['rotation'] = kind_keys
    tracks['root']['position'] = [[round(b * seconds, 4), [round(x, 2) for x in p['root_pos']]] for b, p in keys]
    return {'length': round(length, 4), 'loop': True, 'tracks': tracks}


# --- The dances ------------------------------------------------------------


def griddy():
    # Hop on the spot, one heel tapping out in front while the other knee
    # bends; arms swing opposite, and every other tap the hands come up as
    # goggles round the eyes.
    tap = pose(
        root=[-6, 0, 0], root_pos=[0, 0.6, 0],
        right_leg=[-32, 0, 4], right_leg_bend=[4, KNEE],
        left_leg=[18, 0, -2], left_leg_bend=[38, KNEE],
        right_arm=[30, 0, 10], right_arm_bend=[40, ELBOW],
        left_arm=[-48, 0, -8], left_arm_bend=[60, ELBOW],
        head=[-4, 0, 0],
    )
    hop = pose(
        root=[-4, 0, 0], root_pos=[0, -0.8, 0],
        right_leg=[-8, 0, 2], right_leg_bend=[20, KNEE],
        left_leg=[6, 0, -2], left_leg_bend=[22, KNEE],
        right_arm=[0, 0, 12], right_arm_bend=[30, ELBOW],
        left_arm=[-10, 0, -12], left_arm_bend=[30, ELBOW],
    )
    goggles = pose(
        root=[-8, 0, 0], root_pos=[0, 0.6, 0],
        right_leg=[-34, 0, 4], left_leg=[20, 0, -2], left_leg_bend=[40, KNEE],
        right_arm=[-150, 0, 30], right_arm_bend=[130, ELBOW],
        left_arm=[-150, 0, -30], left_arm_bend=[130, ELBOW],
        head=[-8, 0, 0],
    )
    keys = [(0, tap), (0.5, hop), (1, mirror(tap)), (1.5, mirror(hop)),
            (2, goggles), (2.5, hop), (3, mirror(goggles)), (3.5, mirror(hop))]
    return 'Griddy', clip(150, 4, keys)


def l_dance():
    # An L held to the forehead, legs kicking out to the sides in turn on a
    # bounce.
    base = dict(right_arm=[-150, 10, 25], right_arm_bend=[118, ELBOW], head=[-6, 0, 0])
    out_r = pose(**base, root=[0, 0, 6], root_pos=[0, 0.4, 0],
                 right_leg=[0, 0, 32], right_leg_bend=[30, KNEE],
                 left_leg=[0, 0, 0], left_leg_bend=[22, KNEE],
                 left_arm=[20, 0, -30], left_arm_bend=[30, ELBOW])
    mid = pose(**base, root_pos=[0, 1.2, 0], right_leg_bend=[34, KNEE], left_leg_bend=[34, KNEE],
               left_arm=[-10, 0, -20], left_arm_bend=[40, ELBOW])
    out_l = pose(**base, root=[0, 0, -6], root_pos=[0, 0.4, 0],
                 left_leg=[0, 0, -32], left_leg_bend=[30, KNEE],
                 right_leg_bend=[22, KNEE],
                 left_arm=[-30, 0, -14], left_arm_bend=[50, ELBOW])
    keys = [(0, out_r), (0.5, mid), (1, out_l), (1.5, mid)]
    return 'L Dance', clip(124, 2, keys)


def orange_swing():
    # Bouncing side to side, one leg swinging out while both arms scoop
    # across the body the other way, like swimming.
    a = pose(root=[4, 0, -10], root_pos=[0, 1.0, 0],
             right_leg=[-6, 0, 44], right_leg_bend=[16, KNEE], left_leg_bend=[32, KNEE],
             right_arm=[-46, 0, -38], right_arm_bend=[26, ELBOW],
             left_arm=[-24, 0, -62], left_arm_bend=[18, ELBOW], head=[4, 0, -6])
    b = pose(root=[6, 0, 0], root_pos=[0, 2.2, 0],
             right_leg_bend=[42, KNEE], left_leg_bend=[42, KNEE],
             right_arm=[10, 0, 10], right_arm_bend=[30, ELBOW],
             left_arm=[10, 0, -10], left_arm_bend=[30, ELBOW], head=[8, 0, 0])
    keys = [(0, a), (0.5, b), (1, mirror(a)), (1.5, b)]
    return 'Orange Swing', clip(118, 2, keys)


def twerk():
    # Squatting low, bent forward with hands on the knees, looking ahead;
    # the hips pop up and back on every half beat with a small side rock.
    down = pose(root=[42, 0, 0], root_pos=[0, 3.2, 0],
                right_leg=[-36, 0, 10], right_leg_bend=[58, KNEE],
                left_leg=[-36, 0, -10], left_leg_bend=[58, KNEE],
                right_arm=[-28, 0, 12], right_arm_bend=[18, ELBOW],
                left_arm=[-28, 0, -12], left_arm_bend=[18, ELBOW],
                head=[-46, 0, 0])
    up = blend(down, pose(root=[50, 0, 0], root_pos=[0, 2.4, -0.8],
                          right_leg=[-30, 0, 10], right_leg_bend=[48, KNEE],
                          left_leg=[-30, 0, -10], left_leg_bend=[48, KNEE],
                          right_arm=[-30, 0, 12], right_arm_bend=[20, ELBOW],
                          left_arm=[-30, 0, -12], left_arm_bend=[20, ELBOW],
                          head=[-52, 0, 0]), 1.0)
    rock_r = dict(up)
    rock_r['root'] = [50, 0, 5]
    rock_l = dict(up)
    rock_l['root'] = [50, 0, -5]
    keys = [(0, down), (0.25, rock_r), (0.5, down), (0.75, up),
            (1, down), (1.25, rock_l), (1.5, down), (1.75, up)]
    return 'Twerk', clip(128, 2, keys)


def sturdy():
    # Getting Sturdy: a low, wide stance, stomping knee lifts in turn, the
    # body twisting and dipping into each stomp with fists pumping at the
    # chest.
    lift = pose(root=[16, 18, 4], root_pos=[0, 2.0, 0],
                right_leg=[-58, 0, 12], right_leg_bend=[84, KNEE],
                left_leg=[-8, 0, -16], left_leg_bend=[40, KNEE],
                right_arm=[-70, 0, 24], right_arm_bend=[110, ELBOW],
                left_arm=[-30, 0, -30], left_arm_bend=[100, ELBOW], head=[6, -10, 0])
    stomp = pose(root=[22, -6, -2], root_pos=[0, 3.0, 0],
                 right_leg=[-14, 0, 18], right_leg_bend=[46, KNEE],
                 left_leg=[-14, 0, -18], left_leg_bend=[46, KNEE],
                 right_arm=[-20, 0, 30], right_arm_bend=[96, ELBOW],
                 left_arm=[-60, 0, -20], left_arm_bend=[112, ELBOW], head=[10, 6, 0])
    keys = [(0, lift), (0.5, stomp), (1, mirror(lift)), (1.5, mirror(stomp))]
    return 'Getting Sturdy', clip(140, 2, keys)


def gangsta_walk():
    # Memphis gangsta walk / jookin: gliding, bouncing footwork, the feet
    # crossing and stepping out on the toes, shoulders loose, leaning back.
    cross = pose(root=[-8, 10, 0], root_pos=[0, 0.8, 0],
                 right_leg=[-16, 0, -14], right_leg_bend=[22, KNEE],
                 left_leg=[10, 0, -6], left_leg_bend=[34, KNEE],
                 right_arm=[-24, 0, 6], right_arm_bend=[70, ELBOW],
                 left_arm=[20, 0, -14], left_arm_bend=[60, ELBOW], head=[-6, -8, 0])
    step = pose(root=[-10, -4, 0], root_pos=[0, 1.8, 0],
                right_leg=[-6, 0, 24], right_leg_bend=[38, KNEE],
                left_leg=[4, 0, -18], left_leg_bend=[38, KNEE],
                right_arm=[6, 0, 16], right_arm_bend=[80, ELBOW],
                left_arm=[-14, 0, -16], left_arm_bend=[80, ELBOW], head=[-4, 4, 0])
    keys = [(0, cross), (0.5, step), (1, mirror(cross)), (1.5, mirror(step))]
    return 'Gangsta Walk', clip(132, 2, keys)


def passinho():
    # Brazilian funk passinho: quick feet flicking in and out on the toes,
    # hips shaking, and one hand raised high pumping on the beat.
    # A straight-up Minecraft arm only reaches the top of the head, so the
    # raised arm leans out to the side to read as up from the front. The
    # side swing turns about the body's axis after the raise, so on a raised
    # right arm negative z is outward.
    up = dict(right_arm=[-168, 0, -30], right_arm_bend=[2, ELBOW])
    pump = dict(right_arm=[-158, 0, -38], right_arm_bend=[14, ELBOW])
    a = pose(**up, root=[2, 12, 4], root_pos=[0, 0.6, 0],
             right_leg=[-10, 0, 20], right_leg_bend=[26, KNEE],
             left_leg=[6, 0, -4], left_leg_bend=[30, KNEE],
             left_arm=[-30, 0, -24], left_arm_bend=[70, ELBOW], head=[0, -8, 0])
    b = pose(**pump, root=[4, -8, -4], root_pos=[0, 1.6, 0],
             right_leg=[6, 0, 4], right_leg_bend=[34, KNEE],
             left_leg=[-10, 0, -20], left_leg_bend=[26, KNEE],
             left_arm=[-10, 0, -34], left_arm_bend=[60, ELBOW], head=[2, 6, 0])
    c = dict(a)
    c['right_leg'] = [-4, 0, -8]
    c['left_leg'] = [4, 0, 8]
    keys = [(0, a), (0.25, b), (0.5, c), (0.75, b), (1, a), (1.25, b), (1.5, c), (1.75, b)]
    return 'Passinho', clip(130, 2, keys)


def shoot():
    # Shoot: a hop onto one foot, the other leg kicking forward with the heel
    # out while the opposite arm shoots forward and the other swings back.
    kick = pose(root=[-6, 14, 0], root_pos=[0, -0.6, 0],
                right_leg=[-52, 0, 6], right_leg_bend=[6, KNEE],
                left_leg=[8, 0, 0], left_leg_bend=[24, KNEE],
                left_arm=[-96, 0, 4], left_arm_bend=[6, ELBOW],
                right_arm=[36, 0, 10], right_arm_bend=[20, ELBOW], head=[0, -10, 0])
    land = pose(root=[6, 0, 0], root_pos=[0, 1.6, 0],
                right_leg_bend=[36, KNEE], left_leg_bend=[36, KNEE],
                right_arm=[-10, 0, 14], right_arm_bend=[50, ELBOW],
                left_arm=[-10, 0, -14], left_arm_bend=[50, ELBOW])
    keys = [(0, kick), (0.5, land), (1, mirror(kick)), (1.5, land)]
    return 'Shoot', clip(124, 2, keys)


def shmoney():
    # Shmoney: bouncing with the knees, arms swinging forward and back in
    # turn with loose wrists, the body rocking with them.
    a = pose(root=[6, 12, 0], root_pos=[0, 1.4, 0],
             right_leg_bend=[30, KNEE], left_leg_bend=[30, KNEE],
             right_arm=[-84, 0, -14], right_arm_bend=[70, ELBOW],
             left_arm=[50, 0, -16], left_arm_bend=[24, ELBOW], head=[2, -6, 0])
    b = pose(root=[2, 0, 0], root_pos=[0, 0.2, 0],
             right_leg_bend=[12, KNEE], left_leg_bend=[12, KNEE],
             right_arm=[-10, 0, 8], right_arm_bend=[40, ELBOW],
             left_arm=[-10, 0, -8], left_arm_bend=[40, ELBOW])
    keys = [(0, a), (0.5, b), (1, mirror(a)), (1.5, b)]
    return 'Shmoney', clip(128, 2, keys)


def milly_rock():
    # Milly Rock: stepping side to side, both arms sweeping round in a wide
    # arc at chest height, the body swaying into the step.
    a = pose(root=[0, 18, 8], root_pos=[0, 1.0, 0],
             right_leg=[0, 0, 22], right_leg_bend=[24, KNEE], left_leg_bend=[34, KNEE],
             right_arm=[-80, -30, 60], right_arm_bend=[40, ELBOW],
             left_arm=[-90, 0, 30], left_arm_bend=[70, ELBOW], head=[0, 10, 0])
    b = pose(root=[0, 0, 0], root_pos=[0, 1.8, 0],
             right_leg_bend=[36, KNEE], left_leg_bend=[36, KNEE],
             right_arm=[-48, 0, 22], right_arm_bend=[64, ELBOW],
             left_arm=[-48, 0, -22], left_arm_bend=[64, ELBOW])
    keys = [(0, a), (0.5, b), (1, mirror(a)), (1.5, b)]
    return 'Milly Rock', clip(116, 2, keys)


def nae_nae():
    # Nae Nae: one arm up high waving side to side, the other low, rocking
    # from side to side on bent knees.
    a = pose(root=[2, 6, 8], root_pos=[0, 1.6, 0],
             right_leg_bend=[34, KNEE], left_leg=[0, 0, -10], left_leg_bend=[20, KNEE],
             right_arm=[-170, 0, -32], right_arm_bend=[12, ELBOW],
             left_arm=[-20, 0, -20], left_arm_bend=[60, ELBOW], head=[-6, 6, 0])
    b = pose(root=[2, -6, -8], root_pos=[0, 1.6, 0],
             left_leg_bend=[34, KNEE], right_leg=[0, 0, 10], right_leg_bend=[20, KNEE],
             right_arm=[-170, 0, -10], right_arm_bend=[16, ELBOW],
             left_arm=[-10, 0, -10], left_arm_bend=[60, ELBOW], head=[-6, -6, 0])
    keys = [(0, a), (1, b)]
    return 'Nae Nae', clip(100, 2, keys)


def woah():
    # Hit the Woah: a quick down-and-across arm hit with a body lean,
    # held for a beat and repeated to the other side.
    hit = pose(root=[6, 20, 6], root_pos=[0, 2.0, 0],
               right_leg_bend=[34, KNEE], left_leg_bend=[34, KNEE],
               right_arm=[-60, 0, -40], right_arm_bend=[70, ELBOW],
               left_arm=[-40, 0, -50], left_arm_bend=[20, ELBOW], head=[10, 12, 0])
    hold = dict(hit)
    hold['root_pos'] = [0, 1.6, 0]
    rest = pose(root_pos=[0, 0.4, 0], right_arm_bend=[30, ELBOW], left_arm_bend=[30, ELBOW])
    keys = [(0, rest), (0.35, hit), (1.2, hold), (1.6, rest), (2.0, rest),
            (2.35, mirror(hit)), (3.2, mirror(hold)), (3.6, rest)]
    return 'Hit the Woah', clip(120, 4, keys)


DANCES = {
    'emote_griddy': griddy,
    'emote_take_l': l_dance,
    'emote_orange_swing': orange_swing,
    'emote_twerk': twerk,
    'emote_sturdy': sturdy,
    'emote_gangsta_walk': gangsta_walk,
    'emote_passinho': passinho,
    'emote_shoot': shoot,
    'emote_shmoney': shmoney,
    'emote_milly_rock': milly_rock,
    'emote_nae_nae': nae_nae,
    'emote_woah': woah,
}


def main():
    out = Path(sys.argv[1])
    only = set(sys.argv[2:])
    for emote_id, make in DANCES.items():
        if only and emote_id not in only:
            continue
        name, c = make()
        path = out / f'{emote_id}.json'
        model = {'id': emote_id, 'name': name, 'slot': 'emote', 'parts': [], 'clips': {'emote': c}}
        path.write_text(json.dumps(model, indent=1) + '\n')
        print('DANCE', emote_id, name, c['length'])


if __name__ == '__main__':
    main()
