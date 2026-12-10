#!/usr/bin/env python3
"""Retarget CMU motion capture (BVH) onto Bob's blocky player as an emote clip.

Usage: python3 tools/emotes/mocap_to_emote.py SPEC.json BVH_DIR OUT_DIR

Each spec entry names an emote id, a BVH take, the seconds to use, where the
loop starts, and a few corrections (speed, mirroring, how much of the root's
travel and turn to keep). The player's bones get what Minecraft's model can
show: the whole body's turn and travel (`root`), the head, the upper arms and
legs, and the elbow and knee bends (`<limb>_bend`: degrees of bend, and the
bend axis round from +X), which the client draws as bendy limbs.

Everything is computed in the model's own axes (x left, y down, z back), from
joint positions for directions and from joint rotations only for limb twist.
The CMU Graphics Lab Motion Capture Database is free for any use.
"""
import json
import math
import sys
from pathlib import Path

import numpy as np


class Joint:
    def __init__(self, name, parent):
        self.name, self.parent = name, parent
        self.offset = np.zeros(3)
        self.channels = []
        self.end = None


def parse_bvh(path):
    tokens = Path(path).read_text().split()
    i = 0
    stack, order = [], []
    current = None
    while tokens[i] != 'MOTION':
        t = tokens[i]
        if t in ('ROOT', 'JOINT'):
            current = Joint(tokens[i + 1], stack[-1] if stack else None)
            order.append(current)
            i += 2
        elif t == 'End':
            # End Site { OFFSET x y z }
            current.end = np.array([float(v) for v in tokens[i + 4:i + 7]])
            i += 8
        elif t == '{':
            stack.append(current)
            i += 1
        elif t == '}':
            stack.pop()
            current = stack[-1] if stack else None
            i += 1
        elif t == 'OFFSET':
            current.offset = np.array([float(v) for v in tokens[i + 1:i + 4]])
            i += 4
        elif t == 'CHANNELS':
            n = int(tokens[i + 1])
            current.channels = tokens[i + 2:i + 2 + n]
            i += 2 + n
        else:
            i += 1
    frames = int(tokens[i + 2])
    frame_time = float(tokens[i + 5])
    data = np.array([float(v) for v in tokens[i + 6:]]).reshape(frames, -1)
    return order, data, frame_time


def axis_rotation(axis, degrees):
    r = math.radians(degrees)
    c, s = math.cos(r), math.sin(r)
    if axis == 'X':
        return np.array([[1, 0, 0], [0, c, -s], [0, s, c]])
    if axis == 'Y':
        return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])
    return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]])


def forward_kinematics(order, row):
    """Global positions and rotations of every joint for one frame."""
    pos, rot = {}, {}
    k = 0
    for joint in order:
        local = np.eye(3)
        translation = joint.offset.copy()
        for channel in joint.channels:
            value = row[k]
            k += 1
            if channel.endswith('position'):
                translation['XYZ'.index(channel[0])] = value
            else:
                local = local @ axis_rotation(channel[0], value)
        if joint.parent is None:
            pos[joint.name] = translation
            rot[joint.name] = local
        else:
            p = joint.parent.name
            pos[joint.name] = pos[p] + rot[p] @ joint.offset
            rot[joint.name] = rot[p] @ local
        if joint.end is not None:
            pos[joint.name + '_end'] = pos[joint.name] + rot[joint.name] @ joint.end
    return pos, rot


def unit(v):
    n = np.linalg.norm(v)
    return v / n if n > 1e-9 else v


def euler_zyx(m):
    """Angles (x, y, z) in degrees with m = Rz(z) Ry(y) Rx(x)."""
    beta = math.asin(max(-1.0, min(1.0, -m[2, 0])))
    alpha = math.atan2(m[2, 1], m[2, 2])
    gamma = math.atan2(m[1, 0], m[0, 0])
    return [math.degrees(alpha), math.degrees(beta), math.degrees(gamma)]


def frame_from(y, z_reference):
    """A rotation with column y along `y` and z as near `z_reference`."""
    y = unit(y)
    z = z_reference - np.dot(z_reference, y) * y
    if np.linalg.norm(z) < 1e-6:
        z = np.array([0.0, 0.0, 1.0]) - y[2] * y
    z = unit(z)
    x = np.cross(y, z)
    return np.column_stack([x, y, z])


