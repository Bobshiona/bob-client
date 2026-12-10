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



# --- Gestures ----------------------------------------------------------------
# Elbow bend axes: 180 forward; on the right arm -135 forward-and-inward
# (towards the chest), on the left 135; outward-forward is 160 / -160.


def clip_intro(seconds, keys, loop_from):
    """A gesture played once up to `loop_from` seconds, then the rest looping."""
    c = clip(60.0, seconds, keys)
    c['loop'] = False
    c['loop_from'] = loop_from
    return c


def siuu():
    # Ronaldo's celebration: a hop, a half turn in the air, a wide landing
    # with the arms thrown down and back, chest out, held.
    crouch = pose(root_pos=[0, 2.5, 0], right_leg=[-22, 0, 0], left_leg=[-22, 0, 0],
                  right_leg_bend=[44, KNEE], left_leg_bend=[44, KNEE],
                  right_arm=[30, 0, 8], left_arm=[30, 0, -8], root=[10, 0, 0])
    rise = pose(root=[0, 90, 0], root_pos=[0, -9, 0], right_leg_bend=[50, KNEE], left_leg_bend=[50, KNEE],
                right_arm=[-60, 0, 30], left_arm=[-60, 0, -30], right_arm_bend=[30, ELBOW], left_arm_bend=[30, ELBOW])
    apex = pose(root=[0, 165, 0], root_pos=[0, -11, 0], right_leg=[0, 0, 12], left_leg=[0, 0, -12],
                right_leg_bend=[30, KNEE], left_leg_bend=[30, KNEE],
                right_arm=[-20, 0, 60], left_arm=[-20, 0, -60])
    land = pose(root=[-12, 180, 0], root_pos=[0, 2.0, 0], right_leg=[0, 0, 26], left_leg=[0, 0, -26],
                right_leg_bend=[30, KNEE], left_leg_bend=[30, KNEE],
                right_arm=[28, 0, 42], left_arm=[28, 0, -42], right_arm_bend=[6, ELBOW], left_arm_bend=[6, ELBOW],
                head=[-16, 0, 0])
    hold = dict(land)
    hold['root_pos'] = [0.0, 1.2, 0.0]
    hold['right_leg_bend'] = [20.0, KNEE]
    hold['left_leg_bend'] = [20.0, KNEE]
    breathe = dict(hold)
    breathe['root'] = [-14.0, 180.0, 0.0]
    keys = [(0, crouch), (0.22, rise), (0.45, apex), (0.66, land), (0.9, hold), (1.6, breathe)]
    return 'Suiii Spin', clip_intro(2.3, keys, 0.9)


def ice_cold():
    # Arms wrapped round the chest, shoulders shivering, head tucked.
    # Palmer: arms crossed, hands rubbing the opposite upper arms up and
    # down, shoulders shivering, head tucked.
    a = pose(root=[6, 0, 3], root_pos=[0, 0.6, 0], head=[10, 0, 4],
             right_arm=[-30, 0, 2], right_arm_bend=[132, -118], left_arm=[-22, 0, -2], left_arm_bend=[112, 118],
             right_leg_bend=[12, KNEE], left_leg_bend=[12, KNEE])
    b = pose(root=[6, 0, -3], root_pos=[0, 0.9, 0], head=[10, 0, -4],
             right_arm=[-22, 0, 2], right_arm_bend=[112, -118], left_arm=[-30, 0, -2], left_arm_bend=[132, 118],
             right_leg_bend=[14, KNEE], left_leg_bend=[14, KNEE])
    return 'Icy Palms', clip(240, 2, [(0, a), (1, b)])


def assert_dominance():
    # The T-pose: arms straight out, legs together, nothing moves but a slow turn.
    t = pose(right_arm=[0, 0, 90], left_arm=[0, 0, -90], right_arm_bend=[0, ELBOW], left_arm_bend=[0, ELBOW],
             right_leg_bend=[0, KNEE], left_leg_bend=[0, KNEE])
    u = dict(t)
    u['head'] = [-4.0, 0.0, 0.0]
    return 'Assert Dominance', clip(30, 2, [(0, t), (1, u)])


