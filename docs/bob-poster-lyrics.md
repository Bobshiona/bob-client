# Poster menu assets and word-timed lyrics

The poster menu loads the owner's 53 original 720 × 1040 PNGs, including the six
corrected two-line titles. The client supplies placement and motion; it no longer
composes poster illustrations or lettering. The records remain unchanged when a
module is disabled. A supplied motion sheet supplies the hover sheen and switch
stamp.

`tools/pack_bob_poster_assets.py /path/to/bob-poster-ui` copies the original posters
and sample cover, packs the 23 control slices without changing their pixels, and
fits the supplied parchment into the existing texture-array layer. Its generated
`art/poster-manifest.json` records SHA-256 hashes of the original PNGs. The source
asset kit is never modified. Original PNGs increase the executable's packaged
size; poster pages are decoded on workers and uploaded only for records in view.
Captures wait for those pages, as well as the ordinary art layers. Fully closed
menus skip control-list allocation and switch animation updates.

The reference's immediate record order is Sprint, Keystrokes, Armor, Potions,
Crosshair, Zoom. HUD contains those screen utilities; global appearance settings
remain under Gameplay and All. All 53 records remain accessible. Reference art
uses physical window dimensions before logical GUI rounding, avoiding a one-pixel
stretch on odd window sizes.

## Music and timing

The bundled BSD-licensed MediaRemote Adapter runs as a read-only stream in Apple's
system Perl host, with no helper installation or credentials. The library is
built from the pinned upstream source under `platform/mediaremote`, embedded in
the executable, and extracted into a private per-process directory. The Rust
worker owns its lifetime and removes the directory after the reader exits. The
previous system metadata reader remains a fallback if extraction is unavailable.
No player-facing game logic moves into the adapter. Its license and pinned source
revision are included with the source.

Artwork comes from the actual Now Playing item. Cover decoding, nearest-neighbor
pixel grids, optional quantization/Bayer dithering, corner masks, ambient treatment
and palette extraction run on the metadata worker. The renderer selects cached
variants. Covers are cached for up to 32 tracks in memory; missing artwork uses
the supplied Floating Stone cover rather than a synthetic image or catalog search.

The automatic lyrics waterfall requires no user account, API key, or lyric file:

1. LRCLIB exact lookup, then search, checking `hasWordSync` and parsing native
   absolute `start_ms` / `end_ms` values from its YAML Lyricsfile.
2. The three LyricsPlus mirrors listed by the upstream client, accepting v2
   `syllabus` timings in milliseconds.
3. LRCLIB line timing and the existing NetEase backend, including YRC word timing
   when returned. Lines without native word times receive deterministic,
   length-weighted estimates bounded by the next line.

Native word boundaries and gaps are preserved. The network worker uses a custom
User-Agent, bounded responses and request timeouts, and a host backoff for 429/503.
Successful timing is cached in `HORIZON_HOME/lyrics-v2` (or the app cache), with a
30-day lifetime for native word records and one day for line-only records. A YAML
file beside a track's JSON cache can act as a passive override; it is never
required. Failed lookups can retry after ten minutes rather than remaining missing
for the whole process lifetime. No official Musixmatch developer API is used.

Sources: [LRCLIB API](https://lrclib.net/docs),
[LyricsPlus endpoints](https://github.com/ibratabian17/lyricsplus/blob/cookie/docs/endpoints.md),
[YouLy+ mirror list](https://github.com/ibratabian17/YouLyPlus/blob/main/src/background/constants.js),
[MediaRemote Adapter](https://github.com/ungive/mediaremote-adapter).

## Lyrics sleeve and motion

The existing Layout / Appearance / Behavior tabs contain the new controls:

- Cover placement: left, right, above, below, corner badge, independent draggable
  screen anchor, ambient background, or hidden; size, gap and opacity.
- Original Crisp or 16/24/32/48 pixel grids, optional quantization or dithering,
  Pixel / Soft / Square corners, and the supplied card frame.
- Match Album Cover colors, with explicit manual color choices disabling that
  mode; six kinetic presets, micro accents, and reduced motion.
- An offline Floating Stone preview and a per-track timing nudge that resets on
  track change. Positive nudges delay the lyrics. Position on Screen opens the
  existing HUD editor; the detached cover has its own drag target and saved anchor.

The six presets use the same absolute word clock but different layouts: Ship
projects text into a drifting depth plane; Fisheye moves a three-word lens;
Codestyle types characters with a following cursor; Constellation draws phrase
connections and nodes; Native Bubbles stacks paper-backed messages; Kinetic Stack
centers a spring-driven word stack with a sweep highlight. Seeks sample the new
absolute time immediately. Reduced motion removes the spatial motion while
retaining readable timing feedback.

Validation captures can use `--smoke-lyrics 1 --smoke-lyrics-preset 0..5` and
`--smoke-lyrics-art 0..7`. The Armor comparison uses `--smoke-menu-tab 3
--smoke-menu-focus 3 --smoke-armor-hud --gui-scale 2` at 1671 × 941.

## Visual acceptance boundary

Asset integrity is exact: the 53 packaged poster PNGs and fallback cover are
byte-identical to the supplied files, and every control slice retains its source
pixels. The original mockup and those supplied assets are not themselves pixel
identical. Printed artwork, paper texture, icon silhouettes and rasterized glyphs
have visible differences. The rendered game world also differs from the mockup's
background. Geometry checks and a side-by-side/overlay comparison must not be
reported as a pixel-perfect raster match. No changes to the validated source art
are implied by this implementation.