LIMBS = {
    # bone: (joint, child, grandchild)
    'right_arm': ('RightArm', 'RightForeArm', 'RightHand'),
    'left_arm': ('LeftArm', 'LeftForeArm', 'LeftHand'),
    'right_leg': ('RightUpLeg', 'RightLeg', 'RightFoot'),
    'left_leg': ('LeftUpLeg', 'LeftLeg', 'LeftFoot'),
}
SWAP = [('Left', 'Right'), ('Right', 'Left'), ('LHip', 'RHip'), ('RHip', 'LHip'), ('LThumb', 'RThumb'), ('RThumb', 'LThumb')]


def mirror_name(name):
    for a, b in SWAP:
        if name.startswith(a):
            return b + name[len(a):]
    return name


def retarget(spec, bvh_dir):
    order, data, frame_time = parse_bvh(Path(bvh_dir) / (spec['take'] + '.bvh'))
    fps = 1.0 / frame_time
    start = int(spec.get('start', 0) * fps)
    end = int(spec['end'] * fps) if 'end' in spec else len(data)
    rows = data[start:end]
    mirror = spec.get('mirror', False)
    name = (lambda n: mirror_name(n)) if mirror else (lambda n: n)

    p0, r0 = forward_kinematics(order, rows[0])
    # Model axes from the first frame: down is -Y; left and back from the
    # torso, levelled. Mirroring swaps the sides and flips left.
    left_world = (p0[name('LeftArm')] - p0[name('RightArm')]) + (p0[name('LeftUpLeg')] - p0[name('RightUpLeg')])
    left_world[1] = 0
    left_world = unit(left_world)
    down_world = np.array([0.0, -1.0, 0.0])
    back_world = unit(np.cross(left_world, down_world))
    toes = p0['RightToeBase'] - p0['RightFoot']
    toes[1] = 0
    if np.dot(toes, back_world) > 0:
        back_world = -back_world
    basis = np.vstack([left_world, down_world, back_world])
    inverse = np.linalg.inv(basis)

    def model(v):
        return basis @ v

    leg = np.linalg.norm(p0['RightLeg'] - p0['RightUpLeg']) + np.linalg.norm(p0['RightFoot'] - p0['RightLeg'])
    pixels = 12.0 / leg
    hips0 = model(p0['Hips'])

    def torso(p):
        chest = (p['Neck'] + p['Spine1']) * 0.5
        down = unit(model(p['Hips'] - chest))
        left = model((p[name('LeftArm')] - p[name('RightArm')]) + (p[name('LeftUpLeg')] - p[name('RightUpLeg')]))
        left = unit(left - np.dot(left, down) * down)
        return np.column_stack([left, down, np.cross(left, down)])

    t0 = torso(p0)
    facing = t0[:, 2].copy()
    facing[1] = 0
    facing = unit(facing)
    up = np.array([0.0, 1.0, 0.0])
    f0 = np.column_stack([np.cross(up, facing), up, facing])

    # Each limb's twist reference: the torso's back at the first frame,
    # carried by the limb's own joint rotation.
    back0 = inverse @ t0[:, 2]
    rest_back = {}
    for bone, (joint, _, _) in LIMBS.items():
        j = name(joint)
        rest_back[bone] = (j, np.linalg.inv(r0[j]) @ back0)
    rest_head = np.linalg.inv(r0['Head']) @ back0

    frames = []
    for row in rows:
        p, r = forward_kinematics(order, row)
        body = torso(p)
        root = f0.T @ body

        def local(v):
            return body.T @ v

        tracks = {'root': {
            'rotation': euler_zyx(root),
            'position': list((f0.T @ (model(p['Hips']) - hips0)) * pixels),
        }}
        for bone, (joint, child, grand) in LIMBS.items():
            j, c, g = name(joint), name(child), name(grand)
            upper = local(model(p[c] - p[j]))
            ref_joint, ref = rest_back[bone]
            limb = frame_from(upper, local(model(r[ref_joint] @ ref)))
            tracks[bone] = {'rotation': euler_zyx(limb)}
            lower = limb.T @ unit(local(model(p[g] - p[c])))
            theta = math.degrees(math.acos(max(-1.0, min(1.0, lower[1]))))
            phi = math.degrees(math.atan2(-lower[0], lower[2]))
            tracks[bone + '_bend'] = {'rotation': [theta, phi, 0.0]}
        top = p['Head_end'] if 'Head_end' in p else p['Head']
        head = frame_from(local(model(p['Neck1'] - top)), local(model(r['Head'] @ rest_head)))
        tracks['head'] = {'rotation': euler_zyx(head)}
        frames.append(tracks)
    return frames, fps


def unwrap(values):
    out = [values[0]]
    for v in values[1:]:
        out.append(out[-1] + (v - out[-1] + 180) % 360 - 180)
    return out


