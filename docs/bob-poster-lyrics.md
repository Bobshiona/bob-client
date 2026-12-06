# Poster menu assets and word-timed lyrics

The poster menu preserves the owner's 53 original 720 × 1040 PNGs, including the six
corrected two-line titles. An explicit reference override now uses the original mockup pixels for Armor.
The client supplies placement and motion; it no longer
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

The 53 packaged poster PNGs remain byte-identical to the supplied files, and
the supplied 2x controls retain their source pixels. Handoff 154 intentionally
replaces the runtime fallback cover with generated artwork and retains its
1024 px master; the original kit cover is unchanged. The original mockup and those supplied assets are not themselves pixel
identical. Printed artwork, paper texture, icon silhouettes and rasterized glyphs
have visible differences. The rendered game world also differs from the mockup's
background. Geometry checks and a side-by-side/overlay comparison must not be
reported as a pixel-perfect raster match. No changes to the validated source art
are implied by this implementation.

## Original-pixel corrections and shared surfaces

The owner approved deterministic original-pixel extraction on December 5, 2026.
`tools/extract_bob_reference.py /path/to/01-armor-appearance.png` extracts the
four Armor HUD silhouettes, toolbar wordmark/search/close, and unwarps the fully
visible Armor sleeve. Outputs live in `art/reference/`; their source hash, crop
rectangles and extraction method live in `extraction.json`. The source kit's 53
PNGs remain intact. `finished.rs` and its generator explicitly select the Armor
reference override. The HUD/header sprites occupy the previously unused chrome
atlas tail, without an additional GPU layer. Alpha matting estimates the local
background; edge samples and the sleeve's hand-traced alpha boundary still need
visual review and are not claimed pixel-exact.

Every HUD material, shared control, launcher icon, mode badge and module symbol
now routes to the poster kit. The old Cutstone PNGs are no longer embedded or
loaded. Numeric HUD-theme preferences retain their saved indices but now select
Minimal, Ink, Paper and Clear. Paper uses dark default lettering; ink and pressed
cobalt controls use cream. Main-menu search, profiles, all 53 module sheets and
the Lyrics tabs retain the poster interaction model. Functional values and
click targets remain live, rather than a flattened screenshot.

Remaining reference differences include the settings parchment, neighboring
poster art, tray texture, control shading and live font rasterization. Push is
held at the owner's request; source asset integrity does not satisfy that gate.

## Bespoke generated HUD artwork and new header

The owner subsequently requested image-generated components for every HUD mod
and explicitly asked to redesign the top bar. That supersedes original-pixel
matching for those surfaces. `art/hud-generated/` records 22 original generated
PNGs: one dedicated kit per HUD kind (20), the catalogue-spine header, and
a full-resolution shared panel sheet. Originals and isolated sprites are exported
in the asset kit under `hud-generated-v2/`.
Keystrokes includes 16 separate key/backing/indicator states. The complete final
prompts and built-in tool provenance are in `production-jobs.json`.

`tools/pack_bob_generated_hud.py /path/to/hud-generated-v2` isolates connected alpha silhouettes, crops and
resizes their original pixels into `hud-poster-plates.png`,
`hud-poster-stock.png` and `poster-shell-stock.png`. It does not draw replacements for the generated art.
`art/generated.rs` records the actual atlas rectangles. The 20 HUD kinds select
their own generated backing, with a reserved illustration column and live values
rendered separately. Keys and shared buttons use generated states. The header
uses the generated record-jacket spine: an ink brand field, continuous cream
catalogue index, cobalt selection strip and ink action area, replacing the old
rounded pill bar. Search, category transitions and click regions use the revised
geometry. The source kit's original posters remain unchanged.

## Record-library launcher

The owner rejected the first launcher reskin. The replacement uses a dedicated
image-generated record-library composition: a Play sleeve flanked by real
Keystrokes and Potions covers, editorial type on quiet ink stock, one cream Play
ticket, and small server/Mods/Settings catalogue rows. The giant framed panel,
blank color swatches, oversized bitmap heading and repeated keycap textures are
removed from Home. Geometry and hit testing use the same fitted composition.
The cover itself also launches the selected server. Sign-in state, player face,
copy code, verification URI, server choice and updater remain live.

