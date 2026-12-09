# Bob cosmetics

Hats, back items, capes, pets and emotes worn by the local player. Each is a
`<id>.json` box model with a texture beside it, compiled into the client by
`src/cosmetics.rs` (add new files to `FILES` and `TEXTURES` there).

`build_cosmetics.py OUT_DIR` writes every model and texture in this folder
from one Python description, laying out each box's UV and painting its pixel
art, so geometry and texture never drift apart. Edit it and rerun, or edit
the JSON and PNG files directly. Most textures were then repainted from
artwork with `import_nanobanana.py SOURCE_DIR`, which maps each picture onto
its model's box-UV faces; rerunning the builder alone brings back the
builder's own painting.

## Coordinates

The numbers are vanilla `ModelPlayer`'s: pixels, **y down**, the face toward
**-z**, the player's right toward **-x**.

- A part hangs from a player bone (`attach`: `root`, `head`, `body`,
  `right_arm`, `left_arm`, `right_leg`, `left_leg`) or another part
  (`parent`, listed earlier in the file).
- `pivot` is relative to that bone: the head's is the neck (the head spans
  y -8..0), the body's the top of the spine (y 0..12, back at z +2), an arm's
  its shoulder, `root` the model origin 24 px above the feet.
- `rotation` is degrees about the pivot, applied Z, then Y, then X.
- `scale` shrinks a part about its pivot for detail finer than a pixel.
- A cube's `origin` is its corner relative to the part's pivot; `size` is
  whole pixels; `uv` is the corner of its vanilla box-UV layout (width
  `2 * (x + z)`, height `z + y`). Textures fit in 128 x 128.
- `glow` draws a part full bright; `pulse` swells it on the music's beat;
  `only_in: "emote"` shows a prop only while its emote plays.

## Animation

`clips` hold keyframes, `[seconds, [x, y, z]]`, smoothed with Catmull-Rom:

- `idle` loops always; `move` blends in with walking speed.
- An emote's `emote` clip poses the player's own bones by name (`head`,
  `body`, `right_arm`, `left_arm`, `right_leg`, `left_leg`) in absolute
  degrees, and `root` moves (pixels) and turns the whole body about its
  middle. Set `"loop": false` for one-shot emotes.
- Signs: an arm's x negative swings it forward and up; the right arm's z
  positive lifts it out to the side (the left arm's z negative); once an arm
  is raised, swing it across the body with y instead of z; a leg's x negative
  kicks forward; the head's x positive looks down; root y negative is up.

An animated texture sets `frames`, `frame_size` and `fps`: copies of the UV
layout left to right, then down.

## Checking

`--smoke-cosmetics HAT,BACK,CAPE,PET,FRAME,HOLOGRAM` wears menu choices and
`--smoke-emote ID@SECONDS` holds an emote at one moment, with
`--smoke-perspective 1` (behind) or `2` (in front) for captures.
