#!/usr/bin/env python3
"""Turn a dance video into a Bob emote: track one dancer with MediaPipe pose
landmarks and retarget the body onto the player, like mocap_to_emote.py does
for motion capture.

Usage:
  python3 tools/emotes/video_to_emote.py VIDEO --model POSE_MODEL.task \\
      --id emote_x --name "X" --out crates/horizon-189-client/cosmetics \\
      [--pick X,Y --at SECONDS] [--start S] [--end E] [--loop auto|none]
      [--cycles N] [--mirror] [--smooth 5] [--bend-gain 1] [--bob 1]
      [--lean 1] [--turn 1] [--sheet SHEET.png] [--preview P.png] [--gif P.gif]

Needs `pip install mediapipe opencv-python-headless numpy` and a pose
landmarker model (pose_landmarker_heavy.task from MediaPipe's model page).

`--pick X,Y` (fractions of the frame, from the top left) at `--at` seconds
chooses the dancer; the tracker then follows the nearest body frame to frame,
so other people in shot are ignored. With `--loop auto` the clip is cut to the
dance's own repeat (found from the limb angles' autocorrelation) at the point
where the cut is least visible. Landmarks are cached next to the video, so
re-runs with other settings are quick. `--sheet` draws the tracked skeleton
over frames, to check that the right person was followed.
"""
import argparse
import json
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from mocap_to_emote import bake, euler_zyx, unit  # noqa: E402
from preview_emote import render  # noqa: E402
from flow import flow
from keypose import keypose  # noqa: E402

NOSE, L_EAR, R_EAR = 0, 7, 8
L_SH, R_SH, L_EL, R_EL, L_WR, R_WR = 11, 12, 13, 14, 15, 16
L_HIP, R_HIP, L_KN, R_KN, L_AN, R_AN = 23, 24, 25, 26, 27, 28
PAIRS = [(1, 4), (2, 5), (3, 6), (7, 8), (9, 10), (11, 12), (13, 14), (15, 16), (17, 18),
         (19, 20), (21, 22), (23, 24), (25, 26), (27, 28), (29, 30), (31, 32)]
BONES = [(L_SH, R_SH), (L_SH, L_EL), (L_EL, L_WR), (R_SH, R_EL), (R_EL, R_WR), (L_SH, L_HIP),
         (R_SH, R_HIP), (L_HIP, R_HIP), (L_HIP, L_KN), (L_KN, L_AN), (R_HIP, R_KN), (R_KN, R_AN)]


def extract(video, model):
    """Every frame's detected bodies: image landmarks (x, y, z, visibility)
    and world landmarks (metres about the hips)."""
    import cv2
    import mediapipe as mp
    from mediapipe.tasks.python import BaseOptions, vision

    options = vision.PoseLandmarkerOptions(
        base_options=BaseOptions(model_asset_path=str(model)),
        running_mode=vision.RunningMode.VIDEO,
        num_poses=4,
        min_pose_detection_confidence=0.4,
        min_pose_presence_confidence=0.4,
        min_tracking_confidence=0.4,
    )
    capture = cv2.VideoCapture(str(video))
    fps = capture.get(cv2.CAP_PROP_FPS) or 30.0
    size = (int(capture.get(cv2.CAP_PROP_FRAME_WIDTH)), int(capture.get(cv2.CAP_PROP_FRAME_HEIGHT)))
    frames = []
    with vision.PoseLandmarker.create_from_options(options) as landmarker:
        i = 0
        while True:
            ok, bgr = capture.read()
            if not ok:
                break
            rgb = cv2.cvtColor(bgr, cv2.COLOR_BGR2RGB)
            result = landmarker.detect_for_video(mp.Image(image_format=mp.ImageFormat.SRGB, data=rgb),
                                                 int(i * 1000 / fps))
            bodies = []
            for image, world in zip(result.pose_landmarks, result.pose_world_landmarks):
                bodies.append((np.array([[l.x, l.y, l.z, l.visibility or 0.0] for l in image]),
                               np.array([[l.x, l.y, l.z] for l in world])))
            frames.append(bodies)
            i += 1
    return frames, fps, size