def sarcastic_clap():
    # Slow, deliberate claps at chest height, head cocked.
    apart = pose(right_arm=[-44, 0, 10], right_arm_bend=[64, 160], left_arm=[-44, 0, -10], left_arm_bend=[64, -160],
                 head=[0, 8, 8], root=[0, 6, 0])
    clap = pose(right_arm=[-50, 0, -6], right_arm_bend=[78, -140], left_arm=[-50, 0, 6], left_arm_bend=[78, 140],
                head=[2, 8, 8], root=[2, 6, 0], root_pos=[0, 0.3, 0])
    return 'Sarcastic Clap', clip(70, 2, [(0, apart), (0.8, clap), (1, apart)])


def fake_tears():
    # Fists rubbing the eyes, hunched over, shoulders heaving with fake sobs.
    a = pose(root=[12, 0, 0], root_pos=[0, 0.8, 0], head=[16, 0, 0],
             right_arm=[-88, 0, -24], right_arm_bend=[100, -165], left_arm=[-82, 0, 24], left_arm_bend=[88, 165],
             right_leg_bend=[14, KNEE], left_leg_bend=[14, KNEE])
    b = pose(root=[10, 0, 0], root_pos=[0, 0.2, 0], head=[13, 0, 0],
             right_arm=[-82, 0, -24], right_arm_bend=[88, -165], left_arm=[-88, 0, 24], left_arm_bend=[100, 165],
             right_leg_bend=[12, KNEE], left_leg_bend=[12, KNEE])
    return 'Fake Tears', clip(200, 2, [(0, a), (1, b)])

DANCES = {
    'emote_siuu': siuu,
    'emote_ice_cold': ice_cold,
    'emote_assert_dominance': assert_dominance,
    'emote_sarcastic_clap': sarcastic_clap,
    'emote_fake_tears': fake_tears,
    'emote_griddy': griddy,
    'emote_take_l': l_dance,
    'emote_orange_swing': orange_swing,
    'emote_twerk': twerk,
    'emote_sturdy': sturdy,
    'emote_gangsta_walk': gangsta_walk,
    'emote_shoot': shoot,
    'emote_shmoney': shmoney,
    'emote_milly_rock': milly_rock,
    'emote_nae_nae': nae_nae,
    'emote_woah': woah,
}



# --- Celebrations --------------------------------------------------------------
# Arm z turns about the body's forward axis after the raise: a hanging right
# arm goes out with +z, a raised one with -z; straight out sideways is ±90.
# Leg y turns a forward leg out to the side.


def hold(p, **kw):
    q = {k: list(v) for k, v in p.items()}
    for k, v in kw.items():
        q[k] = [float(x) for x in v]
    return q


def arms_crossed():
    # Mbappé: hands tucked under the armpits, chin up, composed.
    a = pose(right_arm=[-14, 0, 0], right_arm_bend=[140, -112], left_arm=[-16, 0, 0], left_arm_bend=[138, 112],
             head=[-10, 8, 0], root=[-4, 0, 0], left_leg=[0, 0, -6])
    b = hold(a, head=[-12, 4, 0], root=[-5, 4, 0])
    return "Killin' It Cool", clip(30, 2, [(0, a), (1, b)])


def zen_mode():
    sit = pose(root_pos=[0, 10, 0], root=[-4, 0, 0],
               right_leg=[-90, 40, 0], right_leg_bend=[150, -90], left_leg=[-90, -40, 0], left_leg_bend=[150, 90],
               right_arm=[-44, 0, 20], right_arm_bend=[14, ELBOW], left_arm=[-44, 0, -20], left_arm_bend=[14, ELBOW],
               head=[-4, 0, 0])
    breathe = hold(sit, root=[-7, 0, 0], head=[-8, 0, 0], root_pos=[0, 9.6, 0])
    return 'Viking Zen', clip(20, 2, [(0, sit), (1, breathe)])


def big_brain():
    a = pose(right_arm=[-24, 0, 40], right_arm_bend=[150, -150], head=[-4, -10, -4], root=[0, 8, 0],
             left_arm=[6, 0, -6])
    tap = hold(a, right_arm_bend=[142, -150], head=[-2, -10, -4])
    return 'Think Ford', clip(150, 2, [(0, a), (1, tap)])