def smooth(values, width):
    if width <= 1:
        return values
    half = width // 2
    out = []
    for i in range(len(values)):
        lo, hi = max(0, i - half), min(len(values), i + half + 1)
        out.append(sum(values[lo:hi]) / (hi - lo))
    return out


def build(spec, bvh_dir):
    frames, fps = retarget(spec, bvh_dir)
    return bake(frames, fps, spec)


def bake(frames, fps, spec):
    """Per-frame bone angles to a looping clip: unwrapped, smoothed, the
    root's travel and lean scaled, a blended loop seam, keys at `key_fps`.
    Shared with video_to_emote.py."""
    speed = spec.get('speed', 1.0)
    n = len(frames)
    length = (n - 1) / fps / speed
    tracks = {}
    for bone in frames[0]:
        for kind in frames[0][bone]:
            channels = []
            for axis, column in enumerate(zip(*[f[bone][kind] for f in frames])):
                column = list(column)
                if kind == 'rotation' and not (bone.endswith('_bend') and axis == 0):
                    column = unwrap(column)
                channels.append(smooth(column, spec.get('smooth', 9)))
            if bone == 'root' and kind == 'position':
                keep = spec.get('travel', 0.0)
                for axis in (0, 2):
                    first = channels[axis][0]
                    channels[axis] = [first + (v - first) * keep for v in channels[axis]]
                channels[1] = [v * spec.get('bob', 1.0) for v in channels[1]]
            if bone == 'root' and kind == 'rotation':
                # Standing upright in the model is the take's starting
                # posture (with `upright: median`, its usual one; with
                # `level`, the take is already level and only the usual
                # facing is taken as straight ahead): lean is measured from it.
                upright = spec.get('upright', 'first')
                for axis, key in ((0, 'lean'), (1, 'turn'), (2, 'lean')):
                    column = channels[axis]
                    usual = sorted(column)[len(column) // 2]
                    if upright == 'level':
                        first = usual if axis == 1 else 0.0
                    elif upright == 'median':
                        first = usual
                    else:
                        first = column[0]
                    channels[axis] = [(v - first) * spec.get(key, 1.0) for v in channels[axis]]
            if bone.endswith('_bend') and kind == 'rotation':
                channels[0] = [v * spec.get('bend_gain', 1.0) for v in channels[0]]
            tracks.setdefault(bone, {})[kind] = channels
    # Seamless loop: the last `loop_blend` seconds ease into the loop start.
    loop_from = spec.get('loop_from', 0.0)
    i_from = min(n - 1, int(loop_from * speed * fps))
    i_blend = max(2, int(spec.get('loop_blend', 0.3) * speed * fps))
    tail = n - i_blend
    for kinds in tracks.values():
        for channels in kinds.values():
            for column in channels:
                target = column[i_from]
                for i in range(tail, n):
                    w = (i - tail) / (n - 1 - tail)
                    w = w * w * (3 - 2 * w)
                    column[i] = column[i] * (1 - w) + target * w
    keys_per_second = spec.get('key_fps', 24)
    count = int(length * keys_per_second) + 1
    clip_tracks = {}
    for bone, kinds in tracks.items():
        out = {}
        for kind, channels in kinds.items():
            keys = []
            for k in range(count):
                t = min(length, k / keys_per_second)
                i = min(n - 1, int(round(t * speed * fps)))
                keys.append([round(t, 4), [round(c[i], 2) for c in channels]])
            out[kind] = keys
        clip_tracks[bone] = out
    clip_tracks['body'] = {'rotation': [[0, [0.0, 0.0, 0.0]]]}
    return {
        'length': round(length, 4),
        'loop': False,
        'loop_from': round(loop_from / 1.0, 4),
        'tracks': clip_tracks,
    }


def main():
    specs = json.loads(Path(sys.argv[1]).read_text())
    bvh_dir, out_dir = sys.argv[2], Path(sys.argv[3])
    only = set(sys.argv[4:])
    for spec in specs:
        if only and spec['id'] not in only:
            continue
        path = out_dir / f"{spec['id']}.json"
        model = json.loads(path.read_text()) if path.exists() else {
            'id': spec['id'], 'name': spec.get('name', spec['id']), 'slot': 'emote', 'parts': [], 'clips': {}}
        model['clips']['emote'] = build(spec, bvh_dir)
        if 'name' in spec:
            model['name'] = spec['name']
        path.write_text(json.dumps(model, separators=(',', ':')) + '\n')
        print('EMOTE', spec['id'], 'from', spec['take'], 'length', model['clips']['emote']['length'])


if __name__ == '__main__':
    main()