def track(frames, size, pick, at, fps):
    """One body per frame: the one nearest the pick at `at`, then the one
    nearest the previous frame's, forwards and backwards. Missing frames are
    NaN."""
    aspect = size[0] / size[1]

    def centre(image):
        hips = (image[L_HIP, :2] + image[R_HIP, :2]) / 2
        return np.array([hips[0] * aspect, hips[1]])

    n = len(frames)
    images = np.full((n, 33, 4), np.nan)
    worlds = np.full((n, 33, 3), np.nan)
    seen = np.zeros(n, dtype=bool)
    start = min(n - 1, max(0, int(at * fps)))
    while start < n and not frames[start]:
        start += 1
    if start >= n:
        sys.exit('no body found from --at onwards')
    if pick is None:
        # The most prominent dancer seen head to feet: the tallest body whose
        # ankles are visible, anywhere in the video.
        def height(b):
            return float(np.nanmax(b[0][:, 1]) - np.nanmin(b[0][:, 1]))
        best = (-1.0, start, None)
        for i, bodies in enumerate(frames):
            for b in bodies:
                if b[0][L_AN, 3] > 0.5 and b[0][R_AN, 3] > 0.5 and height(b) > best[0]:
                    best = (height(b), i, b)
        if best[2] is None:
            sys.exit('no full-body dancer found')
        start = best[1]
        c = centre(best[2][0])
        target = np.array([c[0], c[1]])
    else:
        target = np.array([pick[0] * aspect, pick[1]])

    def follow(order, last):
        for i in order:
            if not frames[i]:
                continue
            best = min(frames[i], key=lambda b: np.linalg.norm(centre(b[0]) - last))
            if np.linalg.norm(centre(best[0]) - last) > 0.2:
                continue
            images[i], worlds[i] = best
            seen[i] = True
            last = centre(best[0])

    first = min(frames[start], key=lambda b: np.linalg.norm(centre(b[0]) - target))
    images[start], worlds[start] = first
    seen[start] = True
    follow(range(start + 1, n), centre(first[0]))
    follow(range(start - 1, -1, -1), centre(first[0]))
    # Short gaps are filled from their neighbours.
    for arr in (images, worlds):
        flat = arr.reshape(n, -1)
        good = ~np.isnan(flat[:, 0])
        if good.sum() >= 2:
            idx = np.arange(n)
            for c in range(flat.shape[1]):
                flat[:, c] = np.interp(idx, idx[good], flat[good, c])
    return images, worlds, seen


def hinge_frame(upper, lower, rest, bends_forward):
    """The limb's frame: y along the upper part; twist set so a bent joint
    bends straight forward (elbows) or back (knees), easing to the torso's
    `rest` reference as the limb straightens."""
    y = unit(upper)
    bend = lower - np.dot(lower, y) * y
    amount = math.degrees(math.acos(max(-1.0, min(1.0, float(np.dot(unit(lower), y))))))
    w = min(1.0, max(0.0, (amount - 10.0) / 25.0))
    w = w * w * (3 - 2 * w)
    hinge = unit(bend) * (-1.0 if bends_forward else 1.0) if np.linalg.norm(bend) > 1e-6 else rest
    ref = hinge * w + rest * (1 - w)
    z = ref - np.dot(ref, y) * y
    if np.linalg.norm(z) < 1e-3:
        alt = np.array([0.0, 1.0, 0.0]) if abs(y[1]) < 0.9 else np.array([1.0, 0.0, 0.0])
        z = alt - np.dot(alt, y) * y
    z = unit(z)
    return np.column_stack([np.cross(y, z), y, z])


# How far the hips may sway side to side, model pixels (16 = a block).
SWAY = 5.0
# Key poses per beat: 4 keeps the moves between the half-beats (2 rounds
# them off), still landing every hit on the grid.
KEYS_PER_BEAT = 4


