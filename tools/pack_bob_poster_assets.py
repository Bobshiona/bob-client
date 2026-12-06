#!/usr/bin/env python3
"""Package supplied Bob poster art. No typography or illustration is generated.
Usage: python3 tools/pack_bob_poster_assets.py /path/to/bob-poster-ui
Requires Pillow for atlas packing only. Original poster/fallback PNGs are copied.
"""
import hashlib
import json
from pathlib import Path
import shutil
import sys
from PIL import Image

source = Path(sys.argv[1]).expanduser()
client = Path(__file__).resolve().parents[1] / 'crates/horizon-189-client'
out = client / 'art'
posters = sorted((source / 'posters').glob('*.png'))
assert len(posters) == 53, f'Expected 53 posters, found {len(posters)}'
(out / 'posters').mkdir(exist_ok=True)
manifest = {'version': 1, 'posters': {}}
for path in posters:
    with Image.open(path) as im:
        assert im.size == (720, 1040) and im.mode == 'RGBA', path.name
    shutil.copyfile(path, out / 'posters' / path.name)
    manifest['posters'][path.stem] = hashlib.sha256(path.read_bytes()).hexdigest()
if (out / 'sample-cover-1024.png').exists():
    with Image.open(out / 'sample-cover-1024.png') as im:
        im.resize((512,512),Image.Resampling.LANCZOS).save(out / 'sample-cover.png')
else:
    shutil.copyfile(source / 'sample_cover.png', out / 'sample-cover.png')
manifest['sample_cover'] = hashlib.sha256((out / 'sample-cover.png').read_bytes()).hexdigest()
# Existing art layers are 1024 square. UV packing is lossless for controls;
# the sheet is scaled once to fit that layer (the runtime fits it to the sleeve).
canvas = Image.new('RGBA', (1024, 1024))
with Image.open(source / 'sheet_16_parchment.png') as im:
    canvas.alpha_composite(im.convert('RGBA').resize((1024, 995), Image.Resampling.LANCZOS))
canvas.save(out / 'poster-sheet.png', optimize=True)
spec = json.loads((source / 'controls_2x.json').read_text())
canvas = Image.new('RGBA', (1024, 1024))
rects = {}
x = y = row = 0
with Image.open(source / spec['sheet']) as im:
    for name, r in sorted(spec['sprites'].items(), key=lambda item: -item[1]['height']):
        w, h = r['width'], r['height']
        if x + w > 1024:
            x, y, row = 0, y + row + 4, 0
        canvas.alpha_composite(im.crop((r['x'], r['y'], r['x']+w, r['y']+h)), (x, y))
        rects[name.upper()] = [x, y, w, h]
        x, row = x + w + 4, max(row, h)
assert y + row <= 1024
canvas.save(out / 'poster-controls.png', optimize=True)
module = client / 'src/menu/poster'
(module / 'controls.rs').write_text('//! Lossless slices of sheet_17_controls_2x.png. See tools/pack_bob_poster_assets.py.\n' + ''.join(
    f'pub(crate) const {name}: [u32; 4] = {rect};\n' for name, rect in sorted(rects.items())))
(module / 'finished.rs').write_text('//! Original finished poster PNGs; no template compositing.\nuse crate::menu::Entry;\n'
    'pub(super) fn finished(entry: Entry) -> Option<&\'static [u8]> {\n    Some(match entry.id() {\n' + ''.join(
        f'        "{p.stem}" => include_bytes!("../../../art/{"reference" if p.stem == "hud_armor" else "posters"}/{p.name}"),\n' for p in posters) + '        _ => return None,\n    })\n}\n')
(out / 'poster-manifest.json').write_text(json.dumps(manifest, indent=2) + '\n')
print(f'Packed {len(posters)} original PNGs, {len(rects)} lossless control slices, parchment and cover')
