#!/usr/bin/env python3
"""Bob's own hit sounds, synthesised from scratch (no samples, no recordings):
short, punchy, and different enough that each pack has a character.

  crisp  a bright tick over a filtered noise snap
  punch  a body blow: a pitched thump with a dull slap on top
  glass  two inharmonic bell partials, a clean ping
  pop    a bubble pop: a fast upward sweep with a soft click
  sub    an 808-style knock: a sine that drops in pitch, a touch of drive

Usage: hit_sounds.py OUT_DIR   (writes hit_<name>.ogg, mono 44.1 kHz)
"""
import sys
from pathlib import Path

import numpy as np
import soundfile as sf

RATE = 44100


def t(seconds):
    return np.arange(int(seconds * RATE)) / RATE


def env(x, attack, decay):
    a = np.clip(x / max(attack, 1e-4), 0, 1)
    return a * np.exp(-np.maximum(x - attack, 0) / decay)


def noise(n, seed):
    return np.random.default_rng(seed).standard_normal(n)


def lowpass(x, cutoff):
    a = np.exp(-2 * np.pi * cutoff / RATE)
    y = np.zeros_like(x)
    acc = 0.0
    for i, v in enumerate(x):
        acc = (1 - a) * v + a * acc
        y[i] = acc
    return y


def highpass(x, cutoff):
    return x - lowpass(x, cutoff)


def crisp():
    x = t(0.12)
    tick = np.sin(2 * np.pi * 3200 * x) * env(x, 0.0005, 0.012)
    snap = highpass(noise(len(x), 1), 2500) * env(x, 0.0008, 0.025)
    return tick * 0.7 + snap * 0.5


def punch():
    x = t(0.22)
    f = 140 * np.exp(-x * 18) + 55
    thump = np.sin(2 * np.pi * np.cumsum(f) / RATE) * env(x, 0.002, 0.07)
    slap = lowpass(noise(len(x), 2), 1800) * env(x, 0.001, 0.03)
    return thump * 0.9 + slap * 0.8


def glass():
    x = t(0.45)
    a = np.sin(2 * np.pi * 2093 * x) * env(x, 0.001, 0.16)
    b = np.sin(2 * np.pi * 2093 * 2.76 * x) * env(x, 0.001, 0.07)
    click = highpass(noise(len(x), 3), 4000) * env(x, 0.0003, 0.004)
    return a * 0.6 + b * 0.35 + click * 0.3


def pop():
    x = t(0.14)
    f = 380 + 1400 * (1 - np.exp(-x * 40))
    sweep = np.sin(2 * np.pi * np.cumsum(f) / RATE) * env(x, 0.001, 0.035)
    click = lowpass(noise(len(x), 4), 3000) * env(x, 0.0005, 0.006)
    return sweep * 0.9 + click * 0.4


def sub():
    x = t(0.35)
    f = 95 * np.exp(-x * 9) + 42
    body = np.sin(2 * np.pi * np.cumsum(f) / RATE) * env(x, 0.002, 0.12)
    knock = lowpass(noise(len(x), 5), 900) * env(x, 0.0008, 0.015)
    return np.tanh((body + knock * 0.6) * 1.8) * 0.8


SOUNDS = {'crisp': crisp, 'punch': punch, 'glass': glass, 'pop': pop, 'sub': sub}


def main():
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for name, make in SOUNDS.items():
        y = make()
        y = y / max(np.abs(y).max(), 1e-9) * 0.89
        # A short fade so nothing clicks at the end.
        y[-200:] *= np.linspace(1, 0, 200)
        sf.write(out / f'hit_{name}.ogg', y.astype(np.float32), RATE, format='OGG', subtype='VORBIS')
        print('SFX', name, f'{len(y) / RATE:.2f}s')


if __name__ == '__main__':
    main()