`tools/pack_bob_launcher_art.py /path/to/hud-generated-v2` isolates and unwarps the
original pixels of the generated Play sleeve and its printed Play ticket. The
client places those PNGs; it does not approximate their illustration, paper or
fixed button lettering. The complete 24 generation prompts are retained with
source references. All raw generated originals and isolated components are in
the asset kit; the checkout embeds only packed runtime PNGs and small reference
overrides. Shared controls use full-resolution stock with safe inner slice cuts,
so corner wear is preserved without smearing border pixels across the button.

## Handoff 154 refinements

All launcher pages now share Home's record-library typography and navigation.
The four additional category covers are image-generated assets, while server
rows, settings and toggles remain functional controls over the supplied
parchment. The News file describes the current release rather than retired HUD
skins. The shared 2x control constants are crate-visible for this reuse.

`tools/pack_bob_refinements.py /path/to/refinements-v3` packs the new seamless
header, small-scale status tabs and keycaps, dedicated Lyrics liner, feathered
Armor fade and category covers into reserved atlas layers 3 and 4. It retains a
1024 px Floating Stone master and produces the 512 px runtime cover. The original
kit's older cover remains unchanged; the runtime cover's manifest hash now
records the regenerated artwork. The poster packer preserves that cover override
when repacking the original kit.

The HUD editor uses a short nine-sliced strip above the vanilla hotbar reserve.
Count columns have a distinct header row and right padding; Held Item's empty
state uses a glyph and unruled text. Lyrics content gets equal outer insets in
all cover placements, with the dedicated dark liner protecting contrast across
HUD themes. Direction uses theme-appropriate text colours. Isolated smoke
captures clear closed chat and omit the song toast; live user history and
explicit open-chat previews are preserved. Claude's kinetic preset file is not
modified in this round. The owner retains the push and A/B gates.

## Small-window editor and UI entrances

The editor chooses its compact nine-sliced hint/Organize/Undo group from the
live HUD bounds. It prefers a clear top or bottom band, searches the interior
when necessary, and strongly avoids the dragged card. Drawing and clicking
use the same placement function, so controls do not retain old hit targets.
Inventory-list headers reserve the corner emblem's width before their text.

Launcher pages enter with an 8 GUI-pixel, 180 ms cubic ease-out. The poster menu
uses one coordinated 12-reference-pixel lift over the same duration. Opening
skips the separate sleeve flip/unfold, which remains available when browsing.
macOS Reduce Motion is sampled when a view opens; that preference and the
existing Reduce motion option skip entrance movement. Settled launcher views
stop sampling the clock and stop applying a transform. Menu entrances reuse
their existing bounded progress state. No fields are added to Launcher, App
or Menu; the restored 16-byte timestamp remains in its original field.

## Catalogue ownership (handoff 158)

Right Shift contains 47 active records: 24 HUD and 23 Gameplay. Brightness,
Mipmap Levels, Clouds, Particles and Max Framerate are owned by Esc > Video
Settings. Max FPS is there too, immediately after Max Framerate, enabled only
with Unlimited. It retains the existing video.max_fps value while unavailable;
no saved settings or keys are removed. The six retired catalogue identities
and original art remain available for compatibility, while category/search/
favorites use only the active entry list. FPS HUD, Raw Input, Keep Chunks,
Dynamic FOV, Fullbright and Scoreboard Numbers remain in the catalogue.

## Sky sleeve and resident art (handoff 160)

Lyrics alone has four sub-tabs. Sky contains extras 13 through 19; Layout
contains extras 3 through 6. Existing tab art is nine-sliced to a narrower width,
with no new illustration. Non-Lyrics HUD sleeves retain their three-tab layout.
Unsaved HUD defaults reserve a clear Lyrics lane at GUI Auto; saved coordinates
are preserved. Packed editor views may stack the existing chrome vertically.

Art layers remain logical in Image/Poster APIs. A boxed residency table maps
them to a dense GPU array, copied across growth with every mip intact. The
vertex-stage uniform resolves physical slots; missing layers stay transparent.
Uploads completed together grow the array once, and poster pages reuse slots.
RGBA8/mips are unchanged. Residency is cached across views, rather than evicted.
The state carrier preserves the former decoder field’s size, alignment and
niche; measured Pass/Renderer/App sizes and hot offsets remain unchanged.
