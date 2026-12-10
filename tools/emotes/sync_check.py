#!/usr/bin/env python3
"""Rhythm check: the emote's skeleton looping beside its source video, with the
song at its original speed, so a person can see whether every loop lands on
the beat. Writes a local MP4 for review only; the audio never ships.

Usage: sync_check.py EMOTE.json VIDEO --audio SONG.m4a --start SECONDS --out OUT.mp4 [--loops 4]
"""
import argparse
import json
import subprocess
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

from preview_emote import draw, skeleton


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('emote')
    ap.add_argument('video')
    ap.add_argument('--audio', required=True)
    ap.add_argument('--start', type=float, required=True, help='source time where the loop starts')
    ap.add_argument('--out', required=True)
    ap.add_argument('--loops', type=int, default=4)
    ap.add_argument('--fps', type=float, default=30.0)
    ap.add_argument('--height', type=int, default=360)
    args = ap.parse_args()
    import cv2

    clip = json.loads(Path(args.emote).read_text())['clips']['emote']
    length = clip['length']
    duration = length * args.loops
    cap = cv2.VideoCapture(args.video)
    cap.set(cv2.CAP_PROP_POS_MSEC, args.start * 1000.0)
    src_fps = cap.get(cv2.CAP_PROP_FPS) or 30.0
    cell = (args.height * 2 // 3, args.height)
    frames = []
    have, last = 0.0, None
    for k in range(int(duration * args.fps)):
        t = k / args.fps
        # Read source frames up to this time (no seeking: stays in sync).
        while have <= t:
            ok, bgr = cap.read()
            if not ok:
                break
            last = bgr
            have += 1.0 / src_fps
        if last is None:
            break
        h, w = last.shape[:2]
        video = Image.fromarray(cv2.cvtColor(last, cv2.COLOR_BGR2RGB)).resize((w * args.height // h, args.height))
        # The emote's own time: the clip restarts every loop, as in game.
        lines = skeleton(clip, t % length)
        front = draw(lines, cell, 'front')
        side = draw(lines, (cell[0] * 3 // 4, cell[1]), 'side')
        frame = Image.new('RGB', (video.size[0] + front.size[0] + side.size[0], args.height))
        frame.paste(video, (0, 0))
        frame.paste(front, (video.size[0], 0))
        frame.paste(side, (video.size[0] + front.size[0], 0))
        # A flash on each loop start, where the seam would show.
        if t % length < 1.0 / args.fps * 2:
            ImageDraw.Draw(frame).rectangle([video.size[0], 0, frame.size[0] - 1, 6], fill=(220, 40, 40))
        frames.append(cv2.cvtColor(np.asarray(frame), cv2.COLOR_RGB2BGR))
    if not frames:
        raise SystemExit('no frames read')
    H, W = frames[0].shape[:2]
    W -= W % 2
    with tempfile.TemporaryDirectory() as tmp:
        silent = Path(tmp) / 'silent.mp4'
        writer = cv2.VideoWriter(str(silent), cv2.VideoWriter_fourcc(*'mp4v'), args.fps, (W, H))
        for f in frames:
            writer.write(f[:, :W])
        writer.release()
        subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', str(silent), '-ss', f'{args.start:.3f}',
                        '-t', f'{duration:.3f}', '-i', args.audio, '-map', '0:v', '-map', '1:a',
                        '-c:v', 'libx264', '-preset', 'veryfast', '-pix_fmt', 'yuv420p', '-c:a', 'aac',
                        '-shortest', args.out], check=True)
    print('SYNC_CHECK', args.out, f'{length:.3f}s x {args.loops}')


if __name__ == '__main__':
    main()
