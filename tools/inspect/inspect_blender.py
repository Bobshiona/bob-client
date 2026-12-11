"""Item Inspect animations, keyed in Blender and baked for the client.

Each inspect is an Empty keyed on location (view-space offset of the held
item), rotation (pitch, yaw, roll about the hand, degrees) and a "spin"
property (turns about the item's own long axis, degrees). Every segment has
its own Blender easing: BACK for moves that land a touch past and settle,
ELASTIC for catches, QUAD/EXPO for throws under gravity and snaps, SINE for
slow drifts, BEZIER where Blender's auto handles read best. The curves are
sampled at 30 per second into crates/horizon-189-client/src/hand_anim_keys.rs.

Run: Blender -b --factory-startup --python inspect_blender.py -- OUT.rs [SAVE.blend]
"""
import math
import sys

import bpy

RATE = 30
FPS = 60
REST = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]


def k(t, x, y, z, pitch, yaw, roll, spin, ease='BEZIER', mode='AUTO'):
    """A key at t seconds; ease/mode shape the segment that follows it."""
    return (t, [x, y, z, pitch, yaw, roll, spin], ease, mode)


# Swords and axes: up to the centre (lands past and settles), admire,
# flipped up spinning one and a half turns, caught with a dip that rings
# out, tipped edge-on to the camera, back.
BLADE = [
    k(0.00, *REST, 'BACK', 'EASE_OUT'),
    k(0.28, -0.22, 0.10, -0.10, 14, 38, 22, 0, 'SINE', 'EASE_IN_OUT'),
    k(0.72, -0.22, 0.12, -0.10, 10, 48, 18, 0, 'QUAD', 'EASE_OUT'),
    k(0.98, -0.21, 0.30, -0.10, 2, 42, 10, 540, 'QUAD', 'EASE_IN'),
    k(1.22, -0.22, 0.11, -0.10, 12, 46, 20, 720, 'QUAD', 'EASE_OUT'),
    k(1.30, -0.22, 0.07, -0.10, 17, 46, 23, 720, 'ELASTIC', 'EASE_OUT'),
    k(1.62, -0.22, 0.11, -0.10, 12, 46, 20, 720, 'SINE', 'EASE_IN_OUT'),
    k(1.95, -0.18, 0.08, -0.06, -24, 30, 8, 720, 'BACK', 'EASE_OUT'),
    k(2.40, 0, 0, 0, 0, 0, 0, 720),
]

# Bows: turned side-on, the string drawn back with a tremble, loosed in a
# snap that rings, rolled over, back.
BOW = [
    k(0.00, *REST, 'BACK', 'EASE_OUT'),
    k(0.30, -0.20, 0.08, -0.10, 5, -50, 10, 0, 'QUAD', 'EASE_IN_OUT'),
    k(0.62, -0.20, 0.08, -0.04, 8, -54, 12, 0, 'EXPO', 'EASE_OUT'),
    k(0.70, -0.20, 0.09, -0.14, 2, -50, 9, 0, 'ELASTIC', 'EASE_OUT'),
    k(1.05, -0.20, 0.09, -0.11, 5, -52, 10, 0, 'SINE', 'EASE_IN_OUT'),
    k(1.65, -0.19, 0.10, -0.10, -15, -40, 5, 360, 'BACK', 'EASE_OUT'),
    k(2.10, 0, 0, 0, 0, 0, 0, 360),
]

# Sticks, blaze rods, bones: a baton twirl that speeds up, tossed in a
# spin, caught with a ringing dip.
STICK = [
    k(0.00, *REST, 'BACK', 'EASE_OUT'),
    k(0.24, -0.24, 0.16, -0.06, 0, 10, 40, 0, 'CUBIC', 'EASE_IN'),
    k(0.95, -0.25, 0.18, -0.07, 0, 10, 760, 0, 'QUAD', 'EASE_OUT'),
    k(1.22, -0.25, 0.36, -0.07, 0, 10, 940, 0, 'QUAD', 'EASE_IN'),
    k(1.46, -0.24, 0.16, -0.06, 0, 10, 1080, 0, 'QUAD', 'EASE_OUT'),
    k(1.54, -0.24, 0.12, -0.06, 0, 12, 1084, 0, 'ELASTIC', 'EASE_OUT'),
    k(1.85, -0.24, 0.16, -0.06, 0, 10, 1080, 0, 'BACK', 'EASE_OUT'),
    k(2.20, 0, 0, 0, 0, 0, 1080, 0),
]