def plant(clip):
    """Feet on the ground: at every key the whole body is raised or lowered
    so the lowest foot stands on the floor, as the legs' own bends would
    put it. Tracked hip height floats with the camera and the crop; this
    follows the legs, so a deep knee bend crouches and nothing hovers."""
    from blocky import PANTS, posed_boxes
    root = clip['tracks'].setdefault('root', {})
    keys = root.get('position')
    times = sorted({k[0] for bone in clip['tracks'].values() for ks in bone.values() for k in ks}
                   | ({k[0] for k in keys} if keys else set()))
    if not keys:
        keys = [[0.0, [0.0, 0.0, 0.0]]]
    from preview_emote import sample
    dense = []
    for t in times:
        pos = list(sample(keys, t, clip['length'], True)) if len(keys) > 1 else list(keys[0][1])
        dense.append([round(t, 4), pos])
    root['position'] = dense
    for k in dense:
        boxes = posed_boxes(clip, k[0])
        lowest = max(c[:, 1].max() for c, _, col in boxes if col == PANTS)
        k[1][1] = round(k[1][1] + 24.0 - lowest, 3)
    # Exact repeats at the seam.
    dense[-1][1][1] = dense[0][1][1]
    return clip


# The body-frame limb directions retarget() worked from, per frame (fidelity.py).
DIRS = {}