def open_arms():
    a = pose(right_arm=[10, 0, 104], left_arm=[10, 0, -104], right_arm_bend=[4, ELBOW], left_arm_bend=[4, ELBOW],
             root=[-10, 0, 0], head=[-14, 0, 0], right_leg=[0, 0, 8], left_leg=[0, 0, -8])
    b = hold(a, right_arm=[12, 0, 110], left_arm=[12, 0, -110], root=[-12, 0, 0])
    return 'Belli Wide', clip(30, 2, [(0, a), (1, b)])


def sky_point():
    a = pose(right_arm=[-10, 0, 152], left_arm=[-10, 0, -152], right_arm_bend=[6, ELBOW], left_arm_bend=[6, ELBOW],
             head=[-30, 0, 0], root=[-6, 0, 0])
    b = hold(a, right_arm=[-14, 0, 156], left_arm=[-14, 0, -156], head=[-34, 0, 0])
    return 'GOAT Point', clip(40, 2, [(0, a), (1, b)])


def the_robot():
    # Stiff, snapping arm pumps; each pose is held, then snaps to the next.
    a = pose(right_arm=[-90, 0, 0], right_arm_bend=[90, ELBOW], left_arm=[0, 0, 0], left_arm_bend=[90, ELBOW],
             head=[0, 20, 0], right_leg_bend=[0, KNEE], left_leg_bend=[0, KNEE])
    b = pose(right_arm=[0, 0, 0], right_arm_bend=[90, ELBOW], left_arm=[-90, 0, 0], left_arm_bend=[90, ELBOW],
             head=[0, -20, 0], right_leg_bend=[0, KNEE], left_leg_bend=[0, KNEE])
    keys = [(0, a), (0.8, a), (1.0, b), (1.8, b)]
    return 'Crouch Bot', clip(100, 2, keys)


def shush():
    a = pose(right_arm=[-36, 0, -8], right_arm_bend=[146, 180], left_arm=[-10, 0, -40], left_arm_bend=[30, ELBOW],
             head=[-6, 0, 0], root=[-4, 0, 0])
    b = hold(a, left_arm=[-14, 0, -46], head=[-8, 6, 0])
    return 'Shh Squad', clip(40, 2, [(0, a), (1, b)])


def samba():
    a = pose(root=[2, 12, 6], root_pos=[0, 1.2, 0], right_leg=[-16, 0, 6], right_leg_bend=[30, KNEE],
             left_leg=[8, 0, -4], left_leg_bend=[14, KNEE],
             right_arm=[-30, 0, 30], right_arm_bend=[70, 160], left_arm=[-60, 0, -20], left_arm_bend=[90, -160])
    keys = [(0, a), (0.5, hold(a, root_pos=[0, 0.4, 0], right_leg=[0, 0, 0], left_leg=[0, 0, 0])),
            (1, mirror(a)), (1.5, hold(mirror(a), root_pos=[0, 0.4, 0], right_leg=[0, 0, 0], left_leg=[0, 0, 0]))]
    return 'Vini Vibes', clip(104, 2, keys)


def calma():
    up = pose(right_arm=[-38, 0, 16], right_arm_bend=[34, ELBOW], left_arm=[-38, 0, -16], left_arm_bend=[34, ELBOW],
              head=[4, 0, 0])
    down = hold(up, right_arm=[-24, 0, 20], left_arm=[-24, 0, -20], root_pos=[0, 1.6, 0],
                right_leg_bend=[24, KNEE], left_leg_bend=[24, KNEE], head=[8, 0, 0])
    return 'Calma Calma', clip(50, 2, [(0, up), (1, down)])


def shuffle_spike():
    ball = dict(right_arm=[-140, 0, -10], right_arm_bend=[16, ELBOW], left_arm=[-30, 0, -20], left_arm_bend=[60, ELBOW])
    land = pose(**ball, root_pos=[0, 1.2, 0], right_leg_bend=[24, KNEE], left_leg_bend=[24, KNEE])
    keys = []
    for k, x in enumerate([-3, -6, -3, 0, 3, 0]):
        air = hold(land, root_pos=[x, -2.5, 0], right_leg=[0, 0, 14 if x < 0 else 4],
                   left_leg=[0, 0, -4 if x < 0 else -14], right_leg_bend=[10, KNEE], left_leg_bend=[10, KNEE])
        keys += [(k, hold(land, root_pos=[x, 1.2, 0])), (k + 0.5, air)]
    return 'Icky Shuffle', clip(140, 6, keys)


