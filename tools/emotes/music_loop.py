#!/usr/bin/env python3
"""Cut an emote's music loop from a generated take: find its beats, stretch it
to the emote's exact tempo (Rubber Band), take the strongest section starting
on a beat, a whole number of the emote's loops long (16 beats or more), and
blend the audio just past the end into the start so the seam is inaudible.

Usage: music_loop.py TAKE.wav --bpm 92.29 --beats 4 --out OUT.ogg
"""
import argparse
import math
import subprocess
import tempfile
from pathlib import Path

import librosa
import numpy as np
import soundfile as sf


def beats_of(mono, sr):
    _, frames = librosa.beat.beat_track(y=mono, sr=sr, units='frames')
    return librosa.frames_to_time(frames, sr=sr)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('take')
    ap.add_argument('--bpm', type=float, required=True)
    ap.add_argument('--beats', type=int, required=True, help="the emote loop's beats")
    ap.add_argument('--out', required=True)
    ap.add_argument('--min-beats', type=int, default=16)
    args = ap.parse_args()

    audio, sr = sf.read(args.take, always_2d=True)
    mono = audio.mean(1)
    found = beats_of(mono, sr)
    period = float(np.median(np.diff(found)))
    target = 60.0 / args.bpm
    # Read half or double time as the same groove when that is closer.
    period = min((period * k for k in (0.5, 1.0, 2.0)), key=lambda p: abs(math.log(p / target)))
    ratio = target / period
    with tempfile.TemporaryDirectory() as tmp:
        if abs(ratio - 1) > 0.003:
            src = Path(tmp) / 'in.wav'
            dst = Path(tmp) / 'out.wav'
            sf.write(src, audio, sr)
            subprocess.run(['rubberband', '-q', '-3', '-t', f'{ratio:.6f}', str(src), str(dst)], check=True)
            audio, sr = sf.read(dst, always_2d=True)
    mono = audio.mean(1)
    found = beats_of(mono, sr)

    music_beats = args.beats * max(1, math.ceil(args.min_beats / args.beats))
    n = int(round(music_beats * target * sr))
    fade = int(0.04 * sr)
    rms = librosa.feature.rms(y=mono, frame_length=2048, hop_length=512)[0]
    onset = librosa.onset.onset_strength(y=mono, sr=sr, hop_length=512)
    best = None
    for t in found:
        s = int(round(t * sr))
        if t < 1.0 or s + n + fade >= len(mono):
            continue
        a, b = s // 512, (s + n) // 512
        loud = float(rms[a:b].mean())
        hit = float(onset[max(0, a - 1):a + 2].max()) / (float(onset.max()) or 1.0)
        # The seam: how alike the audio is either side of the cut.
        seam = float(np.abs(mono[s:s + fade] - mono[s + n:s + n + fade]).mean())
        score = loud * (0.6 + 0.4 * hit) - 0.5 * seam
        if best is None or score > best[0]:
            best = (score, s)
    if best is None:
        raise SystemExit('take too short for the loop')
    s = best[1]
    loop = audio[s:s + n].copy()
    tail = audio[s + n:s + n + fade]
    w = np.sin(np.linspace(0, math.pi / 2, fade))[:, None]
    loop[:fade] = loop[:fade] * w + tail * np.cos(np.linspace(0, math.pi / 2, fade))[:, None]
    peak = float(np.abs(loop).max()) or 1.0
    loop = loop / peak * 0.89
    sf.write(args.out, loop.astype(np.float32), sr, format='OGG', subtype='VORBIS')
    print(f'MUSIC_LOOP {args.out} stretch {ratio:.3f} start {s / sr:.2f}s {music_beats} beats {n / sr:.3f}s')


if __name__ == '__main__':
    main()