# Fishing rods: brought across, wound back, cast in a snap, the tip
# ringing out, reeled in with a few quick turns, back.
ROD = [
    k(0.00, *REST, 'BACK', 'EASE_OUT'),
    k(0.25, -0.16, 0.06, -0.04, 10, 20, 10, 0, 'QUAD', 'EASE_IN_OUT'),
    k(0.48, -0.16, 0.13, 0.04, 44, 20, 10, 0, 'EXPO', 'EASE_IN'),
    k(0.62, -0.16, 0.0, -0.12, -46, 20, 10, 0, 'ELASTIC', 'EASE_OUT'),
    k(1.25, -0.16, 0.02, -0.06, -28, 20, 10, 0, 'SINE', 'EASE_IN_OUT'),
    k(1.33, -0.16, 0.035, -0.06, -24, 20, 14, 0, 'SINE', 'EASE_IN_OUT'),
    k(1.41, -0.16, 0.02, -0.06, -28, 20, 6, 0, 'SINE', 'EASE_IN_OUT'),
    k(1.49, -0.16, 0.035, -0.06, -24, 20, 14, 0, 'SINE', 'EASE_IN_OUT'),
    k(1.57, -0.16, 0.02, -0.06, -26, 20, 10, 0, 'BACK', 'EASE_OUT'),
    k(2.00, *REST),
]

# Pearls, eyes, snowballs, eggs: close up and turned, flicked high in two
# flips, caught with a ringing dip, spun once on the spot, back.
ORB = [
    k(0.00, *REST, 'BACK', 'EASE_OUT'),
    k(0.30, -0.34, 0.18, -0.08, 8, 40, 6, 0, 'SINE', 'EASE_IN_OUT'),
    k(0.75, -0.34, 0.19, -0.08, 10, 68, 4, 0, 'QUAD', 'EASE_OUT'),
    k(1.05, -0.33, 0.44, -0.08, 0, 50, 0, 540, 'QUAD', 'EASE_IN'),
    k(1.35, -0.34, 0.19, -0.08, 8, 42, 5, 720, 'QUAD', 'EASE_OUT'),
    k(1.43, -0.34, 0.14, -0.08, 12, 42, 7, 720, 'ELASTIC', 'EASE_OUT'),
    k(1.75, -0.34, 0.19, -0.08, 8, 42, 5, 720, 'CUBIC', 'EASE_IN_OUT'),
    k(2.15, -0.30, 0.18, -0.08, 8, 402, 5, 720, 'BACK', 'EASE_OUT'),
    k(2.60, 0, 0, 0, 0, 360, 0, 720),
]

# Food: to the mouth, two quick nibbles, turned over to show the bite,
# back.
SNACK = [
    k(0.00, *REST, 'BACK', 'EASE_OUT'),
    k(0.30, -0.36, 0.07, -0.04, -6, 40, 0, 0, 'EXPO', 'EASE_IN'),
    k(0.52, -0.36, 0.04, 0.03, -14, 38, 0, 0, 'BACK', 'EASE_OUT'),
    k(0.64, -0.36, 0.08, -0.05, -5, 38, 0, 0, 'EXPO', 'EASE_IN'),
    k(0.80, -0.36, 0.04, 0.03, -14, 40, 0, 0, 'BACK', 'EASE_OUT'),
    k(0.94, -0.36, 0.08, -0.05, -5, 38, 0, 0, 'SINE', 'EASE_IN_OUT'),
    k(1.35, -0.35, 0.10, -0.05, -20, 64, 6, 0, 'BACK', 'EASE_OUT'),
    k(1.80, *REST),
]

# Potions: lifted, shaken hard with the shakes dying away, held up to the
# light and swirled slowly, back.
POTION = [
    k(0.00, *REST, 'BACK', 'EASE_OUT'),
    k(0.28, -0.31, 0.17, -0.08, 0, 42, 0, 0, 'SINE', 'EASE_IN_OUT'),
    k(0.38, -0.31, 0.18, -0.08, 0, 42, 22, 0, 'SINE', 'EASE_IN_OUT'),
    k(0.48, -0.31, 0.16, -0.08, 0, 42, -22, 0, 'SINE', 'EASE_IN_OUT'),
    k(0.58, -0.31, 0.18, -0.08, 0, 42, 16, 0, 'SINE', 'EASE_IN_OUT'),
    k(0.68, -0.31, 0.17, -0.08, 0, 42, -10, 0, 'ELASTIC', 'EASE_OUT'),
    k(1.00, -0.31, 0.17, -0.08, 0, 42, 0, 0, 'SINE', 'EASE_IN_OUT'),
    k(1.40, -0.30, 0.25, -0.10, -26, 52, 8, 0, 'SINE', 'EASE_IN_OUT'),
    k(1.75, -0.30, 0.25, -0.10, -26, 30, -8, 0, 'BACK', 'EASE_OUT'),
    k(2.15, *REST),
]