def dirty_bird():
    down = pose(right_arm=[-10, 0, 20], right_arm_bend=[130, -100], left_arm=[-10, 0, -20], left_arm_bend=[130, 100],
                root=[14, 0, 0], root_pos=[0, 2.2, 0], right_leg_bend=[40, KNEE], left_leg_bend=[40, KNEE],
                right_leg=[-14, 0, 6], left_leg=[-14, 0, -6], head=[-10, 0, 0])
    up = hold(down, right_arm=[-10, 0, 62], left_arm=[-10, 0, -62], root_pos=[0, 0.6, 0],
              right_leg_bend=[18, KNEE], left_leg_bend=[18, KNEE], head=[4, 0, 0], root=[8, 0, 0])
    return 'Dirty Bird', clip(150, 2, [(0, down), (1, up)])


def squirrel_dance():
    crouch = pose(root=[24, 0, 0], root_pos=[0, 3.2, 0],
                  right_leg=[-30, 0, 18], left_leg=[-30, 0, -18], right_leg_bend=[60, KNEE], left_leg_bend=[60, KNEE],
                  right_arm=[-30, 0, 58], right_arm_bend=[80, ELBOW], left_arm=[-30, 0, -58], left_arm_bend=[80, ELBOW],
                  head=[-20, 10, 0])
    stomp_r = hold(crouch, right_leg=[-44, 0, 18], right_leg_bend=[80, KNEE], head=[-20, -10, 0], root=[24, -6, 0])
    stomp_l = hold(crouch, left_leg=[-44, 0, -18], left_leg_bend=[80, KNEE], head=[-20, 10, 0], root=[24, 6, 0])
    roar = pose(root=[-16, 0, 0], root_pos=[0, 0.6, 0], right_leg=[0, 0, 16], left_leg=[0, 0, -16],
                right_leg_bend=[16, KNEE], left_leg_bend=[16, KNEE],
                right_arm=[-20, 0, 120], right_arm_bend=[40, ELBOW], left_arm=[-20, 0, -120], left_arm_bend=[40, ELBOW],
                head=[-30, 0, 0])
    keys = [(0, crouch), (0.5, stomp_r), (1, stomp_l), (1.5, stomp_r), (2, stomp_l), (2.5, stomp_r),
            (3, crouch), (3.6, roar), (4.6, roar)]
    return 'Squirrel Mode', clip(120, 5.2, keys)


def high_step():
    ball = dict(right_arm=[-100, 0, -6], right_arm_bend=[6, ELBOW])
    a = pose(**ball, right_leg=[-86, 0, 2], right_leg_bend=[96, KNEE], left_leg_bend=[6, KNEE],
             left_arm=[30, 0, -10], left_arm_bend=[60, ELBOW], head=[-6, 18, 0], root=[-8, 0, 0], root_pos=[0, -1.5, 0])
    b = pose(**ball, left_leg=[-86, 0, -2], left_leg_bend=[96, KNEE], right_leg_bend=[6, KNEE],
             left_arm=[-50, 0, -10], left_arm_bend=[70, ELBOW], head=[-6, -18, 0], root=[-8, 0, 0], root_pos=[0, -1.5, 0])
    return 'Showtime Strut', clip(120, 2, [(0, a), (1, b)])


def rip_the_shirt():
    grip = pose(right_arm=[-40, 0, -4], right_arm_bend=[124, -135], left_arm=[-40, 0, 4], left_arm_bend=[124, 135],
                head=[6, 0, 0])
    rip = pose(right_arm=[-30, 0, 46], right_arm_bend=[56, 160], left_arm=[-30, 0, -46], left_arm_bend=[56, -160],
               root=[-12, 0, 0], head=[-14, 0, 0], root_pos=[0, -0.4, 0])
    keys = [(0, grip), (0.6, grip), (1.0, rip), (2.4, rip)]
    return 'Shirt Rip Hero', clip(60, 3, keys)


def mile_high_salute():
    a = pose(right_arm=[-60, 0, 60], right_arm_bend=[110, 120], head=[-4, 0, 0], left_arm=[2, 0, -4])
    b = hold(a, head=[-6, 0, 0], root_pos=[0, 0.2, 0])
    return 'Mile High Salute', clip(40, 2, [(0, a), (1, b)])


