"""Drums, 808 and bass synthesised from scratch (no General MIDI kit), so the
emote music has a modern low end instead of a sound-module groove."""
import math

import numpy as np

RATE = 44100


def _t(seconds):
    return np.arange(int(seconds * RATE)) / RATE


def _env(n, attack, decay):
    t = np.arange(n) / RATE
    a = np.clip(t / max(attack, 1e-4), 0, 1)
    return a * np.exp(-t / max(decay, 1e-4))


def _noise(n, rng):
    return rng.uniform(-1, 1, n)


def _onepole_hp(x, cutoff):
    a = math.exp(-2 * math.pi * cutoff / RATE)
    y = np.empty_like(x)
    prev_x = prev_y = 0.0
    for i, v in enumerate(x):
        prev_y = a * (prev_y + v - prev_x)
        prev_x = v
        y[i] = prev_y
    return y


def _onepole_lp(x, cutoff):
    a = math.exp(-2 * math.pi * cutoff / RATE)
    y = np.empty_like(x)
    acc = 0.0
    for i, v in enumerate(x):
        acc = (1 - a) * v + a * acc
        y[i] = acc
    return y


def kick(rng, punch=1.0):
    t = _t(0.45)
    f = 45 + 110 * np.exp(-t / 0.035)
    phase = 2 * np.pi * np.cumsum(f) / RATE
    body = np.sin(phase) * _env(len(t), 0.001, 0.22)
    click = _onepole_hp(_noise(len(t), rng), 2000) * _env(len(t), 0.0005, 0.004)
    return np.tanh((body + 0.4 * click) * 1.6 * punch) * 0.95


def snare(rng):
    t = _t(0.3)
    body = np.sin(2 * np.pi * 185 * t) * _env(len(t), 0.001, 0.05)
    hiss = _onepole_lp(_onepole_hp(_noise(len(t), rng), 1800), 7000) * _env(len(t), 0.001, 0.1)
    return np.tanh(0.8 * body + 0.6 * hiss) * 0.75


def clap(rng):
    n = int(0.35 * RATE)
    out = np.zeros(n)
    for k in range(3):
        s = int(k * 0.011 * RATE)
        burst = _noise(n - s, rng) * _env(n - s, 0.0005, 0.008 if k < 2 else 0.16)
        out[s:] += burst
    out = _onepole_hp(out, 900)
    return np.tanh(_onepole_lp(out, 6000) * 1.4) * 0.7


def hat(rng, open_=False):
    n = int((0.32 if open_ else 0.06) * RATE)
    x = _onepole_lp(_onepole_hp(_onepole_hp(_noise(n, rng), 7000), 7000), 12000)
    return x * _env(n, 0.0005, 0.12 if open_ else 0.016) * 0.28


def rim(rng):
    t = _t(0.06)
    return (np.sin(2 * np.pi * 1700 * t) + 0.5 * _noise(len(t), rng)) * _env(len(t), 0.0003, 0.012) * 0.5


def shaker(rng):
    n = int(0.08 * RATE)
    return _onepole_lp(_onepole_hp(_noise(n, rng), 5000), 10000) * _env(n, 0.006, 0.025) * 0.2


def tom(rng, freq):
    t = _t(0.35)
    f = freq * (1 + 0.5 * np.exp(-t / 0.03))
    return np.sin(2 * np.pi * np.cumsum(f) / RATE) * _env(len(t), 0.001, 0.14) * 0.7


def crash(rng):
    n = int(1.4 * RATE)
    return _onepole_lp(_onepole_hp(_noise(n, rng), 4000), 11000) * _env(n, 0.001, 0.45) * 0.18


DRUMS = {36: kick, 38: snare, 40: snare, 39: clap, 37: rim, 42: hat, 44: hat, 82: shaker, 49: crash}


def drum_hit(note, rng):
    if note == 46:
        return hat(rng, True)
    if note in (41, 43, 45):
        return tom(rng, {41: 70, 43: 95, 45: 120}[note])
    if note in (75, 76, 77):
        return rim(rng)
    return DRUMS.get(note, rim)(rng)


def midi_hz(note):
    return 440.0 * 2 ** ((note - 69) / 12)


def bass808(note, seconds, glide_from=None, drive=2.2):
    t = _t(seconds + 0.25)
    f0 = midi_hz(note)
    f = np.full(len(t), f0)
    if glide_from is not None:
        g = midi_hz(glide_from)
        f = f0 + (g - f0) * np.exp(-t / 0.06)
    phase = 2 * np.pi * np.cumsum(f) / RATE
    tone = np.sin(phase) + 0.15 * np.sin(2 * phase)
    env = _env(len(t), 0.003, max(seconds * 0.9, 0.25))
    tail = np.clip((seconds + 0.25 - t) / 0.03, 0, 1)
    return np.tanh(tone * env * tail * drive) / math.tanh(drive) * 0.8


def synth_bass(note, seconds):
    t = _t(seconds + 0.05)
    f = midi_hz(note)
    saw = 2 * ((t * f) % 1.0) - 1
    sub = np.sin(2 * np.pi * f * t)
    x = _onepole_lp(_onepole_lp(0.6 * saw, 900), 900) + 0.7 * sub
    return x * _env(len(t), 0.004, max(seconds * 0.7, 0.12)) * np.clip((seconds + 0.05 - t) / 0.02, 0, 1) * 0.7


def place(buffer, sound, at_seconds, gain):
    s = int(round(at_seconds * RATE))
    if s >= len(buffer):
        return
    n = min(len(sound), len(buffer) - s)
    buffer[s:s + n] += sound[:n] * gain
