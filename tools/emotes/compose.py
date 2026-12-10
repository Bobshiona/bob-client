#!/usr/bin/env python3
"""Original loop music for an emote: drums, bass, chords and a melody written
by rules (scales, motifs, genre grooves), at the emote's own tempo, rendered
through a General MIDI SoundFont and mixed. Nothing is copied from any song:
the melody is generated from the scale with a seeded motif, so each emote
gets its own tune in the feel of its dance.

The music loop is a whole number of the emote's loops (16 beats or more), so
it stays on the beat however long the emote plays.

Usage: compose.py --id ID --bpm 123 --beats 8 --style trap --sf2 FONT.sf2 --out OUT.ogg
"""
import argparse
import math
import random
import subprocess
import tempfile
from pathlib import Path

import mido
import numpy as np
import soundfile as sf

PPQ = 480
DRUM = 9
# GS kits on the drum channel.
KIT = {'standard': 0, 'power': 16, 'electronic': 24, 'tr808': 25}

# style: kit, bass program, chord program, lead program, scale, groove, swing
STYLES = {
    'trap': dict(kit='tr808', bass=38, chords=89, lead=0, scale='minor', groove='trap', swing=0.0, half=True),
    'drill': dict(kit='tr808', bass=38, chords=49, lead=0, scale='minor', groove='drill', swing=0.0, half=True),
    'gfunk': dict(kit='tr808', bass=38, chords=4, lead=4, scale='dorian', groove='boom', swing=0.12, half=False),
    'edm': dict(kit='electronic', bass=38, chords=90, lead=81, scale='minor', groove='four', swing=0.0, half=False),
    'house': dict(kit='electronic', bass=38, chords=0, lead=0, scale='dorian', groove='house', swing=0.05, half=False),
    'disco': dict(kit='standard', bass=36, chords=49, lead=4, scale='dorian', groove='disco', swing=0.0, half=False),
    'hyperpop': dict(kit='electronic', bass=38, chords=90, lead=81, scale='major', groove='four', swing=0.0, half=False),
    'bounce': dict(kit='tr808', bass=38, chords=89, lead=4, scale='minor', groove='bounce', swing=0.0, half=False),
    'snap': dict(kit='tr808', bass=38, chords=89, lead=4, scale='minor', groove='snap', swing=0.0, half=True),
    'kpop': dict(kit='electronic', bass=38, chords=90, lead=5, scale='minor', groove='four', swing=0.0, half=False),
    'dark': dict(kit='standard', bass=33, chords=49, lead=0, scale='harmonic', groove='boom', swing=0.0, half=False),
    'rnb': dict(kit='tr808', bass=38, chords=4, lead=4, scale='dorian', groove='boom', swing=0.1, half=True),
    'rock': dict(kit='power', bass=33, chords=90, lead=0, scale='major', groove='rock', swing=0.0, half=False),
    'eurodance': dict(kit='electronic', bass=38, chords=90, lead=81, scale='minor', groove='euro', swing=0.0, half=False),
    'samba': dict(kit='standard', bass=32, chords=24, lead=24, scale='major', groove='samba', swing=0.0, half=False),
}
SCALES = {
    'minor': [0, 2, 3, 5, 7, 8, 10], 'dorian': [0, 2, 3, 5, 7, 9, 10], 'major': [0, 2, 4, 5, 7, 9, 11],
    'harmonic': [0, 2, 3, 5, 7, 8, 11],
}
# Chord roots as scale degrees, four bars.
PROGRESSIONS = {
    'minor': [[0, 5, 2, 6], [0, 3, 5, 4], [0, 6, 5, 6], [0, 5, 3, 4]],
    'dorian': [[0, 3, 0, 3], [0, 6, 3, 4], [0, 3, 6, 4]],
    'major': [[0, 4, 5, 3], [0, 5, 3, 4], [3, 4, 0, 5]],
    'harmonic': [[0, 5, 3, 4], [0, 3, 4, 0]],
}