CELEBRATIONS = {
    'emote_arms_crossed': arms_crossed, 'emote_zen_mode': zen_mode, 'emote_big_brain': big_brain,
    'emote_open_arms': open_arms, 'emote_sky_point': sky_point, 'emote_robot': the_robot, 'emote_shush': shush,
    'emote_samba': samba, 'emote_calma': calma, 'emote_shuffle_spike': shuffle_spike,
    'emote_dirty_bird': dirty_bird, 'emote_squirrel_dance': squirrel_dance, 'emote_high_step': high_step,
    'emote_rip_the_shirt': rip_the_shirt, 'emote_mile_high_salute': mile_high_salute,
}

DANCES.update(CELEBRATIONS)



# --- Meme loops -----------------------------------------------------------------


def six_seven():
    # Both palms up at the waist, weighing: one hand up while the other drops.
    a = pose(right_arm=[-26, 0, 14], right_arm_bend=[84, ELBOW], left_arm=[-14, 0, -14], left_arm_bend=[34, ELBOW],
             root_pos=[0, 0.8, 0], head=[4, 6, 0], right_leg_bend=[14, KNEE], left_leg_bend=[14, KNEE])
    b = pose(right_arm=[-14, 0, 14], right_arm_bend=[34, ELBOW], left_arm=[-26, 0, -14], left_arm_bend=[84, ELBOW],
             root_pos=[0, 0.2, 0], head=[4, -6, 0], right_leg_bend=[8, KNEE], left_leg_bend=[8, KNEE])
    return '6 7', clip(150, 2, [(0, a), (1, b)])


def aura_farm():
    # The boat kid: calm knees, chin up, one arm sweeping out wide then
    # across the body, then the other.
    base = dict(root_pos=[0, 1.0, 0], right_leg_bend=[18, KNEE], left_leg_bend=[18, KNEE], head=[-10, 0, 0])
    r_out = pose(**base, right_arm=[-30, 0, 72], right_arm_bend=[36, 160], left_arm=[6, 0, -8], left_arm_bend=[20, ELBOW],
                 root=[0, -10, 0])
    r_across = pose(**base, right_arm=[-64, 0, -18], right_arm_bend=[52, -140], left_arm=[6, 0, -8],
                    left_arm_bend=[20, ELBOW], root=[0, 8, 0])
    r_across['root_pos'] = [0.0, 0.3, 0.0]
    keys = [(0, r_out), (1, r_across), (2, mirror(r_out)), (3, mirror(r_across))]
    return 'Aura Farm', clip(96, 4, keys)


def chicken_walk():
    a = pose(right_arm=[-8, 0, 52], right_arm_bend=[132, -100], left_arm=[-8, 0, -24], left_arm_bend=[132, 100],
             root=[22, 0, 0], root_pos=[0, 1.6, 0], right_leg=[-70, 0, 4], right_leg_bend=[80, KNEE],
             left_leg=[-20, 0, 0], left_leg_bend=[30, KNEE], head=[-26, 0, 0])
    b = hold(mirror(a), head=[-8, 0, 0])
    keys = [(0, a), (0.5, hold(a, head=[-8, 0, 0], root_pos=[0, 0.4, 0])), (1, b), (1.5, hold(b, head=[-26, 0, 0], root_pos=[0, 0.4, 0]))]
    return 'Chicken Walk', clip(130, 2, keys)


def skibidi():
    arms = dict(right_arm=[-30, 0, 30], right_arm_bend=[110, 160], left_arm=[-30, 0, -30], left_arm_bend=[110, -160])
    knees_in = pose(**arms, root_pos=[0, 2.0, 0], right_leg=[-20, 0, -8], left_leg=[-20, 0, 8],
                    right_leg_bend=[48, -40], left_leg_bend=[48, 40], head=[4, 0, 8])
    knees_out = pose(**arms, root_pos=[0, 1.2, 0], right_leg=[-20, 0, 22], left_leg=[-20, 0, -22],
                     right_leg_bend=[40, 40], left_leg_bend=[40, -40], head=[4, 0, -8])
    knees_out['right_arm'] = [-36.0, 0.0, 36.0]
    knees_out['left_arm'] = [-36.0, 0.0, -36.0]
    return 'Skibidi', clip(160, 2, [(0, knees_in), (1, knees_out)])