# Blocks and everything else: a dip, tossed up turning twice, caught with
# a heavy landing that rings out.
TOSS = [
    k(0.00, *REST, 'SINE', 'EASE_OUT'),
    k(0.14, 0.0, -0.05, 0.0, -6, 0, 0, 0, 'QUAD', 'EASE_OUT'),
    k(0.50, -0.20, 0.12, -0.10, 0, 0, 0, 360, 'QUAD', 'EASE_IN'),
    k(0.86, 0.0, 0.0, 0.0, 0, 0, 0, 720, 'QUAD', 'EASE_OUT'),
    k(0.94, 0.0, -0.07, 0.0, 6, 0, 0, 720, 'ELASTIC', 'EASE_OUT'),
    k(1.40, 0, 0, 0, 0, 0, 0, 720),
]

TRACKS = {'BLADE': BLADE, 'BOW': BOW, 'STICK': STICK, 'ROD': ROD, 'ORB': ORB,
          'SNACK': SNACK, 'POTION': POTION, 'TOSS': TOSS}


def fcurves(obj):
    action = obj.animation_data.action
    if hasattr(action, 'fcurves'):
        return list(action.fcurves)
    # Layered actions (Blender 4.4+).
    return [fc for layer in action.layers for strip in layer.strips
            for bag in strip.channelbags for fc in bag.fcurves]


def build(name, keys):
    obj = bpy.data.objects.new(f'inspect_{name.lower()}', None)
    bpy.context.scene.collection.objects.link(obj)
    obj['spin'] = 0.0
    for t, v, _, _ in keys:
        frame = t * FPS
        obj.location = (v[0], v[1], v[2])
        obj.rotation_euler = (math.radians(v[3]), math.radians(v[4]), math.radians(v[5]))
        obj['spin'] = float(v[6])
        obj.keyframe_insert('location', frame=frame)
        obj.keyframe_insert('rotation_euler', frame=frame)
        obj.keyframe_insert('["spin"]', frame=frame)
    curves = {}
    for fc in fcurves(obj):
        for i, kp in enumerate(fc.keyframe_points):
            _, _, ease, mode = keys[i]
            kp.interpolation = ease
            if ease != 'BEZIER':
                kp.easing = mode
            else:
                kp.handle_left_type = kp.handle_right_type = 'AUTO_CLAMPED'
            if ease == 'BACK':
                kp.back = 1.4
            if ease == 'ELASTIC':
                kp.amplitude, kp.period = 0.0, 3.2
        fc.update()
        curves[(fc.data_path, fc.array_index)] = fc
    return obj, curves


def sample(curves, t):
    f = t * FPS
    loc = [curves[('location', i)].evaluate(f) for i in range(3)]
    rot = [math.degrees(curves[('rotation_euler', i)].evaluate(f)) for i in range(3)]
    return loc + rot + [curves[('["spin"]', 0)].evaluate(f)]


def num(x):
    """A Rust f32 literal: 4 decimals at most, never more digits than an f32 holds."""
    x = round(float(x), 4)
    if abs(x) < 5e-5:
        return '0.0'
    text = f'{x:.7g}'
    return text if '.' in text or 'e' in text else text + '.0'


def main():
    argv = sys.argv[sys.argv.index('--') + 1:]
    out = argv[0]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.render.fps = FPS
    lines = ['// Generated by tools/inspect/inspect_blender.py from Blender-keyed curves',
             f'// sampled {RATE} times a second. Do not edit; change the script and rerun.', '']
    for name, keys in TRACKS.items():
        _, curves = build(name, keys)
        end = keys[-1][0]
        n = int(round(end * RATE))
        lines.append(f'const {name}: &[Key] = &[')
        for i in range(n + 1):
            t = min(end, i / RATE)
            v = keys[-1][1] if i == n else (REST if i == 0 else sample(curves, t))
            vals = ', '.join(num(x) for x in v)
            lines.append(f'    ({t:.4f}, [{vals}]),')
        lines.append('];')
        lines.append('')
    with open(out, 'w') as fh:
        fh.write('\n'.join(lines))
    if len(argv) > 1:
        bpy.ops.wm.save_as_mainfile(filepath=argv[1])
    print('INSPECT_BAKED', out)


main()