def retarget(images, worlds, mirror, size):
    n = len(worlds)
    swap = list(range(33))
    if mirror:
        for a, b in PAIRS:
            swap[a], swap[b] = b, a
    # MediaPipe world axes are the image's (x right, y down, z away); make
    # them y-up and right-handed: (x, -y, -z).
    world = worlds[:, swap] * np.array([1.0, -1.0, -1.0])
    if mirror:
        world[:, :, 0] *= -1
    # The camera's tilt (and MediaPipe's depth guess) leans the whole scene;
    # on average the feet are under the hips, so that line is made vertical.
    # Real lean of the body against its legs is kept.
    rise = (world[:, L_HIP] + world[:, R_HIP] - world[:, L_AN] - world[:, R_AN]) / 2
    g = unit(np.median(rise / np.linalg.norm(rise, axis=1, keepdims=True), axis=0))
    up = np.array([0.0, 1.0, 0.0])
    axis = np.cross(g, up)
    if np.linalg.norm(axis) > 1e-6:
        angle = math.acos(max(-1.0, min(1.0, float(np.dot(g, up)))))
        k = unit(axis)
        K = np.array([[0, -k[2], k[1]], [k[2], 0, -k[0]], [-k[1], k[0], 0]])
        tilt = np.eye(3) + math.sin(angle) * K + (1 - math.cos(angle)) * (K @ K)
        world = world @ tilt.T

    def p(f, j):
        return world[f, j]

    left_world = (p(0, L_SH) - p(0, R_SH)) + (p(0, L_HIP) - p(0, R_HIP))
    left_world[1] = 0
    left_world = unit(left_world)
    down_world = np.array([0.0, -1.0, 0.0])
    back_world = unit(np.cross(left_world, down_world))
    basis = np.vstack([left_world, down_world, back_world])

    def model(v):
        return basis @ v

    def torso(f):
        chest = (p(f, L_SH) + p(f, R_SH)) / 2
        hips = (p(f, L_HIP) + p(f, R_HIP)) / 2
        down = unit(model(hips - chest))
        left = model((p(f, L_SH) - p(f, R_SH)) + (p(f, L_HIP) - p(f, R_HIP)))
        left = unit(left - np.dot(left, down) * down)
        return np.column_stack([left, down, np.cross(left, down)])

    t0 = torso(0)
    facing = t0[:, 2].copy()
    facing[1] = 0
    facing = unit(facing)
    up = np.array([0.0, 1.0, 0.0])
    f0 = np.column_stack([np.cross(up, facing), up, facing])

    # Bounce from the image: the hips' height against the legs' length
    # (a Minecraft leg is 12 pixels).
    img = images[:, swap]
    hip_y = (img[:, L_HIP, 1] + img[:, R_HIP, 1]) / 2
    legs = np.linalg.norm((img[:, L_HIP, :2] - img[:, L_KN, :2]) * [size[0] / size[1], 1], axis=1) \
        + np.linalg.norm((img[:, L_KN, :2] - img[:, L_AN, :2]) * [size[0] / size[1], 1], axis=1)
    leg = float(np.median(legs))
    rest_y = float(np.median(hip_y))
    # Side to side: the dancer's own left is the model's +x (mirrored takes
    # were swapped above), in leg lengths of the image.
    hip_x = (img[:, L_HIP, 0] + img[:, R_HIP, 0]) / 2 * size[0] / size[1]
    sway = -(hip_x - float(np.median(hip_x))) / leg * 12.0
    if mirror:
        sway = -sway

    limbs = {
        'right_arm': (R_SH, R_EL, R_WR, True),
        'left_arm': (L_SH, L_EL, L_WR, True),
        'right_leg': (R_HIP, R_KN, R_AN, False),
        'left_leg': (L_HIP, L_KN, L_AN, False),
    }
    # A Minecraft leg is 1.5 body widths long, a person's about 2.5: the same
    # spread angle would move the feet far less. Sideways leg motion is scaled
    # to keep the feet's travel against the body's width.
    shoulders = np.median(np.linalg.norm(world[:, L_SH] - world[:, R_SH], axis=1))
    leg_len = np.median(np.linalg.norm(world[:, L_HIP] - world[:, L_KN], axis=1)
                        + np.linalg.norm(world[:, L_KN] - world[:, L_AN], axis=1))
    spread = min(2.0, max(1.0, (leg_len / shoulders) / (12.0 / 8.0)))
    rest = np.array([0.0, 0.0, 1.0])
    frames = []
    DIRS.clear()
    for f in range(n):
        body = torso(f)

        def local(v):
            return body.T @ model(v)

        tracks = {'root': {
            'rotation': euler_zyx(f0.T @ body),
            'position': [float(sway[f]), (hip_y[f] - rest_y) / leg * 12.0, 0.0],
        }}
        for bone, (a, b, c, elbow) in limbs.items():
            upper = local(p(f, b) - p(f, a))
            lower = local(p(f, c) - p(f, b))
            DIRS.setdefault(f, {})[bone] = [list(unit(upper)), list(unit(lower))]
            if not elbow:
                upper[0] *= spread
                lower[0] *= spread
            limb = hinge_frame(upper, lower, rest, elbow)
            tracks[bone] = {'rotation': euler_zyx(limb)}
            low = limb.T @ unit(lower)
            theta = math.degrees(math.acos(max(-1.0, min(1.0, low[1]))))
            phi = math.degrees(math.atan2(-low[0], low[2]))
            tracks[bone + '_bend'] = {'rotation': [theta, phi, 0.0]}
        ears = (p(f, L_EAR) + p(f, R_EAR)) / 2
        neck = (p(f, L_SH) + p(f, R_SH)) / 2
        head = hinge_frame(local(neck - ears), local(neck - ears), local(ears - p(f, NOSE)), True)
        tracks['head'] = {'rotation': euler_zyx(head)}
        frames.append(tracks)
    # The head's usual pose (looking at the camera) is straight ahead.
    usual = np.median([fr['head']['rotation'] for fr in frames], axis=0)
    for fr in frames:
        fr['head']['rotation'] = list(np.array(fr['head']['rotation']) - usual)
    return frames


def signals(frames):
    rows = []
    for fr in frames:
        row = []
        for bone in ('right_arm', 'left_arm', 'right_leg', 'left_leg'):
            row += [math.radians(v) for v in fr[bone]['rotation']]
            row.append(math.radians(fr[bone + '_bend']['rotation'][0]))
        rows.append(row)
    s = np.unwrap(np.array(rows), axis=0)
    return s - s.mean(axis=0)