def superman_that():
    # Crank That: rev the bike, lean and bounce, then the Superman hop with
    # one arm punched out and a leg kicked to the side.
    crank_a = pose(right_arm=[-56, 0, 12], right_arm_bend=[80, ELBOW], left_arm=[-56, 0, -12], left_arm_bend=[80, ELBOW],
                   root_pos=[0, 1.4, 0], right_leg_bend=[24, KNEE], left_leg_bend=[24, KNEE], root=[8, 0, 0])
    crank_b = hold(crank_a, right_arm=[-70, 0, 12], left_arm=[-44, 0, -12], root_pos=[0, 0.6, 0])
    lean = pose(root=[-6, 0, 12], root_pos=[0, 1.0, 0], right_arm=[10, 0, 30], left_arm=[10, 0, -30],
                right_leg_bend=[20, KNEE], left_leg_bend=[20, KNEE])
    hop = pose(root=[6, 0, -8], root_pos=[0, -5, 0], right_arm=[-150, 0, -10], right_arm_bend=[4, ELBOW],
               left_arm=[30, 0, -20], right_leg=[0, 0, 4], left_leg=[-10, 0, -60], left_leg_bend=[10, KNEE],
               right_leg_bend=[30, KNEE], head=[-10, 0, 0])
    land = hold(hop, root_pos=[0, 1.6, 0], left_leg=[0, 0, -10], right_leg_bend=[34, KNEE], left_leg_bend=[30, KNEE])
    keys = [(0, crank_a), (0.5, crank_b), (1, crank_a), (1.5, crank_b), (2, lean), (3, mirror(lean)),
            (4, crank_a), (4.6, hop), (5.4, hop), (6, land), (7, crank_b)]
    return 'Crank & Fly', clip(130, 8, keys)


DANCES.update({'emote_six_seven': six_seven, 'emote_aura_farm': aura_farm, 'emote_chicken_walk': chicken_walk,
               'emote_skibidi': skibidi, 'emote_superman_that': superman_that})



def knee_slide():
    # Run in, drop onto both knees and glide forward leaning back, arms
    # spread, chest up; then hold the pose.
    run_a = pose(root=[14, 0, 0], right_leg=[-50, 0, 0], right_leg_bend=[60, KNEE], left_leg=[30, 0, 0],
                 left_leg_bend=[40, KNEE], right_arm=[40, 0, 8], right_arm_bend=[70, ELBOW], left_arm=[-50, 0, -8],
                 left_arm_bend=[70, ELBOW], root_pos=[0, -0.5, 0])
    drop = pose(root=[4, 0, 0], root_pos=[0, 4, -3], right_leg=[-40, 0, 6], left_leg=[-40, 0, -6],
                right_leg_bend=[100, KNEE], left_leg_bend=[100, KNEE],
                right_arm=[-10, 0, 50], left_arm=[-10, 0, -50])
    kneel = dict(right_leg=[20, 0, 8], left_leg=[20, 0, -8], right_leg_bend=[92, KNEE], left_leg_bend=[92, KNEE],
                 right_arm=[10, 0, 100], left_arm=[10, 0, -100], right_arm_bend=[6, ELBOW], left_arm_bend=[6, ELBOW],
                 root=[-20, 0, 0], head=[-26, 0, 0])
    touch = pose(**kneel, root_pos=[0, 6, -5])
    glide = pose(**kneel, root_pos=[0, 6, -13])
    held = hold(glide, root=[-22, 0, 0], head=[-28, 0, 0])
    keys = [(0, run_a), (0.25, mirror(run_a)), (0.5, drop), (0.75, touch), (1.5, glide), (2.6, held)]
    return 'Knee Slide', clip_intro(3.2, keys, 1.5)


CELEBRATIONS['emote_knee_slide'] = knee_slide
DANCES['emote_knee_slide'] = knee_slide


def main():
    out = Path(sys.argv[1])
    only = set(sys.argv[2:])
    for emote_id, make in DANCES.items():
        if only and emote_id not in only:
            continue
        name, c = make()
        path = out / f'{emote_id}.json'
        model = {'id': emote_id, 'name': name, 'slot': 'emote', 'parts': [], 'clips': {'emote': c}}
        path.write_text(json.dumps(model, separators=(',', ':')) + '\n')
        print('DANCE', emote_id, name, c['length'])


if __name__ == '__main__':
    main()