class Song:
    def __init__(self, bpm):
        self.tracks = {}
        self.bpm = bpm

    def note(self, ch, beat, length, pitch, vel):
        self.tracks.setdefault(ch, []).append((beat, length, int(pitch), int(max(1, min(127, vel)))))

    def midi(self, programs, path):
        mid = mido.MidiFile(ticks_per_beat=PPQ)
        for ch, notes in sorted(self.tracks.items()):
            tr = mido.MidiTrack()
            mid.tracks.append(tr)
            if ch == 0:
                tr.append(mido.MetaMessage('set_tempo', tempo=mido.bpm2tempo(self.bpm)))
            events = []
            if ch in programs:
                events.append((0, 0, mido.Message('program_change', channel=ch, program=programs[ch])))
            if ch == DRUM:
                events.append((0, 0, mido.Message('control_change', channel=ch, control=0, value=0)))
            else:
                events.append((0, 0, mido.Message('control_change', channel=ch, control=91, value=50)))
            for beat, length, pitch, vel in notes:
                on = int(round(beat * PPQ))
                off = int(round((beat + length) * PPQ))
                events.append((on, 2, mido.Message('note_on', channel=ch, note=pitch, velocity=vel)))
                events.append((max(on + 1, off), 1, mido.Message('note_off', channel=ch, note=pitch, velocity=0)))
            events.sort(key=lambda e: (e[0], e[1]))
            now = 0
            for tick, _, msg in events:
                tr.append(msg.copy(time=tick - now))
                now = tick
        mid.save(path)


def drums(song, style, bars, rng, swing):
    g = style['groove']
    half = style['half']

    def at(b):  # swung sixteenth position
        whole = math.floor(b * 4)
        return b + (swing * 0.25 if whole % 2 == 1 else 0.0)

    for bar in range(bars):
        o = bar * 4
        fill = bar % 4 == 3
        if g in ('four', 'house', 'disco', 'euro'):
            for b in range(4):
                song.note(DRUM, o + b, 0.2, 36, 118)
            for b in (1, 3):
                song.note(DRUM, o + b, 0.2, 39 if g != 'disco' else 38, 100)
            for s in range(8):
                if s % 2 == 1:
                    song.note(DRUM, at(o + s * 0.5), 0.2, 46 if g in ('house', 'euro') else 42, 85)
                elif g in ('disco', 'four'):
                    song.note(DRUM, at(o + s * 0.5), 0.1, 42, 60)
            if g == 'house':
                for s in range(16):
                    song.note(DRUM, at(o + s * 0.25), 0.1, 82, 45 + 20 * (s % 2))
        elif g in ('trap', 'drill', 'snap'):
            snare = [2] if half else [1, 3]
            kicks = rng.choice([[0, 1.75, 2.5], [0, 0.75, 2.25, 3.5], [0, 2.75, 3.25], [0, 1.5, 2.75]])
            if g == 'drill':
                snare = [1.5, 3]
                kicks = [0, 0.75, 2.5]
            for k in kicks:
                song.note(DRUM, o + k, 0.3, 36, 120)
            for s in snare:
                song.note(DRUM, o + s, 0.2, 39 if g != 'snap' else 37, 110)
                if g == 'trap':
                    song.note(DRUM, o + s, 0.2, 38, 70)
            sub = 3 if g == 'drill' else 2
            step = 1.0 / sub
            b = 0.0
            while b < 4 - 1e-6:
                roll = fill and b >= 3 or rng.random() < 0.12
                if roll:
                    for r in range(3 if g == 'drill' else 4):
                        song.note(DRUM, o + b + r * step / (3 if g == 'drill' else 4) * (3 if g == 'drill' else 2),
                                  0.05, 42, 70 + 10 * r)
                    b += step
                    continue
                song.note(DRUM, o + b, 0.1, 42, 95 if abs(b % 1) < 1e-6 else 70)
                b += step
            if g == 'snap':
                for s in (1, 3):
                    song.note(DRUM, o + s, 0.1, 39, 90)
        elif g == 'boom':
            for k in ([0, 2.5] if bar % 2 == 0 else [0, 0.75, 2.5]):
                song.note(DRUM, at(o + k), 0.3, 36, 115)
            for s in (1, 3):
                song.note(DRUM, o + s, 0.2, 38, 108)
            for s in range(8):
                song.note(DRUM, at(o + s * 0.5), 0.1, 42, 85 if s % 2 == 0 else 60)
        elif g == 'bounce':
            # Tamborzao-style syncopation.
            for k in (0, 0.75, 1.5, 2.5, 3.25):
                song.note(DRUM, o + k, 0.2, 36, 118)
            for s in (0.75, 1.5, 2.5, 3.5):
                song.note(DRUM, o + s, 0.15, 39, 95)
            for s in range(16):
                song.note(DRUM, o + s * 0.25, 0.05, 42, 50 + 25 * (s % 4 == 2))
        elif g == 'rock':
            for k in (0, 1.5, 2):
                song.note(DRUM, o + k, 0.3, 36, 115)
            for s in (1, 3):
                song.note(DRUM, o + s, 0.2, 38, 115)
            for s in range(8):
                song.note(DRUM, o + s * 0.5, 0.1, 42, 85)
        elif g == 'samba':
            for b in range(4):
                song.note(DRUM, o + b + 0.5, 0.3, 41 if b % 2 else 43, 110)
            for s in range(16):
                if s % 16 in (0, 3, 6, 10, 12):
                    song.note(DRUM, o + s * 0.25, 0.05, 76, 100)
                song.note(DRUM, o + s * 0.25, 0.05, 82, 40 + 30 * (s % 4 == 0))
        if bar == 0:
            song.note(DRUM, o, 0.5, 49, 90)