def longest(frames, fps, seen, most):
    """For routines that do not repeat: the longest stretch where the dancer
    is seen and moving, its middle `most` seconds at most."""
    s = signals(frames)
    speed = np.linalg.norm(np.diff(s, axis=0), axis=1)
    speed = np.append(speed, speed[-1])
    k = max(1, int(fps))
    speed = np.convolve(speed, np.ones(k) / k, mode='same')
    busy = np.median(speed[seen]) if seen.any() else 0.0
    good = seen & (speed > 0.5 * busy)
    best, run, start = (0, 0), 0, 0
    for i, g in enumerate(list(good) + [False]):
        if g:
            if run == 0:
                start = i
            run += 1
        else:
            if run > best[1] - best[0]:
                best = (start, start + run - 1)
            run = 0
    i, j = best
    span = int(most * fps)
    if j - i > span:
        mid = (i + j) // 2
        i, j = mid - span // 2, mid - span // 2 + span
    if j - i < fps:
        sys.exit('no second of full-body dancing found; set --start/--end or --allow-cropped')
    return i, j


def find_loop(frames, fps, cycles, seen):
    """The dance's repeat length and the start where a cut of that length
    joins best, among stretches where the dancer was seen and kept moving
    (a held pose or a frozen end card repeats perfectly, and is no dance)."""
    s = signals(frames)
    n = len(s)
    speed = np.linalg.norm(np.diff(s, axis=0), axis=1)
    speed = np.append(speed, speed[-1])
    lo, hi = int(0.6 * fps), min(int(6.0 * fps), n // 2)
    if hi <= lo:
        return 0, n - 1
    corr = []
    for lag in range(lo, hi):
        a, b = s[:-lag], s[lag:]
        corr.append(float((a * b).sum() / (np.linalg.norm(a) * np.linalg.norm(b) + 1e-9)))
    corr = np.array(corr)
    best = corr.max()
    # The shortest lag that repeats nearly as well as the best.
    peaks = [i for i in range(1, len(corr) - 1) if corr[i] >= corr[i - 1] and corr[i] >= corr[i + 1]]
    lag = lo + next((i for i in peaks if corr[i] >= 0.9 * best), int(corr.argmax()))
    span = lag * cycles
    if span >= n:
        span = lag
    busy = np.median(speed[seen]) if seen.any() else 0.0
    joins = []
    for i in range(0, n - span - 1):
        window = slice(i, i + span + 1)
        if not seen[window].all() or speed[window].mean() < 0.6 * busy:
            continue
        joins.append((np.linalg.norm(s[i] - s[i + span])
                      + 0.5 * np.linalg.norm((s[i + 1] - s[i]) - (s[i + span + 1] - s[i + span])), i))
    if not joins:
        sys.exit('no stretch of one repeat where the dancer is seen and moving; set --start/--end')
    start = min(joins)[1]
    return start, start + span


def zero_phase(values, sigma):
    """Gaussian smoothing along time with a symmetric kernel: it removes
    tracking jitter without moving any beat earlier or later."""
    if sigma <= 0:
        return values
    r = int(3 * sigma) + 1
    k = np.exp(-0.5 * (np.arange(-r, r + 1) / sigma) ** 2)
    k /= k.sum()
    flat = values.reshape(len(values), -1)
    pad = np.pad(flat, ((r, r), (0, 0)), mode='reflect')
    out = np.stack([np.convolve(pad[:, c], k, mode='valid') for c in range(flat.shape[1])], axis=1)
    return out.reshape(values.shape)


def beat_times(video, audio, start, end):
    """The music's beat times (seconds in the video), from its audio track or
    a sibling .m4a; None when there is no audio to read."""
    import subprocess
    import tempfile
    source = Path(audio) if audio else video.with_suffix('.m4a')
    if not source.exists():
        source = video
    with tempfile.TemporaryDirectory() as tmp:
        wav = Path(tmp) / 'a.wav'
        cmd = ['ffmpeg', '-v', 'error', '-y', '-ss', f'{start:.3f}']
        if end:
            cmd += ['-to', f'{end:.3f}']
        cmd += ['-i', str(source), '-vn', '-ac', '1', '-ar', '22050', str(wav)]
        if subprocess.run(cmd).returncode != 0 or not wav.exists() or wav.stat().st_size < 20000:
            return None, None
        import librosa
        y, sr = librosa.load(str(wav), sr=None)
        tempo, beats = librosa.beat.beat_track(y=y, sr=sr, units='time')
    tempo = float(np.atleast_1d(tempo)[0])
    if len(beats) < 8 or tempo <= 0:
        return None, None
    return tempo, [start + float(t) for t in beats]


def beat_loop(frames, fps, seen, beat_frames, counts, prefer_long, energetic=False):
    """A loop exactly `count` beats long (for one of `counts`), starting on a
    beat, where the dancer is seen and moving and the join is least visible.
    Its length is `count` times the median beat period around it, not the
    distance between two detected beats: detected beats jitter, and a loop a
    few frames off the bar drifts further from the song every time it
    repeats. Returns (score, start, end, count, period in frames)."""
    s = signals(frames)
    n = len(s)
    speed = np.linalg.norm(np.diff(s, axis=0), axis=1)
    speed = np.append(speed, speed[-1])
    busy = np.median(speed[seen]) if seen.any() else 0.0
    beats = np.asarray(beat_frames, dtype=float)
    best = None
    for count in counts:
        for b in range(0, len(beats) - count):
            local = np.diff(beats[max(0, b - 8):b + count + 9])
            if len(local) < 2:
                continue
            period = float(np.median(local))
            i = int(round(beats[b]))
            j = i + int(round(count * period))
            if i < 0 or j >= n - 1 or j - i < fps * 0.8:
                continue
            window = slice(i, j + 1)
            # A few dropped frames inside a window are already bridged.
            if seen[window].mean() < 0.96 or speed[window].mean() < 0.6 * busy:
                continue
            seam = np.linalg.norm(s[i] - s[j]) + 0.5 * np.linalg.norm((s[i + 1] - s[i]) - (s[j + 1] - s[j]))
            score = seam - (0.15 * count if prefer_long else 0.0)
            if energetic:
                # The demo at full speed, not the walk-through: favour big moves.
                score = score / max(speed[window].mean() / max(busy, 1e-6), 0.2) ** 2
            if best is None or score < best[0]:
                best = (score, i, j, count, period)
    return best


def retime(clip, length):
    """Stretch a clip's keys so it lasts exactly `length` seconds."""
    k = length / clip['length']
    for kinds in clip['tracks'].values():
        for keys in kinds.values():
            for key in keys:
                key[0] = round(key[0] * k, 4)
    clip['length'] = round(length, 4)
    if clip.get('loop_from'):
        clip['loop_from'] = round(clip['loop_from'] * k, 4)
    return clip


def draw_sheet(video, images, frames_at, out):
    import cv2
    capture = cv2.VideoCapture(str(video))
    shots = []
    for f in frames_at:
        capture.set(cv2.CAP_PROP_POS_FRAMES, f)
        ok, bgr = capture.read()
        if not ok:
            continue
        h, w = bgr.shape[:2]
        pts = images[f]
        for a, b in BONES:
            if np.isnan(pts[a, 0]) or np.isnan(pts[b, 0]):
                continue
            cv2.line(bgr, (int(pts[a, 0] * w), int(pts[a, 1] * h)), (int(pts[b, 0] * w), int(pts[b, 1] * h)), (0, 0, 255), 6)
        cv2.putText(bgr, str(f), (20, 60), cv2.FONT_HERSHEY_SIMPLEX, 2, (0, 255, 255), 4)
        shots.append(cv2.resize(bgr, (w * 360 // h, 360)))
    if not shots:
        return
    cols = min(6, len(shots))
    rows = [shots[i:i + cols] for i in range(0, len(shots), cols)]
    blank = np.zeros_like(shots[0])
    grid = np.vstack([np.hstack(r + [blank] * (cols - len(r))) for r in rows])
    cv2.imwrite(str(out), grid)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('video')
    ap.add_argument('--model', required=True)
    ap.add_argument('--id', required=True)
    ap.add_argument('--name')
    ap.add_argument('--out', required=True, help='cosmetics directory')
    ap.add_argument('--pick', default='auto', help="X,Y of the dancer at --at, or 'auto' for the most prominent full-body dancer")
    ap.add_argument('--at', type=float, default=0.0)
    ap.add_argument('--start', type=float, default=0.0)
    ap.add_argument('--end', type=float)
    ap.add_argument('--loop', default='auto', choices=['auto', 'longest', 'none'],
                    help='auto: the dance\'s own repeat; longest: the longest full-body stretch (routines)')
    ap.add_argument('--max', type=float, default=12.0, help='longest: at most this many seconds')
    ap.add_argument('--allow-cropped', action='store_true', help='accept frames without both feet in shot')
    ap.add_argument('--cycles', type=int, default=1)
    ap.add_argument('--mirror', action='store_true')
    ap.add_argument('--smooth', type=int, default=1, help='extra moving-average frames (jitter is already filtered)')
    ap.add_argument('--bend-gain', type=float, default=1.0)
    ap.add_argument('--bob', type=float, default=1.0)
    ap.add_argument('--lean', type=float, default=1.0)
    ap.add_argument('--turn', type=float, default=1.0)
    ap.add_argument('--speed', type=float, default=1.0)
    ap.add_argument('--max-lean', type=float, default=30.0,
                    help='cap on whole-body lean (degrees); busy or dark shots can tip the depth estimate')
    ap.add_argument('--audio', help='audio for the beat (default: VIDEO.m4a beside it, else the video)')
    ap.add_argument('--counts', help='loop lengths to try, in beats (default 4,8,16; 16,32 for longest)')
    ap.add_argument('--worlds', help='3D landmarks (sam_track.py) used instead of MediaPipe depth where given')
    ap.add_argument('--raw', action='store_true', help='keep the tracked motion as is (no key poses)')
    ap.add_argument('--energetic', action='store_true', help='prefer the biggest-moving beat window')
    ap.add_argument('--no-beat', action='store_true', help='ignore the music; cut loops by motion only')
    ap.add_argument('--sheet', help='tracked skeleton over the video, to check the dancer')
    ap.add_argument('--preview', help='the emote beside the video, drawn without the game')
    ap.add_argument('--gif', help='the same as an animation')
    ap.add_argument('--debug', help='write the loop\'s tracked angles here (JSON), for fidelity.py')
    args = ap.parse_args()

    video = Path(args.video)
    pick = None if args.pick == 'auto' else [float(v) for v in args.pick.split(',')]
    tag = 'auto' if pick is None else f'{pick[0]:.2f}-{pick[1]:.2f}-{args.at:.2f}'
    cache = video.with_suffix(f'.pose-{tag}.npz')
    print('POSE_CACHE', cache)
    if cache.exists():
        data = np.load(cache)
        images, worlds, fps, size = data['images'], data['worlds'], float(data['fps']), tuple(data['size'])
        seen = data['seen']
    else:
        raw, fps, size = extract(video, args.model)
        images, worlds, seen = track(raw, size, pick, args.at, fps)
        np.savez_compressed(cache, images=images, worlds=worlds, seen=seen, fps=fps, size=size)
        print('POSE_FRAMES', len(raw), 'with bodies', sum(1 for r in raw if r))

    if args.worlds:
        better = np.load(args.worlds)
        worlds = worlds.copy()
        worlds[better['mask']] = better['worlds'][better['mask']]
        # Loops only where the better depth covers.
        seen = seen & better['mask']
        print('WORLDS from', args.worlds, int(better['mask'].sum()), 'frames')
    a = int(args.start * fps)
    b = int(args.end * fps) if args.end else len(worlds)
    images, worlds, seen = images[a:b], worlds[a:b], seen[a:b]
    if not args.allow_cropped:
        seen = seen & (images[:, L_AN, 3] > 0.5) & (images[:, R_AN, 3] > 0.5)
    if np.isnan(worlds).any():
        sys.exit('the dancer was not tracked in part of the range; narrow --start/--end')
    images = np.nan_to_num(images)
    sigma = fps / 20.0
    worlds = zero_phase(worlds, sigma)
    images[:, :, :2] = zero_phase(images[:, :, :2], sigma)
    frames = retarget(images, worlds, args.mirror, size)
    for fr in frames:
        r = fr['root']['rotation']
        r[0] = max(-args.max_lean, min(args.max_lean, r[0]))
        r[2] = max(-args.max_lean, min(args.max_lean, r[2]))
    i, j = (0, len(frames) - 1)
    tempo, beats = (None, None) if args.no_beat or args.loop == 'none' else \
        beat_times(video, args.audio, a / fps, b / fps if args.end else None)
    chosen = None
    if beats:
        beat_frames = [(t - a / fps) * fps for t in beats]
        counts = [int(c) for c in args.counts.split(',')] if args.counts else \
            ([16, 32] if args.loop == 'longest' else [4, 8, 16])
        counts = [c for c in counts if c * 60.0 / tempo <= args.max + 0.01] or [min(counts)]
        chosen = beat_loop(frames, fps, seen, beat_frames, counts, args.loop == 'longest', args.energetic)
    if beats and not chosen:
        print(f'NO_BEAT_WINDOW {len(beats)} beats, seen {seen.mean():.2f}')
    exact = None
    if chosen:
        _, i, j, count, period = chosen
        exact = count * period / fps
        print(f'BEAT {60 * fps / period:.1f} bpm, loop {count} beats {(a + i) / fps:.2f}s to {(a + j) / fps:.2f}s'
              f' ({exact:.3f}s)')
    elif args.loop == 'auto':
        i, j = find_loop(frames, fps, args.cycles, seen)
        print(f'LOOP {(a + i) / fps:.2f}s to {(a + j) / fps:.2f}s ({(j - i) / fps:.2f}s)')
    elif args.loop == 'longest':
        i, j = longest(frames, fps, seen, args.max)
        print(f'ROUTINE {(a + i) / fps:.2f}s to {(a + j) / fps:.2f}s ({(j - i) / fps:.2f}s)')
    spec = {
        'smooth': args.smooth, 'bend_gain': args.bend_gain, 'bob': args.bob, 'lean': args.lean,
        'turn': args.turn, 'speed': args.speed, 'travel': 1.0, 'upright': 'level',
        'loop_from': 0.0, 'loop_blend': 0.12,
    }
    loop = frames[i:j + 1]
    xs = np.array([fr['root']['position'][0] for fr in loop])
    xs = np.clip(xs - np.linspace(xs[0], xs[-1], len(xs)) - (xs - np.linspace(xs[0], xs[-1], len(xs))).mean(),
                 -SWAY, SWAY)
    for fr, x in zip(loop, xs):
        fr['root']['position'][0] = float(x)
    if args.debug:
        # The tracked angles of the loop, for tools that score the result.
        Path(args.debug).write_text(json.dumps({
            'fps': fps, 'start': (a + i) / fps, 'end': (a + j) / fps, 'exact': exact,
            'frames': frames[i:j + 1],
            'dirs': [DIRS.get(k) for k in range(i, j + 1)]}, default=float))
    clip = bake(frames[i:j + 1], fps, spec)
    if exact and not args.raw:
        # Key poses on the half-beat, pushed and eased (see keypose.py).
        clip = keypose(clip, exact, count * KEYS_PER_BEAT, accent_every=KEYS_PER_BEAT)
    clip = flow(clip, 'tracked')
    if exact:
        clip = retime(clip, exact)
        clip['beats'] = count
        clip['bpm'] = round(60.0 * count / exact, 2)
    clip = plant(clip)
    path = Path(args.out) / f'{args.id}.json'
    emote = json.loads(path.read_text()) if path.exists() else {
        'id': args.id, 'name': args.name or args.id, 'slot': 'emote', 'parts': [], 'clips': {}}
    emote['clips']['emote'] = clip
    if args.name:
        emote['name'] = args.name
    path.write_text(json.dumps(emote, separators=(',', ':')) + '\n')
    print('EMOTE', args.id, 'length', clip['length'])
    if args.preview or args.gif:
        render(clip, args.preview or str(Path(args.gif).with_suffix('.png')), 8, args.gif, video, (a + i) / fps)
    if args.sheet:
        draw_sheet(video, np.concatenate([np.full((a, 33, 4), np.nan), images]),
                   [a + i + k * (j - i) // 11 for k in range(12)], args.sheet)


if __name__ == '__main__':
    main()