def compose(bpm, beats_total, style_name, seed):
    style = STYLES[style_name]
    rng = random.Random(seed)
    scale = SCALES[style['scale']]
    key = rng.choice([0, 1, 2, 3, 5, 7, 8, 10]) + 48
    prog = rng.choice(PROGRESSIONS[style['scale']])
    bars = beats_total // 4
    song = Song(bpm)
    drums(song, style, bars, rng, style['swing'])

    def degree(d, octave=0):
        return key + scale[d % 7] + 12 * (d // 7 + octave)

    # Chords and bass.
    for bar in range(bars):
        root = prog[bar % len(prog)]
        o = bar * 4
        triad = [degree(root), degree(root + 2), degree(root + 4), degree(root + 6) if rng.random() < 0.5 else None]
        triad = [n for n in triad if n is not None]
        if style['groove'] in ('four', 'euro', 'house'):
            for b in (0.5, 1.5, 2.5, 3.5) if style['groove'] != 'house' else (0.5, 1.75, 2.5, 3.75):
                for n in triad:
                    song.note(1, o + b, 0.35, n + 12, 62)
        else:
            for n in triad:
                song.note(1, o, 3.9, n + 12, 50)
        bass_root = degree(root) - 12
        if style['groove'] in ('trap', 'drill', 'snap', 'bounce'):
            song.note(2, o, 1.6, bass_root - 12, 112)
            song.note(2, o + 2.5, 1.2, bass_root - 12 + (7 if rng.random() < 0.3 else 0), 105)
        elif style['groove'] in ('four', 'euro', 'house'):
            for b in range(4):
                song.note(2, o + b + 0.5, 0.4, bass_root, 105)
        elif style['groove'] == 'disco':
            for s in range(8):
                song.note(2, o + s * 0.5, 0.3, bass_root + (12 if s % 2 else 0), 100)
        else:
            for b, n in ((0, 0), (1.5, 0), (2.5, 7 if rng.random() < 0.5 else 0), (3.5, 5)):
                song.note(2, o + b, 0.45, bass_root + n, 100)

    # Melody: a two-bar motif (rhythm + contour) answered with a variation.
    pool = [0, 0.5, 0.75, 1, 1.5, 2, 2.5, 3, 3.25, 3.5]
    rhythm = sorted(rng.sample(pool, 5))
    contour = [rng.choice([0, 2, 4, 1, 3, 4, 2]) for _ in rhythm]
    for bar in range(0, bars, 2):
        answer = (bar // 2) % 2 == 1
        for k, (b, c) in enumerate(zip(rhythm, contour)):
            d = c + (prog[bar % len(prog)] if answer else 0)
            if answer and k == len(rhythm) - 1:
                d = 0
            length = 0.35 if style['groove'] in ('trap', 'drill', 'four', 'euro') else 0.45
            if bar % 4 >= 2 and style['groove'] in ('trap', 'drill', 'snap', 'bounce'):
                continue  # leave room: the beat carries every other phrase
            song.note(3, bar * 4 + b, length, degree(d, 1), 72)
        # The second bar of the pair breathes: a short echo of the motif's end.
        song.note(3, bar * 4 + 4 + rhythm[-1], 0.3, degree(contour[-1], 1), 55)
    programs = {1: style['chords'], 2: style['bass'], 3: style['lead']}
    return song, programs, KIT[style['kit']]


def render(song, programs, kit, sf2, seconds, out, loops=3):
    """Drums and bass synthesised (synth.py); keys, pads and the lead from the
    SoundFont, filtered, spaced and ducked under the kick."""
    import synth
    from pedalboard import (Compressor, HighpassFilter, Limiter, LowpassFilter, Pedalboard,
                            Reverb)
    rate = synth.RATE
    beat_s = 60.0 / song.bpm
    beats = seconds / beat_s
    total = int(round(seconds * loops * rate)) + rate
    rng = np.random.default_rng(7)
    drums = np.zeros(total)
    bass = np.zeros(total)
    kicks = []
    style_808 = programs.get(2) == 38 and kit == KIT['tr808']
    for k in range(loops):
        for b, ln, p, v in song.tracks.get(DRUM, []):
            at = (b + k * beats) * beat_s
            synth.place(drums, synth.drum_hit(p, rng), at, (v / 127) ** 1.5)
            if p == 36:
                kicks.append(at)
        prev = None
        for b, ln, p, v in sorted(song.tracks.get(2, [])):
            at = (b + k * beats) * beat_s
            if style_808:
                glide = prev if prev is not None and prev != p and rng.random() < 0.35 else None
                synth.place(bass, synth.bass808(p, ln * beat_s, glide), at, v / 127)
            else:
                synth.place(bass, synth.synth_bass(p, ln * beat_s), at, v / 127)
            prev = p
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        keys = Song(song.bpm)
        for k in range(loops):
            for ch in (1, 3):
                for b, ln, p, v in song.tracks.get(ch, []):
                    keys.note(ch, b + k * beats, ln, p, v)
        keys.midi({1: programs[1], 3: programs[3]}, tmp / 'k.mid')
        subprocess.run(['fluidsynth', '-ni', '-g', '0.5', '-r', str(rate), '-F', str(tmp / 'k.wav'), sf2,
                        str(tmp / 'k.mid')], check=True, capture_output=True)
        melodic, _ = sf.read(tmp / 'k.wav', always_2d=True)
    mel = np.zeros((total, 2))
    n = min(total, len(melodic))
    mel[:n] = melodic[:n]
    mel = Pedalboard([HighpassFilter(180), LowpassFilter(5200), Reverb(room_size=0.55, wet_level=0.22,
                                                                         dry_level=0.8, width=1.0)])(
        mel.T.astype(np.float32), rate).T
    # Duck the keys and bass under each kick.
    duck = np.ones(total)
    for at in kicks:
        s = int(at * rate)
        m = min(total - s, int(0.18 * rate))
        if m > 0:
            duck[s:s + m] = np.minimum(duck[s:s + m], 0.45 + 0.55 * (np.arange(m) / m) ** 0.6)
    drums_st = np.stack([drums, drums], 1)
    bass_st = np.stack([bass, bass], 1) * duck[:, None]
    mix = drums_st * 0.9 + bass_st * 0.85 + mel * duck[:, None] * 0.55
    mix = Pedalboard([HighpassFilter(28), Compressor(threshold_db=-14, ratio=2.5, attack_ms=10, release_ms=150),
                      Limiter(threshold_db=-1.0)])(mix.T.astype(np.float32), rate).T
    n = int(round(seconds * rate))
    part = mix[n:2 * n]
    peak = np.max(np.abs(part)) or 1.0
    part = part / peak * 0.85
    sf.write(str(out), part.astype(np.float32), rate, format='OGG', subtype='VORBIS')


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--id', required=True)
    ap.add_argument('--bpm', type=float, required=True)
    ap.add_argument('--beats', type=int, required=True, help="the emote loop's beats")
    ap.add_argument('--style', required=True, choices=sorted(STYLES))
    ap.add_argument('--sf2', required=True)
    ap.add_argument('--out', required=True)
    ap.add_argument('--min-beats', type=int, default=16)
    args = ap.parse_args()
    total = args.beats * max(1, math.ceil(args.min_beats / args.beats))
    total = max(4, total - total % 4)
    seed = sum(ord(c) * 131 ** i for i, c in enumerate(args.id)) % (2 ** 31)
    song, programs, kit = compose(args.bpm, total, args.style, seed)
    seconds = total * 60.0 / args.bpm
    render(song, programs, kit, args.sf2, seconds, args.out)
    print('MUSIC', args.id, args.style, f'{args.bpm:.1f} bpm', total, 'beats', f'{seconds:.3f}s', args.out)


if __name__ == '__main__':
    main()
