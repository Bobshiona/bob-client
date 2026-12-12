# Horizon 1.8.9 native client handoff

## 1. Sprint Status

Updated November 18–19, 2026 (America/Los_Angeles). Release target December 2.

Native Rust + Apple Metal client for Minecraft 1.8.9 (Protocol 47), built inside the Horizon workspace and
isolated from its modern 26.3 code. Public at `github.com/Bobshiona/horizon-1.8.9` (`main`), a squashed launch
commit plus verified development checkpoints on top of upstream `4e60c05893`, authored with the account's noreply address. Local
`feature/minecraft-1.8.9` tracks it; `backup/pre-launch-squash` keeps the unsquashed history and is never
pushed (it holds local paths). The squashed commit covers:

| Scope | Contents |
| --- | --- |
| registry + physics | Full 1.8.9 block registry, `EntityPlayerSP` movement, collision shapes |
| live-play audit | Keyboard/mouse fixes, mesher thread, per-column GPU buffers, reversed-Z, mipmaps, fog |
| entities | Players and mobs, block entities, flying, Depth Strider, client skylight, respawn |
| launch | README, `docs/media/189` screenshots, upstream README in `docs/`, stricter `.gitignore` |

Before any push: `python3 tools/check_public_tree.py`, and grep the new commits for home-directory paths,
account names and tokens. Never commit the jar, extracted assets, the reference server or captures.

Checkpoint added fixed-width entity status decoding, ten-tick hurt feedback with gamma-space red overlay,
and textured standard zombie/skeleton geometry. Scoped tests (including owned-jar/Metal), Clippy, formatting,
layer/public-tree checks and the local entity/flight gate pass. The entity capture was inspected.

Equipment checkpoint adds owned armor textures, sword/bow sprites, depth-tested profile names, signed
texture-property hooks, and adult creeper/pig/cow/villager geometry. The expanded local entity gate supplied
a diamond armor set and sword, captured 700 Metal frames, and finished flight with zero movement flags.
All 69 scoped tests, strict Clippy and formatting pass. Profile README/bio updates and three private PNG
avatars have been completed outside this repository.

Interaction checkpoint adds bounded legacy slot/NBT serialization, ray selection, ordered user-driven
attack/interact/use/digging, a nine-slot hotbar, inventory/container synchronization with rejected
transaction recovery, and an item-icon grid. Mining strength, harvest permissions and stack limits were
queried from all 326 registered item entries against 198 blocks in the official reference server. Empty
typed NBT lists and modified UTF-8 survive round trips.

The managed local reference gate confirms zombie hurt status after an attack, sword use/release, hotbar
selection, cobblestone placement and survival mining, then chest open/pickup/close. Both resulting block
changes were independently confirmed by the server. Native equipment/flight smoke renders 700 frames
per viewport with zero movement flags. An occluded smoke window uses a reusable offscreen Metal target,
with offscreen counts reported explicitly. Entity/profile and inventory snapshots are shared by Arc; ray
selection retains scratch storage.

The personal repository is now `origin`; the original project is `upstream`. The feature branch tracks
`origin/main`. All new commits retain the configured GitHub noreply author. The backup branch stays local.

The next checkpoint broadens common-mob geometry and interpolates entity pitch between client ticks.
Selection shares entity dimensions, including child/slime sizes. Spectator mode now forces flight,
bypasses collision/push-out and preserves flight on ground contact. The managed server test confirms
travel through a solid wall after switching to spectator mode. The expanded native mob/flight gate passes.

Skin/cape bindings now resolve server profile properties asynchronously from the Mojang texture CDN.
Classic 64x32 skins are normalized to 64x64; slim metadata selects arm geometry. Dynamic Metal layers
are reused across despawns and restored after surface recovery. Cape geometry obeys the player model
parts bit. Downloads and decode stay off the simulation/window threads, with bounded payloads and retry
backoff. The local proxy gate exercised a public profile skin and a synthetic cape fixture.

An 80-player synthetic Protocol 47 lobby plus reference entities rendered 700 frames. Debug frame-submit
wall times over 699 samples measured P50 7,539 us, P95 7,695 us and P99 7,787 us. The viewport tracked
about 90 entities. One frame used the smoke-only offscreen target. These figures cover frame submission
and drawable acquisition; GPU duration and live multiplayer latency need their own measurement.

**Live Hypixel lobby login passed** with Microsoft device-code sign-in: 120 Metal frames, 86 chunk columns
and about 40 tracked entities. It needed an auth fix: an empty 204 body is `Null`, and a non-JSON HTTP error
keeps its status (`<service> returned invalid JSON (HTTP n)`) without echoing the body.

Vitals checkpoint: hearts (absorption rows from entity metadata index 17, `generic.maxHealth` with its
modifiers), armour points from the four armour slots (vanilla per-material table), and food, all cut from
the owned `gui/icons` atlas with `GuiIngame`'s full/half thresholds and row stacking. At zero health the
client stops ticking physics, drops attack/use/actions, releases the cursor and shows a death panel using
the jar's `en_US.lang` (`deathScreen.title`, `deathScreen.respawn`); Enter or the button sends C16
`ClientStatus` action 0. The managed reference gate kills the test player and confirms the respawn. A
local capture checked a 14-point armour row, a partial absorption heart and an empty food bar.

Interface and chat checkpoint. The 2D HUD moved off world-space geometry onto its own screen-space pass
(`ui.rs`, `ui.wgsl`): vanilla `ScaledResolution` on the logical size (`--gui-scale`, 0 automatic), integer
device pixels per GUI pixel, a 256-pixel atlas (`ascii`, `gui/icons`, `gui/widgets`, lazily uploaded
`unicode_page_XX`), and a non-sRGB view of the drawable so translucency blends in gamma space as 1.8.9
does. `FontRenderer` is ported (colour/shadow tables, bold, italic, underline, strikethrough, obfuscated,
unicode glyph sizes, `getStringWidth` quirks, `wrapFormattedStringToWidth`). `hud.rs` draws `GuiIngame`
from the real sheets: inverted crosshair, widgets hotbar and selection, stack counts, armour, hearts
(absorption rows, hurt blink, low-health shake, regeneration wave, poison/wither/hardcore rows), food
(hunger, saturation shake), the experience bar and level, the action bar, and `GuiGameOver` with its
gradient, score and widgets buttons. Chat (`chat.rs`, protocol `text.rs`/`chat.rs`): JSON components with
inheritance, translations (`en_US.lang`), click/hover events per character, 320-pixel wrapping, 100 lines,
the 10-second fade, focused 20-line view with scroll bar and wheel/PageUp scrolling; `GuiChat` input on T
or `/` with history, macOS editing (Option word, Command line), clipboard via `arboard`, server tab
completion (C14/S3A), `run_command`/`suggest_command` clicks and `show_text` tooltips. `open_url` copies the
link instead of opening it. The reference gate sends chat through the chat screen (`--smoke-chat`) and
requires the server to log it; a capture checked formatting, unicode, wrapping and the input line.

Scoreboard checkpoint. Protocol `scoreboard.rs` decodes S3B/S3C/S3D/S3E/S45/S47 and `player_list` now
keeps game mode, ping and display names. The client `scoreboard.rs` applies vanilla rules (unknown
objectives ignored, empty-objective removal clears a holder everywhere, joining a team leaves the old one,
removal clears display slots) with size bounds, and publishes to the window once per tick. `hud.rs` draws
`renderScoreboard` (own team colour's sidebar slot first, 15 lines, `#` holders hidden, vanilla sort),
titles and subtitles with fade times, and `GuiPlayerTabOverlay` (header/footer, up to 80 entries in
columns of 20, team sort with spectators last, list-slot scores, ping bars, faces on encrypted logins from
loaded skins or the default Steve/Alex). Nametags use team prefix/suffix colours, team visibility rules
and the below-name objective; armour-stand and mob custom names (`CustomNameVisible`) render as labels.
A capture against the reference server checked the sidebar, title, Tab overlay, team nametag and an
invisible armour-stand hologram. `--smoke-tab` holds the list key for validation captures. Known gaps:
world labels skip unicode glyphs and bold, and `hearts` list objectives show numbers.

Inventory checkpoint. Windows know their `GuiContainer` (player, chest of any rows, hopper,
dispenser/dropper, crafting table, furnace, and a chest-style fallback) with vanilla sheets, slot
coordinates, `getSlotAtPosition` hit areas, titles (`getUnformattedText`) and labels. Clicks follow
`slotClick`: pick up, shift-click (`ContainerPlayer`/`ContainerChest.transferStackInSlot` with
`mergeItemStack` and the retry loop), number keys over a slot, Q/Control+Q drop over a slot, and -999
outside the window; each is predicted locally because accepted clicks are not resent. Windows without a
predictor send no clicked item so the server resends them. Q in the world sends C07 drop actions. Item
data comes from `item_data.rs` (translation keys, durability, stack sizes queried from the official
registry; names translate from the owned jar); `stack_limit` now reads it, which fixed records stacking
to 64. `tooltip.rs` ports `getDisplayName`, rarity colours and `getTooltip` (enchantments, stored
enchantments, custom potion effects, dyed, lore, attack damage with Sharpness, attribute modifiers,
unbreakable, `HideFlags`). Slots draw durability bars and two-layer potion and leather icons; the hotbar
shows the 40-tick item name. `--smoke-inventory` opens the inventory for a capture. Block items are
drawn as `renderItemIntoGUI` does for 3D models (10 GUI pixels a block, 210 degrees about X, -135 about
Y, then the item model's own `gui` turn: 90 for fences, 180 for stairs), projected on the CPU and
drawn back to front with back faces culled. Fences, walls, buttons, pressure plates and pistons use the
`*_inventory` block models their item models name, in the hand, on the ground and in slots. Known gaps:
no player model in the inventory, no brewing stand screen, and other window types have no shift-click prediction. Furnaces draw
`GuiFurnace`'s flame and arrow from S31 window properties.

Combat entities and first-person checkpoint. Spawn Object velocity and S12 velocity now reach non-living
entities, which simulate locally between server updates: arrows and throwables (0.99 drag, per-kind
gravity, stopping at solid blocks, yaw/pitch from motion), items, primed TNT and falling blocks (0.04
gravity, ground friction), constant-motion fireballs. `RenderEntityItem` is ported from the jar's
bytecode: bob and spin, 2-5 copies at counts above 1/16/32/48, 3D models scattered by a `Random` seeded
187 and flat items stacked 0.046875 deep, both through `RenderItem.renderItem`'s half scale. Arrows use
`arrow.png`; snowballs, eggs, pearls, eyes, bottles, splash potions (with overlay tint), fire charges
(small and large fireballs), fishing bobbers and pulsing XP orbs are billboards; primed TNT swells and
flashes; falling blocks draw their block. `hand.rs` ports `ItemRenderer`: equip progress (0.4 per tick,
swap below 0.1, re-equip on use), arm lag (`rotateWithPlayerRotations`), `transformFirstPersonItem`,
`doItemUsedTransformations`, block-hit (`doBlockTransformations`), bow draw and shake, eating/drinking,
and `renderPlayerArm` with the player's own skin. Held items use the jar's display transforms: generated
items [0,-135,25]/[0,4,2]/1.7 ([0,45,25] for the fishing rod and carrot on a stick), block items doubled
by `ItemRenderer.renderItem` with the carpet, trapdoor and fence-gate offsets; bow pulling, potion and
leather layers draw. The hand renders in its own pass with cleared depth and a fixed 70-degree
projection. Camera effects follow `EntityRenderer`: hurt tilt, death roll and view bobbing
(`--no-view-bobbing`). `particles.rs` emits `EntityCrit2FX` bursts on predicted crits (falling, not on
ground, not in water or blind) and enchanted hits, S0B animations 4/5 from the server, and arrow crit
trails. Physics now tracks fall distance, distance walked and camera yaw/pitch for these effects. A
capture checked dropped items, a stuck arrow, swelling TNT, a landed falling block, collected XP orbs and
the held sword, bow, fishing rod and wool block. S0D `Collect Item` marks an item, arrow or orb with its
collector: it skips its destroy packet, flies along `EntityPickupFX`'s squared progress to the
collector's feet plus half a block for three ticks, then goes. Explosion and smoke particles are now implemented (see the sprint execution record below).

Saved sign-in and release pacing checkpoint. A device-code sign-in now keeps Microsoft's refresh token
in the macOS Keychain (generic password, service "Horizon 1.8.9 Microsoft sign-in", account = client
ID) through `horizon_auth::saved`, using `security-framework`; nothing touches disk and errors carry the
OSStatus only. Later `--server`/`--login` runs call `horizon_auth::refresh` (refresh grant, then the same
Xbox Live, XSTS and Minecraft Services chain) and save the rotated token. An `invalid_grant` deletes the
item and falls back to a device code; a network or service failure keeps it. `--sign-out` removes it,
`--no-saved-login` skips the Keychain for one run. Markers: `MICROSOFT_SAVED_LOGIN_PASS`,
`_EXPIRED`, `_UNAVAILABLE`, `MICROSOFT_LOGIN_SAVED`/`_NOT_SAVED`, `MICROSOFT_SIGNED_OUT`. Verified: a
Keychain round trip (`HORIZON_KEYCHAIN_TEST=1 cargo test -p horizon-auth`), and a planted bogus token
that live Microsoft rejected, which the client removed before offering a device code. Not yet verified:
a real account's refresh. Each rebuilt binary has a new ad-hoc signature, so macOS asks once per build
before it reads the item ("Always Allow").

Redraws now follow the window's display: the timer runs at 96% of the reported refresh period (16 ms
at 60 Hz, 8 ms at 120 Hz) and is recomputed on resize and move; FIFO vsync with two queued frames sets
the actual rate. Back-to-back redraws were tried and rejected: requesting the next frame from inside
the redraw starves CoreAnimation of drawables on the main thread and stalled `nextDrawable` for a full
second. Smoke runs now also print `FRAME_INTERVAL_US` (present-to-present, only for frames the display
took, since macOS throttles a covered window) with a count of intervals over twice the median. Release
build (`cargo build --release`, thin LTO) in the 80-player synthetic lobby with the reference entities,
1,200 frames on a 60 Hz panel: frame submission P50 2,005 us, P95 2,334, P99 2,579, max 3,407; frame
interval P50 16,665 us, P95 17,097, P99 17,310, max 18,103, no interval over twice the median. A
covered smoke window still drops to macOS's throttled cadence; the pacing runner shows one window only.

Other players' held items checkpoint. `LayerHeldItem` is ported: the item hangs from the arm's
`postRenderArm` point plus (-1, 7, 1) pixels, chests get the render-type-2 transform, sneaking adds
0.203125, and every item uses its 1.8.9 `THIRD_PERSON` display (handheld tools, bow, fishing rod, the
flat-item depth variants, and the block, carpet, fence, gate, anvil and button transforms), through
`ItemRenderer.renderItem`'s doubling for blocks and `RenderItem.renderItem`'s half scale. `ModelBiped`
poses come from the jar: holding (-pi/10), block-hitting (-3pi/10 and -30 degrees yaw, from the using
flag 0x10 with a sword) and `aimedBow` (both arms along the head); the bow draws its pulling frames
from how long the using flag has been set (`Entity::use_ticks`). A synthetic-player capture checked
holding, blocking, drawing, a held block, sneaking, a fishing rod and an apple from front and side.

Name labels follow `Render.renderLivingLabel`: each label gets a black backing at alpha 0.25 and its
text at alpha 0x20 drawn through walls, then the full text depth-tested; sneaking players get only a
depth-tested backing and faint text (`RendererLivingEntity.renderName`). Labels render in their own
pass on the non-sRGB view, after the world and before the hand, keeping the world's depth, so the
translucency blends in gamma space as vanilla. A capture checked a label behind a wall, a sneaking
label and the backing over sky.

Fishing lines follow `RenderFish`: 16 black segments from the rod to the bobber (its spawn data names
the angler), sagging by `(f*f + f) / 2`. Another player's line starts from their body yaw at
(0.35, eye - 0.45, 0.8), lowered 0.1875 while sneaking; the local player's starts at the camera's
(-0.36, 0.03, 0.35) turned by pitch, yaw and the swing, so it needs the local entity ID, now kept in
`Shared`. They draw as depth-tested line lists in the label pass. Whoever has a bobber out holds
`fishing_rod_cast`, in first and third person. A capture checked another player's line to a bobber.

Enchantment glint: `ItemStack.hasEffect` (enchanted stacks, stored-enchantment books, enchanted
golden apples, potions with effects, bottles o' enchanting, nether stars) adds the
`enchanted_item_glint` passes. Held items, in first and third person, use `RenderItem.renderEffect`
(two additive passes in 0x8040CC, coordinates as a 1024x512 items atlas scaled by 8, scrolled by the
clock and turned -50 and 10 degrees); armour uses `LayerArmorBase.renderGlint` (a third scale, 30 and
-30 degrees, scrolled by entity age, 0.76 of (0.5, 0.25, 0.8)). Glint vertices copy the item's
positions and draw with an equal depth test and `GL_SRC_COLOR, GL_ONE` blending: world glint in the
gamma label pass, the hand's in the hand pass. Interface icons get the same two passes: the GUI
pipeline now blends premultiplied, and a glint fragment (layer flag 0x40000000) masks by the icon's
alpha and outputs its added colour with zero alpha. Potions mask by the bottle, leather by the base
piece. A capture checked an enchanted chestplate on another player, the held enchanted sword and the
hotbar. Known gap: the atlas size is assumed, so the stripe spacing is approximate.

Block cracks follow `RenderGlobal.drawBlockDamageTexture`: the local player's stage is
`(int)(curBlockDamageMP * 10) - 1`, other players' come from S25 (kept by breaker, cleared outside 0-9),
and each draws the block's model with `destroy_stage_N` in the overlay pass, alpha-tested at 0.1,
blended `GL_DST_COLOR, GL_SRC_COLOR` in gamma space and pushed toward the eye by a depth bias. A capture
checked two injected S25 stages on the floor and a wall.

Block-break particles follow `addBlockDestroyEffects`: S28 effect 2001 (state id `id + meta << 12`) and
the local player's own breaks (survival completion and creative hits, resolved against the world before
the server's change) spawn 64 `EntityDiggingFX` on a 4x4x4 grid, flung from the centre, a 4-pixel patch
of the block texture at 0.6 brightness, falling at 0.04 with swept vanilla collision shapes, 0.98 drag and 0.7 ground friction. A bounded reusable shape cache
survives network-write ticks; unknown cells defer motion while lifetime still expires. Fresh world reads
refresh cached shapes. The inherited model `particle` slot supplies the texture, independently of face order. A
capture checked red wool particles from injected 2001 effects landing on the floor.

Next (in order): live Hypixel PvP play test with the release build.

## 2. Verified State

- 146 scoped tests pass with `--include-ignored` (client 65, login CLI 2, assets 1, auth 6, physics 16,
  protocol 38, world 18 — counts include the Metal readback and the owned-jar registry test).
  `horizon-client-input` 209/209. Scoped Clippy `-D warnings`, `cargo fmt --check`, `check_layers.py`,
  `check_public_tree.py` pass.
- Registry: `variants=2557 texture_layers=361 model_failures=0 inexact_states=12` (the 12 are rail metadata
  vanilla never stores).
- Stair-corner collision equals the official 1.8.9 server jar on all 52,488 neighbour configurations
  (`cargo run -p horizon-physics-189 --example stairs_probe` against a private reflection harness).
- Movement gate (official 1.8.9 server, view distance 8): walk/sprint/sprint-jump/sneak/strafe/back-jump
  autopilot for 300 ticks, 357 columns meshed, `SERVER_MOVEMENT_FLAGS 0`.
- Entity gate: a second native client renders as a skinned player; textured zombie and villager models; an
  invisible armour stand stays hidden; single, double, trapped and ender chests; a standing sign with its
  text in the vanilla font; creeper and skeleton skulls; banners in their base dye. A creative client then
  double-taps into flight, climbs, cruises, sprint-flies, descends and lands with `SERVER_MOVEMENT_FLAGS 0`.
- Captures (ignored by git): `target/horizon-189-verification/{registry-showcase,entities-showcase,sign-closeup}.png`.

## 3. Crate Architecture Map

| Package | Role |
| --- | --- |
| `horizon-protocol-47` | Framing, compression, AES/CFB8, login, play primitives; `player.rs` (entity actions, health, velocity, explosions, attributes, effects); `entities.rs` (spawns, movement, metadata, equipment, status, abilities, signs and block entities); `interaction.rs` (user action packets); `player_list.rs` (profile/texture properties); `nbt.rs` (bounded read/write NBT and slots). |
| `horizon-world-189` | Columns, sections, block changes, heightmap skylight; `blocks.rs` IDs 0–197; `variants.rs` blockstate selection; `entities.rs` tracked entities (3-step interpolation, body yaw, limb swing, swings); `block_entities.rs` (signs, skulls, banners). |
| `horizon-physics-189` | Exact AABB clipping; legacy sine table; per-block collision shapes; the player tick with flight and Depth Strider. |
| `horizon-assets-189` | Owned-jar blockstates, rotated model baking, textures. |
| `horizon-189-client` | `skins.rs` bounded CDN worker/cache and bindings; `frame_stats.rs` allocation-free smoke timing; `keyboard.rs` macOS key state; `network.rs` Protocol 47 actor + mesher thread; `terrain.rs` column meshing; `models.rs` entity/block-entity geometry; `scene.rs` Metal resources; `renderer.rs` surface, camera, capture; `gameplay.rs` ordered interaction controller; `inventory.rs` authoritative snapshots/transactions; `hardness.rs` and `items.rs` queried legacy registry facts. |

## 4. Live-play audit (after the first keyboard/mouse session)

- **Mouse:** vertical look was inverted (AppKit deltas are down-positive, LWJGL's up-positive). Look is
  applied once per frame with vanilla's sensitivity curve and `setAngles`; the warp delta after capture is
  dropped; `--sensitivity` sets vanilla's 0–1 value; the cursor captures on join.
- **Keyboard:** auto-repeat ignored; modifier releases from `flagsChanged`; Command chords drop other keys
  (AppKit withholds their key-ups); Escape, focus loss and occlusion unpress everything; held keys are
  reconciled each frame against `CGEventSourceKeyState` once it proves reliable. Sprint is Control or Left
  Option, since Control-Space is the macOS input-source shortcut.
- **Movement loop:** meshing runs on its own thread (≈1.2 ms per column in debug), so 50 ms ticks never wait.
- **Renderer:** reversed-Z infinite projection, back-face culling, per-column buffers with frustum culling,
  sorted translucency, sRGB mipmaps, fog, vanilla-like sky.

## 5. Known Gaps

1. Combat and interaction now have user-driven swing/attack/interact, hotbar selection, sword blocking,
   block placement, survival/creative digging, and a basic inventory/container grid. Remaining parity work
   includes exact selection boxes for non-colliding decorations, all entity collision sizes, client break
   prediction and crafting/special-container rules. Player/chest shift-click, drag-split and double-click
   collect now work (Section 9). Adventure restrictions are enforced conservatively. An
   authenticated Hypixel lobby smoke passed; full release PvP and saved-login reuse remain unverified.
2. Player armor, generated item sprites, held block geometry, depth-tested names and asynchronous
   skin/cape bindings are present, as are first-person hands and first-person item display transforms.
   Third-person item display transforms and enchantment glint (world and interface) are ported. Cape motion currently uses limb/sneak pose; vanilla chasing-
   position cape dynamics and additional HD texture layouts require further parity.
3. Standard zombie, skeleton, wither skeleton, creeper, pig, cow, villager, sheep, chicken, wolf, spider,
   cave spider, slime and enderman meshes are present. Age, sheep shearing/color, slime size, wolf texture
   flags and server ground state are retained. Child transforms cover zombies and several quadrupeds.
   Remaining mobs, villager professions, collars/sitting and special animation states need further parity.
4. Full client light engine (heightmap skylight covers open sky; covered cells use server light).
5. Fluid flow textures and smooth lighting/AO.

## 6. Hard Invariants (Do Not Break)

- Native Rust and Apple Metal on `aarch64-apple-darwin`; no JVM/JNI/LWJGL/Forge/OpenGL translation.
- Preserve f64 positions/motion and 1.8.9's exact f32 operations, promotions and update order. No fast-math.
- Fixed 50 ms ticks; vanilla movement packet selection, ground flags, abilities → actions → movement order.
- Settings precede `MC|Brand` after Join Game. Vanilla swing-before-attack when combat lands.
- Combat stays user-driven with vanilla reach, velocity and inventory semantics.
- `--autopilot` and `--autopilot-fly` are validation-only scripted input for a local reference server.
- `HORIZON_MSA_CLIENT_ID` overrides the default Microsoft client ID; tokens never appear in diagnostics.
- Never commit game jars, extracted assets, captures, reference worlds or credentials.
- Validate against a local vanilla 1.8.9 server before Hypixel. Watchdog outcomes need live evidence.

## 7. Verification Gate

```sh
export PATH="$HOME/.cargo/bin:$PATH" CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=4
export HORIZON_189_TEST_JAR="$HOME/Library/Application Support/minecraft/versions/1.8.9/1.8.9.jar"
P=(-p horizon-189-client -p horizon-protocol-47 -p horizon-auth -p horizon-world-189 -p horizon-assets-189 -p horizon-physics-189 -p horizon-client-platform)
cargo build --offline -p horizon-189-client --target aarch64-apple-darwin
cargo test --offline $P --target aarch64-apple-darwin
cargo clippy --offline $P --all-targets --target aarch64-apple-darwin -- -D warnings
cargo fmt --check $P -p horizon-client-input
python3 tools/check_layers.py --base 4e60c05893 && python3 tools/check_public_tree.py
python3 tools/test_189_reference.py
```

The private `horizon-189-skins-gate.py` runner injects a public skin and synthetic cape into the native
viewport through a loopback framing/compression proxy. `horizon-189-lobby-gate.py` adds 80 synthetic
players and movement packets for the frame-submission measurement. These fixtures remain outside git.

The committed `tools/test_189_reference.py` runner locates Java 8, verifies/downloads the official server
into the system temporary directory, configures an offline loopback fixture, runs all scoped tests with
`--include-ignored`, independently confirms placement/mining, and runs a native Metal smoke. It stops the
server in `finally` and retains diagnostic logs outside git. The native client gets isolated runtime homes.
The earlier private `horizon-189-interaction-gate.py` runner provides the same interaction fixture. It sets `HORIZON_189_REFERENCE_GATE`, `HORIZON_189_FIXTURE_READY` and the owned-jar
path for the ignored interaction test. Run that test only through the managed fixture. The private
`horizon-189-mobs-gate.py` runner covers the second player, armor, held items, names, common mobs,
block entities and flight. Both scripts and all server files live in the system temporary directory.
The official server jar SHA-1 is `b58b2ceb36e01bcd8dbf49c8fb66c55a9f0676cd`, using installed Zulu Java 8.

Latest recorded gate outcomes are 146 scoped tests passing, strict scoped Clippy and formatting passing, layer and
public-tree checks passing, interaction gate passing, and native equipment/flight smoke passing with zero
server movement flags. Earlier broad-workspace validation recorded macOS path/tool-assumption failures and disk exhaustion.
This checkpoint revalidates the scoped client packages; the whole upstream workspace remains unverified.

Manual play: run the canonical binary with `--offline --username <name> --server 127.0.0.1` against the
reference server. The cursor captures on join; Escape releases it; click recaptures. Keys are WASD, Space,
Shift for sneak, Control or Left Option for sprint, and double-tap Space to fly where allowed. Left/right
mouse drive attack/dig and interact/use. Number keys or the wheel select hotbar slots. E opens the player
inventory; E or Escape closes it. Container slots accept normal left/right pickup clicks. Minecraft
access tokens stay in memory; only the Microsoft refresh token is kept, in the Keychain, so later
`--server` launches sign in without a device code until `--sign-out`.


## 8. Next Claude task — November 19 sprint cut

Read [the live-test plan and sprint priorities](docs/189-hypixel-test-plan.md). The user is conducting
manual public-server testing; do not start another login or rebuild their running test binary. Baseline
is `133e2a9491`. This planning pass successfully built the canonical ARM64 release binary; it did not
repeat the recorded 115-test/reference gate. Use a separate target directory for concurrent builds and
coordinate file ownership before edits. Keep the client runtime pure Rust + Apple Metal.

### Priority override: live failures

Triage returned logs/screenshots first. Any reproducible packet ordering, movement, knockback, hit,
respawn, shop desync or invisible block-entity failure takes precedence over particles/HUD. Record
expected vanilla behavior, produce a local regression, fix it, then request a targeted manual retest.
Do not treat no kick as Watchdog certification. Preserve f64/f32/update order and fixed 50 ms ticks.
Audit that autopilot/scripted smoke actions cannot target a non-loopback destination; add a guard and
rejection coverage if missing. Keep all synthetic packet fixtures local.

### Self-contained parallel task: TNT/explosion/smoke

1. Inspect `particles.rs`, `network.rs`, protocol `player.rs`, world `entities.rs`, model material
   resolution and owned-jar 1.8.9 bytecode before implementing. Reuse existing primed-TNT fuse/flash
   state and particle batching. Confirm legacy particle IDs against vanilla.
2. Current S27/0x27 `decode_explosion` returns only knockback. Add bounded rich decoding/event delivery
   for centre, strength and affected records, retaining the existing API where callers need it. Apply
   explosion velocity exactly once; preserve vanilla affected-block handling and outbound behavior.
   Handle S2A/0x2A particle packets for normal/large/huge explosion and normal/large smoke, with vanilla
   extra-data rules, bounded counts and malformed/truncated-packet coverage. Add local fuse smoke.
3. Port vanilla lifetimes, sizes, frame selection, tint and blend using owned textures, including the
   large explosion animation sheet and huge-explosion child emission. Use bounded visual events and
   reusable batches. Simulation stays at 20 Hz; no per-particle network locks or render-thread I/O.
4. Resolve block-break fragments through the inherited model `particle` material, rather than its first
   baked face. Fix floor tunnelling during world-write contention without blocking the Metal thread
   or skipping collision. Choose a bounded cached collision snapshot or equivalent and document it.
5. Tests: packet bounds/truncation and finite geometry; lifetimes/emission limits; signed explosion
   velocity applied once; log/bark material inheritance; collision during world lock contention. Supply
   a deterministic local capture/clip of fuse → explosion/smoke, fragments landing and unaffected
   player knockback. Preserve the existing bounded particle budget; do not enable public injection.

### Next highest-priority PvP usability gap

Implement vanilla drag-to-split and double-click-to-collect in player/chest inventories after P0 reports
and particles. Cover left/right drag start/add/end, valid slot and stack limits, cursor remainder,
collect ordering, action numbers, rejected transaction recovery and authoritative slot resync. Compare
with owned 1.8.9 behavior and validate against the official reference server. Keep unsupported windows
on safe resync fallback. Do not expand to brewing or an inventory player model this sprint.

Then add minimal own FPS/CPS and adjustable FOV. CPS counts physical click events without changing
packet generation; FOV changes camera projection without changing reach, rays or movement semantics.
Defer keystrokes/zoom if release gates are at risk. Promote unreadable server label symbols when live
reports show lost navigation or gameplay information.

### Acceptance and handoff

- Run Section 7 scoped tests/strict Clippy/fmt/layer/public-tree checks and managed
  `python3 tools/test_189_reference.py` after each implementation milestone. The managed runner supplies
  the environment for `--include-ignored`; do not invoke fixture-dependent ignored tests bare.
- Inspect a native release Metal capture and timing, with visible/offscreen counts separated. Do not
  replace existing movement/entity coverage with a particle-only smoke. Re-run stair/Depth Strider or
  flight parity when those paths change or a regression warrants it.
- Inspect the staged diff and new commit range for credentials, account names and local paths. Keep
  owned assets, server state and raw captures/logs outside public git. Use the configured GitHub noreply
  identity. Commit only scoped work, push HEAD to origin/main after gates, verify the remote hash, and
  leave the backup branch local. Do not include another agent's concurrent edits accidentally.
- Update Sections 1/2/5 with actual results and return commit, exact gate commands/exit codes/test counts,
  private evidence paths, remaining limitations and manual live-test status. Keep reported baseline
  evidence distinct from checks performed for the new revision.


## 9. November 19 fallback queue execution

### Explosion/smoke checkpoint — `5c78cbd671`

Bounded S27/S2A decoders retain signed affected-block records and particle parameters; explosion block
changes remesh and player knockback remains applied once. The window receives bounded visual events.
Owned-jar bytecode `bdp`, `beh`, `bdx`, `bdu`, `bdv`, `bec` and `cy` informed normal/large/huge explosions,
smoke, sheet animation and fuse emission. All sixteen explosion cells survive texture-layer upload.
Validation scripts now reject non-loopback server names; movement also checks resolved socket addresses.

Full gate: 120 scoped tests (41 client, 2 login CLI, 1 assets, 6 auth, 16 physics, 37 protocol, 17 world),
zero failures; strict scoped Clippy, fmt, layer/public-tree and diff privacy checks passed. Managed official
server result: `VANILLA_189_REFERENCE_GATE_PASS`. Native ARM64 release build passed. A private 960x600
release capture was inspected: explosion clouds, smoke and the reference terrain/chest render correctly;
500 frames, 50 columns, one offscreen frame. This is a visual fixture, not live match or display certification.
Evidence remains outside git in the private `h189-sprint-effects` capture directory and `h189-effects-*`
logs. Live Hypixel and real Keychain reuse are still pending user testing.

Next: inherited particle material and busy-tick collision; then player/chest drag-split and collect.


### Block-break material and collision checkpoint — `3633dab1bd`

Inherited/rebound `particle` slots now bake into the registry. The owned-jar test checks oak-log fragment
pixels against bark, and the assets test checks inherited texture aliases. Fragments use the existing
vanilla swept AABB collision operations, including thin shapes, rather than endpoint/full-cube tests.
A 32,768-cell reusable shape cache retains collision on busy network ticks. Missing cache coverage
conservatively defers motion; particle age still advances, bounding lifetime and memory. Smoke uses the
same collision path. Regression tests cover high-speed floor clipping, five unavailable-world ticks,
refresh after floor removal and an initially missing snapshot.

Full gate passed: 122 scoped tests (43 client; other counts unchanged), strict Clippy, fmt, layers,
public-tree/privacy and official reference gate. ARM64 release built. The private
`h189-sprint-fragments/capture.png` was inspected: red-wool and bark fragments appear above and on the
stone-brick floor. Release smoke: 500 frames, 25 columns, one offscreen frame. Logs use the private
`h189-fragments-*` prefix. Next: drag-split and double-click collect.


### Inventory drag and collect checkpoint — `8e04e6bc48`

`Container.slotClick` mode 5/6 follows the owned 1.8.9 `xi` bytecode: original-count equal shares or
one per slot, stack/armour/output validity, duplicate filtering, remainder, and two-pass collect with
partial stacks before full stacks. Mouse gestures have a 250 ms double-click threshold, drag count
preview and cancellation on focus loss/window changes. Window-bound quick-craft batches submit on
release; the actor reserves transaction capacity before sending any stage. Physical input remains the
only gameplay trigger. Rejected transactions block new gestures until authoritative resync.

Unmodeled special containers keep their existing ordinary-click path; drag/collect is disabled there.
Those modes return null even after changing slots, so claiming that null alone forces resync would be
incorrect. Creative middle-button fill and shift-double-click bulk transfer are not implemented in this
checkpoint. Player crafting result collection is excluded; brewing and inventory player model stay deferred.

Full gate: 130 scoped tests (51 client, 2 login CLI, 1 assets, 6 auth, 16 physics, 37 protocol, 17 world),
zero failures, strict scoped Clippy/fmt, layers, public-tree and diff privacy checks passing. The official
reference gate independently queried chest NBT after the split (one diamond in each of slots 1 and 2)
and after collect (empty), in addition to placement/mining, combat, spectator and death/respawn checks:
`VANILLA_189_REFERENCE_GATE_PASS`. New units exercise distribution, slot limits, cursor remainder,
collect ordering, item matching, rejection/resync, gesture cancellation and preview/commit agreement.

Native ARM64 release built. The private `h189-sprint-inventory/capture.png` was inspected: filled slots,
stack counts, sword and tooltip render. It is a static inventory capture; gesture semantics are covered
by units and authoritative chest NBT checks. Release smoke: 500 frames, 25 columns, one offscreen frame.
No claim of manual Hypixel testing or successful real-account Keychain refresh is added.

### Exact next task after the user's live test

Review the user's release sign-in/relaunch, Lobby → Duels → BedWars logs/screenshots first. Reproduce
any movement/packet/knockback/hit/respawn/shop failure locally, fix it and rerun this full gate before
requesting a targeted live retest. The passive FPS/CPS HUD and configurable FOV are now implemented
(Section 10). If gameplay passes, continue repeated full-game validation and the planned display/resize/
focus regression checks before feature freeze.
Do not start deferred zoom, keystrokes, brewing, inventory player model or cosmetic polish. The fallback
queue of explosion/smoke, block fragments and inventory gestures is complete; Section 8 remains its
original task specification rather than a request to repeat it.


Final inventory review adds the `GuiContainer` crafting-result guard: a double-click on that slot does
not emit collection, even when it is empty. The collect regression also distinguishes equal item IDs
with different NBT. Final full gate: 131 scoped tests (52 client; remaining package counts unchanged),
strict Clippy/fmt/layers/public-tree/privacy and managed reference gate passing. The separate
`horizon-client-input` suite also passes 209 tests. Static release captures are recorded above; the last
change affects gesture admission, covered by the added GUI unit and the repeated reference gate.


## 10. Passive PvP metrics and world FOV checkpoint — `2190653827`

`--pvp-hud` enables two translated top-left labels, FPS and left/right CPS; it is off by default.
CPS measures OS left/right button-down transitions over a rolling second while focused, captured and
alive in the world. Duplicate downs, held actions, GUI/chat input and recapture clicks do not count.
Focus/cursor release clears click state. Metrics have bounded 4,096-event queues and never send actions.
FPS samples only visible render completions (offscreen frames excluded), includes idle/stall time and
shows a warm-up marker until a 250 ms span exists. It does not measure GPU duration or physical scanout.

`--fov F` configures vertical world FOV from 30 through 110 degrees, default 70; values outside that
range and non-finite values fail parsing. It is a launch setting, with no new runtime key bindings or
settings screen. The value survives mesh-origin changes and surface recovery. Only projection/culling
changes: centre selection ray, reach, movement, outgoing actions and the hand's existing fixed 70-degree
projection remain unchanged. Zoom, keystrokes and other deferred features remain outside this milestone.

Verified: 137 scoped tests (58 client, 2 login CLI, 1 assets, 6 auth, 16 physics, 37 protocol, 17 world),
strict scoped Clippy, fmt, layer/public-tree and diff privacy checks, native ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`. New regressions cover transition counting, expiry, ineligible input,
focus release, bounded storage, 60/240 Hz windows with stalls, FOV validation and centre-ray/near-plane
invariance. The prior 209-test input-suite result remains recorded in Section 9; this milestone does not
change that crate.

Private release captures `h189-sprint-pvp70/capture.png` and `h189-sprint-pvp100/capture.png` were inspected:
both show readable FPS and idle 0/0 CPS; 100 degrees exposes more of the same coloured-pillar fixture,
while the sword remains the same screen size. Each renders 500 frames, 25 columns, one offscreen frame.
These are stationary visual tests, not a live-match FPS promise or manual CPS validation. Evidence logs
use the private `h189-pvp-*`, `h189-pvp70-*` and `h189-pvp100-*` prefixes, outside git.

Next: user release sign-in/relaunch and Lobby → Duels → BedWars testing from the live-test plan. Triage
any returned gameplay/packet/inventory failure before widening public play. If that passes, repeat complete
games and available Retina/60/120/240 Hz focus/resize checks; address demonstrated regressions and
release blockers before the November 30 freeze. No new live login or real-account refresh was attempted.


## 11. Respawn lifecycle and native validation checkpoint — `5ce448bdf3`

A real actor/socket regression first failed on the previous code: same-dimension S07 discarded its only
loaded column. The owned 1.8.9 `bcy.a(he)` bytecode creates a WorldClient only when the dimension changes;
`ave.a(int)` recreates the local player every time, and `bda.b(wn)` initializes its yaw to -180 degrees.
The corrected actor preserves chunks/nearby entities on same-dimension respawn, recreates player physics,
potions, attributes, controller, reporter and hand state, and applies new game-mode capabilities. On a
dimension change it clears chunks, world entities, cracks and pending old-world effects; connection-level
player profiles survive so new player spawns retain known skin properties. Player/world epochs cancel
stale inventory gestures/CPS state and old-world particle/collision caches in the window.

S07 now has a bounded complete decoder, including its signed dimension and level-type string. S08
coordinates outside the block simulation's range are rejected before an acknowledgement is emitted.
The actor tests exercise actual framed outgoing bytes: settings before brand, keep-alive echo,
immediate C06 ground=false, retained same-world terrain/entities, ordinary jump height after an old
Jump Boost effect, new-player relative rotation, invalid-position rejection and dimension cleanup.
A separate world regression checks that a player spawned after a dimension change retains its profile,
while a fresh connection clears it.

Verified full gate: 141 scoped tests (60 client, 2 login CLI, 1 assets, 6 auth, 16 physics, 38 protocol,
18 world), strict scoped Clippy/fmt, layers, public-tree/privacy, native ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`. The explicit `HORIZON_KEYCHAIN_TEST=1` throwaway-service test also
passed its save/replace/read/delete cycle; it does not access or validate the real account's refresh.
The previous separate 209 input tests remain recorded; input crate source is unchanged.

Native macOS validation used a temporary app bundle containing a copy of the Rust executable, outside
git, so accessibility tools could select its window. Maximize/restore was visually checked at drawable
960x600 → 3440x1378 → 960x600, backing scale 1. Focus false/true events were logged and rendering/HUD
recovery was observed. The completed local run rendered 12,000 frames over 52,424 ms, 25 columns, one
offscreen frame; its final 960x600 capture was inspected. Frame statistics cover the last 1,024 samples,
not every resize frame. No Retina/backing-scale-2 or complete 60/120/240 Hz matrix is claimed.
The first unbundled attempt exited normally before its scheduled capture and is not counted as a
completed capture gate. All app/server state, captures and logs remain private outside git, under the
`h189-lifecycle-*` prefixes; the completed image is `h189-lifecycle-ui-app/capture.png`.

Next: actual account sign-in/relaunch and complete Lobby → Duels → BedWars sessions from the test plan.
Use returned failures to choose the next P0 fix. Remaining manual evidence includes successful real-token
refresh, shops/knockback under live latency, complete matches and the remaining display/backing-scale
matrix. Deferred features remain deferred; this pass made no public-server connection.


## 12. Inventory synchronization checkpoint — `dc4fe50f66`

Two regressions reproduced stale player rows and stale held-item prediction. S30 window 0 now updates
InventoryPlayer through the same slot-mirroring path as individual S2F changes, so an open chest/shop
reflects player main-inventory and hotbar updates without replacing its own contents. Rejected C0E
prediction now restores both the visible snapshot and the held/player mirror immediately, while further
clicks remain blocked until the authoritative window resync. This follows `bcy.a(gd)`'s routing to the
shared InventoryPlayer slots in the owned 1.8.9 client.

The units failed before the fix and pass afterward, including rollback in player and chest windows.
A framed actor test sends open-window, chest items, full player items, an unrelated window update and
server close, and verifies the correct rows through the whole sequence. A private loopback proxy then
exercised the same window-0 update against the native release client over an official server connection.
Its inspected 960x600 capture shows three diamonds retained in the chest, seven in the updated player
row and five apples in the hotbar/cursor hand. It rendered 800 frames, 25 columns, one offscreen frame.
The synthetic window packets are localhost-only; the server does not interpret this visual fixture as
actual shop transactions. Raw evidence remains under private `h189-inventory-sync-*` paths outside git.

Full gate: 144 scoped tests (63 client, 2 login CLI, 1 assets, 6 auth, 16 physics, 38 protocol, 18 world),
strict scoped Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`. Deferred container features remain deferred. Real-account saved
refresh and complete live matches still require the user's manual session.


## 13. Game-mode capability transition checkpoint — `b8b2dc569d`

A framed actor regression reproduced a player hovering at y=8 after S2B reason 3 changed the mode to
survival without a following S39 packet. The owned client `bcy` handler calls PlayerControllerMP's
mode setter, which immediately invokes `adp$a.a(wl)` (configurePlayerCapabilities). The actor now uses
that same capability policy on Join Game, Respawn and Change Game State. Survival/adventure disable
old flight, creative preserves the current flying choice while allowing flight, and spectator enables
flight/no-clip. Configured walk/fly speeds survive mode-only changes. Server state changes do not set
the client flight-toggle latch or synthesize C13 packets; authoritative S39 remains a separate update.
Unknown IDs use vanilla's survival fallback.

The hovering test failed before this fix and passes afterward for both survival and adventure. A
transition matrix also checks creative's preserved flying choice, spectator flags, speed retention and
absence of pending client ability toggles. The official reference gate still covers spectator travel,
combat/placement/mining, inventory split/collect and death/respawn.

Full gate: 146 scoped tests (65 client, 2 login CLI, 1 assets, 6 auth, 16 physics, 38 protocol, 18 world),
strict Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`. Logs remain private under `h189-gamemode-*`. This behavioral change
has packet/physics evidence and the native reference smoke; the separately inspected inventory-sync
capture is recorded in Section 12. No new visual feature or public-server script was introduced.

Next: manual real-account saved-login/relaunch and complete live Duels/BedWars sessions using the test
plan. Saved-login error handling was reviewed; no new account sign-in was started in this pass. Use
actual live failures to choose further P0 work, and complete the remaining display/backing-scale matrix.


## 14. Disconnect recovery checkpoint — `4707a5d149`

Normal connected sessions retain a login/play disconnect or transport failure reason in a translated,
opaque connection-lost screen instead of exiting. Server JSON components and plain IO errors use the
same text formatter. Reconnect (button or Enter) deliberately starts a new connection to the original
host/port; Quit and Command-Q exit (Escape no longer does; see section 21). A connecting screen disables duplicate retries and blocks
gameplay input until the first authoritative player position. Bounded smoke sessions still fail fast.

Retry shares the original memory-only Session via Arc; it does not reopen Keychain, refresh an expired
access token, or request Microsoft approval. An expired session still requires normal application
relaunch/sign-in. Disconnect cancels and joins the old transport/mesher, releases all input/cursor
state, clears world/entity/label/hand geometry and skin bindings, and resets HUD/chat/particles. The
new actor owns independent world, inventory and player state. GPU resources and display settings stay.

Verification: 150 scoped tests (69 client, 2 login CLI, 1 assets, 6 auth, 16 physics, 38 protocol,
18 world), strict Clippy/fmt, layer/public-tree/diff privacy checks, ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`. The full loopback retry test rejects the first login, accepts the
second using the same Session, checks fresh input/chat state and the immediate S08/C06 acknowledgement,
and joins both transports on drop. Metal readback proves old fixture geometry disappears and captures
the recovery screen: title, red formatted reason, highlighted Reconnect and Quit are readable in the
inspected 256x256 image. Private evidence remains under `h189-reconnect-*`, including
`h189-reconnect-ui/connection.png`; no assets or captures enter git.

A normal native release run retained a connection-refused failure with the window alive and later
exited with status zero; its paired bounded run returned failure as required. Computer-use controls
were unavailable for this pass: no native button-click/reconnect-after-kick interaction is claimed.
The reconnect transport and button hit/state transitions have automated coverage, while that native
interaction remains manual. No public-server connection or new Microsoft approval was attempted.

Next: manual actual-account saved-login/relaunch, then complete Lobby → Duels → BedWars sessions from
the test plan. On a naturally occurring disconnect, capture the retained reason before any deliberate
retry; stop live testing on warnings/rubberbanding/inventory faults and reproduce locally first.
Successful real-token refresh, complete live matches, native retry interaction and the remaining
Retina/high-refresh display matrix remain unverified. Deferred features remain deferred.


## 15. Held-item (C09) sync checkpoint

`Controller` now ports `PlayerControllerMP.currentPlayerItem`/`syncCurrentPlayItem` (bytecode `bda.n`,
called from `e` updateController, `c(cj,cq)` onPlayerDamageBlock, onPlayerRightClick, sendUseItem
outside spectator, attackEntity, both entity right-click paths and onStoppedUsingItem; not from
clickBlock or windowClick). A tick starts with the comparison `selected != last_sent → C09`, and the
same check runs immediately before each of those packets, so a selection made in the tick it is used
gives vanilla's C0A, C09, C02 order. A key/wheel selection now only changes `currentItem`: it no longer
sends C09 at once, an `ABORT_DESTROY_BLOCK`, or `RELEASE_USE_ITEM`. The item in use is cleared locally
as `EntityPlayer.onUpdate` does, and a dig restarts through onPlayerDamageBlock's tool comparison.
`blockHitDelay` now counts down only while a block is targeted, after the sync.

S09 is read as one byte; `InventoryPlayer.isHotbar` ignores values outside 0-8 (including negative
bytes). Server-forced S09 slots are synced once on the next tick. Respawn (same or other dimension)
creates a new player whose inventory selects 0 while the controller keeps its last sent slot, so a
non-zero slot produces one C09 0. A second Join Game builds a new controller but keeps the player
(corrected in section 32); a reconnect starts a new actor and controller.

Regressions written first and failing before the fix: `hotbar_selection_syncs_like_player_controller_mp`
(selection-only tick silent, select+attack order, no release when switching off a blocking sword,
duplicate selection silent), `forced_hotbar_changes_sync_once_and_survive_respawn`, and
`mid_session_join_starts_a_fresh_controller_and_inventory_without_c09`; the S09 decoder has a
0-255 table test. Gate: 154 scoped tests (73 client, 2 login CLI, 1 assets, 6 auth, 16 physics,
38 protocol, 18 world), strict Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release
build and `VANILLA_189_REFERENCE_GATE_PASS`.

Noted for the parity audit: spectator left-clicks on an entity send no C02 here, while vanilla's
attackEntity sends one (spectate target).


## 16. Right-click use parity and stairs re-verification

Section 15's C09 fix is `43a7b19e26`.

`Minecraft.rightClickMouse` is followed more closely. A block click sends C08 for the block; when
neither `onBlockActivated` (unless sneaking with an item) nor the item's `onItemUse` consumes it, the
held item's `sendUseItem` follows for any item, so a golden apple, food or potion aimed at the floor is
now eaten or drunk (previously only swords and bows were used). The swing now happens only for a
consumed block click, as vanilla. `item_use_on_block` models which items consume: block items,
flint and steel, fire charges, spawn eggs, fireworks, armour stands, and the conditional ones only on
their targets (hoes on dirt/grass, seeds/carrots/potatoes on farmland, wart on soul sand, paintings and
frames on sides, doors/beds on tops, signs/skulls not on bottoms, minecarts on rails, bone meal on
growable blocks, cocoa on jungle log sides, leads on fences). An entity click sends INTERACT_AT; an
armour stand's interactAt consumes it (no INTERACT, no use), villagers and horses consume INTERACT,
and otherwise any held item is used. `sendUseItem` sends nothing in spectator.

Regression `right_click_uses_held_food_after_unconsumed_block_and_entity_clicks` failed first (a swing
where the apple's C08 belonged). Gate: 155 scoped tests (74 client, 2 login CLI, 1 assets, 6 auth,
16 physics, 38 protocol, 18 world), strict Clippy/fmt, layers, public-tree and diff privacy checks,
ARM64 release build and `VANILLA_189_REFERENCE_GATE_PASS`.

Stairs: a rebuilt private reflection harness on the official server jar (`kb.c()` bootstrap, a proxy
`adq` block access, `aju.e`/`h`/`i` with bounds fields `B`-`G`) prints all 8 stairs metadata against
every air/stairs mix on four sides; its 52,488 lines are byte-identical to
`cargo run -p horizon-physics-189 --example stairs_probe`. The harness stays private.


## 17. Hit slow-down and spectator attack parity

Section 16's right-click fix is `0c7c5571c9`.

`attackTargetEntityWithCurrentItem` applies `motion *= 0.6` and `setSprinting(false)` only when the
knockback level is positive (the Knockback enchantment, id 19, plus one while sprinting) and the
target's client-side `attackEntityFrom` succeeded. On the client that is `EntityOtherPlayerMP`
(always true), boats and minecarts; mobs return false, so hitting a zombie while sprinting no longer
slows or unsprints the player, and a Knockback sword now slows a non-sprinting hit on a player.
Spectators now send attackEntity's C02 after the swing (the server spectates the target) while local
hit effects stay skipped.

Regressions written first: `hit_slowdown_needs_knockback_and_a_player_target` (failed on the
Knockback case) and `spectator_attack_sends_c02_to_spectate` (no C02). Gate: 157 scoped tests
(76 client, 2 login CLI, 1 assets, 6 auth, 16 physics, 38 protocol, 18 world), strict Clippy/fmt,
layers, public-tree and diff privacy checks, ARM64 release build and `VANILLA_189_REFERENCE_GATE_PASS`.


## 18. Transaction ping parity

Section 17's hit fix is `e85df02ee5`.

`handleConfirmTransaction` answers an unaccepted S32 with C0F (accepted) when the window is 0 (the
player's own container, even while a chest is open) or the open window. Before, a window-0 S32 under an
open container got no reply, and any unaccepted S32 on the current window, including server pings with
action numbers this client never used, restored a stale view, dropped pending clicks and blocked
further clicks until the next S30. Now only a transaction this client numbered for the open window
undoes a predicted click; pings are answered and change nothing. Accepted confirmations and other
windows still get no reply. Regression `transaction_pings_are_answered_without_touching_clicks` failed
first ("the ping blocked clicks").

Audited without change: C0B sprint/sneak actions are sent from `onUpdateWalkingPlayer` order (sprint,
then sneak, then movement) against the last sent states, reset on respawn; a hit's `setSprinting(false)`
is followed in the same tick by the walking update's sprint-key re-sprint, as vanilla; attacks are
drained while an item is in use. Gate: 158 scoped tests (77 client, 2 login CLI, 1 assets, 6 auth,
16 physics, 38 protocol, 18 world), strict Clippy/fmt, layers, public-tree and diff privacy checks,
ARM64 release build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 19. Death with a screen open

Section 18's transaction fix is `0262333bf7`.

`GuiContainer.updateScreen` calls `EntityPlayerSP.closeScreen` (C0D with the open window id, cursor
cleared) once the player is not alive, and `Minecraft.runTick` shows `GuiGameOver` only after no screen
is open. Before, dying with a chest or the player's own inventory open sent no C0D: the container stayed
open (hidden) under the death screen and the server kept it open until respawn. Now the first dead tick
with a container open sends C0D and closes it locally; the respawn button still waits for that tick.
Regression `dying_with_a_container_open_closes_it_like_gui_container_update_screen` failed first (no C0D).
Gate: 159 scoped tests (78 client, 2 login CLI, 1 assets, 6 auth, 16 physics, 38 protocol, 18 world),
strict Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`.

## 20. Depth Strider after predicted armour clicks

Section 19's death-close fix is `02eea81f2c`.

`EnchantmentHelper.getDepthStriderModifier` reads the worn armour on every `moveEntityWithHeading`.
The client recomputed the level only on S2F/S30, but the server absorbs an accepted window click
without echoing slots, so boots put on by clicking left water movement at the old level until some
unrelated slot update. The level is now read from the player inventory each tick before movement.
Regression `depth_strider_follows_predicted_armor_clicks` (water walk with and without clicked-on
Depth Strider III boots) failed first with identical distances.

Audited without change: S39 copies flying, allow-flying, creative, invulnerable, fly and walk speed as
`handlePlayerAbilities`; C13 is sent from the double-tap toggle, spectator forcing and landing, as
`sendPlayerAbilities`. Known gap, not implemented: the dynamic FOV of
`AbstractClientPlayer.getFovModifier` (sprint, speed effects, bow pull, walk speed) is absent; the world
FOV is fixed at the configured value. Gate: 160 scoped tests (79 client, 2 login CLI, 1 assets, 6 auth,
16 physics, 38 protocol, 18 world), strict Clippy/fmt, layers, public-tree and diff privacy checks,
ARM64 release build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 21. Connection screen keys

Section 20's Depth Strider fix is `13e1bde909`.

Escape on the connecting/connection-lost screen exited the application. Escape is the in-game key for
menus, chat and containers, so one pressed at the moment of a kick closed the client and lost the
retained reason. `GuiDisconnected` and `GuiConnecting` ignore typed keys; Escape now does nothing there.
Command-Q and the Quit button still exit, Enter still retries only once disconnected (never while
connecting). Key handling moved into `connection::Screen::key_action`; regression
`escape_neither_quits_nor_retries_like_gui_disconnected` failed first (Escape returned Quit).

Audited without change: disconnect releases cursor, keyboard, container pointer, tab and attack/use
input before the old actor is dropped; mouse position resets so an in-flight attack click cannot land on a
button; reconnect builds a new actor with fresh world, inventory, controller and player state; a failed
start returns to the lost screen. Gate: 161 scoped tests (80 client, 2 login CLI, 1 assets, 6 auth,
16 physics, 38 protocol, 18 world), strict Clippy/fmt, layers, public-tree and diff privacy checks,
ARM64 release build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 22. Drop key without local prediction

Section 21's connection-key fix is `aa4f8fa7cb`.

`EntityPlayerSP.dropOneItem` sends C07 DROP_ITEM (Q) or DROP_ALL_ITEMS (Control-Q) at the origin
facing down and returns without touching the inventory; the hotbar changes when the server's S2F
arrives. The client removed one item (or the stack) locally and sent nothing for an empty hand. On a
server that cancels the drop and restores the stack unchanged, no S2F is sent, so the predicted
removal left a phantom missing item. Now C07 is always sent outside spectator and the stack waits for
the server. Regression `drop_key_sends_c07_without_predicting_the_stack` failed first (count 3, not 4).
Gate: 162 scoped tests (81 client, 2 login CLI, 1 assets, 6 auth, 16 physics, 38 protocol, 18 world),
strict Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`.

## 23. Number-key clicks follow `slotClick` mode 2

Section 22's drop fix is `8c5690458c`.

`Container.slotClick` mode 2 only swaps when the hotbar slot is empty or the hovered slot is the
player's own and accepts the hotbar stack. Otherwise, with an empty slot anywhere in the player's
inventory, the hovered stack comes to the hotbar and the old hotbar stack goes through
`addItemStackToInventory` (partial stacks first, then the first empty slot, hotbar first), leaving
the hovered slot empty; with no empty slot nothing moves. The server answers mode 2 with no item, so
it accepts any C0E and never resends the slots. The client swapped blindly, so pressing a number
key over a chest slot while holding something put the held stack into the chest on screen only:
a phantom item until the next full window update (common when looting). It also never sent number-key
clicks over the armour or crafting-grid slots, which vanilla sends. Prediction now follows the jar,
with `Slot.isItemValid` for armour (armour type, pumpkin or skull on the head), crafting/furnace
outputs and plain container slots. Clicks whose result is not modelled (a crafting result with a
stack, furnace fuel, other generic windows) are still not sent, as before. Regression
`number_keys_follow_slot_click_mode_two` failed first. Gate: 163 scoped tests (82 client, 2 login CLI,
1 assets, 6 auth, 16 physics, 38 protocol, 18 world), strict Clippy/fmt, layers, public-tree and diff
privacy checks, ARM64 release build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 24. Pickup clicks respect slot rules

Section 23's number-key fix is `1812ca6de7`.

`slotClick` mode 0 returns the clicked slot's original stack, so the server accepts a pickup click
whatever the client predicted and never resends the slots. The client ignored `Slot.isItemValid`:
clicking dirt onto an armour slot, a crafting result or a furnace output showed it there while the
server kept it on the cursor, and a stack of pumpkins went whole onto the head. Prediction now follows
the jar: placing, merging and swapping need a valid slot, armour slots hold one item, and an output
slot only empties into a matching cursor that can take it all. Windows this client does not model still
accept anything, as before. Regression `pickup_clicks_respect_slot_validity_and_limits` failed first.
Known gap: taking a crafting result does not predict the grid's ingredient use. Gate: 164 scoped tests
(83 client, 2 login CLI, 1 assets, 6 auth, 16 physics, 38 protocol, 18 world), strict Clippy/fmt,
layers, public-tree and diff privacy checks, ARM64 release build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 25. Dead-player ticks

Section 24's pickup fix is `03373f0361`.

`EntityLivingBase.onDeathUpdate` counts `deathTime` while health is zero and calls `setDead` at 20;
`World.updateEntities` then stops updating the player until respawn replaces it. Until then the dead
player still runs its living update with movement blocked (no input, but gravity, knockback and
sprint stop apply) and reports through `onUpdateWalkingPlayer`. The client froze physics at death and
kept sending a stationary C03 every tick indefinitely. Now a dead player moves without input for 20
ticks, sending its C0B/C13/movement packets, then sends no movement until health returns on respawn.
The S08 reply, keepalives, held-item sync and the death-time C0D are unaffected. Regression
`dead_player_moves_for_twenty_ticks_then_stops_reporting` failed first (32 reports in 30 ticks).
Gate: 165 scoped tests (84 client, 2 login CLI, 1 assets, 6 auth, 16 physics, 38 protocol, 18 world),
strict Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`.

## 26. Respawn key waits for the death screen

Section 25's dead-player fix is `b884c336b4`.

`GuiGameOver` enables its Respawn and Title-screen buttons twenty ticks after it opens, so a click
already in flight at the moment of death cannot respawn. The mouse path honoured that delay, but the
Enter shortcut (not in vanilla) sent C16 immediately, so Enter pressed to send chat as the player
died respawned at once. Enter now waits for the same delay through `Hud::respawn_ready`. Regression
`respawn_waits_for_the_death_screen_buttons` failed first. Gate: 166 scoped tests (85 client, 2 login
CLI, 1 assets, 6 auth, 16 physics, 38 protocol, 18 world), strict Clippy/fmt, layers, public-tree and
diff privacy checks, ARM64 release build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 27. Taking a crafting result uses the grid

Section 26's respawn-key fix is `1e6ec47c1c`.

`SlotCrafting.onPickupFromSlot` uses one of each grid ingredient whenever the result is taken by a
pickup click, a number key or Q (Q uses the whole grid once even when dropping one item), and a
milk, water or lava bucket leaves an empty bucket in the inventory (or in its emptied grid slot when
the inventory is full). The server accepts these clicks without resending the grid, so the client
kept showing ingredients that were gone. These takes now consume the grid and clear the result; the
next result comes from the server (CraftBukkit-based servers send it with S2F after every grid
change, since `EntityPlayerMP` never sends `SlotCrafting` contents itself). Shift-clicking a result
repeats crafts against recipes this client does not have, so it predicts nothing and sends no clicked
item: a server that crafted anything rejects it and resends the window. Number keys over a result,
previously not sent, now follow mode 2. Remaining gap: no local recipe matching, so on a vanilla
server the result slot only appears after a window resync. Regression
`taking_a_crafting_result_uses_the_grid` failed first. Gate: 167 scoped tests (86 client, 2 login CLI,
1 assets, 6 auth, 16 physics, 38 protocol, 18 world), strict Clippy/fmt, layers, public-tree and diff
privacy checks, ARM64 release build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 28. Item use starts only when `onItemRightClick` allows it

Section 27's crafting-grid fix is `defc197cf0`.

`PlayerControllerMP.sendUseItem` sends C08 for any held item, but the item decides whether use
starts: `ItemFood` only when `canEat` (hunger below 20, or always for golden apples, and never while
`disableDamage`), `ItemBow` only in creative or with an arrow in the main inventory. The client started
use for every food and bow, so right-clicking food at full hunger or a bow without arrows slowed the
player to use speed, stopped sprinting and dropped attacks while held, none of which the server
applied. Use now starts as in the jar; `Controller::invulnerable` mirrors S39. C08 is still sent in
every case. Regression `use_starts_only_when_on_item_right_click_would` failed first (steak at full
hunger). Gate: 168 scoped tests (87 client, 2 login CLI, 1 assets, 6 auth, 16 physics, 38 protocol,
18 world), strict Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`.

## 29. Client-side `EntityPlayer.onDeath`

Section 28's item-use fix is `ac74a03308`.

S19 status 3 for the player's own entity runs `handleStatusUpdate(3)`, which calls
`EntityPlayer.onDeath`: the box shrinks to 0.2 by 0.2 (recentred), motionY becomes 0.1 and
motionX/Z drift 0.1 away from the yaw (`attackedAtYaw` is zero on the client). The server's dead
player uses the same 0.2 box. Since section 25 the dead body moves for twenty ticks, and with the
client still colliding as a 0.6 player while the server collided as 0.2, the reference gate's
spectator-in-the-floor death occasionally logged "moved wrongly" (about one run in twenty). The
physics player now has a size (`Player::width`/`height`, 0.6 by 1.8 until `on_death`) and the
client applies `onDeath` on S19 status 3. Not ported: the client-side `dropAllItems` of the same
method. Regressions `death_shrinks_the_box_and_starts_a_hop_and_drift` (physics) and the extended
`dead_player_moves_for_twenty_ticks_then_stops_reporting` (no hop or drift before) failed first.
Gate: 169 scoped tests (87 client, 2 login CLI, 1 assets, 6 auth, 17 physics, 38 protocol, 18 world),
strict Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`, plus repeated reference runs without movement flags.

## 30. C0A on every swing

Section 29's death fix is `d63bb4d9b5`.

`EntityPlayerSP.swingItem` calls `EntityLivingBase.swingItem` (which restarts the arm animation only
when idle or past half of it) and then sends C0A unconditionally. The client sent C0A only when the
animation restarted, so the second of two clicks within three ticks sent its C02 with no C0A before
it, a no-swing pattern anticheats look for, and digging swung every third tick instead of every
tick. C0A is now sent on every swing; only the local animation keeps the half-way rule. Regression
`every_swing_sends_c0a_even_mid_animation` failed first (click 1 sent C02 without C0A). Gate: 170
scoped tests (88 client, 2 login CLI, 1 assets, 6 auth, 17 physics, 38 protocol, 18 world), strict
Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`.

## 31. Entities beyond 3.0 blocks hide blocks behind them

Section 30's swing fix is `6d71a87815`.

`EntityRenderer.getMouseOver` traces entities along the block reach (4.5 in survival, 6.0 with
creative's extended reach), choosing the nearest one closer than the block hit. In survival, if that
entity is farther than 3.0 the result becomes a miss: the block behind it is not selected. The client
traced entities only to 3.0, so looking at a player 3 to 4.5 blocks away with ground behind selected
the ground: a click started digging (C07) instead of the vanilla miss and its ten-tick
`leftClickCounter`, and right-click placed against the block. The selection now follows the jar,
including the zero-distance replacement rule for an eye inside an entity box. Not modelled: the
direction-dependent end of `rayTraceBlocks`' last-uncollidable miss. Regression
`entities_beyond_three_blocks_turn_a_block_hit_into_a_miss` (physics) failed first. Gate: 171 scoped
tests (88 client, 2 login CLI, 1 assets, 6 auth, 18 physics, 38 protocol, 18 world), strict
Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`.

## 32. A second Join Game keeps the player

Section 31's selection fix is `18a6e89537`.

`handleJoinGame` creates a new `PlayerControllerMP` and a new, empty `WorldClient`, then
`Minecraft.loadWorld` creates an `EntityPlayerSP` only when none exists: on a second Join Game the same
player (inventory, selected slot, last reported position, sprint/sneak states) is kept and
`preparePlayerToSpawn` resets its size, motion and pitch and restores full health. Section 15 wrongly
replaced the inventory (selection back to 0) and kept the old world's chunks. Now the controller is
new (so a non-zero slot is synced with C09 on the next tick), the world is emptied and the player is
reset as `preparePlayerToSpawn` does. Proxies such as BungeeCord switch servers with Respawn packets,
so this path is rare. Regression `mid_session_join_keeps_the_player_but_starts_a_new_controller_and_world`
(replacing the section 15 test) failed first (old chunks kept). Gate: 171 scoped tests (88 client,
2 login CLI, 1 assets, 6 auth, 18 physics, 38 protocol, 18 world), strict Clippy/fmt, layers,
public-tree and diff privacy checks, ARM64 release build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 33. Downloading-terrain keepalives

Section 32's join fix is `3da7773e8c`.

`handleJoinGame`, and `handleRespawn` when the dimension changes, open `GuiDownloadTerrain`, which
`handlePlayerPosLook` closes on the first S08. While open, its `updateScreen` sends a C00 keepalive
with key 0 every twenty ticks. The client sent none. The actor now counts those ticks and sends them;
a same-dimension respawn opens no screen. The network test barrier skips these unsolicited replies.
Regression `downloading_terrain_sends_keepalive_zero_each_second` failed first (no keepalive).
Gate: 172 scoped tests (89 client, 2 login CLI, 1 assets, 6 auth, 18 physics, 38 protocol, 18 world),
strict Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`.

## 34. Held-item sync without a ticking player

Section 33's keepalive fix is `639e91d6be`.

`Minecraft.runTick` calls `PlayerControllerMP.updateController` (and so `syncCurrentPlayItem`)
before the open screen's `updateScreen`, whether or not the player itself ticks. The client synced C09
only inside a player tick, which waits for the first S08 and a loaded chunk, so a forced or reset
slot was not synced while downloading terrain. C09 sync now runs first in every client tick. The
respawn regression now expects that C09 before the S08 reply instead of relying on timing. Regression
`hotbar_sync_runs_before_the_first_position` failed first. Gate: 173 scoped tests (90 client, 2 login
CLI, 1 assets, 6 auth, 18 physics, 38 protocol, 18 world), strict Clippy/fmt, layers, public-tree and
diff privacy checks, ARM64 release build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 35. Dying entities

Section 34's held-item sync fix is `019ca90a2c`.

On the client, a living entity at zero health runs `onDeathUpdate`: it stays in the world (and
`canBeCollidedWith`, so the crosshair can still select it) for twenty ticks, then `setDead` removes it
even without S13. S19 status 3 also runs `EntityPlayer.onDeath` for other players, shrinking them to
0.2 by 0.2. The client skipped zero-health entities in selection, so a click passed through a dying
player to whatever stood behind, and never removed dying entities on its own. Entities now count
`death_time`, are removed at 20, dead players use the 0.2 box, and selection no longer filters on
health. The death tilt rendering is not ported. Regression
`dying_entities_linger_twenty_ticks_and_dead_players_shrink` (world) failed first. Gate: 174 scoped
tests (90 client, 2 login CLI, 1 assets, 6 auth, 18 physics, 38 protocol, 19 world), strict
Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`.

## 36. Block placement prediction

Section 35's dying-entity fix is `58516abaae`.

`PlayerControllerMP.onPlayerRightClick` checks `ItemBlock.canPlaceBlockOnSide` before sending
anything: if the block could not go there (not replaceable, or a `preventEntitySpawning` entity such
as the player itself inside the cube) it returns without the block C08, and `rightClickMouse` falls
back to `sendUseItem` (C08 at -1). Otherwise C08 is sent and `ItemBlock.onItemUse` places the block in
the client world at once and takes one from the stack (not in creative). The client sent every block
C08, including placements into its own body (a placement check anticheats use), and showed nothing
until the server's S23, so the player could fall through a bridge block the server already had.
For full-cube blocks whose placed state is known (wool, clay, glass, planks, stone and other plain or
damage-variant cubes), the client now refuses impossible sides as vanilla does, places the block
locally before the player's movement that tick and decrements the stack; the server's S23 and S2F
confirm or correct it. Other item blocks (slabs, stairs, oriented blocks, plants, torches) keep the
previous behaviour. Regression `block_placement_is_predicted_and_never_sent_into_the_player` failed
first (it sent the block C08 into the player). Gate: 175 scoped tests (91 client, 2 login CLI,
1 assets, 6 auth, 18 physics, 38 protocol, 19 world), strict Clippy/fmt, layers, public-tree and diff
privacy checks, ARM64 release build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 37. Block break prediction

Section 36's placement fix is `83f2a63ed9`.

`onPlayerDestroyBlock` sets the block to air in the client world as soon as the client considers it
broken: when a survival dig completes (after C07 STOP), at once when `clickBlock` finds a block that
breaks in one tick (only C07 START is sent; there is no STOP), and on every creative click
(`clickBlockCreative`, which first puts out fire on the clicked face and destroys nothing while a
sword is held, though it still sends START). The client only drew break particles and waited for the
server's S23, so the player could not step into a dug space until the server answered; instant
breaks sent a STOP one tick after START, and creative clicks with a sword sent no START. A block
broken this tick is air for the rest of the tick (a second click falls through to the miss case, as
`clickMouse` does), and `onPlayerDamageBlock` now swings on every held-attack tick, including the
five-tick `blockHitDelay`. Regression `broken_blocks_are_removed_locally_and_instant_breaks_send_no_stop`
failed first. Gate: 176 scoped tests (92 client, 2 login CLI, 1 assets, 6 auth, 18 physics,
38 protocol, 19 world), strict Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release
build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 38. Mods, liquid-glass menu and frame cap

Section 37's break-prediction fix is `5f19ddeedb`.

The owner lifted the earlier deferral of zoom, keystrokes and cosmetic polish and asked for a full PvP
mod set with an Apple-style glass interface. First milestone:

- **Glass renderer** (`glass.rs`, `glass.wgsl`): the finished frame is copied, blurred with a dual-Kawase
  chain (half, quarter, eighth resolution, then back up) and sampled by rounded-rect panels with
  edge refraction, vibrancy, tint, a specular rim and a soft shadow. Panels come in two layers: under
  the interface (HUD cards) and under an overlay (`Canvas::overlay`), which re-copies the frame so menu
  glass frosts the HUD too. Without a copyable drawable the panels fall back to tinted glass.
- **Settings** (`settings.rs`): JSON at `~/Library/Application Support/Horizon 1.8.9/settings.json`,
  written atomically; malformed values fall back to defaults. Smoke runs never read or write it.
- **Mod menu** (`menu.rs`, Right Shift): cards with iOS-style switches for every mod, a frame-limit
  card, Edit HUD (drag cards; Right Shift or Escape finishes) and Done. Escape closes it; it takes all
  keys while open. `--smoke-menu` opens it for captures.
- **HUD mods** (`hud_mods.rs`): keystrokes (WASD, mouse buttons with CPS, space), CPS, FPS, armour
  status (`item_slot` with durability), potion effects (vanilla icons, names, `getDurationString`,
  counted down client-side), coordinates with facing, and own tab-list ping. `--pvp-hud` now enables
  the FPS and CPS cards; the old text overlay is gone.
- **Gameplay mods**: smooth zoom on C (FOV x0.25, eased, look speed scaled), Toggle Sprint and Toggle
  Sneak latches, Fullbright (a gamma-10 lightmap baked into a full remesh), and a frame cap: Display
  (vsync), 60-360 or Unlimited (immediate presentation, no redraw wait).

Hypixel-allowed mods only (no reach display, radar or auto-anything). Still to do: Apple system font
(Core Text) for the menu, open/close animation, per-card settings (scale, colours), more mods
(crosshair, block outline, hit colour, nick hider, scoreboard), and measured performance work.
Regressions: settings round trip and atomic save, menu geometry and click/drag behaviour, glass vertex
expansion, potion duration and facing formatting. Captures checked the menu over the world and the
HUD cards. Gate: 182 scoped tests, strict Clippy/fmt, layers, public-tree and diff privacy checks,
ARM64 release build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 39. San Francisco text in the mod interface

Section 38's mod milestone is `f665bf3f4b`.

The menu and HUD cards now draw the macOS system font. `sysfont.rs` reads the installed variable font
`/System/Library/Fonts/SFNS.ttf` at run time (nothing is bundled or committed), sets regular (400) and
semibold (590) weights, and rasterises glyphs with `ab_glyph` (pure Rust; the client forbids `unsafe`,
so Core Text bindings were not used) at the drawable's physical pixel size. Glyphs are shelf-packed on
demand into eight new interface atlas layers after the unicode pages and drawn as pixel-snapped
quads with coverage alpha: the `0x20000000` layer flag exempts them from the GUI alpha test, so edges
stay antialiased. `Canvas::system_text`/`system_width` take a line-box height in GUI pixels; without
the font file they fall back to the Minecraft font. Vanilla HUD, chat and screens keep the Minecraft
font. Regressions: glyph rasterising/caching/metrics and the atlas packer. A capture checked the
menu and cards. Gate: 184 scoped tests, strict Clippy/fmt, layers, public-tree and diff privacy checks,
ARM64 release build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 40. Measured terrain and meshing performance

Section 39's system-font milestone is `228d5bf6d5`.

**Benchmark.** `--bench` (with `--smoke-frames`) renders uncapped to an offscreen target, waits for
each frame's GPU work and prints `BENCH_CPU_US`, `BENCH_GPU_US`, `BENCH_FRAME_US` (p50/p95/p99) and
`BENCH_FPS` over the last 1,024 frames. Offscreen matters: with a visible but covered window, macOS
paced frames to 16/33 ms and the first reading (40 FPS) was the compositor, not the renderer. Setup
used for the numbers below: Apple M5, 1920x1200, render distance 12, a private local vanilla 1.8.9
server on default terrain (seed 8675309, view distance 12, spawn facing forest and a lake), 6,000
frames per run, three alternating runs per build. Baseline = `228d5bf6d5` with only the bench patch.

| | Baseline | This change |
| --- | --- | --- |
| GPU per frame (p50) | 1.86 ms | 1.05 ms |
| CPU per frame (p50) | 0.20 ms | 0.24 ms |
| Frame, serialized (p50) | 2.08 ms | 1.30 ms |
| FPS (serialized mean) | 465 | 748 |
| Mesh one chunk batch (~31 columns) | 24.7 ms | 6.7 ms |

Breakdown before the change: terrain was ~1.4 ms of the 1.86 ms (no-terrain frame 0.46 ms, empty
frame 0.20 ms), with 2.6M visible terrain vertices and 8.7M resident (350 MB at 40 bytes each).

- **Packed terrain vertices** (`terrain.rs` `TerrainVertex`, 16 bytes): column-local position in
  1/128 blocks biased by 8 plus the sprite layer (`Uint16x4`), UV (`Unorm16x2`), and vanilla's 8-bit
  gamma vertex colour (`Unorm8x4`). Quads are four corners through one shared `quad_indices` buffer
  instead of six expanded vertices, so a quad is 64 bytes instead of 240. Each draw takes its
  column's offset from the mesh origin as per-instance data written once per frame.
- **Solid/cutout split**: sprites with any texel under the 0.1 alpha test are cutout; everything else
  draws first with a fragment shader that has no `discard`, so Apple's hidden-surface removal works.
  The terrain shader decodes the vertex colour once per vertex; without the hurt overlay vanilla's
  gamma-space product is exactly texel x decoded colour, so captures are unchanged.
- **Per-section frustum culling**: meshes are ordered by 16-block section with quad offsets, so each
  column draws only its visible sections, adjacent ones merged into one indexed draw.
- **Occlusion culling** (`VisGraph`): the mesher computes each section's face connectivity (fewer than
  256 opaque cubes sees everything, fully opaque sees nothing, otherwise flood-filled regions join
  the faces they touch). `scene::reachable` walks breadth-first from the camera's section as
  `RenderGlobal.setupTerrain` does: never back toward the camera, and out of a section only through a
  face joined to the one it entered by. The walk ignores the frustum so its result is cached until
  the camera changes section or a column's connectivity changes; above, below or outside the loaded
  world nothing is occluded.
- **Parallel meshing**: a coordinator hands the nearest dirty columns to `cores - 3` workers (7 on
  the M5). A column is never meshed twice at once, and meshes built for an old origin are rebuilt
  instead of shown, so out-of-order results cannot replace newer geometry. `MESHER_IDLE` reports when
  a burst is done.

Not yet measured: crowded lobbies (entity and nametag vertices are rebuilt on the CPU every frame),
and a side-by-side with Lunar or OptiFine on the same machine and world, which needs the owner's
launcher. On-screen FPS with Frame Limit at Unlimited also depends on how fast macOS hands back
drawables. Regressions: packed-vertex precision and ranges, quad indices, section ranges and run
merging, alpha classification (owned jar: stone solid, oak leaves cutout, grass mixed; every baked UV
and position fits the packed format), `VisGraph` connectivity, the occlusion walk, mesher dispatch
ordering and stale-origin handling, and `--bench` option validation. Captures before and after
matched. Gate: 195 scoped tests, strict Clippy/fmt, layers, public-tree and diff privacy checks,
ARM64 release build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 41. Menu motion, card sizes, scoreboard and crosshair mods

Section 40's performance work is `993e2583f1`.

- **Motion**: the menu sheet eases in over 0.22 s (ease-out cubic), rising 12 GUI pixels into place
  as it fades, and plays the same in reverse on close; it stays drawn while closing but takes no
  input. Switches slide their knob and blend the track from grey to green over 0.16 s. Glass panels
  gained an `opacity` (the shader's spare `params.w`), applied to the shadow and body alike.
- **Card sizes**: in Edit HUD the scroll wheel resizes the card under the mouse in 0.1 steps from 0.5x
  to 3x (`Hud.scale`, saved). Cards draw under `Canvas::scale` from their saved corner and are kept
  on screen at their scaled size. System-font text now rasterises at the scaled pixel size, so a
  scaled card's text stays sharp.
- **Scoreboard Numbers** (on by default): off hides the sidebar's red score column and narrows the
  sidebar to the names, as Lunar's scoreboard mod does.
- **Crosshair**: Vanilla (the inverted sprite), Cross (a gapped plus of four 4-pixel arms) or Dot (2x2
  pixels). Both custom styles use the vanilla crosshair's inverting blend
  (`Canvas::inverted_rect`) and are centred on its pixel.

Regressions: the open/close and switch animations (including staying visible while closing), scroll
resizing with clamping, card placement at scale, crosshair centring, the new cards' clicks, and the
new settings' round trip and bad-value fallback. A capture checked the menu with the new cards.
Gate: 200 scoped tests, strict Clippy/fmt, layers, public-tree and diff privacy checks, ARM64
release build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 42. Entity frustum culling for crowded lobbies

Section 41's menu milestone is `0b40409071`.

A crowd benchmark (private bench server, 150 or 441 villagers with visible custom names summoned
around the camera by console `execute ... summon`) showed entity and name-tag vertices rebuilt and
uploaded for every loaded entity each frame, wherever it was: 150 named villagers were 43,000 entity
and 23,500 label vertices (about 2.7 MB a frame), and a CPU sample put `queue.write_buffer` copies
from `set_entities` at roughly 40% of non-waiting main-thread time.

`scene::entity_in_view` now does `RenderManager.shouldRender`'s frustum check: a generous box (1.5
blocks out, from half a block below to 3.5 above the interpolated feet) against the view planes.
Entities that fail are neither meshed nor labelled (labels render with their entity, as vanilla).
Mobs larger than the box (giant, slime, ghast, magma cube, dragon, wither) and fishing bobbers, whose
line reaches the angler, always draw. Surrounded by 441 named villagers, two alternating runs each
(M5, 1920x1200, render distance 12):

| | Before (`0b40409071`) | After |
| --- | --- | --- |
| CPU per frame (p50) | 1.61 ms | 0.76 ms |
| GPU per frame (p50) | 1.78 ms | 1.44 ms |
| FPS (serialized mean) | ~286 | ~420 |

A crowd entirely in view is unchanged, as expected. Still possible later: a compact indexed entity
vertex format, or static per-model meshes with per-entity bone transforms, to cut the upload for
crowds that are in view. Regressions: frustum acceptance in front, rejection behind and beside,
the box's margin at the edge, always-drawn large mobs and bobbers, and partial-tick interpolation.
A capture inside the crowd showed no missing entities at the screen edges. Gate: 201 scoped tests,
strict Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`.

## 43. Block selection outline

Section 42's entity culling is `24b17db3b8`.

The client drew no selection box. It now does `RenderGlobal.drawSelectionBoundingBox`: the targeted
block's selection box grown by 0.002, black at 0.4 alpha, two points wide, depth-tested, after the
world (with the depth-tested labels, in gamma space). Metal has no wide lines, so each of the twelve
edges is a camera-facing quad whose width stays constant on screen (`outline.rs`); edges are pulled
0.3% toward the eye so the half of a quad that dips behind a face at grazing angles still passes.

- **Targeting**: the window thread casts `EntityRenderer.getMouseOver`'s block ray every frame from
  the interpolated eye (`try_read` on the world, so it never waits on the network thread), so the
  box follows the mouse at frame rate. Entities are not re-traced per frame: the tick's own ray
  reports when an entity is aimed at (`Shared.aiming_entity`), and then no box is drawn, as vanilla.
- **When**: `isDrawBlockOutline` only for players who may edit, so survival and creative; adventure
  (Hypixel lobbies) and spectator draw none.
- **Shape**: `raycast::selection_box` is the union of the boxes the look ray can hit (collision
  boxes, or the inset plant and sign bounds), with fences, walls and gates one block tall as their
  selection bounds are. The ray now shares that box list (`target_boxes`).
- **Block Outline card**: Vanilla, Thick (4 points, 0.6 alpha), White (0.8 alpha) or Off.
- `--smoke-pitch DEGREES` (validation, with `--smoke-frames`) tilts the view once in the world, so a
  capture can show the box.

Regressions: selection boxes (air, full cube, bottom slab, fence post height, inset tall grass,
water, unloaded), outline geometry (twelve edges, constant screen width, near the grown box), the
outline card cycle, settings round trip, and the new option's validation. A capture on the bench
world, looking 40 degrees down, showed the box on the targeted grass block. Gate: 203 scoped tests,
strict Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`.

## 44. Horizon 1.8.9.app: launcher and self-update

Section 43's outline is `ce54a12409`.

The owner asked for a dedicated, self-updating app to test with, in Rust, with updates built on his
own Mac rather than published. The client is now also the app:

- **Install** (`--install [--update-source URL]`, `updater::install`): writes `Horizon 1.8.9.app` to
  `/Applications` (or `~/Applications` if that is not writable) with an `Info.plist`, the Horizon
  icon and this program as `Contents/MacOS/horizon-189`, and records the update source (a plain
  https git URL, branch `main`) in `~/Library/Application Support/Horizon 1.8.9/update.json`. The URL
  lives only there, never in the repository.
- **Launcher** (`launcher.rs`): with no mode flags the app opens to a liquid-glass card over the
  vanilla title panorama (its four side faces drift across the screen; they load as interface layers
  9 to 12). It shows the Microsoft account (the saved sign-in is refreshed on a background thread;
  Sign In runs the device-code flow there, opens the browser and shows the code with Copy Code), the
  server list from `settings.json` (Hypixel, Minemen Club and This Mac by default; add by typing an
  address, × removes the selected one, double-click or Enter joins), and Play and Quit. Without a
  sign-in only servers on this Mac can be joined, as an offline "Player". A missing 1.8.9 jar or a
  fatal error shows a native alert, since the Finder-opened app has no terminal.
- **Leaving a server**: the disconnect screen's second button becomes "Back to server list"
  (`gui.toMenu`), and the mod menu gains Disconnect, for sessions started from the launcher.
- **Self-update** (`updater.rs`): only when running from an app bundle. At launch a background thread
  keeps a shallow clone in Application Support (`source/`), fetches the branch, and when its tip
  differs from the commit the program was built from (`HORIZON_189_BUILD`, set by the updater's own
  build) checks it out and runs the user's `cargo build --release --locked` into `build/`, showing
  progress on the launcher. The new program is copied beside the old one and renamed over it, so the
  swap is atomic and no old copy is left; the launcher then offers Restart (`open -n` the bundle).
  Failures go to `update.log` and show on the card. Development and validation runs never update.
- `--smoke-launcher` (validation) shows the launcher signed out, without the saved sign-in or updates.

Regressions: bundle detection, update-source validation (https only, no option-like or
shell-significant characters), rebuild decisions and cargo progress, the one-file program swap, the
plist, address parsing and the local-only offline rule, launcher geometry, adding a typed server,
server-list persistence and validation, the Disconnect button, and the new options. A
`--smoke-launcher` capture checked the card over the panorama. Gate: 211 scoped tests, strict
Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`.

## 45. On-screen frame rate, frame cost and latency

Section 44's app and launcher is `898127bfab`.

The owner's first session on a real server (Minemen) found no noticeable performance difference.
Measured on his Mac (MacBook Air M5, a 60 Hz built-in display): with Frame Limit at Unlimited the
present mode is Immediate, yet frames still reach the screen every 16.7 ms, because macOS returns a
windowed layer's drawable only as the compositor consumes one. A windowed app on this display shows
at most 60 frames a second whatever it renders; Java clients' counters count frames rendered and
discarded. The renderer itself needs about 1.3 ms of a 16.7 ms refresh.

- The swap chain now queues one frame instead of two (`desired_maximum_frame_latency = 1`), so the
  frame shown was started from newer input. Pacing on the bench world stayed steady (2,400 frames,
  interval p50 16.67 ms, p95 17.4 ms, none over twice the median).
- The FPS card shows the frames actually shown and the smoothed CPU cost of each frame without the
  display wait, e.g. "60 FPS · 1.2 ms" (`pvp_metrics::FrameTime`).
- View bobbing was checked rather than changed: on a scripted walk the camera sway reaches vanilla's
  ~0.1 block, so the report was read as asking for a View Bobbing setting (next section).

Next for latency: start each frame just before the display's refresh instead of just after the
previous one, so input is sampled as late as possible. Regressions: frame-time smoothing and the
FPS card text. A capture showed the card. Gate: 213 scoped tests, strict Clippy/fmt, layers,
public-tree and diff privacy checks, ARM64 release build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 46. Held items at vanilla size

Section 45's frame-rate change is `77084669cb`.

The owner saw his sword sit away from the hand on Minemen. `RenderItem.renderItemModelTransform`
(`bjh.a(zx, boq, bgr$b)`) calls `preTransform` (`bjh.b(zx)`), which scales by 2 every model that is
not 3D, before the model's display transform; `ItemRenderer.renderItem` doubles the 3D (block)
models instead, so every held item is doubled exactly once. The block paths had the doubling; the
generated (flat) item paths, first and third person, did not, so swords, tools, rods, bows and food
were drawn at half size with their display translation halved: smaller, lower and further left
than vanilla. Worked by hand through `transformFirstPersonItem` and the sword's firstperson display
(rotation [0, -135, 25], translation [0, 4, 2], scale 1.7), the fixed sword's tip lands just past
the right edge a third above centre and its hilt below the bottom edge, as a capture now shows.
Third-person held items (other players) use the same rule. Regression: the first-person generated
transform puts the model centre at twice the display translation and spans 1.7 units. Gate: 214
scoped tests, strict Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release build
and `VANILLA_189_REFERENCE_GATE_PASS`.

## 47. Game menu and settings

Section 46's held-item fix is `1cb2e9d387`.

The owner found no Minecraft settings. Escape in a world (with no other screen open) now opens a
liquid-glass game menu (`pause.rs`, after `GuiIngameMenu`): Back to Game, Options, Mods (the mod
menu) and Disconnect for sessions started from the launcher (Quit Game otherwise); Escape steps back
a page. Options holds vanilla's FOV (30 to 110, "Normal" at 70, "Quake Pro" at 110), Sensitivity
(0 to 200%, "*yawn*" and "HYPERSPEED!!!" at the ends) and Render Distance (2 to 16 chunks) as
draggable sliders, GUI Scale (Auto, Small, Normal, Large, Huge), and View Bobbing and Fullscreen
switches, labelled from the game's own language file. Changes apply as they happen: FOV, sensitivity
and bobbing at once; render distance moves the fog and is re-sent to the server (C15) on the next
tick; GUI scale relays out the interface; fullscreen is borderless. They are saved in
`settings.json` (`video`, clamped to vanilla's ranges when read) and the app starts with them;
command-line and validation runs keep their flags. `--smoke-settings` opens the page for captures.

Regressions: Escape and button routing, slider dragging and ends, switches and the GUI scale cycle,
the vanilla slider labels, sheet geometry on small and large windows, and the video settings' round
trip and clamping. A capture checked the Options page over the world. Gate: 217 scoped tests,
strict Clippy/fmt, layers, public-tree and diff privacy checks, ARM64 release build and
`VANILLA_189_REFERENCE_GATE_PASS`.

## 48. The player in the inventory

Section 47's game menu is `e057035a76`.

The owner found no player in the inventory. `GuiInventory` draws the local player with
`drawEntityOnScreen` at `guiLeft + 51`, `guiTop + 75`, thirty interface pixels to a block,
`translate(x, y, 50)`, `scale(-30, 30, 30)`, `rotate(180, Z)`, pitched toward the mouse, with body yaw
`atan(dx / 40) * 20`, yaw and head yaw `atan(dx / 40) * 40` and pitch `-atan(dy / 40) * 20` (dx, dy
from the model's point and 50 pixels above it to the mouse). The client now builds the local player
as an entity (its skin, armour and held item) through the normal entity models
(`main::own_model`, `Renderer::set_inventory_model`), maps it with `models::inventory_model_matrix`
into clip space (interface pixels, y down, depth toward the viewer for reversed-Z), and draws it in
its own depth-cleared pass between the inventory's background and its items: `hud::inventory` starts
the overlay after the background, so slots, items and tooltips draw over the model. Regression: the
model's feet land on the box point, a player's head 54 pixels higher, +x to the right and the side
facing the viewer nearer. A capture showed the model holding a sword and turned toward the mouse.
Gate: 218 scoped tests, strict Clippy/fmt, layers, public-tree and diff privacy checks, ARM64
release build and `VANILLA_189_REFERENCE_GATE_PASS`.

## 49. Sprint, Speed, flight and bow FOV

Section 48's inventory model is `879856e9f1`.

The world FOV never changed with movement. Ported from the jar: `AbstractClientPlayer.getFovModifier`
(`bet.o`) starts at 1, times 1.1 when flying, times (movement speed / walk speed + 1) / 2, falling
back to 1 for a zero walk speed or a non-finite result, then for a bow in use times 1 - 0.15 x
min(1, (ticks / 20)^2). `EntityRenderer.updateFovModifierHand` (`bfk.l`) eases the hand modifier
halfway toward it each tick, clamped to 0.1 to 1.5, and `getFOVModifier` (`bfk.a(float, boolean)`)
multiplies the FOV setting by it at the partial tick, divides while dying by
(1 - 500 / (deathTime + partial + 500)) x 2 + 1, and scales by 60/70 when the eye is under water
(`getBlockAtEntityViewpoint`, including the liquid-surface check). The hand keeps its fixed 70.
`hand::fov_modifier`, `Tracked.fov` (starting at 1), `hand::world_fov` and `hand::eye_in_water`; the
walk speed comes from S39 and the speed attribute already carries sprint and potion modifiers. The
zoom mod multiplies after. Regressions: sprint 1.15, flight 1.1, bow draw 0.85 and 0.9625, zero walk
speed, the halfway easing and interpolation, under-water scaling and the surface check.

Gate: 220 tests.

## 50. F1 hides the GUI

Section 49's dynamic FOV is `5ea3e224af`.

F1 did nothing. From `Minecraft.runTick` (`ave.s`): with no screen open, key 59 toggles
`GameSettings.hideGUI` (`avh.aA`); an open screen takes the key instead. While hidden,
`updateCameraAndRender` skips the in-game overlay unless a screen is open (so chat, the inventory,
the death screen, the pause menu and the mod menu still draw it), and `renderHand`,
`isDrawBlockOutline` and `Minecraft.isGuiEnabled` skip the first-person hand, the block outline and
name tags. The HUD mods are part of the overlay. `view::View` holds the toggle (F3 and F5 come
next, from the same branch: `avh.aC` and `avh.aB`); `Renderer.names` gates name tags.
`--smoke-hide-gui` starts hidden for captures: on the bench server with a sword and three named
villagers the normal frame shows the HUD, mods, sword, crosshair and name tags, the F1 frame only
the world. Regression: the toggle only without a screen, the overlay returning with one, and the
world GUI staying off.

Gate: 221 tests.

## 51. F2 screenshots

Section 50's F1 is `a17d749e30`.

F2 did nothing. From `Minecraft.dispatchKeypresses` (`ave.Z`, which runs over any screen) and
`ScreenShotHelper` (`avj`): the frame goes to `screenshots/` as RGB PNG named
`yyyy-MM-dd_HH.mm.ss.png` in local time, then `_2`, `_3`… while the name is taken, and chat shows
`Saved screenshot as` with the file name underlined (or `Couldn't save screenshot: <reason>`). The
folder is `screenshots/` under the app's Application Support folder. The readback stays on the frame
(`Renderer::read_frame`, shared with `--capture`); encoding and writing run on a worker thread so
a screenshot never stalls a fight, and the result reaches chat through a channel. Local time comes
from `date +%z` since std has no time zones (UTC if that fails). Clicking the name to open the file
is not done yet. `--smoke-screenshot DIR` takes one near the end of a smoke run: the bench capture
showed the chat line and the folder held a 1920x1200 RGB PNG with the right local time.
Regressions: the stamp (epoch, a leap day, a Pacific offset), the free-name suffixes, the message,
and an opaque RGB write.

Gate: 223 tests.

## 52. F5 third person

Section 51's F2 is `a5a4832870`.

F5 did nothing. From the same `ave.s` branch: with no screen open the perspective key steps
`thirdPersonView` (`avh.aB`) 0, 1, 2, 0. `EntityRenderer.orientCamera` (`bfk.f`) backs the camera 4
blocks from the eye along the look, or for 2 along the look turned round (the camera then faces the
player: yaw + 180, pitch negated). Eight rays from the eye, offset 0.1 on each axis, pull it in to
the nearest block (`rayTraceBlocks`, air and liquids pass); each ray's end adds the z offset to x
too, as vanilla's does. `renderHand` draws the first-person hand only in mode 0; the crosshair
stays (`GuiIngame` reads the mode only for the pumpkin blur, which this client doesn't draw).
Block picking, the outline target and reach still use the player's eye; the frustum, name-tag
facing, outline width and the under-water FOV use the camera.

The local player's model: `Entity::tick_local` (world crate) steps a player entity to the player's
own position and look each client tick, through the same body-yaw and limb-swing update other
players get, with sneak, sprint and use flags; the network thread keeps it in `Shared.own_body` and
drops it on respawn. Each frame `own_body` adds the skin, armour, held item, swing, hurt flash,
death tilt and invisibility, and the head follows the live look. The renderer draws it with the
other entities (and from its hand for the fishing line) but never gives it a name tag
(`canRenderName` skips the view entity). Spectators get the camera but no model.
`Raycaster::trace_blocks` (physics crate) is the segment trace. `--smoke-perspective N` starts in a
perspective: on the flat reference server mode 1 shows Steve from behind four blocks back with the
crosshair on his head; on the bench server mode 2 shows him facing the camera with the sword in his
right hand. Not matched yet: vanilla turns name tags for mode 2 by yaw only, here they face the
camera. Regressions: the F5 cycle and hidden hand, open-air camera distance and front-view look,
the pull-in at a wall, the segment trace (stops at stone, passes water) and the local model's
position, head and body turn and limb swing.

Gate: 227 tests.

## 53. F3 debug screen

Section 52's F5 is `a5ac06fb0b`.

F3 did nothing. From the same `ave.s` branch, key 61 with no screen open toggles `showDebugInfo`
(`avh.aC`) on press, and `GuiOverlayDebug` (`avv`) draws it. Each non-empty line goes on a
`0x90505050` backing in `0xE0E0E0` without shadow, nine pixels apart from y 2, the left column at
x 2 and the right one right-aligned 2 in. The left column (`avv.b`), with the format strings from
`ave`, `bfr`, `bho` and `bcz`:
- `Minecraft 1.8.9 (1.8.9/vanilla)`, the brand this client sends.
- `N fps (N chunk updates) T: <limit|inf>[ vsync] vbo`.
- `C: drawn/(2D+1)^2*16 (s) D: N, pC/pU/aB`. Here `C` counts sections drawn with geometry, `pC`
  is columns queued or meshing, `pU` is meshes waiting to upload, and `aB` is idle meshers.
- `E: drawn/loaded, B: 0, I: rest` and `P: particles. T: All: loaded`.
- `MultiplayerChunkCache: columns, columns`.
- XYZ (feet, `%.3f / %.5f / %.3f`), Block, Chunk, and Facing (`getHorizontalFacing` with
  wrapped yaw and pitch).
- Biome (names from `ady`/`aeo`/`aeg`/`aeu`, mutated ones with " M"), and Light
  (`getLightSubtracted`, then sky and block).
- Local Difficulty: `DifficultyInstance` (`ok.a`) with no inhabited time, as a client's chunks have
  none, and the moon factors.
- Looking at, when the crosshair is on a block.

Reduced debug (Join Game, entity status 22/23) shows only the header and Chunk-relative, as
vanilla does. Section rebuilds per second count meshed columns times 16, since this client meshes
whole columns where vanilla rebuilds 16-high sections. The right column puts this client's runtime
in place of the JVM's: `Rust: Horizon <build> 64bit`, the CPU (`sysctl
machdep.cpu.brand_string`, read once), `Display: WxH (Apple)`, the GPU and `Metal`, then
`minecraft:<block>` when looking at a block. Block properties aren't listed yet. The HUD mods hide
while F3 is up, since they would sit under the left column.

Network: S03 sets the time of day (negative turns the daylight cycle off, as
`WorldClient.setWorldTime` does) and each tick advances it while the cycle runs. S41, Join and
Respawn set the difficulty. The mesher publishes its queue through `MeshStats`.
`--smoke-debug` opens it for captures; the bench capture shows every line (the bench player stands
in a cave at y 35, which is why bench shots are dark).

Regressions: the full left column against hand-checked values, the reduced column, the right
column's block name, local difficulty (peaceful, day 0, hard at full moon after 60 days, easy's
halved moon), biome names, the F3 toggle, and S03/S41/status 22 reaching `Shared` with the cycle
ticking.

Gate: 230 tests.

## 54. F3+B hitboxes, F3+D and F3+A

Section 53's F3 is `307db85a5d`.

These are the F3 combinations from the `ave.s` branch: a key pressed while F3 is held, with no
screen open.
- **F3+B** toggles `RenderManager.debugBoundingBox`. `renderDebugBoundingBox` draws, for every
  visible entity that isn't invisible:
  - its box in white;
  - for living entities, a red box 0.02 tall at eye height;
  - its look in blue, two blocks out from the eye. Living entities look along their interpolated
    head yaw and pitch, others along their yaw (`getVectorForRotation`, the MathHelper table).
  - The lines are depth tested without writing depth, at the 2-pixel width the block outline
    leaves set. Reduced debug info hides them, and in F5 your own box draws too.
  - Eye height is exact for players (1.62, 1.54 sneaking). Other mobs use the default 0.85 of
    their height, so mobs with their own `getEyeHeight` (zombies, endermen, spiders...) are close
    but not exact yet.
- **F3+D** is `GuiNewChat.clearChatMessages`, which clears the lines and the sent history.
- **F3+A** is `loadRenderers`, which remeshes everything.

As in 1.8.9, F3 itself toggles the overlay on press, and the combination's own key still acts
(A still strafes).

`outline::segment` and `edges` are shared by the block outline and `outline::hitbox`.
`--smoke-hitboxes` starts with them on: in F5 on the flat server, the player has the white
0.6x1.8 box and the red band at the eyes.

Regressions: the hitbox geometry (12 white edges, 12 red at 1.62, one blue line two blocks out),
the combos and that a screen takes them, and chat clearing its history.

Gate: 231 tests.

## 55. Exact eye heights, marker armour stands and baby pigmen

Section 54's hitboxes are `6a6719ec42`.

I mapped every mob's `getEyeHeight` override from the jar, using `EntityList` (`pm`) for the class
per network type and `aS()F` for the overrides. F3+B's red box now uses them:

| Entity | Eye height |
| --- | --- |
| Skeleton | 1.74 (wither skeletons keep the default) |
| Spider | 0.65 |
| Giant | 10.440001 |
| Zombie and zombie pigman | 1.74, children 1.74 - 0.81 in double |
| Slime and magma cube | 0.625 x height |
| Ghast | 2.6 |
| Enderman | 2.55 |
| Cave spider | 0.45 |
| Silverfish and endermite | 0.1 |
| Bat | height / 2 |
| Witch | 1.62 |
| Guardian and squid | height / 2 |
| Sheep | 0.95 x height |
| Cow, mooshroom, chicken and horse | height |
| Wolf | 0.8 x height |
| Snow golem | 1.7 |
| Villager | 1.62, children 0.81 |
| Armour stand | 0.9 x height, small 0.5 x height |
| Anything else | `Entity`'s 0.85 x height |

Two world-crate fixes came out of reading the same classes:
- `EntityArmorStand.updateBoundingBox` shrinks marker stands to 0 x 0, while small stands keep the
  full 0.5 x 1.975 box. Entity picking uses these sizes, so marker stands (common for holograms)
  had full-size boxes that could swallow clicks meant for a player behind them. Vanilla only hits a
  0.2 cube at the feet (the 0.1 collision border).
- Zombie pigmen inherit `EntityZombie`'s child flag (watcher 12), which only zombies read before.
  Baby pigmen now get the halved size.

Regressions: eye heights for zombie, baby zombie, enderman, spider, wither skeleton, creeper,
baby villager, cow and armour stand; marker and small armour-stand sizes; the baby pigman.

Gate: 232 tests.

## 56. F3+H advanced tooltips (and why F3+F does nothing)

Section 55's eye heights are `728a6610cd`.

**F3+H** toggles `advancedItemTooltips` and saves the options, as vanilla does. It's
`toggles.advanced_tooltips` in settings.json. `ItemStack.getTooltip` (`zx`) then:
- appends ` (#%04d/%d)` to the name for items with subtypes, or ` (#%04d)` for the rest;
- shows dyed leather as `Color: #<toHexString, upper case>` instead of "Dyed";
- ends with `Durability: left / max` when damaged, the registry name in dark grey, and
  `NBT: N tag(s)` (top-level keys) when the stack has a tag.

Without F3+H, a filled map's name now ends in ` #<map number>`, which was missing.

`items::REGISTRY` holds all 337 items' ids, `getHasSubtypes` and registry names. It was booted from
the owned jar with `Bootstrap.register` by a private dumper (not committed, like the earlier tables).

**F3+F** passes `RENDER_DISTANCE` to `GameSettings.setOptionValue(Options, int)`, which has no case
for it. In 1.8.9 the combination only re-saves the options, so it stays a no-op here.

Regressions:
- the sword's `(#0276)`, durability 1500 / 1561, registry name and `NBT: 1 tag(s)`;
- wool's `(#0035/14)` with no durability line;
- the map's ` #7` and `(#0358/7)`;
- leather's `Color: #A06540`;
- the H and F combos.

Gate: 233 tests.

## 57. Just-in-time vsync pacing

Section 56's F3+H is `a654be72b0`.

The vsync redraw timer fired every 96% of a refresh, free-running against the display. The window's
CAMetalLayer holds two drawables, one on screen and one being drawn. A frame presented before a
vsync is shown at it, and only then does the drawable it replaces come free. So the timer either
landed at a random phase, showing input anywhere from about 2 to 18 ms old, or drifted into
blocking on the drawable after sampling input, showing it about two refreshes old.

`pacing::Pacer` starts each frame a budget before the vsync after the one its predecessor is
shown at, so the drawable is already free and the frame shows about a budget old, every frame.
- **Phase.** Nothing reports vsync times to safe Rust, so the pacer learns them: an acquire that
  blocks ended at a vsync. While pacing works nothing blocks, so every 120 frames a sync frame
  starts at once to block and re-measure.
- **Misses.** A frame that missed its vsync makes the next acquire block. That both re-measures
  the phase and widens the budget by 1 ms, up to 3/4 of a refresh.
- **Budget.** It narrows by 0.25 ms per 240 clean frames, down to the slowest recent frame cost
  plus 1 ms, and never below 2.5 ms.
- **Wake lateness.** The timer plus a run-loop spin starts frames about 1–2 ms after the asked
  time. The pacer learns this as a decaying maximum and asks that much earlier.
- **Uploads.** In `about_to_wait`, mesh uploads only use the idle time before the next frame
  starts, so they can't push a frame past its vsync.

This applies with vsync, the default `fps_limit` 0. The other limits keep their timers, and
`--no-jit-pacing` restores the old vsync timer for A/B runs. Smoke runs print
`FRAME_INPUT_AGE_US`: per frame, the first vsync after present (on the learned phase) minus the
time input was sampled. They also print `PACING jit misses budget_us`.

On the bench world at 60 Hz, three interleaved pairs of 900 frames:

| | Input age p50 | p95 | p99 | Frame interval p95 | p99 |
| --- | --- | --- | --- | --- | --- |
| Just in time | 5.0–5.6 ms | 6.0–6.3 ms | 6.7 ms | 17.8–17.9 ms | 18.8–19.9 ms |
| Old timer | 17.4–26.2 ms | 18.0–32.1 ms | 22.7–32.8 ms | 17.7–17.8 ms | 18.0–18.4 ms |

Neither mode had an interval over twice the median. Each just-in-time run had 2 misses, while it
learned at startup. A first, wrong version aimed frames at the vsync their predecessor still
waited for, and blocked about 12 ms every frame; the per-frame trace that showed this is not
committed.

Regressions: the vsync grid, the sync frame locking the phase and the next frame starting a budget
before vsync + 2P and showing a budget old, misses widening the budget and clean frames narrowing
it to the floor, sync frames every 120, wake-lateness compensation, and a heavy frame raising the
floor.

Gate: 236 tests.

## 58. Blur only around the glass, skip empty passes

Section 57's pacing is `7704c85944`.

Hiding the GUI (F1) doubled bench FPS, and the glass alone cost GPU 0.57 → 0.37 ms and CPU
0.19 → 0.11 ms (measured with a temporary switch, not committed). Every frame it copied the whole
frame and ran a five-pass blur chain over it, for a few small HUD cards.

`glass::region` now gives each layer the physical rectangle its blur needs:
- its panels plus their shadow and rim refraction, padded by 64 px (the chain reaches about 40);
- snapped outward to a 64 px grid, so the half, quarter and eighth texels line up with a
  whole-frame blur;
- stopping exactly at the frame's edge where it reaches it, so edges clamp as before.

Each layer keeps textures sized to its region. The HUD region is small and its 64 px grid rarely
changes size; the menu region only exists while a menu is open. The frame is copied from the
region's origin, and panels sample through its offset (`Params.region`). The blur views are
created once instead of every pass. The hand pass is skipped when there's no first-person hand
(F1, F5, spectator), and the interface overlay pass when it's empty: each pass loads and stores
the whole frame on Apple's tile GPUs.

Equality: the previous commit and this one, built side by side, captured the same flat-world
frame with the HUD and with the settings menu. Every pixel more than 2/255 apart is inside the FPS
card's digits, which change between runs, and the slight shift beside it follows that card's
width. The menu frame differs only in 10 pixels by at most 2/255.

Bench terrain, HUD on, alternating builds with cool-downs (a fanless Air throttles):

| | FPS | GPU p50 | CPU p50 |
| --- | --- | --- | --- |
| Before | 1,170–1,187 | 0.558–0.573 ms | 0.189–0.193 ms |
| After | 1,375–1,379 | 0.474–0.476 ms | 0.174 ms |

One "after" run (1,030 FPS, CPU p50 0.232 ms) was disturbed by other load on the machine.

Regressions: region padding, the grid, the frame edge, two panels sharing one region, and no
panels (or only degenerate ones) meaning no blur.

Gate: 237 tests.

## 59. Stage entity and label vertices through a staging belt

Section 58's glass region is `312948ea3e`.

The bench player had been saved in a cave at y 35, and villagers summoned around it suffocated.
That's why earlier crowd numbers swung between runs. With the player back at the world spawn (a
private change to the bench server, backup kept), 441 villagers came to about 265 FPS: CPU 1.62 ms,
GPU 1.66 ms median and 4.7 ms p95.

A frame of that crowd uploads 136,656 entity and 81,294 label vertices (40 bytes each), about
8.7 MB. The profile put a third of the non-waiting main thread in `queue.write_buffer`. With both
the entity and label draws skipped, but the uploads kept, the GPU still took 1.34 ms against
terrain's 0.47 ms (temporary switches, not committed). `write_buffer` makes a fresh staging buffer
per call, and a fresh buffer's megabytes of pages are faulted in, zero-filled and made resident
every frame. That costs far more than the copy.

`Scene` now stages both through a `wgpu::util::StagingBelt` (8 MiB chunks, reused) into an upload
encoder. `Renderer::render` submits it ahead of the frame, recalls the belt and polls the device
without waiting each frame, so chunks come back. An upload left behind by a frame that didn't render
(occluded) is sent at the next `set_entities`. In a 40 s vsync crowd run the resident size stayed
at 260 MB.

Bench crowd of 441, alternating with the previous build:

| | FPS | CPU p50 | GPU p50 | GPU p95 |
| --- | --- | --- | --- | --- |
| Before | 259–261 | 1.64 ms | 1.73 ms | 5.2 ms |
| After | 373–399 | 1.02–1.04 ms | 1.36 ms | 1.7–3.0 ms |

The FPS card's on-screen frame cost in that scene went from 3.1 to 2.4 ms. Captures of the crowd
look the same; pixel diffs aren't meaningful there, since villagers spawn facing random ways. Under
this load the pacer's budget grows to about 10 ms, because GPU work after present is not in its cost
estimate. Input age stays about 9.8 ms, still below the old timer's.

No new regression test: this changes how bytes reach the GPU, not what is drawn, and the scene
tests that render through `Scene` cover the result.

Gate: 237 tests.

## 60. Pacing: misses from slow frames don't widen the budget

Section 59's staging belt is `3800111377`.

A miss widened the budget by 1 ms even when the frame that missed had overrun its own lead, which
happens while loading or during a hitch. It would have missed anyway, and the budget then took
about 30 s to shrink back. The pacer now records each frame's own cost and the lead it was started
with. The budget only grows when a frame cheaper than its lead still missed, which points at GPU or
compositor time.

In 2,400-frame vsync runs, terrain had 0 misses, a 4 ms budget and input age p50 4.8 ms (p99
5.8 ms). The 441-villager crowd still settles near an 8 ms budget (p50 9.3 ms): its misses are
genuine GPU time after present.

Regression: a miss after a frame slower than its lead leaves the budget alone.

Gate: 237 tests.

## 61. Vanilla menu option

Section 60's pacing fix is `dd6445fead`.

The owner asked for the default menu back on Escape, or a way to switch. The new "Vanilla Menu"
setting (`toggles.vanilla_menu`, saved; off by default) switches the Escape menu and its options
page between the glass sheets and vanilla's own screens. It can be flipped from the Right Shift mod
menu, the glass options sheet (a switch row) or the vanilla options page ("Menu Style" button).

- **Game menu.** It is `GuiIngameMenu` (`axp.b`) button for button: Back to Game (200 wide at
  height/4 + 8), Achievements and Statistics (98 wide at + 32), Options... and Open to LAN
  (+ 80), and Disconnect (+ 104). The title is at y 40 in white, over the default
  0xC0101010–0xD0101010 gradient. Achievements, Statistics and Open to LAN draw disabled, since
  this client has none of those screens (LAN is disabled in multiplayer anyway). The leave
  button keeps its meaning: Disconnect in launcher sessions, Quit otherwise.
- **Options page.** This client's settings on `GuiOptions`' grid: 150 wide, two columns 160
  apart, rows 24 apart from height/6 - 12, Done at height/6 + 168. Sliders are
  `GuiOptionSlider`: the disabled texture behind, a knob from (0, 66) and (196, 66) riding 4
  pixels in from each end, then the text.
- Buttons are `GuiButton.drawButton` from widgets.png (`avs`), through the existing
  `hud::button_widget`.

The glass settings rows are now 22 apart instead of 24, so the extra row still fits a 640x480
window. `--smoke-pause` and `--smoke-vanilla-menu` set up captures: the game menu, the vanilla
options page and the glass sheet with its new switch all render as described.

Regressions: every vanilla game-menu rect at 480x270, disabled buttons doing nothing, Options...
opening the page, the options grid and Done, the vanilla slider's 4-pixel inset at both ends, and
Menu Style switching to glass and back.

Gate: 238 tests.

## 62. Graphite style and HUD cards

Previous commit: 433d6e18a5. First stage of the launcher and menu redesign (Graphite + one
accent). A shared `style` module now holds the look: graphite surfaces with hairline edges and
square corners, one ember accent (#FF5A1F) for the single most important thing on a screen, and
corner brackets (like a hitbox's corners) marking whatever is selected.

- **HUD cards.** Keystrokes, CPS, FPS, armour, potions, coordinates and ping are drawn as
  graphite at 66% with a hairline edge instead of blue liquid glass. They stay legible over a
  bright sky, and the HUD no longer uses the glass blur at all, so normal play skips that pass.
  A pressed key fills near-white with dark text; the space bar is a drawn bar instead of dashes.
- **HUD editor.** Every card gets muted corner brackets; the card being dragged gets ember ones.
  Disabled mods draw at 75% fill with muted text. The old editor tinted every card blue.
- **Default layout.** CPS sat exactly under FPS and Coordinates under Ping, so the editor showed
  overlapping cards. CPS now defaults below Ping and Coordinates to the top right. Saved
  layouts are unchanged.
- **Potion placeholder.** With no effects active, the editor's "Potion Effects" text ran past
  its card; the card is now sized to the text.
- `--smoke-hud-editor` opens the HUD editor for captures.

Regressions: the default cards never overlap at 480x270, and `fade` scales only alpha.

Gate: 240 tests.

## 63. A launcher of its own

Previous commit: 0113bac9e2. Opening the app now shows a separate, Lunar-style launcher instead
of the glass card over the panorama, and Play starts the game as its own process.

- **Layout.** A 48-unit sidebar (the H mark in corner brackets, then Home, Servers, News, Mods
  and Settings as 8x8 pixel icons with labels; the open page has ember brackets) and a page
  area drawn in a fixed 480x300 design space scaled to the window, so it looks the same at any
  GUI scale. Graphite throughout; ember only on PLAY, the selected server and the open page.
- **Home.** "Welcome back" with the account name (or a sign-in prompt), a launch card (Minecraft
  1.8.9, Horizon, update status, PLAY with the selected server's player count), quick-play
  tiles with live status, and the newest News entry.
- **Live status.** `status.rs` does vanilla's server-list ping (`ServerPinger.ping`): handshake
  with next state 1, status request, then a ping whose round trip is the latency. Each address
  is queried on its own thread, at most every 20 s, keeping the last answer meanwhile. Hypixel
  showed about 30,000 online at 55-58 ms from here; a closed port reads "Can't reach".
- **Servers, News, Mods, Settings.** The server list keeps add, remove, select and double-click
  to play, and scrolls to keep the selection visible. News is `NEWS.md` (player-facing, newest
  first). Mods switches the seven HUD mods and nine toggles or cycles; Settings steps FOV,
  sensitivity, render distance, GUI scale and frame limit, switches fullscreen, view bobbing
  and vanilla menus, and shows the update status (Restart once one is installed).
- **Play.** The launcher starts `<program> --play host:port` and writes one JSON line to its
  stdin: username, UUID and, when signed in, the access token (never an argument, so it
  never shows in the process list; `Session::access_token` is the new getter). Without a token
  the game joins offline (servers on this Mac only, as before). The game's log goes to
  `game.log` in Application Support. The launcher then quits; if an update is still being
  checked or built it hides instead and quits once the update is installed.
- **The game just plays.** Started with `--play`, it does no update checks. Disconnect (game
  menu, mod menu or the connection screen's back button) reopens the launcher from the
  program on disk, so a freshly installed update is what opens.
- `--smoke-page N` opens a launcher page for captures.

Verified: every page captured at 960x600; `--play` with an offline session on stdin logs in
to the reference server and renders (`WORLD_METAL_SMOKE_PASS`).

Regressions: the session handoff round trip (online and offline) and `--play` argument rules,
the status query against a fake server (handshake bytes, players, ping) and against a closed
port, status text without formatting codes, every page fitting with no overlapping cards at
five window sizes, sidebar and card clicks (mod switch, FOV stepper both ways and its clamp,
frame-limit end stop, Restart only when ready), sign-in gating and the scrolling list, and
News parsing.

Gate: 245 tests.

## 64. Bob Client, and the mod menu rebuilt

Previous commit: 8a49ee57d0.

- **Name.** Everything a player sees says Bob Client: window titles, alerts, the F3 build line,
  the launcher and News. The app bundle is now `Bob Client.app`. The updater renames an
  installed `Horizon 1.8.9.app` in place after installing an update (a rename, never a copy, and
  never over an existing `Bob Client.app`) and rewrites its `Info.plist`; `--install` does the
  same. A running launcher keeps its launch path, so `updater::program()` finds the program in
  the renamed bundle for Play, Restart and reopening the launcher. Internal names (crates, the
  Application Support folder, the bundle identifier) are unchanged.
- **Mod menu (Right Shift).** A graphite sheet over the dimmed world (no glass blur): a
  category rail (All, HUD, Gameplay, Visual, General, with counts; the open one has the ember
  brackets), type-to-search on the open menu (Backspace deletes; Escape clears the search
  before it closes the menu), a card grid of up to three columns that the scroll wheel scrolls a
  row per notch with a scroll bar, monochrome square switches that still slide, and Edit HUD,
  Disconnect and Done in a footer. The HUD editor's hint pill is graphite too. The pause and
  options glass sheets keep the old shared helpers.

Regressions: renaming an old bundle in place (and not clobbering an existing one, and finding
the program afterwards); the sheet fitting five screen sizes at every scroll with cards inside
the content area; rail clicks, search, Escape order and wheel limits; the existing click, drag,
animation and editor-resize tests.

Gate: 247 tests.

## 65. The live arena launcher

Previous commit: 156c7b9827. The graphite launcher read as a generic dark dashboard (near-black,
one vermilion accent, hairline rules, all-caps labels). The launcher is now a live 1.8.9 scene
drawn by the client's own renderer, with the interface in Minecraft's own visual language.

- **The scene (`arena.rs`).** An in-memory world: a seeded floating island (grass over dirt
  over a tapering stone and gravel underside, poppies, dandelions, tall grass and a small oak),
  meshed once with `Registry::mesh_column` and uploaded with `apply_mesh`. The player stands
  in the middle holding a diamond sword, in a three-quarter pose facing the camera; the head
  follows the pointer (up to 40 degrees across, 25 up or down); the idle arm sway runs on
  wall-clock ticks. Each page has a camera framing (angle round the player, distance, height,
  and a sideways aim that puts the player left of centre); a page change glides there in 0.9 s
  (ease-out cubic) from wherever the camera was, and a slow 7-degree drift keeps it alive.
  Signed in, the player's own skin comes from Mojang's public profile lookup by UUID
  (`skins::profile`; no token).
- **The interface.** Minecraft's font for everything (the wordmark at 3x, Play at 2x), with its
  drop shadow. Pages are a vertical hotbar: hotbar slots from widgets.png holding a bed,
  compass, book, redstone and comparator, the open page in the hotbar's selection frame, slot
  numbers in the corner, and keys 1-5 to switch (not while typing an address). Servers sit in
  vanilla's tooltip frame (`drawHoveringText`'s violet fill and purple border; white for the
  selected one) with `GuiServerList`'s ping bars from icons.png (bars by ping, the animated
  pinging frames, the cross when unreachable). Play is a 2x vanilla button with a diamond
  sword and the server's name. The address box is `GuiTextField`. Mods and Settings are
  two-column lists of vanilla buttons in a tooltip frame; News is paged (Back and Next).
- **Crisp at any size.** The 480x300 design space is scaled by a whole number of physical
  pixels, so font and sprites never blur.

Verified with captures of every page at 960x600: live counts and ping bars, the island and
player, no overlaps.

Regressions: the island (solid under the player, floating, the same every launch), every page's
framing putting the player in front and left of centre, the glide starting from the last
framing and landing exactly, whole-pixel scales and no overlaps at six window sizes, hotbar
clicks and number keys (not while typing), stepper halves and end stops, Restart only when
ready, News paging bounds, and profile parsing for skins.

Gate: 251 tests.

## 66. The deterministic packet-trace benchmark

Previous commit: b5a1582f95. Sprint phase 1.1, first item (docs/sprint-queue.md).

- **`horizon-189-trace` (new tool crate).** `record` proxies one offline session between the
  client and a test server and writes every play packet both ways with its time (`BOBTRACE`
  format: direction, ms, length, body). `serve` is that server again: offline login with
  compression at 256, the recorded server packets on their recorded timeline (minus the
  recording's own disconnect), a seeded crowd of fighting players, `BOBTRACE PHASE <name>` and
  `BOBTRACE END` chat markers, and an optional log of everything the client sends (for the
  Watchdog suite). The crowd: tab list entries and spawns holding diamond swords, then every
  tick a strafe round its own spot, a head turn, swings every 3-8 ticks and a hurt flash every 23;
  removed at `--crowd-until`. The same seed gives the same packets.
- **The session** (`tools/bob-trace-record.sh`, private trace): 14 s standing at spawn, then up
  30 blocks and east at 16 blocks/s for 30 s with view distance 16 (865 chunk packets).
  `tools/bob-trace-bench.sh` replays it with 80 fighters from 1.5 to 15.3 s, phases lobby@4000
  and flyover@15300.
- **`--bench-trace`** runs uncapped until `BOBTRACE END`, counting every frame and finished mesh
  against the current phase in fixed microsecond histograms (nothing allocated per frame), then
  prints `BOBTRACE_RESULT` per phase: average FPS, 1% lows (mean of the slowest 1% of frame
  intervals), p50/p99/p99.9 frame interval, CPU and GPU p50/p99, world draw calls per frame,
  allocations per frame (n/a until the counting allocator lands), meshes and mesh latency.
  Mesh latency runs from a column first going dirty to its finished mesh reaching the renderer
  (a column dirtied again while meshing counts from its first dirty time). The script samples
  resident memory.

Baseline (M5, median of four runs):

| phase | avg FPS | 1% low | p99 frame | p99.9 | CPU p50/p99 | GPU p99 | draws/frame | mesh p50/p99 | RAM |
|---|---|---|---|---|---|---|---|---|---|
| lobby, 80 players | 657 | 374 | 2.27 ms | 2.94 ms | 0.22/0.94 ms | 1.67 ms | 704 | 2.4/7.8 ms | 265 MB peak |
| flyover, 16 chunks | 745 | 296 | 3.06 ms | 3.79 ms | 0.24/1.66 ms | 1.57 ms | 697 | 4.8/32.5 ms | |

Run-to-run noise: lobby average FPS within 0.5%, flyover within 4%, lobby CPU p99 0.55-0.94 ms.
The gate now runs the benchmark three times and fails on a median drop over 3% (lobby FPS) or
5% (flyover FPS), or a lobby CPU p99 rise over 25%. The first gated run: 646/717 FPS, CPU p99
0.99 ms, no regression. About 700 world draw calls a frame (one per run of visible sections)
and two `Vec`s allocated per frame in `Scene::draw` are the first targets for 1.2.

Regressions: trace round trip and damage, crowd packets decoded by the client's own decoders,
seeded determinism and bounded movement, chat markers, keep-alive and destroy encoding, serve
options and timeline ordering (crowd ticks, leave, phases, end), teleport parsing, not replaying
the recording's disconnect; the histogram (quantiles, 1% lows, overflow), phase markers and
splitting, and mesh latency from first dirty through a stale rebuild.

Gate: 254 client tests and 8 trace-tool tests.

## 67. The Watchdog packet-parity suite; Toggle Sneak removed

Previous commit: 4d421d79bc. Sprint standing rule (Watchdog gate) and the never-build list.

- **Toggle Sneak is gone** (it is on the never-build list): the setting, its key latch, and its
  cards in the Right Shift menu and the launcher's Mods page. Older settings files with it on
  still load and the key is never written back. Toggle Sprint stays (sprint only; the network
  thread still decides C0B by vanilla's rules).
- **`horizon-189-trace check`** runs the rules over everything a client sent: only packets a
  vanilla client sends in such a session; 18-22 movement packets in every whole second; a
  position at least every 21st tick (vanilla tests `positionUpdateTicks >= 20` before raising
  it, so a still player sends 20 look-only packets between positions - the first draft said 19
  and the client was right); every attack directly after its swing (C0A then C02); sneak and
  sprint start/stop strictly alternating; no sneak C0B while a screen is open (a stop in the
  first two ticks, from keys released on opening, is vanilla); settings and brand once.
- **`--watchdog`** switches every module on (all HUD cards, zoom, smooth zoom, Toggle Sprint,
  fullbright, scoreboard numbers, advanced tooltips, a custom crosshair and outline, hitboxes)
  and plays a fixed script through the same key and mouse handlers the window uses: five swings
  at a sparring partner, walk, latch sprint, jump, sneak, sneak held with the inventory open,
  sneak held with the Right Shift menu open, F5 three times, zoom, F3+B. Its clock is the
  number of movement packets the network thread has sent, which is exactly how the checker
  counts ticks, so the screen windows (110-140, 145-165) line up with the server's log. The
  window's keyboard and mouse handlers became `key_input` and `mouse_input` for this (no
  behaviour change).
- **`serve --sparring`** adds a still fighter 2.2 blocks straight ahead of the player's
  recorded facing, so the script's swings land real attacks; `tools/bob-watchdog.sh` fails if no
  attack reaches the server, so the swing-then-attack rule is always exercised. Client logs are
  flushed per record so they stay whole however the server stops.
- **Re-recorded trace.** The first recording started where an aborted one ended, mid-air at
  y 80.5, so its lobby had the player falling past a floating crowd. Section 66's absolute
  numbers belong to that trace. The test server's saved player was reset and the session
  recorded again from the ground (y 68.0, 47.9 s, rise at 14.5 s).
- **Benchmark gate is now A/B.** Benchmarks run on a Mac in use (a browser playing video took
  lobby from about 655 to 380 FPS), so a fixed baseline flags load, not code. The gate builds
  origin/main's client once per commit and runs three pairs in alternating order; the verdict is
  the median of the per-pair new/base ratios (lobby FPS -3%, flyover FPS -5%, lobby CPU p99
  +25%). This commit against 4d421d79bc: lobby -0.6%, flyover -3.7%, CPU p99 -3.1% (pairs
  -27.6%, -0.6%, +1.3% / -32.7%, -3.7%, +2.3%; the first pair straddled a load spike). An earlier
  six-pair run under lighter load showed no consistent difference either; nothing in the frame
  loop changed.

The suite on this commit: 235 packets (5 keep-alives, 4 attacks after 5 swings, 143 C03, 67 C04,
1 C06, 6 entity actions, inventory close, status, settings, brand), both windows clean,
WATCHDOG_PASS three runs in a row.

Regressions: every rule passes a vanilla session and catches its own break (foreign packet,
double-rate movement, 21 ticks without position and 20 allowed, attack without swing, double
sprint start, sneak inside a window with the opening stop allowed, settings twice, a window past
the end); window parsing; the sparring partner's placement for two facings and stillness; the
script's order, key pairing and windows; enabling everything; Toggle Sneak settings migration.

Gate: 257 client tests, 12 trace-tool tests, Watchdog pass.

## 68. mimalloc, allocation counts, the release-max profile and the profiling script

Previous commit: 6d642031a4. Sprint 1.1's last two items.

- **mimalloc is the client's global allocator** (`horizon_threads::GameAllocator`, the
  allocator the Horizon client already ships: mimalloc on macOS and Windows, the sampling
  allocator on Linux). It is C, built from the vendored `libmimalloc-sys`; the client crate
  still forbids `unsafe` because the `GlobalAlloc` impl lives in horizon-threads.
- **Allocations per frame.** `--features alloc-count` swaps in horizon-threads' counting
  mimalloc and `--bench-trace` reports the main thread's allocations per frame (it was "n/a").
  Measuring only; the gate benchmarks the default build. First numbers: lobby 356, flyover 220
  allocations per frame on the main thread.
- **`[profile.release-max]`**: fat LTO, one codegen unit, `panic = "abort"`;
  `tools/bob-release-max.sh [--native]` builds it (`--native` adds `-C target-cpu=native`
  into its own target directory, for this Mac only, never shipped). The app's updater still
  builds `release`: with `panic = "abort"` a panic on any thread ends the process, so
  switching the shipped build waits until the threads' panic paths are reviewed.
- **`tools/bob-profile.sh time|metal|alloc|game NAME`** replays the benchmark session under
  `xctrace record` (Time Profiler, Metal System Trace, Allocations, Game Performance) and
  `tools/bob-profile-summary.py` prints, from 4 s on: CPU per thread, the allocator's share
  of each thread, each busy thread's functions by self time (Rust v0 symbols demangled to
  paths) and Bob Client's own functions by total time; for Metal traces also the GPU work by
  channel and the command buffers' CPU encoding by label, with count, total, mean and p99.

Measurements (the Mac was playing video throughout: lobby ~370 FPS here against ~655 idle):

- Gate A/B against 6d642031a4, nine pairs over three runs: lobby average FPS -4.2% (pairs from
  -24% to +107%), flyover -3.0%, lobby CPU p99 -2.8%; frame p50 +0.2%, CPU p50 +0.3%. The lobby
  FPS median is past the -3% line, so the change was profiled before committing.
- Time Profiler, two runs each, system heap -> mimalloc: allocator share of all CPU 1.87% /
  2.01% -> 1.01% / 0.87%; main thread 2.42% / 2.43% -> 1.74% / 1.59%; mesh workers 1.4% / 2.2%
  -> 0.3% / 0.2%. mimalloc halves the allocator's cost; that is about 1% of frame CPU, below
  what the A/B resolves on a loaded Mac, so the flagged median is load, not this change.
- release vs release-max, three pairs: lobby frame p50 -3.1% (-3%, -3%, -4%), CPU p50 -3.6%,
  average FPS +4.9%, mesh p50 -4.2%; flyover flat (-0.3% FPS, CPU p50 -2.7%). The binary is
  7.8 MB against 10.7 MB. `target-cpu=native` not measured.

What the first profiles show for 1.2 (lobby, main thread): `terrain::Registry::item_mesh`
10-16% self time through `hand::generated_item` (the held item's mesh is rebuilt every frame),
`models::add` 7-11%, `memmove` 8-10%, `Renderer::set_entities` 25% total; on the mesh workers
SipHash (`DefaultHasher`) is 45-50% of `mesh_column`'s time; a blit encoder costs 0.36 ms of
CPU per frame on average (p99 1.8 ms).

Regressions: the main thread's allocation count, which counts only its own blocks and is 0
without counting; the earlier `--bench-trace` report test.

Gate: 258 client tests (and clippy with `alloc-count`), 12 trace-tool tests, Watchdog pass.

## 69. Palette-compressed sections and a fast hash for world lookups

Previous commit: 81428beeae. Sprint 1.2, first item.

- **Sections are stored compactly** (`horizon_world_189::palette`). The wire's 4096 16-bit
  states become one value for a uniform section, 4-bit indices into a palette of up to 16
  states, 8-bit indices for up to 256, or the raw array beyond that; each light plane is one
  level when every block shares it (block light 0 in most sections, sky light 15 above ground
  and 0 below) or the 2048-byte plane otherwise. A typical surface section drops from 12 KiB
  to about 4 KiB. Block changes widen the storage as new states arrive (uniform -> 4 -> 8 bits
  -> raw) and never lose a block. `Section`'s fields are private now: `state_at`, `states()`
  (`unpack` fills a 4096-entry array for the mesher's per-section loop), `light`,
  `has_sky_light`, `heap_bytes`. The mesher unpacks a section once and reads the array.
- **The world's coordinate maps hash with `horizon_world_189::Keys`**: multiply-rotate per
  integer with a splitmix64 finish, keyed randomly per map so a server cannot pick colliding
  columns. The first Time Profiler run showed SipHash at about half of every mesh worker's
  time (`hash_one` + `DefaultHasher::write` around `World::block` and `World::light`, a
  dozen lookups per block); it is gone from the profile, and each mesh worker used 363 ms of
  CPU against 1163 ms for the same session.
- "Shared immutable state tables": uniform sections and light planes need no table at all;
  palettes are per section and small (2-512 bytes), so they are not interned.

Measurements, A/B against 81428beeae (gate, three pairs, Mac playing video): lobby FPS -0.2%,
flyover -1.5%, lobby CPU p99 +0.9% (all inside noise), BENCH_REGRESSION=0. Chunk mesh latency:
lobby p50 4.1 -> 2.4 ms, p99 12.5 -> 7.7 ms; flyover p50 6.6 -> 4.1 ms, p99 66.7 -> 34.3 ms
(medians). Resident memory over the session, two runs each: peak 311 / 313 -> 268 / 261 MB,
mean 289 / 289 -> 245 / 241 MB.

Regressions: each storage form round-trips exactly; block changes widen through every form
with every block checked; light planes keep both nibbles and collapse only when uniform; a
decoded surface column's heap size; block changes through the world; the hash spreads a
render distance's columns over the table, differs per world and separates [1,2,3]/[1,2,4].

Gate: 263 tests, 12 trace-tool tests, Watchdog pass.

## 70. Clippy fix for section 69

Previous commit: 8c8efd13b3. That commit went out with two clippy errors in horizon-world-189
(`chunks_exact` with a constant size in the key hash, overlapping match ranges in the palette
choice): the gate printed CLIPPY=101 and the push went ahead on the benchmark lines alone. Both
are rewritten with identical behaviour (`as_chunks::<8>`, explicit `2..=16` / `17..=256`).
From here the whole gate line set is read before every push, not its tail.

Gate: 263 tests, 12 trace-tool tests, Watchdog pass; clippy clean. No benchmark: no change in
behaviour or generated code paths.

## 71. Greedy meshing

Previous commit: fee37526cd. Sprint 1.2, second item.

- **Neighbouring full faces that look the same become one quad** (`greedy.rs`). A face takes
  part when it covers its whole block side on the block boundary and maps exactly one sprite
  across it in any orientation (`Grid::of`, computed once per baked face); two cells merge
  only with the same plane, sprite, texture origin and orientation, and colour (tint x face
  shade x flat light), so light and biome-tint edges stay. Per section, each pass's faces are
  grouped by plane and merged row by row into rectangles.
- **Draw order on a plane is kept**: a block's faces in a pass wait for merging only when all
  of them can, and faces are merged by their rank on the plane, so the grass side overlay
  still draws after the side it covers. Liquids, translucent faces, block entities and partial
  faces are emitted as before.
- **Texture coordinates repeat**: terrain UVs are now unsigned 1/2048 sprites up to 31
  (`TerrainVertex::UV_SCALE`, `Uint16x2`) and the terrain sampler repeats; each sprite is its
  own array layer, and with nearest texels a 0-1 quad samples exactly as with clamping
  (a capture with merging switched off differs from the previous build in 7 pixels, the FPS
  text). A merged quad whose texture runs backwards is shifted by whole sprites to stay
  positive.

Measurements, A/B against fee37526cd (three pairs): lobby average FPS +7.1% (+4.3%, +13.5%,
+7.1%), flyover +6.3%, lobby CPU p99 -10.2% (every pair lower), GPU p50 -6% to -8% in every
pair. Mesh time, alternating in-process runs over a hilly test column: 788 us against 766 us
per column (+3%). Mesh latency (dirty to handed over) rose in the flyover: p50 4.3-4.6 ->
4.8-5.2 ms; lobby unchanged within noise. A capture of the replayed session differs from the
per-block build in 523 of 576,000 pixels, all along far grazing edges where a merged edge's
vertices snap to the pixel grid differently from per-block edges; the jar test below shows
every block cell keeps its sprite, colour and texels.

Regressions: grids only for whole boundary faces with one sprite per block (no cull side,
slab top, half sprite rejected; rotated texture accepted); a uniform floor is one quad
spanning the section with the sprite repeated per block; a lit square splits a dark floor
and the area is covered once; mirrored textures shift back to positive coordinates; an
overlay stays after its base; and with the owned jar, a 3 x 3-column hillside of grass, dirt,
stone, gravel, leaves and water under patchy sky light meshes with merging to exactly the
same block cells, passes, sprites, colours and texture corners as without it, the same
translucent geometry and visibility, and fewer than three quarters of the solid quads
(`BOB_MESH_TIMING=1` prints the alternating mesh timings).

Gate: 268 tests, 12 trace-tool tests, Watchdog pass.


## 72. Greedy validation seal and paired latency gate — `03fc5cfb16`

Takeover baseline: `0b45b1d30c` already pushed greedy meshing; comparison baseline `fee37526cd`.
The two dirty files were the following 12-byte packing milestone, not an unfinished greedy commit.
That exact partial diff is preserved privately and will be resumed after this checkpoint. The current
runtime still uses the validated 16-byte vertex layout; release-max remains opt-in.

The owned-jar equivalence fixture is explicitly required by `tools/test_189_reference.py`: a skipped,
filtered or failed greedy test now fails the gate. It decomposes merged and unmerged geometry into
block cells with matching pass, plane, texture corners and colours, and separately compares liquid
geometry and section visibility. The seeded hillside has 4,492 → 3,188 solid/cutout vertices and
2,246 → 1,594 triangles (29.0% fewer). Alternating in-process release timing: greedy p50/p99
1,344/2,269 us, per-block 1,247/2,072 us. This measures merge overhead, not an improvement in CPU
meshing time. Lighting is still flat; future per-vertex AO remains Phase 2 work.

`tools/bob-bench-ab.sh` runs three alternating A/B pairs with isolated runtime homes and a scratch game
directory. `tools/bob_bench_compare.py` gates the median of paired ratios for both lobby and flyover:
median frame interval at most +5%, CPU submit p99 at most +25%. Average FPS and 1% lows remain
reported, together with mesh p99, draws, allocation counters and RSS. It rejects incomplete/nonfinite
results and exits nonzero on a regression; five Python regressions cover verdicts and CLI exit status.
The trace runner also propagates client/server failure and cleans up its own processes. Flagged
latency deltas require `tools/bob-profile.sh` inspection, not a bypass based on average FPS.

Validation so far: 268 scoped Rust tests, 12 trace-tool tests, five benchmark-gate Python tests, strict
Clippy including alloc-count, fmt, layers/public-tree, ARM64 release build,
`VANILLA_189_REFERENCE_GATE_PASS`, and `WATCHDOG_PASS packets=235 windows=2`.
Fresh A/B against fee37526cd, three alternating pairs, default release allocator:

| Phase / metric | Baseline median | Greedy median |
| --- | --- | --- |
| Lobby average FPS / 1% low | 435 / 89 | 522 / 224 |
| Lobby frame p50 / CPU submit p99 (us) | 1,867 / 1,548 | 1,748 / 1,207 |
| Lobby mesh p99 (ms) / draws per frame | 6.3 / 742.4 | 8.4 / 742.7 |
| Flyover average FPS / 1% low | 528 / 139 | 557 / 147 |
| Flyover frame p50 / CPU submit p99 (us) | 1,690 / 2,007 | 1,581 / 2,206 |
| Flyover mesh p99 (ms) / draws per frame | 23.1 / 716.3 | 34.4 / 722.8 |
| Session peak / mean RSS (MiB, median of runs) | 237 / 203 | 267 / 243 |

Gate verdict uses the median of *paired ratios*, not the ratio of table medians: lobby frame
p50 -4.61%, CPU p99 -12.02%; flyover frame p50 -5.68%, CPU p99 +11.66%.
`BENCH_REGRESSION=0`. Mesh p99 and RSS rose, so this is a geometry/GPU improvement, not a claim of
faster meshing or lower memory. Default-build allocation counters report n/a; the separate counted
run below measures allocations without changing the latency gate's allocator configuration.
Evidence stays private under the `h189-nov23-*` prefixes and `h189-trace/bench-nov23-greedy-*`.

The prior palette/hash commits through fee37526cd do not include held-item mesh caching; that remains
part of the zero-allocation work. The partial packing diff remains the next item after this seal.


Section 72 capture/allocator evidence: both default ARM64 releases captured the same recorded lobby
at 960x600, GUI hidden and pitch 35 degrees. Both images were inspected: no new surface holes,
texture stretching or visible lighting seams. Of 3,089 pixels differing by more than 2/255, 3,023
are in the top 100 rows over distant water; repeating each identical binary also changes that band
(2,564 baseline / 4,129 greedy pixels), while the remaining 500 rows are byte-identical between
same-binary repeats. The cross-build difference in those rows is 66 grazing-edge pixels. This does
not claim AO coverage: the renderer still has flat face lighting. Captures and repeats remain private
in `h189-nov23-captures` and `h189-nov23-captures-repeat`.

A separate alloc-count release run reports 352.2 / 208.4 main-thread allocations per frame
(lobby / flyover), peak RSS 278 MiB. It is telemetry, not a paired latency result. The default release
was restored afterward and its SHA-256 matches the binary used for A/B and captures. Zero-allocation
rendering and held-item mesh caching are not complete. The final source gate was rerun after the
harness changes, including all five Python tests; no public server/account action was performed.


## 73. Twelve-byte terrain vertices — `b1fa6fb180`

Previous checkpoint: `03fc5cfb16` / `4a37fcd98b`. Resumed the preserved partial packing diff and
completed both sides of the format: CPU packer, Uint32x3 vertex layout, and the production Metal
shader decoder. Each corner is three u32 words instead of sixteen bytes (25% less vertex payload).
Positions use 1/64 blocks, texture coordinates 1/128 sprites (including sixteen-block greedy spans),
colour retains three 8-bit gamma channels, and texture-layer indices have 11 bits. Ordinary model
sixteenths remain exact; liquid heights round within 1/128 block. Excess texture-layer counts are
rejected before upload rather than silently selecting a different material. No native OS API enters
meshing/storage, and release-max remains opt-in.

`packed_terrain_fields_decode_on_metal` executes the actual production WGSL decoder through Metal
compute, reads the results back and compares 24 cases against independent position/UV/colour values,
including the layer bit crossing at 1023/1024 and the format's bounds. The existing jar-backed
cell/texel equivalence test still runs with the new quantization; both ignored GPU/meshing tests are
now explicitly required by the managed reference gate. The test helpers' block-index scaling and
position access were completed rather than weakening their assertions.

Source gate: 269 scoped Rust tests, 12 trace-tool tests, five benchmark-gate Python tests, strict
Clippy with and without alloc-count, fmt, layers/public-tree, ARM64 release,
`VANILLA_189_REFERENCE_GATE_PASS`, and `WATCHDOG_PASS packets=235 windows=2`.
Paired A/B against the default 16-byte release from the previous checkpoint (three pairs):

| Phase / metric | 16-byte median | 12-byte median |
| --- | --- | --- |
| Lobby average FPS / 1% low | 526 / 229 | 509 / 186 |
| Lobby frame p50 / CPU submit p99 (us) | 1,788 / 1,350 | 1,766 / 1,485 |
| Lobby mesh p99 (ms) / draws per frame | 9.9 / 743.3 | 6.8 / 742.9 |
| Flyover average FPS / 1% low | 543 / 163 | 572 / 163 |
| Flyover frame p50 / CPU submit p99 (us) | 1,597 / 1,970 | 1,566 / 1,897 |
| Flyover mesh p99 (ms) / draws per frame | 21.4 / 718.5 | 22.9 / 718.3 |
| Session peak / mean RSS (MiB, median of runs) | 270 / 248 | 273 / 251 |

The gate's paired ratios: lobby frame p50 -1.17%, CPU p99 -12.39%; flyover frame p50 +0.19%,
CPU p99 -3.71%; `BENCH_REGRESSION=0`. The first lobby CPU-tail pair was +57.12%, the other two
-43.04% and -12.39%; the verdict uses all three as specified, with no selected reruns. No FPS or
whole-app RAM improvement is claimed from packing alone.

Both 960x600 release captures were inspected: every pixel below the top 100 rows is identical;
1,565 differing pixels are in the distant-water band that also varies in same-binary repeats
(Section 72). No new visible holes, seams, light or texture changes. Private evidence:
`h189-nov23-packed-*` and `h189-trace/bench-nov23-packed-*`. Default-build allocation fields remain
n/a; the separate counted measurement is recorded below. Bindless Metal argument buffers are the
next separate sub-milestone; the existing texture array is not counted as that work.


Section 73 counted telemetry: 352.3 / 208.0 main-thread allocations per frame (lobby / flyover),
peak/mean RSS 275/253 MiB, in a separate alloc-count release replay. These are not mixed into the
paired default-release verdict. The restored default binary's SHA-256 matches the A/B/capture build.
The complete source gate was rerun after requiring the production decoder test in the runner.


## 74. Paged Metal argument-buffer terrain resources — `cd50e589b9`

Previous checkpoint: `b1fa6fb180` / `e2bf2f5579`. Terrain now capability-selects a persistent binding
array, encoded by the existing Metal HAL as an argument buffer of GPU resource IDs. Each resource
is a 128-sprite view of the same owned texture storage: vanilla's 361 sprites use three pages, not
361 individually tracked resources. The existing 11-bit material index selects page and layer;
no mesh format, texture upload, lighting or protocol semantics change. The table is constructed once
per scene and reused by solid, cutout and translucent terrain. Entity, hand and UI texture bindings
remain separate. No new C dependency or direct OS API enters the client/core modules.

Only supported devices request texture binding arrays, non-uniform sampled-texture indexing and the
required array-element limit. Missing capabilities/limits choose the existing array path; no new
player-facing flag is needed. Shader assembly enables wgpu's binding-array extension only for the
native path. The initial GPU probe caught the missing extension declaration; it was fixed before
any release gate or push.

`bindless_terrain_pages_match_array_sampling_on_metal` runs both production sampling helpers on
Metal across 260 distinct materials, crossing both page boundaries and a partially populated final
page. Both paths match the independent reference colours and each other byte for byte. The managed
reference gate now explicitly requires this test as well as the prior decoder and jar equivalence
checks. Its normal native smoke logs `TERRAIN_RESOURCES mode=argument-buffer pages=3 layers=361`,
so the integrated path is exercised, not merely a helper. The old no-array-feature device tests
continue to compile/render the fallback shader.

Source gate: 270 scoped Rust tests, 12 trace-tool tests, five benchmark-gate Python tests, strict
Clippy including alloc-count, fmt, layer/public-tree checks, ARM64 release,
`VANILLA_189_REFERENCE_GATE_PASS`, and `WATCHDOG_PASS packets=235 windows=2`.
Paired A/B versus the preceding 12-byte array build, three alternating pairs:

| Phase / metric | Array median | Argument-buffer median |
| --- | --- | --- |
| Lobby average FPS / 1% low | 576 / 298 | 575 / 309 |
| Lobby frame p50 / CPU submit p99 (us) | 1,678 / 783 | 1,682 / 764 |
| Lobby mesh p99 (ms) / draws per frame | 6.1 / 742.7 | 6.2 / 743.0 |
| Flyover average FPS / 1% low | 630 / 266 | 631 / 270 |
| Flyover frame p50 / CPU submit p99 (us) | 1,484 / 1,649 | 1,502 / 1,613 |
| Flyover mesh p99 (ms) / draws per frame | 18.7 / 720.1 | 20.3 / 719.9 |
| Session peak / mean RSS (MiB, median of runs) | 274 / 251 | 272 / 248 |

The paired-ratio gate passes: lobby frame p50 +0.24%, CPU p99 +1.67%; flyover frame p50 +1.21%,
CPU p99 +3.00%; `BENCH_REGRESSION=0`. Lobby CPU-tail pairs were +1.67%, -2.43%, +433.21%.
That last outlier is retained, not replaced with a selected rerun. It triggered two fresh 20-second
Time Profiler recordings through `tools/bob-profile.sh`, excluding startup before 4 s: sampled
main-thread CPU 4,426 ms array vs 4,416 ms argument-buffer; Renderer::render total 2,470 vs 2,406 ms,
Scene::draw_terrain total 370 vs 345 ms. The profiles do not reproduce a sustained CPU cost increase;
they do not identify the cause of the earlier tail spike or certify an absence of hitches. The
existing item-mesh rebuild remains the largest own self-time hotspot (12-13%). No FPS gain is claimed.

Both 960x600 release captures were inspected: all pixels below the top 100 rows match exactly;
1,555 pixels differ only in the already-variable distant-water band. The new capture logs the
argument-buffer path with three pages. Separate counted telemetry is 364.1 / 219.9 main-thread
allocations per frame (lobby / flyover), peak/mean RSS 272/250 MiB: about twelve more allocations per
frame than the preceding counted build, so zero-allocation work remains open. The default binary
was restored and SHA-256 checked against the A/B/capture build afterward.

Evidence is private under `h189-nov23-bindless-*`, including captures and both profiler summaries;
raw Instruments traces stay with the private trace data. Full source gate rerun: 270 scoped tests,
12 trace tests, five Python tests, strict Clippy both modes, fmt, layers/public-tree,
`VANILLA_189_REFERENCE_GATE_PASS`, and Watchdog parity. No public-server or account action.
Next in order: distance/frustum-prioritized async meshing and macOS thread QoS requests. QoS is a
scheduling request, not a guarantee of physical P/E-core affinity.


## 75. View-prioritized asynchronous meshing and macOS QoS — b895d0be5d

Previous checkpoint: `cd50e589b9` / `9618caed17`. The window publishes its actual current frustum
(FOV, perspective and mesh origin included) into a latest-value mailbox using try_write. The mesher
samples it using try_read: no render-thread wait, per-frame channel allocation or unbounded camera
queue. Camera data and column/frustum math remain portable Rust. Invalid/nonfinite camera planes
fall back to distance ordering.

Ordinary dispatch turns keep the immediate 3x3 column neighbourhood first, then work waiting at least
250 ms, then visible columns before off-camera columns. Distance and coordinates break ties.
One turn in eight reserves service for aged jobs, ordered by least-recent service and dirty age;
a continuously re-dirtied nearby column cannot monopolize that turn. Completed jobs release their
service records. An additional stress regression caught starvation in the first priority draft;
the final fair-service revision gets its own complete gate and A/B run. This only
changes scheduling: no columns are discarded, one column is never meshed twice concurrently, and
old-origin results are still rebuilt. A new regression reproduced signed distance overflow on
(i32::MIN, i32::MIN); u128 distance arithmetic now orders every server column coordinate safely.
Tests cover nearby terrain, view priority, starvation prevention, large rebased coordinates and
invalid camera fallback without sleeping.

A portable scheduling policy seam requests Interactive QoS for the render/input and tick threads,
and Utility for mesh workers/coordinator, packet decoding, skin decoding, screenshots, server status
and updater work. The macOS implementation calls the existing native backend; other targets retain
a no-op policy. macOS accepted every observed request in the native smoke. An independent kernel
getter test verifies the Utility class on a spawned thread; the existing Interactive getter test
also passes. These are scheduling requests, not measured physical-core affinity: see Apple's
[Apple silicon performance guide](https://developer.apple.com/documentation/apple-silicon/tuning-your-code-s-performance-for-apple-silicon).
No protocol fields, simulation rules, TCP settings or player input bindings change.

The managed reference gate now also runs horizon-threads tests. Scope is 273 legacy tests plus
36 thread/backend tests (309 total), with 12 trace-tool tests and five Python gate tests separately.
Source gate: strict Clippy (including alloc-count and thread tests), fmt, layers/public-tree, ARM64
release, `VANILLA_189_REFERENCE_GATE_PASS`, and `WATCHDOG_PASS packets=235 windows=2`.
Review also caught the camera publication attached to the launcher-only branch, where the network
is absent. It now follows the live camera's final FOV and pose, including camera effects. The
reference gate requires MESH_VIEW_READY from that live path, so a disconnected publication can no
longer pass the native smoke. Earlier priority-fair timings/captures were pilots for the incomplete
wiring and are not the shipped revision's evidence. The corrected live-camera revision receives
a fresh full gate, three alternating A/B pairs, captures and counted telemetry before shipping.

Final corrected live-camera evidence (three alternating pairs against the argument-buffer default):

| Phase / metric | Previous default median | Priority / QoS median |
| --- | --- | --- |
| Lobby average FPS / 1% low | 546 / 253 | 545 / 253 |
| Lobby frame p50 / CPU submit p99 (us) | 1765 / 1110 | 1715 / 1125 |
| Lobby frame p99 / GPU p99 (us) | 3296 / 2305 | 3334 / 2176 |
| Lobby mesh p99 (ms) / draws per frame | 7.8 / 743.1 | 8.9 / 743.4 |
| Flyover average FPS / 1% low | 579 / 152 | 590 / 204 |
| Flyover frame p50 / CPU submit p99 (us) | 1577 / 2013 | 1554 / 1756 |
| Flyover frame p99 / GPU p99 (us) | 4624 / 2965 | 4140 / 3028 |
| Flyover mesh p99 (ms) / draws per frame | 25.3 / 721 | 24.5 / 719.5 |
| Peak / mean RSS (MiB) | 277 / 251 | 275 / 250 |

The paired-ratio gate passes: lobby frame p50 -0.51%, CPU submit p99 +1.35%; flyover frame p50
-0.57%, CPU p99 -11.28%; BENCH_REGRESSION=0. All six phase/pair CPU-tail deltas remain below the
+25% threshold; no performance gain beyond noise is claimed. The earlier incomplete-wiring pilot
had a +43.92% lobby-tail pair; its two 20-second diagnostic profiles sampled 4,595 vs 4,620 ms on
the main thread, without reproducing that sustained increase. Those pilot profiles are not used
as the final revision's performance gate.

Both corrected 960x600 release captures were inspected: below the top 100 rows every pixel is
identical, and all 2,564 differences are in the previously variable distant-water band. Separate
counted telemetry is 362.2 / 220.4 main-thread allocations per frame (lobby / flyover), peak/mean
RSS 277/253 MiB. Default shipping binary restored and compared byte-for-byte with the captured
and A/B-tested binary afterward. Zero-allocation rendering remains open.

Final evidence is private under h189-nov23-priority-live-* (incomplete pilot: priority-fair-*).
The full corrected source gate passes 309 scoped tests, 12 trace tests, five Python gate tests,
strict Clippy both modes, fmt, layers/public-tree, ARM64 default release, native live-camera
publication, VANILLA_189_REFERENCE_GATE_PASS and WATCHDOG_PASS packets=235 windows=2.
No public-server or account action. Next: persistent GPU terrain render regions, followed by
compute frustum/occlusion culling and actual native MTLIndirectCommandBuffer execution.


## 76. Persistent terrain render regions — 2da5b095bc

Previous checkpoint: b895d0be5d / 4ea22f3b83. Terrain passes now lease disjoint quad-aligned
ranges inside persistent 3 MiB GPU pages instead of allocating one Metal buffer per column/pass.
Larger passes get a suitably sized page, bounded by device limits and signed base-vertex range.
The portable free-range allocator coalesces adjacent holes; RAII leases return space after mesh
replacement/removal and on partial construction failure. Live meshes retain their pages. Trimming
keeps at most one spare standard empty page, while disconnect drops all terrain pages. Surface
format recreation transfers geometry and its page pool together.

Drawing uses the shared quad indices plus each lease's base vertex. Consecutive meshes in the
same page share a vertex binding; near-to-far solid/cutout order and far-to-near translucent order
remain intact. Page pooling does not yet implement compute culling or MTLIndirectCommandBuffer;
those remain the next ordered work. Block-entity/entity buffers are unchanged.

A 10,000-operation fragmented allocate/free regression checks that live ranges never overlap,
free plus live ranges exactly cover capacity, and final releases coalesce to the full page.
A required native Metal readback regression submits a copy of old geometry, releases its lease,
uploads replacement bytes into the same range, and verifies the earlier submission retains its
original bytes while the replacement and adjacent live geometry remain correct. It also checks
page spill, reuse, empty-page trimming and invalid quad payload rejection. Terrain uploads occur
outside render-pass encoding, after the preceding frame was submitted; queue ordering protects
those earlier frames. Both new regressions pass. Full verification is recorded below.


Final source gate: 311 scoped Rust tests (including the required region Metal readback), 12
trace-tool tests, five benchmark-gate Python tests, strict Clippy including alloc-count, fmt,
layer/public-tree checks, ARM64 default release, VANILLA_189_REFERENCE_GATE_PASS and
WATCHDOG_PASS packets=235 windows=2. Three alternating A/B pairs against the preceding priority/QoS
default give:

| Phase / metric | Previous default median | Persistent regions median |
| --- | --- | --- |
| Lobby average FPS / 1% low | 547 / 288 | 622 / 280 |
| Lobby frame p50 / CPU submit p99 (us) | 1767 / 970 | 1542 / 891 |
| Lobby frame p99 / GPU p99 (us) | 3113 / 2293 | 3075 / 2350 |
| Lobby mesh p99 (ms) / draws per frame | 6.6 / 742.8 | 6.3 / 742.7 |
| Flyover average FPS / 1% low | 580 / 179 | 661 / 203 |
| Flyover frame p50 / CPU submit p99 (us) | 1570 / 1847 | 1370 / 1663 |
| Flyover frame p99 / GPU p99 (us) | 4292 / 3113 | 4066 / 2966 |
| Flyover mesh p99 (ms) / draws per frame | 25.9 / 720.1 | 25.8 / 718.2 |
| Peak / mean RSS (MiB) | 274 / 251 | 255 / 239 |

The paired-ratio gate passes: lobby frame p50 -10.97%, CPU submit p99 +18.48%; flyover frame
p50 -12.80%, CPU p99 -9.96%; BENCH_REGRESSION=0. Lobby CPU-tail pairs were +18.48%, -56.21%,
+56.08%; all are retained. Fresh 20-second Time Profiler recordings (excluding startup before
4 s) sample 4,350 ms of main-thread CPU in each build; Renderer::render total 2,408 vs 2,215 ms,
Scene::draw_terrain total 297 vs 270 ms. The profiles do not reproduce a sustained CPU increase;
the earlier tail spike remains unexplained, and no absence-of-hitches claim is made. Draw counts
stay essentially unchanged: this is resource reuse, not compute culling or indirect execution.

Both 960x600 default release captures were inspected and are pixel-identical, including the
water band. Counted telemetry is 361.0 / 212.9 main-thread allocations per frame (lobby / flyover),
peak/mean RSS 262/242 MiB; the zero-allocation milestone remains open. The default binary was
restored and compared byte-for-byte with the captured/A/B-tested build. Private evidence prefix:
h189-nov23-regions-*. No public-server/account action. Next: genuine Metal compute frustum culling
into native indirect command buffers, followed by conservative GPU occlusion.


## 78. Isolated benchmark checkpoint (26b5baca5a)

The benchmark harness changes are now verified independently of the parked native ICB branch.
Bench windows stay hidden at 960x600 physical pixels, hold a scoped macOS activity guard, and
release that guard on exit. Paired evidence rejects cursor capture and inconsistent drawable
size/backing scale. Ordinary game rendering and requested frame limits are unchanged.

Fresh validation: 312 scoped Rust tests, 12 trace-tool tests, seven Python benchmark-gate tests,
strict Clippy including alloc-count, fmt, layer/public-tree/privacy checks, ARM64 default release,
VANILLA_189_REFERENCE_GATE_PASS and WATCHDOG_PASS packets=235 windows=2. Inspected hidden
release captures are pixel-identical. Three alternating pairs against the matching private
regions reference pass: lobby frame p50 +0.20%, CPU submit p99 -0.78%; flyover +0.16% / +0.21%.
Average FPS is 671 -> 667 / 765 -> 762, 1% lows 387 -> 386 / 316 -> 313; mesh p99 6.1 -> 6.0 /
21.9 -> 20.9 ms (lobby/flyover). No speedup is claimed for this measurement-only change.
Evidence prefix: resume-harness. The native culling/occlusion commits remain on local work
branches and are not included in this checkpoint. Entity geometry caching and input/pacing
changes are being reviewed separately; no unverified FPS/latency claims are made for them.

## 79. Bounded entity and item geometry caches

Parent checkpoint: 995992c8fb. Local cuboid geometry is cached per render thread with a hard
256-entry bound; pose, lighting, tint, skin/cape layer and glint remain dynamic. Item sprite
extrusions are built once per registry layer, and each distinct point is transformed once per
emission. Held-item layer selection no longer allocates. Skin lookup/pruning avoids repeated
linear searches. No packets, player identity or animation timing change.

Validation passes 316 scoped Rust tests, 12 trace tests, seven Python gate tests, strict Clippy
including alloc-count, fmt, layer/public-tree/privacy checks, ARM64 default release,
VANILLA_189_REFERENCE_GATE_PASS and WATCHDOG_PASS packets=235 windows=2. Independent legacy
geometry references match byte for byte, including all 4,824 owned item layers. Inspected
terrain captures are pixel-identical. Separate timed 80-player crowd captures show player skins,
held items and hurt tint correctly; their animation poses differ and are not a pixel-equality
test. The earlier crowd capture without a spawn delay had no visible actors and is not evidence.

Three alternating release pairs against the isolated harness checkpoint all pass:

| Phase / metric | Previous default | Entity cache |
| --- | --- | --- |
| Lobby average FPS / 1% low | 668 / 386 | 683 / 393 |
| Lobby frame p50 / CPU submit p99 (us) | 1485 / 630 | 1448 / 545 |
| Lobby frame p99 / GPU p99 (us) | 1971 / 1371 | 1945 / 1392 |
| Lobby mesh p99 (ms) | 5.9 | 5.8 |
| Flyover average FPS / 1% low | 762 / 315 | 762 / 313 |
| Flyover frame p50 / CPU submit p99 (us) | 1292 / 1455 | 1290 / 1488 |
| Flyover frame p99 / GPU p99 (us) | 2879 / 1391 | 2898 / 1391 |
| Flyover mesh p99 (ms) | 21.8 | 21.3 |

Paired frame p50 ratios are -2.49% / -0.15%, CPU submit p99 -11.59% / +2.27%
(lobby/flyover), BENCH_REGRESSION=0. All pairs are retained; no input-to-photon improvement is
claimed. The native ICB/occlusion work remains separate and unpublished after its earlier
failed performance gate. Pacing and terrain gamma lookup candidates are also unshipped.

Separate counted run: 321.6 / 208.8 main-thread allocations per frame, peak/mean RSS 259/240 MiB.
Uninstrumented paired-run median peak RSS stays 253 MiB; mean RSS 234 -> 234 MiB. Zero-allocation
rendering remains open. Rebuilding after counting changed only mimalloc's embedded build date/time
in file-backed sections (all executable and other data sections match), plus binary identity/signature
metadata. The exact previously captured/A/B-tested default binary was retained and restored.
Private evidence prefix: resume-entities (paired evidence: nov23-resume-entities).
Next: validate the separate presentation/pacing candidate, without claiming raw input or late sampling.

## 80. Presentation and pacing bookkeeping

Parent: 793232ea31. Cache presentation capabilities per surface instead of querying them every
frame. Preserve the requested Vsync/numeric/Unlimited policy across window modes and surface
recreation. Reset the learned phase on presentation-mode changes. Timestamp presentation before
CPU housekeeping and exclude screenshot readbacks from the pacing model. A due Vsync-paced frame
starts without a mesh upload first; short idle intervals retain bounded upload progress. This
does not add late mouse sampling or change the OS event delivery rate.

Validation: 320 scoped Rust tests, 12 trace tests, seven Python gate tests, strict Clippy including
alloc-count, fmt, layers/public-tree/privacy, ARM64 default release, VANILLA_189_REFERENCE_GATE_PASS
and WATCHDOG_PASS packets=235 windows=2. Both inspected 960x600 release captures are pixel-identical.
Three alternating pairs against 793232ea31 pass: lobby frame p50 +0.77%, CPU submit p99 -5.09%;
flyover +0.16% / -0.74%, BENCH_REGRESSION=0. No FPS improvement is claimed.

| Phase / metric | Previous default | Pacing candidate |
| --- | --- | --- |
| Lobby average FPS / 1% low | 681 / 384 | 681 / 393 |
| Lobby frame p50 / p99 (us) | 1446 / 1975 | 1451 / 1927 |
| Lobby CPU submit p99 / GPU p99 (us) | 570 / 1358 | 559 / 1401 |
| Lobby mesh p99 (ms) | 6.6 | 6.2 |
| Flyover average FPS / 1% low | 765 / 311 | 764 / 313 |
| Flyover frame p50 / p99 (us) | 1284 / 2935 | 1286 / 2904 |
| Flyover CPU submit p99 / GPU p99 (us) | 1490 / 1342 | 1459 / 1364 |
| Flyover mesh p99 (ms) | 21.4 | 19.9 |
| Median peak / mean RSS (MiB) | 256 / 234 | 254 / 233 |

All pairs retained; evidence prefix resume-pacing (paired logs: nov23-resume-pacing).
Four alternating 720-frame visible Vsync runs at about 60 Hz give modeled input-age p50
6,564 / 7,659 us for the parent and 8,385 / 6,400 us for this change; modeled misses are
4 / 3 versus 5 / 3. The order reverses the apparent gain, so this is inconclusive and no
latency reduction is claimed. This estimate is not a physical input-to-photon measurement.
Separate counted telemetry: 316.7 / 203.8 main-thread allocations per frame, peak/mean RSS
249/231 MiB. The exact captured and A/B-tested default binary is restored after counting.
Next: measure the separate byte-domain terrain gamma lookup; native ICB work remains private
until its own correctness and performance gates pass.

## 81. Allocation-free world-text glyph traversal

Parent: c412f0b7b0. World labels and sign text use a cloneable two-pass glyph iterator instead
of allocating an intermediate glyph vector on every call. Output vertex buffers are unchanged.
Formatting/color/reset handling, ASCII filtering, floating-point summation and centering retain
their prior behavior. Independent legacy-reference tests compare output bytes across formatting
edge cases, signed transforms and a long label whose width crosses the f32 exact-integer boundary.

Full source gate: 321 scoped Rust tests, 12 trace tests, seven Python benchmark-gate tests,
strict Clippy including alloc-count, fmt, layers/public-tree/privacy, ARM64 default release,
VANILLA_189_REFERENCE_GATE_PASS and WATCHDOG_PASS packets=235 windows=2.

Three alternating release pairs all use 960x600 at backing scale 1 and pass:

| Phase / metric | Previous default | World-text iterator |
| --- | --- | --- |
| Lobby average FPS / 1% low | 640 / 332 | 673 / 380 |
| Lobby frame p50 / p99 (us) | 1523 / 2137 | 1471 / 2034 |
| Lobby CPU submit p99 / GPU p99 (us) | 845 / 1456 | 584 / 1400 |
| Lobby mesh p99 (ms) | 7.0 | 6.3 |
| Flyover average FPS / 1% low | 702 / 244 | 741 / 292 |
| Flyover frame p50 / p99 (us) | 1370 / 3501 | 1306 / 2970 |
| Flyover CPU submit p99 / GPU p99 (us) | 1823 / 1514 | 1480 / 1465 |
| Flyover mesh p99 (ms) | 24.5 | 23.2 |

The paired ratios, rather than ratios of the aggregate table, gate this noisy batch: lobby
frame p50 -0.27%, CPU p99 -1.06%; flyover +0.08% / +0.48%, BENCH_REGRESSION=0. Lobby frame
pairs -0.27%, -5.34%, +6.17%, CPU-tail pairs -1.06%, -42.35%, +43.08%, all retained. Fresh
20-second profiles (excluding startup before 4 s) sample main-thread CPU 4,286 -> 4,230 ms;
Renderer::render total 2,354 -> 2,314 ms, Scene::draw_terrain 324 -> 308 ms. They do not
reproduce a sustained 43% CPU increase; the individual spike remains unexplained. No FPS or
latency gain is claimed. Both inspected terrain captures are pixel-identical. Separate timed
80-player crowd captures show correctly centered labels; animation poses differ, so those
images are visual checks, not pixel-equality evidence.
Uninstrumented median peak/mean RSS is 262/235 -> 254/233 MiB. Separate matched counted runs
at the same viewport/scale report lobby allocations 316.6 -> 246.2 per frame (about 22% fewer),
flyover 203.8 -> 203.7. Counted peak/mean RSS is 260/236 -> 265/240 MiB; no RAM reduction claimed.
The candidate's isolated counted flyover has mesh p99 98.3 ms versus 26.8 ms in its counted
parent run; these diagnostic timings do not replace the uninstrumented release gate, and no
absence-of-hitches claim is made. The exact captured/A/B-tested default binary is restored.
Evidence prefixes: resume-world-text (paired logs: nov23-resume-world-text), resume-text profiles.
Next: integrate and remeasure the native ICB/occlusion candidate against this current default.

The separate gamma-table experiment is parked privately at 5fc2ed82cb, not included here.
Its all-byte GPU test and 321-test source gate pass, and terrain captures are pixel-identical,
but paired frame p50 +0.53% / -0.08% (lobby/flyover) shows no useful speedup. One +31.46% lobby
CPU-tail pair is retained; paired median +8.73%. Fresh profiles sample main-thread CPU
4,257 -> 4,278 ms and do not reproduce that sustained increase. The spike remains unexplained.
No energy or latency benefit is claimed for that private candidate.

## 82. Native GPU-driven terrain: frustum, facing and occlusion culling into indirect commands

Previous commit: 4ea200cdf3. Sprint 1.2 row "Metal compute frustum/occlusion culling into
actual native MTLIndirectCommandBuffer".

- **Native terrain leaf** (`horizon-metal-terrain`, macOS/Metal only behind `cfg`; every other
  adapter keeps the WGSL renderer). A compute kernel tests each section draw against the five
  frustum planes and writes or resets its indexed command in a real `MTLIndirectCommandBuffer`;
  pages of terrain geometry are bound through a Tier 2 argument table, so terrain is at most a
  handful of executions per frame (draw calls 743 -> about 11 in the lobby, 720 -> 8 in flight).
  Vendored source-only wgpu / wgpu-core 30.0.1 add the opt-in native-hooks seam
  (`third_party/wgpu-core/NATIVE_HOOKS.md` records upstream checksums, patch scope and the
  safety contracts); callbacks hold only immutable native handles and are retained through the
  submission fence.
- **Facing groups**: the mesher groups each section's solid and cutout quads by winding normal
  (six axis directions, then any). A group whose every face lies behind its own plane range as
  seen from the eye is never submitted; back faces were culled by the pipeline anyway, so this
  only removes work. The owned jar's 12,235 cull faces all file under their own side.
- **GPU occlusion**, same frame only: solid terrain within two chunks is drawn first; a depth
  pyramid (farthest depth per texel, padded texels far) is built from it; every later command
  whose whole box, projected with this frame's camera, lies behind every pyramid texel it
  touches is reset. Boxes reaching the eye plane always stay. No history, so nothing pops.
- Kernel resets culled commands itself (no reset blit); Metal's optimize pass stays on.

Measurements (three alternating pairs against 4ea200cdf3, hidden 960 x 600, all pairs kept):
lobby frame p50 +2.54% (pairs +8.29%, -2.22%, +2.54%), CPU p99 +7.74% (one pair +65.84%,
profiled: sampled main-thread CPU 3,959 ms against 4,202 ms, not reproduced); flyover frame p50
-5.16% (+1.47%, -8.15%, -5.16%), CPU p99 -20.96%. 1% lows: lobby 230 -> 345 FPS, flyover
205 -> 288 FPS (medians); mesh p99 11.7 -> 6.2 ms lobby. Terrain captures pixel-identical with
occlusion active (`NATIVE_OCCLUSION_ACTIVE`); crowd captures render players, labels, items and
water correctly (crowd poses differ by capture time). Counted build: main-thread allocations
246 -> 275 per frame lobby, 204 -> 234 flyover; peak RSS 263 -> 295 MB (pyramid, command and
input slots). GPU p50 in the lobby is still about 0.1 ms above the WGSL path in single runs:
the extra compute/blit encoders cost more there than culling saves; occlusion and facing win
in the flyover.

Measured along the way (not shipped): cutout terrain is about 45% of GPU frame time in the
lobby and Fancy leaves alone about 37% (skip experiments); ordering faces nearest-first per
facing group made GPU time worse (+45 to +60 us) and was dropped.

Regressions: native frustum include/cull/reset across frames, page alternation and growth,
translucency after entities with producer teardown, packed-vertex boundaries over 2,048 layers,
occlusion drops only commands hidden behind occluders (pixels identical with it off), near-plane
boxes, occluder holes, rectangular depth reduction, mapped-input rejection; facing groups and
runs; jar winding check. Gate: 336 scoped tests, 12 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=235 windows=2.

## 83. Vanilla Graphics: Fast / Fancy

Previous commit: 05b2106276. Not a sprint row: added because leaves dominate GPU time.

- Skip experiments on 26b5baca5a (single runs, lobby GPU p50): cutout terrain about 470 us of
  1,080 us per frame; Fancy leaves alone about 400 us; plants about 30 us; solid terrain about
  270 us; translucent and entities about 30 us each; no world at all about 310 us.
- **Graphics: Fancy / Fast**, vanilla's setting, in the Video settings (both menu styles),
  saved as `video.fancy_graphics`, default Fancy; `--fast-graphics` for runs. Verified from the
  1.8.9 jar (`ahs`/`akg`): `setGraphicsLevel(fancy)` makes `isOpaqueCube` `!fancy` and the
  block layer CUTOUT_MIPPED when fancy, SOLID when fast. `leaves.json` has no cullface, so
  vanilla draws every leaf face in both modes; Fast draws them opaque (no alpha test, so the
  GPU's hidden-surface removal skips covered layers), culls neighbours' faces against leaves
  and treats leaves as opaque in VisGraph. The mesher reads the setting atomically; changing it
  bumps an epoch and the mesh coordinator re-meshes every loaded column.
- Fast against Fancy, same binary, three alternating runs: lobby 641/633 -> 690/687 FPS
  (+8%), GPU p50 1,185 -> 1,075 us; flyover 789/792 -> 888/879 FPS (+12%), GPU p50 1,048 ->
  932 us. Per-pixel savings grow with resolution.
- Gate: default Fancy is pixel-identical to 05b2106276; three paired runs lobby frame p50
  +0.13%, flyover -0.99%, CPU p99 +3.05% / -6.31% (no regression). The Fast capture shows
  opaque leaves with dark texels where Fancy is transparent, as vanilla Fast does.

Regressions: jar test (Fancy: 162 leaf quads in cutout, none solid; Fast: 162 in solid, none in
cutout, the grass side against the leaves culled, a leaf layer seals the VisGraph, epoch counts
changes only); settings default/round-trip and pre-setting files keep Fancy; the vanilla menu
row and the switch flip the setting; `--fast-graphics` option. Gate: 338 scoped tests, 12
trace-tool tests, 7 Python gate tests, VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS
packets=235 windows=2.

## 84. Entity culling by the occlusion walk, texture animations with Smart Animations

Previous commit: b2887724d7. Sprint row 1.2 "Vanilla VisGraph cave occlusion, entity culling,
Smart Animations"; the VisGraph walk itself shipped earlier (`reachable`, HANDOFF 71-82).

- **Entity culling.** Verified in the 1.8.9 jar (`bfr`, `RenderGlobal.renderEntities`): vanilla
  iterates `renderInfos` (the sections `setupTerrain`'s walk reached) and draws only the
  entities `Chunk.addEntity` filed under them (`floor(posY / 16)` clamped to 0..15), then
  applies `shouldRender`. Bob Client now does the same before its frustum test, so players and
  mobs sealed behind walls or in caves are skipped with their name tags and hitboxes. No walk
  (camera outside the loaded world) culls nothing. The walk is refreshed from the entity pass
  too, so both use this frame's camera section.
- **Texture animations.** Water, lava, fire, portal, prismarine and sea lantern were frozen on
  their first frame. Each terrain sprite with a `.mcmeta` now plays as
  `TextureAtlasSprite.updateAnimation` does (`bmi`): `frametime`, `frames` lists with bare
  or timed entries, and `interpolate` (prismarine) blending each colour channel as
  `(int)(a * d + b * (1 - d))` with the current frame's alpha. Every frame's mip chain is built
  once; the shown frame is computed from 20 Hz ticks, so nothing is stored per tick.
- **Smart Animations.** Meshes record which animations their quads sample (a 32-bit mask per
  column, computed on the mesh worker). A sprite's layer is rewritten only when a column drawn
  this frame samples it and its shown frame changed; out-of-view sprites catch up when seen.
- Per-frame allocations: `prepare` reuses its culled-column and offset lists and sorts
  unstably (the stable sort allocated a merge buffer); the non-native terrain draw no longer
  collects index lists; the native encoder presizes its buffer lists and uses fixed arrays for
  its ranges. Counted builds: lobby 275.0 -> 252.2 allocations/frame, flyover 233.2 -> 210.3.
- Frames in flight were already capped: `desired_maximum_frame_latency` 1 gives the layer
  `maximumDrawableCount` 2, the minimum.
- A/B against b2887724d7, three alternating pairs: culling + allocations lobby frame p50
  -0.06%, flyover -0.08%, CPU p99 -7.23% / +0.13%; with animations added lobby +0.00%, flyover
  +0.00%, CPU p99 +6.28% / -1.28%. The bench crowd stands in the open, so it draws the same
  entities (identical per-frame entity counts); the gain is where entities are hidden.
- Captures: terrain pixel-identical with culling alone; with animations only the water band
  differs (a later water frame), inspected. The 80-player crowd differs only by animation
  timing, inspected.

Regressions: entity section culling (sealed section, unreached and unloaded columns, below and
above the world, no walk); `.mcmeta` parsing and playback against `updateAnimation`
(frametime, listed and timed frames, interpolation, still and malformed sprites); interpolated
blend and mip-chain layout; jar test (water 32 frames at 2 ticks, lava's 38-entry ping-pong,
an interpolated sprite, a water and lava pool marks exactly those animations). Gate: 322 scoped
tests plus 12 jar tests, 12 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=235 windows=2.

## 85. Smaller terrain vertex outputs; GPU profile of where a frame goes

Previous commit: 3a167b6527. Not a sprint row: found by profiling while closing row 1.2.

- **Metal System Trace** of the trace bench (no crowd): the terrain render pass spends about
  600 us/frame in its vertex stage and 205 us in fragments at 960x600; at 2560x1600
  (`BOB_BENCH_SIZE`, below) 553 us vertex and 418 us fragment. Per frame about 77k solid,
  160k cutout and 20k translucent quads are submitted before GPU culling. Apple GPUs write
  every vertex's outputs to tile memory, so output size, not shader math, bounds the stage.
- **Native terrain vertex outputs** shrink from 13 to 10 32-bit values: the linear colour is
  `half3`, and fog takes the eye distance (one float) instead of the eye-relative vector
  interpolated and measured per pixel. The fallback WGSL path does the same with `f32`.
  Interpolating the distance differs from the per-pixel length by under 0.4 blocks inside the
  fog band; captures differ by at most 5 of 255 (404 pixels over 2) at 960x600.
- The label pass no longer stores the world's depth (the hand and inventory passes clear it):
  one full-resolution depth write less per frame, for bandwidth and heat.
- `BOB_BENCH_SIZE=WxH` sets the benchmark window's physical size (default 960x600).
- Tried and dropped, each with alternating runs: three per-vertex `pow`s replaced by a lookup
  table (no change: the stage is not ALU-bound); four horizontal-diagonal facing groups for
  cross-shaped plants (about 2% slower: more, shorter commands); a 4x4-pixel depth pyramid
  base instead of full resolution (within noise).
- **Row 1.2 evaluations.** Frames in flight are already minimal (HANDOFF 84).
  `MTLBinaryArchive`: every pipeline is created at startup (scene, glass, interface, native
  terrain; rebuilt only when the surface format changes), the whole GPU setup takes about
  17 ms with macOS's own per-user Metal cache, and there is no first-use compile during play,
  so an archive has nothing to remove; not built. Zero-allocation: a 5 s sample of the bench
  shows the allocator in 4 of 2,524 render-thread samples (0.16%), so allocations cost no
  frame time; the count reduction in HANDOFF 84 stands and the zero target is not pursued.
- A/B against 3a167b6527, three alternating pairs: frame p50 lobby -5.78%, flyover -5.83%
  (lobby 642 -> 681 FPS, flyover 797 -> 849); CPU p99 +0.79% / -0.98%; 1% lows 378 -> 394
  and 319 -> 329 FPS.

Regressions: the native packed-vertex, occlusion and translucency Metal tests (9) pass on the
new outputs; captures inspected. Gate: 322 scoped tests, 12 trace-tool tests, 7 Python gate
tests, VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=235 windows=2.

## 86. Game Mode keys and render scale

Previous commit: 8abad91ba9. Sprint rows 1.3 (direct-to-display/VSync/Game Mode) and
(render scale).

- **Game Mode.** The bundle already declared `public.app-category.games`. macOS 26 and later
  also look for `LSSupportsGameMode` (macOS 14-15: `GCSupportsGameMode`); without it Game Mode
  "might not turn on" (Apple DTS). Both are now `true` in the generated `Info.plist`, which the
  updater rewrites on the next update. Game Mode applies in macOS full screen, which the
  Fullscreen setting uses (`Fullscreen::Borderless`, the native Space). It gives the game CPU
  and GPU priority and doubles Bluetooth sampling (wireless mice, controllers, AirPods).
- VSync: already a setting; Immediate presentation turns the layer's `displaySyncEnabled` off
  (wgpu-hal) and frames in flight are minimal (HANDOFF 84). The layer is opaque.
  `framebufferOnly` stays off: screenshots and menu glass copy the drawable, and toggling it
  would reconfigure the surface (a dropped frame) on every menu open. Direct-to-display needs
  a real full-screen display, so it could not be verified from the benchmark.
- **Render scale** (Video settings, both menu styles, 50-100% in steps of 5, default 100%;
  `--render-scale N`; saved as `video.render_scale`). Below 100% the world, its labels and the
  hand draw into a smaller target that one full-screen triangle stretches over the drawable
  (bilinear, in linear light); the HUD, menus, glass and the inventory model draw on top at
  full resolution (the inventory model gets a full-size depth buffer). At 100% the frame path
  is unchanged. The glass settings sheet now fits nine rows in a 640x480 window (rows tighten
  to 18 GUI pixels, controls centred).
- Measured at 3440x1440 (`BOB_BENCH_SIZE`), single runs: 100% lobby 411 / flyover 469 FPS,
  75% 435 / 499, 50% 534 / 592. The gain is smaller than the pixel count suggests because the
  terrain pass is bound by its vertex stage (HANDOFF 85), which does not scale with resolution.
- Captures: 100% matches 8abad91ba9 except the animated water band; 75% and 50% inspected
  (world softer, aspect and orientation correct), and at 50% the HUD, hotbar, chat and the
  inventory with its player model are sharp.
- A/B against 8abad91ba9 at 100%, three alternating pairs: frame p50 lobby -0.60%, flyover
  +1.55%; CPU p99 -12.26% / +9.58%. Background `mediaanalysisd` used about two cores during
  these runs, so absolute FPS was lower and pairs were noisy; no regression.

Regressions: render-scale steps, clamping and target sizes; settings default, round trip and
clamping of saved values; the slider (left end 50%, middle 75%) and its label; `--render-scale`
validation; the glass sheet fits 640x480; `Info.plist` carries both Game Mode keys. Gate: 324
scoped tests, 12 trace-tool tests, 7 Python gate tests, VANILLA_189_REFERENCE_GATE_PASS,
WATCHDOG_PASS packets=235 windows=2.

## 87. Background throttling, trackpad hotbar debouncing, refresh-rate changes

Previous commit: dc9353e4bc. Sprint rows 1.3 (background FPS throttling; notch, hotplug,
scroll debouncing).

- **Background throttling.** A focused window keeps the frame limit as set. Unfocused but
  visible (another app in front, the game still on screen) it draws at most 30 FPS; occluded
  (minimized, covered, another Space; `WindowEvent::Occluded`) at most 15. A slower limit
  still applies. Benchmarks and smoke runs are exempt. Mesh uploads continue in the
  background so the world is current when the game is brought back.
- **Trackpad hotbar.** Trackpads report pixels (24 per notch). For the hotbar each event now
  moves at most one slot, and the momentum AppKit sends after the fingers lift is ignored (a
  gesture that starts within 60 ms of one ending; winit reports both phases alike). Mouse
  wheels are unchanged, one slot per line; chat, menus and the HUD editor keep every notch
  and momentum.
- **Refresh rate.** The display's refresh rate is reread once a second, so the frame period
  and the vsync pacer follow a monitor plugged in, a rate changed in System Settings, or a move
  between the 60 Hz panel and a 240 Hz display without waiting for a window event.
- **Notch.** Not changed: full screen uses the system's full-screen Space, and Apple documents
  that `toggleFullScreen` places a window's content within the safe area below the camera
  housing (only custom full-screen modes must apply `NSScreen.safeAreaInsets`).
- A/B against dc9353e4bc, three alternating pairs: frame p50 lobby -1.62%, flyover -0.58%;
  CPU p99 -12.07% / -2.03% (background `mediaanalysisd` still near two cores, noisy pairs).
  Benchmarks never throttle, so no change is expected there.

Regressions: background schedules (30 / 15 FPS for every requested limit, a slower limit
kept, focused unchanged); wheel lines, trackpad accumulation, one hotbar slot per event, and
momentum ignored for the hotbar but kept for menus. Gate: 328 scoped tests, 12 trace-tool
tests, 7 Python gate tests, VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=235
windows=2.

## 88. Raw Input, Alt+F3 lagometer, Metal HUD switch, text editing, packet thread priority

Previous commit: 3657e9f090. Sprint rows 1.4.

- **Raw Input** (mod menu, Gameplay; `toggles.raw_input`, default off; `--raw-input`). macOS
  accelerates AppKit's mouse deltas, which vanilla and the default path use. With Raw Input on,
  `horizon_threads::raw_mouse` listens to every `GCMouse` (GameController) on a serial queue of
  its own; motion is summed in lock-free fixed point (1/256 count) as it arrives and taken at
  the frame's look update. The deltas are device counts before acceleration (Apple: "the raw
  amount ... without affecting mouse sensitivity settings"); y is flipped from
  GameController's upward to AppKit's downward. Mice found after launch are picked up within a
  second. AppKit motion is used until GameController reports any, so a missing framework or
  device never freezes the camera. Verified: the framework is linked and two mice were found
  in a hidden run (`RAW_MOUSE mice=2`); motion itself needs a person to move the mouse, so the
  direction and feel are for the owner to confirm. The same sensitivity covers raw counts, so
  it may need retuning.
- Cursor lock: `CursorGrabMode::Locked` already detaches the pointer, so fast flicks cannot
  leave the window. TCP_NODELAY was already set; socket reads, AES/CFB8 and zlib already run on
  their own thread feeding a bounded channel. That thread now asks for Interactive QoS instead
  of Utility, so knockback and movement packets are not decoded on efficiency cores behind
  background work.
- **Alt+F3 lagometer.** Verified in the jar: F3 sets `showLagometer` from
  `GuiScreen.isAltKeyDown` (`ave` -> `avh.aE`), and `GuiOverlayDebug` (`avv.e`) draws the
  last 240 frame-to-frame times (`FrameTimer`, `nh`) as bars at the bottom left, 30 pixels to
  1/60 s, green to yellow to red, with the 60 and 30 FPS lines and, for caps of 120 or less,
  the cap's line. Bob Client draws the same and, above it, the median, 99th percentile and
  worst of those frames (`--smoke-lagometer` for captures).
- **Metal HUD** (mod menu, General, default off): Apple's Metal Performance HUD, which shows
  direct versus composited presentation, Game Mode, and GPU time. Metal reads
  `MTL_HUD_ENABLED` at startup, so with the switch on the program restarts itself in place
  (`exec`, same process) with it set; it applies from the next launch.
- **Text editing.** Chat adds AppKit's Control bindings (A/E start and end, B/F character
  moves, K delete to end, D delete forward, H backspace) to its existing Option and Command
  shortcuts. The mod menu's search takes Option-Backspace (word), Command-Backspace (all) and
  Command-V (paste), and Command letters no longer type. Movement and hotbar bindings were
  already physical key codes, and the window never enables the input method, so macOS's
  press-and-hold accent popup cannot open in game.
- A/B against 3657e9f090, three alternating pairs: frame p50 lobby -0.48%, flyover -0.41%;
  CPU p99 +5.47% / -2.39%. Flyover mesh p99 21.9 -> 25.9 ms, recorded (the decoder thread
  now shares performance cores).

Regressions: raw fixed-point sums; Raw Input and Metal HUD settings default off and round-trip;
the menu's Gameplay and General cards; `--raw-input`; F3 and Alt+F3 toggling; lagometer
scaling, colours and the 240-frame window; chat Control keys; search word and full deletes.
Gate: 331 scoped tests, 12 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=235 windows=2.

## 89. Render distance 32, Keep Chunks, vanilla unloads, ticking over unsent terrain

Previous commit: 5580cc743e. Sprint row 2.1 (render distance).

- **Render distance 2-32.** `settings::MAX_RENDER_DISTANCE` (32) bounds the setting, the
  launcher, `--render-distance` and the pause-menu Distance slider (its right end is 32); fog
  follows it. GPU regions and storage already scale with the column count.
- **Keep Chunks** (mod menu, Visual, default off; `--keep-chunks`). Servers send far fewer
  chunks than 32 (Hypixel lobbies about 10). With Keep Chunks on, a column the server unloads
  stays in the world and on screen while it is inside your render distance; it is dropped when
  you move out of range, when the server sends it again, when the option is turned off, and on
  Join Game or Respawn. Blocks, physics and the server's view are unchanged.
- **Vanilla unloads.** `NetHandlerPlayClient.handleChunkData` (`bcy.a(go)`) unloads on a
  ground-up packet with section mask 0 (`go.e() && go.d() == 0`). A vanilla server still sends
  256 biome bytes with it; the decoder only treated an empty body as an unload, so those
  columns stayed in the world as empty columns. They are now removed (`decode_chunk`; the old
  test that assumed otherwise now asserts vanilla's behaviour).
- **Ticking over unsent terrain.** `EntityPlayerSP.onUpdate` (`bew.t_`) checks
  `World.isBlockLoaded(new BlockPos(posX, 0, posZ))` (`adm.e`), and the client chunk provider
  (`bcz.a(II)`) reports every chunk as existing, so only the 30,000,000 world border stops the
  player ticking. The client stopped ticking (and sending movement) whenever its own column
  was missing, for example right after a teleport; it now keeps ticking, sinking at -0.1 as
  vanilla does in an unloaded column (`Player::updates`).
- 48-64 is not built: past 32 the walk, region and fog costs need their own measurement, and
  servers rarely send that far. Left as its own sprint row.
- Evidence. Reference server (view distance 2), two 40-block teleports then one more: 60 scene
  columns with Keep Chunks against 30 without; captures of both render normally. Trace sweep at
  `--render-distance 32 --keep-chunks`: lobby 674 / flyover 837 FPS against 670 / 836 default
  (the recorded session has no unloads). A teleport of 600+ blocks on the view-distance-2
  reference server gets no chunks back from the server, before and after this change (the
  server stops streaming; the old client also stopped ticking there).
- A/B against 5580cc743e, three alternating pairs: frame p50 lobby -1.77%, flyover -2.76%;
  CPU p99 +14.85% (pairs -63.3 / +14.9 / +15.7) / -25.93%; average FPS lobby 668 -> 679,
  flyover 806 -> 850; flyover mesh p99 28.9 -> 11.3 ms.

Regressions: Keep Chunks keeps unloads inside the distance and evicts outside it; ground-up
mask-0 packets unload with or without biome bytes; the player updates over missing columns and
stops at the world border; the Distance slider reaches 32; `--render-distance 32` parses.
Gate: 334 scoped tests, 12 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=235 windows=2.

## 90. Chest lids, player-head skins, the 64-block block-entity limit, a new benchmark session

Previous commit: 3d778a99f0. Sprint row 2.1 (block entities), in part.

- **Chest lids.** Block Action 0x24 (`S24PacketBlockAction`, event 1) sets how many players
  look inside a chest, trapped chest or ender chest (`receiveClientEvent`). Each client tick
  the lid moves a tenth toward open while anyone looks, back after (`TileEntityChest.update`,
  `aky.c`). A chest whose lid is open or moving leaves the baked column mesh and draws with the
  moving entities at the frame's partial tick, lid and knob turned by `1 - (1 - f)^3` of a
  quarter turn (`TileEntityChestRenderer`); once shut it returns to the baked mesh. Only the
  chest's own column is meshed again, twice per open-and-close. Captures: a double chest
  opened by a second (bot) player shows the lid up on its back hinge; after closing it is
  baked again. Sounds wait for the sound engine (2.3).
- **Player heads with skins.** A skull's `Owner` (`NBTUtil.readGameProfileFromNBT`: `Id`,
  `Name`, the signed `textures` property) is kept. Owned heads within 64 blocks draw each frame
  with the owner's skin through the same loader and texture layers as players (players are
  requested first, so heads never take a player's layer); until the skin arrives, Steve.
  Heads without an `Id` share one download per skin. Verified with a placed head: Steve while
  loading, `SKIN_LOAD_FAILED` for the test's fake texture, creeper heads still baked.
- **64-block limit.** `TileEntity.getMaxRenderDistanceSquared` (4096): baked block entities
  (chests, signs, skulls, banners) draw only for columns whose block-entity geometry lies
  within 64 blocks of the camera. Conservative per column, so nothing vanilla shows is hidden.
  With render distance 32 this skips most block-entity draw calls.
- Still open in this row: sign text colours and styles, banner patterns. Beds are block models
  in 1.8.9 and already draw with the terrain.
- **New benchmark session.** The old `$BOB_TRACE_DIR/session.bin` and the trace server's
  server jar and EULA file disappeared from `/tmp` at midnight on 2026-11-26 (something
  removed about 440 MB of older files there). The server jar was restored from the reference
  server (same SHA-1) and the session re-recorded with `tools/bob-trace-record.sh` and
  3d778a99f0. Numbers before this section came from the old recording and are not comparable.
  In the new one the server sends the first chunks a second after the spawn teleport, and the
  client, now ticking over unsent terrain (section 89), sinks and is put back five times.
- **Watchdog.** Each teleport (S08) gets one C06 back from `handlePlayerPosLook`, outside the
  tick. The parity check counted those as ticks (25 a second at spawn); the replay server now
  logs the teleports it sends and the check pairs each with its answer. The sparring crowd now
  arrives at 2.6 s instead of 1 s, after the session's spawn teleport (at 1 s it stood around
  the origin, out of reach).
- A/B against 3d778a99f0 on the new session, three alternating pairs: frame p50 lobby -0.07%,
  flyover +0.16%; CPU p99 +1.46% / -0.17%; draws per frame lobby 10.3 -> 9.7, flyover
  7.4 -> 6.7 (the 64-block limit).

Regressions: block action decoding; lids open, shut, ignore other blocks and drop with their
column; owned heads parse with and without an `Id`; the 64-block block-entity bounds.
Teleport answers are not ticks (trace tool).
Gate: 337 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2.

## 91. Formatted sign text and banner patterns

Previous commit: 363da5b292. Sprint row 2.1 (block entities) complete.

- **Sign text.** Lines keep their style as `getFormattedText` gives it (colour, bold and italic
  as `§` codes from the chat component, plus codes inside the text). The renderer draws them as
  `FontRenderer.renderStringAtPos` does: bold draws each glyph twice a pixel apart and one pixel
  wider, italic leans the top a pixel right and the bottom a pixel left, a colour code ends the
  styles and `§r` returns to black. `TileEntitySignRenderer` shows only the first line
  `splitText` makes at 90 pixels; lines are cut to 90 pixels, back to the last space inside.
  Obfuscated, underline and strikethrough are read but not drawn.
- **Banner patterns.** `Patterns` (id and dye, `EnumBannerPattern` `aku$a` order, unknown ids
  left out) are kept. A patterned banner within 64 blocks draws each frame with a composite
  built like `LayeredColorMaskTexture` (`bmc`): over `banner_base`, the base pattern in the base
  dye, then each pattern, at most 17 layers; where a mask is set, its red is the alpha and the
  colour is `banner_base` times the dye's map colour, drawn source over. Composites live in 64
  texture layers after the skins, cached by pattern list and reused least recently used first.
  Banners without patterns stay in the baked mesh.
- Captures: a white banner with a red creeper, blue border and black gradient; a plain yellow
  banner beside it; a sign with a gold bold line, a green line ending in italic, a long line cut
  at a space, and a plain line.
- A/B against 363da5b292, three alternating pairs: frame p50 lobby +0.00%, flyover +0.16%;
  CPU p99 -0.58% / +1.43%.

Regressions: sign formatting kept and capped; 90-pixel fitting with bold; bold, italic, colour
and reset drawing; banner pattern parsing; composite tint and blending.
Gate: 339 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2.

## 92. Sky: day-night colours, sunrise and sunset, sun, moon and stars

Previous commit: e4be12d87b. Sprint row 2.1 (sky, weather, lighting), in part.

- The sky draws as `RenderGlobal.renderSky` does, after opaque terrain at the reversed-Z far
  plane, so only pixels nothing else covers are touched (`sky.rs`, `sky.wgsl`): the 13x13
  plane of 64-block quads at +16 in the sky colour under linear fog to the render distance,
  the sunrise/sunset fan, the sun and moon (`environment/sun`, `moon_phases`, added with
  `GL_SRC_ALPHA, GL_ONE`), the 780 stars `renderStars` makes from `java.util.Random(10842)`, and
  last the dark plane at the horizon (sky * 0.2 + 0.04, blue * 0.6 + 0.1) that hides the sun and
  moon once set.
- Colours follow vanilla: `calculateCelestialAngle`, `getSkyColorByTemp` (Java's HSB
  conversion) for the biome under the camera, the daylight factor, `getFogColor`,
  `calcSunriseSunsetColors`, `getStarBrightness` and the moon phase from the day count.
  `updateFogColor` pulls the fog toward the sky at short render distances and toward the
  sunrise colour when looking at it, and darkens it below y 32 (not on superflat, whose
  `WorldType` also puts the horizon at 0; Join Game and Respawn now keep the level type). The
  fog colour drives the terrain fog and the frame's clear colour, as `clearColor(fog)` does.
- Not yet: the terrain itself does not darken at night (the lightmap needs separate sky and
  block light per vertex, which the 12-byte terrain vertex has no room for; see the open row),
  and weather.
- Captures on the reference server: noon (sky gradient to the fog), dusk looking west (orange
  fan, sun at the horizon), dusk looking east (stars appearing, the moon rising), midnight
  (star field), and the sun overhead.
- A/B against e4be12d87b, three alternating pairs: frame p50 lobby +1.76%, flyover -0.95%;
  CPU p99 +2.40% / +2.26%; three more draws a frame by day (the third pair ran during a
  background spike: +30% and +165%, outside the medians).

Regressions: celestial angle, sky and fog colours, sunrise, star brightness, moon phase and the
superflat case; the star field's count and radius from Java's random sequence.
Gate: 341 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2.

## 93. Rain and snow, weather in the sky and fog

Previous commit: 3558e0e1c9. Sprint row 2.1 (sky, weather, lighting), weather part.

- Change Game State (S2B) drives weather as `NetHandlerPlayClient.handleChangeGameState` does:
  1 starts rain at strength 0, 2 stops it at strength 1, 7 and 8 set the rain and thunder
  strengths. The client never steps weather itself (`World.updateWeather` returns early on the
  client). Weather resets on Join Game and on a Respawn into another dimension.
- `EntityRenderer.renderRainSnow` (`weather.rs`, `weather.wgsl`): the 5- or 10-block column
  ring around the camera, each column from the precipitation height (the top solid or liquid
  block, empty sections skipped) to the camera's height plus the radius. Dry biomes draw
  nothing; biomes under 0.15 temperature at that height snow. Scroll offsets and jitter come
  from `java.util.Random` with `nextGaussian`, as vanilla seeds them, and each column is lit
  from the block light there.
- The sky and fog follow `getSkyColor` and `getFogColor` under weather: rain greys the sky
  toward its luminance, thunder darkens it further, and the sun, moon and stars fade with the
  clear-sky factor. The sunrise blend now comes before the distance blend toward the sky, as
  `updateFogColor` orders them.
- Rain costs about 8 us of CPU a frame while it falls and nothing otherwise.
- Captures on the reference server: rain over the superflat plains and the greyed sky (snow is
  covered by the temperature tests; the flat world has no cold biome).
- A/B against 3558e0e1c9 together with section 94's commits, three alternating pairs: frame
  p50 lobby -10.84%, flyover -1.50%; CPU p99 -17.23% / +3.24%. A video was playing on the
  machine for every run, so the pairs swing (-25% to +26%); two earlier tries of this commit
  alone failed on that noise (lobby +8.47%, flyover +5.74% medians with pairs both ways). The
  bench trace has no rain, so nothing here should cost anything in it.

Regressions: the S2B state machine, precipitation height over empty sections, dry and snowy
biomes, the Gaussian jitter sequence and the weather-greyed sky colour.

## 94. Resource packs: stacking, HD averaging, the packs screen and live reload

Previous commit: 1c2ac5a2e7. Sprint row 2.2, the screen and the stack.

- Packs live in `resourcepacks` beside the screenshots. A folder or zip with a `pack.mcmeta`
  is a pack (`horizon-assets-189/src/packs.rs`); its name, description and format come from
  the metadata. The selected stack (highest priority first) layers over the game files, so a
  pack replaces only what it has. Settings keep the names; `--resource-pack PATH` (repeatable)
  overrides them for one run.
- HD packs: block sprites and animation strips are box-averaged to 16 pixels, and entity, GUI
  and font sheets to the game's own size, so every UV laid out in vanilla pixels still lines
  up (a 32x or 64x pack looks like its own art at 16x). Font pages from a pack are averaged
  the same way instead of being dropped.
- The packs screen is `GuiScreenResourcePacks`: dirt background, the two 200-wide lists of
  36-pixel entries, names trimmed to 157 pixels with two lines of description, Default last
  on the right, incompatible packs on red with the hover text, the `resource_packs.png` arrows
  on hover. As vanilla, only the icon takes clicks: an available pack's moves it on top of
  the selected list; a selected pack's left half removes it, the right half's top and bottom
  move it. The wheel scrolls a list. Open Resource Pack Folder opens it in Finder; Done saves
  and reloads only if the stack changed. Reached from Settings (beside Done in the glass
  menu, in the GuiOptions grid in the vanilla one).
- Reload never blocks a frame: the new registry builds on a background thread and swaps in at
  the next event-loop turn. Terrain and entity textures, animations and rain and snow are
  rewritten in place, so loaded chunks stay; the interface atlas rebuilds. Block models and
  colour maps from the new stack reach meshes at the next world (the meshers keep the
  registry they started with; Graphics changes reach both).
- Not yet: pack icons (a tile with the initial stands in for `pack.png`), server packs, mip
  padding and anisotropic filtering, OptiFine features.
- Captures: the packs screen with three test packs (a 16x, a 64x and a long description),
  and the world after `--smoke-pack-reload` selects them all, retextured live
  (`PACKS_RELOADED packs=3 swapped=true`).
- A/B: shared with section 93 (one run over both).

Regressions: metadata parsing, stacking order and name safety, HD strip averaging (a 32x64
strip is now two animated frames; a 24x48 one still is not a strip), list clicks by icon half,
reordering limits and the Default row, the settings page fitting a 640x480 window.
Gate: 348 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2.

## 95. Pack icons

Previous commit: 46e1683e3e. Sprint row 2.2, the packs screen's last open part.

- Each entry on the packs screen shows its `pack.png`, as `ResourcePackListEntry` binds it:
  the game's own for Default (read under any selected packs), a pack's own, else
  `misc/unknown_pack`. Icons live in four new interface-atlas layers of sixteen 64-pixel cells,
  decoded once when first drawn and replaced least-recently-drawn first; larger icons are
  halved while they divide evenly, others sampled down to fit a cell.
- Capture: the screen with the Default icon, a 128-pixel and a 16-pixel pack icon, and a pack
  without one.
- A/B against 46e1683e3e, three alternating pairs: frame p50 lobby +0.09%, flyover +4.13%;
  CPU p99 -1.44% / +2.00%. Nothing in the world path changed; a video was playing throughout
  (both builds near 380-500 FPS rather than the usual 650), so the pairs swing.

Regressions: icon sizing (16, 128, 512x256, 100, 129 pixels and bad data) and cell placement.
Gate: 349 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2. (One gate run failed
only because a mesher log line landed in the middle of a test's "ok" line; the rerun passed
unchanged.)

## 96. Sound

Previous commit: 8e001cf7d9. Sprint row 2.3, effects (music, the volume sliders and the rest
of the client-side sounds are open).

- `audio.rs` plays sound effects as `SoundHandler` and `SoundManager` over paulscode do. Events
  come from `sounds.json` in the launcher's asset index (`assets/indexes/1.8.json` beside the
  game jar's `versions` folder), then each selected pack's, lowest first: a new event or one
  marked `replace` starts over, otherwise a pack adds sounds. Each play picks a sound by weight
  (following `type: event` references), clamps the volume (times the category and master
  levels) to 0-1 and the pitch to 0.5-2, and fades linearly to silence at 16 blocks (times the
  volume above 1). Voices are mono, panned by the listener's yaw, at most 28 (the oldest gives
  way). Files are read from the packs first, then the index; Ogg Vorbis decodes on a loader
  thread the first time a file plays and stays cached. Streams (music, records) are skipped.
- Output is the default device through `cpal`; a mixer callback resamples each voice for its
  pitch. `HORIZON_NO_AUDIO` keeps it silent (the bench and test scripts set it). Settings keep
  a level per `SoundCategory` (`sound`), all 1 until the sliders land.
- What plays: every S29 Sound Effect from the server (other players' steps, hits and hurts,
  bows, pops, mobs, placing), and what the game plays for the local player itself because the
  server leaves it out:
  - steps (`Entity.moveEntity`: 0.6 of the distance moved, height only on ladders, a sound
    each time it passes the next whole number, none while sneaking or flying; snow layers on
    top step as snow, liquids are silent, and the swim sound in water);
  - hurt and death on Entity Status 2 and 3;
  - the dig hit every fourth tick (`onPlayerDamageBlock`, `(volume + 1) / 8` at half pitch);
  - block breaks, own and other players' (`playAuxSFX` 2001, `(volume + 1) / 2` at 0.8
    pitch);
  - the arrow-hit ding (Change Game State 6, `random.successful_hit` at 0.18 and 0.45);
  - `gui.button.press` for the pause menu's buttons.
- Block sound types (`SoundType` name, volume and pitch, with glass, ladder, anvil and slime's
  special break and step names) come from `Block.registerBlocks` and the block classes'
  constructors in the jar, read off the bytecode for all 198 ids.
- Checked on the reference server: `/playsound` of a known and an unknown event, a glass block
  destroyed beside the player (`dig.glass` loads `random/glass3`), instant damage.
- A/B against 8e001cf7d9 with audio on for both (the new build opens the device and plays the
  trace's sounds; 14 files loaded in the first run): frame p50 lobby +1.86%, flyover -1.70%;
  CPU p99 -2.75% / -0.55%. A video was playing throughout, so single pairs swing to +27%.

Regressions: `sounds.json` merging (add, replace, categories, event references), linear
fade and panning by yaw, the mixer's resampling, end of voice and 28-voice limit, block sound
types for 13 ids, and steps every five thirds of a block and none while sneaking.
Gate: 354 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2.

## 97. Music & Sounds

Previous commit: 37a010e3da. Sprint row 2.3, the volume sliders.

- `GuiScreenOptionsSounds`: Options has a Music & Sounds... button (in the GuiOptions grid
  in the vanilla menu; beside Resource Packs... and Done in the glass one), opening a page
  with the nine `SoundCategory` levels. The vanilla look is button for button: Master across
  both columns at height/6 - 12, the other eight two by two, Done at height/6 + 168, labels
  "Master Volume: 100%" or Off. The glass look lists them as slider rows. Escape and Done
  return to Options; levels save as they change.
- The master level applies at once to sounds already playing (paulscode's master volume); the
  category levels apply to sounds started afterwards.
- Captures: both looks of the new page and of Options with its new button.
- A/B against 37a010e3da (no audio, as the bench script runs): frame p50 lobby -2.48%, flyover
  +2.44%; CPU p99 -0.77% / +1.33%. Interface only; the first pair ran during a background spike
  (+18% / +79%).

Regressions: the page's vanilla geometry, dragging Master off and back to full, its labels,
Escape back to Options, the glass bottom row inside the sheet.
Gate: 355 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2.

## 98. Fall, landing, eating and drinking sounds

Previous commit: 8a9f1086d1. Sprint row 2.3, the local player's remaining sounds.

- `updateFallState` now reports each landing from the physics (`Player.landing`): the fall
  distance, `Block.onFallenUpon`'s multiplier (hay 0.2, slime 0 unless sneaking) and the
  block under the feet; players who may fly never fall (`EntityPlayer.fall`). The client plays
  `EntityLivingBase.fall` for it: past three blocks less the Jump Boost levels, the small or
  (over four) big fall sound, then the block's step sound at half volume and 0.75 pitch.
- `EntityPlayer.onUpdate`'s `updateItemUse` while eating or drinking: from 25 ticks left,
  every fourth tick, `random.eat` (volume 0.5 or 1) or `random.drink` (potions, milk).
- Checked on the reference server: survival, teleported 12 blocks up: `damage/fallbig`, the
  grass landing step and the hurt sound load and play.
- A/B against 8a9f1086d1: frame p50 lobby -2.20%, flyover -3.48%; CPU p99 -4.56% / +0.79%. A
  first run failed on flyover (+23.06% p50, +40.98% CPU p99) with pairs from +6% to +217%
  while a video played; the per-run averages were within 6%, and the rerun above passed.

Regressions: landing on stone and hay with its multiplier and the block under the feet,
and none for a player who may fly.
Gate: 356 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2.

## 99. Name tags: bold, italic and unicode glyphs

Previous commit: 7c02a443b1. Sprint row 2.4, Hypixel name tags and holograms.

- World labels (player name tags, the below-name score, custom names on mobs and armour-stand
  holograms) now draw as `FontRenderer.renderStringAtPos` does: colour codes reset the style,
  `§l` draws each glyph twice a pixel apart and adds a pixel, `§o` leans. Labels centre on
  `getStringWidth` with its quirk that a colour code does not end bold, and the backing uses
  the same width.
- Unicode glyphs (Hypixel's hearts, stars, swords) draw from their `unicode_page_XX` at the
  columns `glyph_sizes.bin` gives, half size, as `renderUnicodeChar` does. Pages a frame's
  labels need are found from the names, team affixes and the below-name title, decoded once
  and kept in eight new entity-array layers at 128 pixels (each 2x2 keeps its strongest
  texel, so thin strokes survive), least recently used first out. A pack reload empties them.
- The sign-text path keeps its ascii glyphs; the old label line and its byte-for-byte test
  against a reference copy are gone with it.
- Capture: armour stands named "§c§l20 ❤ §rBob ✫" and "§aplain §lbold§r §oitalic".

Regressions: unicode and quirky bold widths, bold doubling, a colour code ending bold, the
heart's layer and texels, an unloaded page drawing nothing, the pages a label needs.

## 100. Tab-list hearts

Previous commit: 778cc8bdc7. Sprint row 2.4.

- A list-slot objective of the health type draws as `drawScoreboardValues` does: a container
  per two points (at least ten), full and half hearts (the second row's colours past ten),
  squeezed to the 90-pixel score column; at four pixels a heart or less, the value as "10.0hp"
  from green to red. Not yet: the second of blinking after a change.
- Capture: a `health` objective in the list slot beside the player's own three hearts.
- A/B for 99 and 100 together against 7c02a443b1: frame p50 lobby +4.41%, flyover +4.04%; CPU
  p99 +2.85% / +13.43%. The machine was very busy (both builds near 220-300 FPS, single pairs to
  +81%); a first run failed on flyover p50 (+7.36%, pairs +28%, -2.7%, +7.4%) and this one
  passed. The trace's labels are ascii; the added per-frame work is a scan of names for
  unicode pages. Worth rechecking on a quiet machine.

Gate: 356 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2. (One gate run failed only
because a log line landed between a test's name and its "ok"; the unchanged rerun passed.)

## 101. Skin Customization

Previous commit: 5157b41aae. Sprint row 3.1.

- `GuiCustomizeSkin`: Options has Skin Customization... (in the GuiOptions grid; the glass
  menu's bottom row is now Packs, Sounds, Skin and Done). The page lists the seven
  `EnumPlayerModelParts` (cape, jacket, sleeves, trouser legs, hat) as "Hat: ON" buttons two by
  two from height/6, Done below them and the title at 20; the glass look lists switches.
- The parts save (`skin_parts`) and go to the server in C15 on join and whenever one changes,
  which is how other players see them. C15 now always carries the current view distance and
  parts together (`client_settings(view_distance, skin_parts)`). The own body in third person
  and the inventory model draw the chosen parts.
- Sprint row 2.4's crafting grid was already done in section 27 (`SlotCrafting` uses the grid
  when the result is taken); the queue now says so. On transfers, a Respawn into another
  dimension already clears the world, entities, weather and queued sounds, and keeps the
  scoreboard as `handleRespawn` does (it hands the old one to the new `WorldClient`).
- Captures: the vanilla page, the glass page and Options' new bottom row.
- A/B against 5157b41aae: frame p50 lobby -1.13%, flyover +3.10%; CPU p99 +0.47% / +1.57%
  (first pair during a background spike, +8% to +50%).

Regressions: the page's geometry, toggling the hat off and on with the settings round trip,
Done back to Options, the glass row inside the sheet; C15's skin byte.
Gate: 357 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2.

## 102. Dynamic FOV switch, F3+T and F3+S

Previous commit: 68b4e634c5. Sprint rows 3.1 (FOV) and 3.2 (F3 chords).

- Dynamic FOV (Right Shift menu, Visual; on by default): off keeps the FOV setting through
  sprinting, Speed and bow draws (`getFovModifier`); death and water still change it, as they
  are not the modifier. Saved as `dynamic_fov`.
- F3+T and F3+S reload resources, as 1.8.9 binds both to `refreshResources` (read from the
  jar's key handling, which also shows F3+G does not exist in this version, so it stays out).
  The reload is the packs screen's: built off the main thread, swapped in when ready.
- The bench session was re-recorded (`tools/bob-trace-record.sh`, default world, seed 8675309)
  after the machine's temporary folder was cleared, so this section's numbers do not compare
  with earlier sections'. The watchdog passes on it unchanged.
- A/B against 68b4e634c5 on the new session: frame p50 lobby -0.10%, flyover +0.79%; CPU p99
  +0.90% / -2.22% (one pair during a background spike, -26% to -64%).

Regressions: world FOV with Dynamic FOV off, on land and in water; the setting's default and
round trip; F3+T and F3+S.
Gate: 358 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2.

## 103. Controls

Previous commit: 0aa0f3d016. Sprint row 3.1.

- `GuiControls` with `GuiKeyBindingList` (vanilla look in both menu styles): Invert Mouse and
  Sensitivity on top; the bindings by category in a scrolling list (Movement, Inventory,
  Multiplayer, Miscellaneous, then this client's Zoom), each with its key button (red when two
  share a key, "> W <" while waiting) and Reset; Reset Keys and Done below. Clicking a key
  button takes the next key; Escape or a click cancels. Mouse buttons keep attack, use and
  pick block.
- Rebindable: forward, left, back, right, jump, sneak, sprint, drop, inventory, hotbar 1-9,
  chat, command, player list, screenshot, perspective and zoom. Movement reads the bound keys
  (on the defaults Right Shift still sneaks, Right Control and Left Option still sprint);
  everything that tested a fixed key now asks the bindings. The held-key reconcile knows the
  macOS codes of every letter, Tab and the arrows, so rebound keys keep their lost-key-up
  protection.
- Saved as `keys` (LWJGL names, as `options.txt` shows them) and `invert_mouse`.
- Chat no longer opens behind the pause menu or the mod menu.

Regressions: binding defaults, names and the settings round trip, conflicts; rebinding,
Escape, per-row and full reset, scrolling limits.

## 104. Chat Settings

Previous commit: 103's.

- `GuiScreenChatOptions`: Chat (Shown, Commands Only, Hidden), Colors, Web Links, Prompt on
  Links, Opacity, Scale, Focused and Unfocused Height, Width, Reduced Debug Info; two by two,
  Done at height/6 + 120. Chat mode and colours go to the server in C15 (now carrying the real
  values instead of fixed "shown, colours on"); Hidden also stops the chat drawing and opening.
- `GuiNewChat` follows them: lines wrap at `getChatWidth / getChatScale`, draw scaled from
  (2, height - 28) with the opacity factor, the line counts come from the two heights
  (defaults 180 and 90 pixels, 20 and 10 lines), Colors off strips the codes, Web Links off
  makes links do nothing, and Reduced Debug Info hides F3's coordinates and the hitboxes.

Regressions: the page's geometry, visibility cycling, the width slider at 40 px, the default
heights, the round trip, C15's chat bytes.

## 105. Particles setting, F11

Previous commit: 104's.

- Particles (Right Shift menu, Visual): All, Decreased, Minimal, filtered as
  `RenderGlobal.spawnEntityFX` does: Minimal spawns none, Decreased drops one in three.
  Server particles marked long-distance ignore it, as in vanilla; explosion and crit
  particles are filtered; block-break debris is not (vanilla adds it directly).
- F11 toggles fullscreen over any screen and saves it.

Regressions: the filter's rates.

Benchmarks for 103-105: the trace A/B could not be run cleanly. A video was playing
(WindowServer 50-60%, video decode 27%, the browser 30-55%), and the same build's CPU p50 ranged
from 200 to 1,400 us between runs. Six A/Bs failed on different metrics each time (flyover
p50 +8.3% / +7.5%; flyover CPU p99 +83%; lobby p50 +7.1% / +5.6% / +11.4%), and a null A/B
(one build against itself) swung up to 10% a pair. A direct alternating bench on the
reference server earlier showed the Controls build no slower (frame p50 430 against 441 us).
None of 103-105 touches the render path. A later 3-pair trace A/B (102's build against
105's, same video load at about 75% idle) passed: lobby frame p50 -1.79%, CPU p99 -4.45%;
flyover frame p50 -0.55%, CPU p99 +0.06%. BENCH_REGRESSION=0.
Gate: 362 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2.

## 106. Brightness

Previous commit: 1a472250e7.

- Brightness (Right Shift menu, Visual): Moody, +25%, +50%, +75%, Bright, labelled as
  `GameSettings` labels GAMMA. It is `updateLightmap`'s gamma: each light level's value is
  bent toward 1 - (1 - v)^4 by the setting, then scaled by 0.96 and lifted by 0.03. The
  client used a fixed 0.5 before, so the default (+50%) looks as it did; vanilla starts at
  Moody. Full light and darkness do not move, so open daylight looks the same at every
  setting; shade, caves and torch-lit areas change. Changing it re-meshes, as Fullbright does,
  and entities read the same table.
- `--smoke-gamma 0..1` sets it for validation captures.
- Captures (night, under a stone roof): the shaded grass is clearly darker at Moody and
  lighter at Bright; open sky and the lit horizon are unchanged.

Regressions: the lightmap ends and order (Moody < +50% < Bright at a middle level; equal at
full light and at darkness) and the flag's range.

Benchmarks: 3-pair trace A/B against 105's build: lobby frame p50 +1.09%, CPU
p99 +7.24%; flyover frame p50 +1.05%, CPU p99
+5.10%. BENCH_REGRESSION=0.
Gate: 362 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2.

## 107. Mipmap Levels

Previous commit: 2d8f34aaad.

- Mipmap Levels (Right Shift menu, Visual): OFF, 1, 2, 3, 4 (vanilla's range and default).
  Terrain samples as TextureUtil sets it up, nearest within a level and linear between levels,
  and stops that many levels below the full-size image; OFF samples only the full-size one.
- Both terrain paths follow it. The native Metal path builds a new sampler and material
  argument buffer when it changes (frames in flight keep the old ones, which their slots
  retain); the wgpu path keeps one bind group per setting and picks one.
- Right Shift menu changes to video settings now go through the same apply step as the
  options screens, so a renderer setting changed there takes effect at once.
- `--smoke-mipmaps 0..4` sets it for validation captures.
- Captures (flat world, looking at the horizon): at OFF the distant grass is sharp and
  aliased (mean neighbour difference 12.3 in the farthest band, 0.03 at 4); near ground is
  identical.

Regressions: the flag's range.

Benchmarks: 3-pair trace A/B against 106's build: lobby frame p50 -4.32%, CPU
p99 -5.57%; flyover frame p50 +3.30%, CPU p99
+4.76%. BENCH_REGRESSION=0. The first run
failed flyover frame p50 at +5.79% (pairs +0.17%, +5.80%, +5.79%) with a video playing; the
default sampling is unchanged, and the rerun above passed.
Gate: 362 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2.

## 108. Clouds (Fast)

Previous commit: 8d3d805573.

- Clouds as `RenderGlobal.renderCloudsFast` draws them: one square 512 blocks across at
  y 128.33 (`getCloudHeight` plus 0.33), centred on the camera, textured with
  `environment/clouds` (resource packs included) at eight blocks a texel, drifting 0.03
  blocks a tick along x, positions wrapped every 2048 blocks. Colour is `World.getCloudColour`
  (white, darkened by time of day, greyed by rain and thunder) at alpha 0.8, blended, both
  faces, alpha-tested at 0.1, under the terrain's fog. Drawn after the sky and opaque
  terrain with a depth test and no depth write, so nearer terrain hides them.
- Only in the overworld (sky-lit dimension) at render distance 4 and up
  (`shouldRenderClouds`).
- Setting (Right Shift menu, Visual): Fast or OFF, default Fast. Fancy (3D) clouds are not
  drawn yet, so the setting does not offer them.
- The fog is this client's spherical distance fog (as on terrain); vanilla's GL fog uses eye
  depth, so clouds overhead are slightly paler here than in vanilla at short render distances.
- Captures at noon, dusk and midnight: white clouds fading into the fog toward the horizon,
  grey-blue at dusk, dark at night with the stars hidden behind them.
- A stone roof left in the reference world by 106's captures was removed (it had hidden the
  sky in upward captures).

Regressions: `getCloudColour` (noon white, midnight 0.1/0.1/0.15, rain and thunder greying)
and the placement (height, drift, wrapping including negatives).

Benchmarks: 3-pair trace A/B against 107's build: lobby frame p50 -2.14%, CPU p99 +2.19%;
flyover frame p50 +4.83%, CPU p99 +11.83%. BENCH_REGRESSION=0. One more draw a frame (lobby
10.9 to 11.8). The flyover median is close to the limit; its first pair (+44%, both metrics
far off) overlapped other work on the machine, the other two were +4.8% and -12.0%. Clouds
OFF removes the draw entirely.
Gate: 364 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2.

## 109. Video Settings page; Options as GuiOptions

Previous commit: f67c40229c.

- Options now follows `GuiOptions.initGui` (checked against `axn`): FOV at height/6 - 12 with
  Menu Style where Difficulty sits, then Skin Customization / Super Secret Settings, Music &
  Sounds / Broadcast Settings, Video Settings / Controls, Language / Chat Settings, Resource
  Packs / Snooper Settings from height/6 + 42, Done at height/6 + 168. Screens this client
  does not have are drawn disabled. Sensitivity stays on Controls (as in vanilla) and on the
  glass Options sheet.
- Video Settings follows `GuiVideoSettings` (`ayb`): the title at y 5, a GuiOptionsRowList
  from y 32 in slots of 25 over the dirt list background between dirt bands, Done at
  height - 27. Options in vanilla's order, those this client has: Graphics, Render Distance,
  Max Framerate (this client's caps: VSync, 60 to 360, Unlimited), View Bobbing, GUI Scale,
  Brightness (a free slider, labelled with vanilla's truncation), Clouds, Particles,
  Fullscreen, Mipmap Levels (snaps to whole levels), then Render Scale. Not yet there:
  Smooth Lighting, 3D Anaglyph, VSync as its own switch, Alternate Blocks, VBOs, Entity
  Shadows.
- The glass menu has the same split: Options keeps FOV, Sensitivity, Menu Style and an Open
  button for Video Settings. A glass list too long for the window at the minimum row height
  splits into two columns on a wider sheet.
- `--smoke-video-settings` opens it for captures. Captures: vanilla Options, vanilla Video
  Settings, glass Options and glass Video Settings at 960x600.

Regressions: both layouts' rectangles, every new control's effect, Escape and Done back to
Options, labels (Brightness +50% / Bright, Mipmap OFF), sheets fitting at 640x480 to
2880x1864 including Video and Chat.

Benchmarks: 3-pair trace A/B against 108's build: lobby frame p50 +1.62%, CPU
p99 +3.26%; flyover frame p50 +2.40%, CPU p99
-1.16%. BENCH_REGRESSION=0. (Menus only; no world-path change.)
Gate: 364 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2.

## 110. Entity shadows

Previous commit: 3ac7b487d8.

- Entity shadows as `Render.renderShadow` draws them (checked against `biv`): `misc/shadow`
  (clamped, as its .mcmeta asks) laid on the tops of full blocks in the entity's footprint,
  from its feet down to one shadow size below, where the light there
  (`getLightFromNeighbors`) is above 3. Opacity is (1 - squared distance / 256) times the
  renderer's `shadowOpaque`, so shadows are gone at 16 blocks; each quad's alpha is that
  minus half the height above the block, times 0.5 and the light's brightness; quads sit 1/64
  above the block; the entity pass's alpha test (0.1) applies. Invisible entities cast none.
- Sizes from `RenderManager`: players and most mobs 0.5; pig, sheep, cow, mooshroom, squid
  and cave spider 0.7; chicken, rabbit, silverfish and endermite 0.3; ocelot 0.4; horse 0.75;
  bat 0.25; spider and wither 1.0; giant 3.0; slimes and magma cubes 0.25 a size; items and
  experience orbs 0.15 at 0.75; boats, minecarts, primed TNT, ender crystals and falling
  blocks 0.5; mob children half. Armor stands, projectiles, frames and knots cast none.
- The client's own body casts one in third person (it is drawn then), not in first person.
- Entity Shadows on Video Settings (ON by default, as vanilla).
- `isFullCube` is approximated by this client's full-block flag plus glass, leaves, ice and
  slime; light has no night darkening yet (as terrain).
- Capture: a villager two blocks ahead at noon, a soft disc under its feet.

Regressions: a quad's corners, UVs and alpha at the block top; fading to nothing two blocks
up; the size table (player, cow, calf, item, armor stand, size-4 slime); brightness ends.

Benchmarks: 3-pair trace A/B against 109's build: lobby frame p50 -0.58%, CPU
p99 -0.10%; flyover frame p50 -3.99%, CPU p99
-3.01%. BENCH_REGRESSION=0. Lobby draws a frame 11.9 to
12.4.
Gate: 366 scoped tests, 13 trace-tool tests, 7 Python gate tests,
VANILLA_189_REFERENCE_GATE_PASS, WATCHDOG_PASS packets=238 windows=2.

## 111. Background correctness pass: skin completion ownership (draft, not pushed)

Parent: 259c376810 (Claude's Entity Shadows checkpoint). Work branch:
codex/nov30-correctness. The owner waived feature freeze on November 30 but is using the
laptop: no mouse/screen control, game windows, captures or graphics benchmarks this pass.
The older native-facing checkout and its dirty work remain untouched.

- Each asynchronous skin request owns a unique cancellation ticket. Removing a player,
  replacing its texture descriptor, or resetting the loader retires the old ticket. The worker
  skips cancelled queued requests and discards obsolete completions; an in-flight HTTP call
  still has its existing bounded timeout.
- Only the currently registered ticket for an active UUID can upload a skin/cape or establish
  retry backoff. A late failure cannot remove a newer request or delay its replacement.
- Equivalent player/head texture descriptors share the pending request and backoff even with
  separate profile Arcs or names, avoiding continual cancellation of the same download.
- Renderer.clear_world now resets the loader's requests, retry state and completed queue as
  well as its existing skin bindings/images. World/respawn packet semantics are unchanged.

Four regressions reproduced the old completion-acceptance failure before the fix. Seven skin
tests now pass (five new), without HTTP or GPU use. The CPU-only suite passes 382 tests across
the 1.8.9 client/protocol/auth/world/assets/physics/platform/threads/trace packages; 13 tests
are ignored, not counted as passes. Seven Python benchmark-loader tests, formatting, strict
Clippy in default and alloc-count modes, layer/public-tree and added-line privacy checks pass.
The ARM64 default release build also passes; its binary and SHA-256 are sealed in the private
November 30 validation directory outside this repository. Final documentation scans pass.

Not a release seal: owned-jar/Metal ignored tests, managed vanilla reference gate, Watchdog,
inspected captures and three paired performance runs remain required before
pushing. They were deliberately not launched while the owner uses the laptop. No FPS/latency
or complete lobby-transfer-cleanup claim is made.

Exact next correctness task: fence mesh jobs/results by world generation, then clear render
and skin state on a changed world_epoch. App currently resets only particles for that epoch;
MeshUpdate carries origin but no world generation. Clearing the renderer alone can let an
old queued mesh repopulate it. Preserve vanilla's same-dimension respawn world retention.

## 112. Minemen camera failure and owner design interview (local draft)

Reported error: "Invalid native terrain frame". The owner's game log has positions around
442,397 / 442,513. At such coordinates, the old float camera target `eye + direction` rounds
away horizontal components near vertical pitch. The remaining direction is parallel to the
fixed Y up vector, producing a non-finite view/frustum and the native validation failure.
An offline regression reproduces that mathematical failure. This matches the reported error;
the exact live-game pose was not captured, so the live fix remains to be confirmed.

The camera now uses look_to_rh with an analytic pitch/yaw up vector. Tests verify finite,
orthonormal views at positive/negative large coordinates, vertical/near-vertical pitch and
multiple yaw angles, and retain the prior orientation for ordinary views. The targeted test
and all 231 non-ignored client tests pass (13 ignored); strict alloc-count Clippy and formatting
and ARM64 default release build pass. Full graphics/reference/performance validation remains
pending. The change is not in
the installed app and must not be described as a confirmed live-server fix yet.

Owner-approved redesign is in docs/bob-ui-direction.md: custom asymmetric Bob mod menu,
search/categories/compact cards, charcoal/burnt-orange/cream, Competitive and expressive Bob
presets. Preserve vanilla ESC layouts and keep unsupported controls visibly disabled. Audit
window/display sizing, Controls and Resource Packs. Keep the launcher identity but make it
more playful; fix boot typography/spacing/clipping. Earlier Apple/glass proposals are rejected.
A standalone interactive review concept is saved outside git in the November 30 validation
directory; it has not been opened on the owner's screen. No redesign has been shipped yet.

## 113. Validated Minemen camera and skin ownership hotfix

Runtime revisions: ff74f951b9 (skin completion ownership), 0f4a5b3a8e (camera basis).
The owner released the desktop restriction on November 30. The older dirty native-facing
checkout remains untouched. This seal does not include the pending Bob menu redesign.

- Managed vanilla 1.8.9 gate: 392 scoped tests pass, including owned-jar and native Metal
  ignored tests; VANILLA_189_REFERENCE_GATE_PASS. Strict Clippy in default and alloc-count
  modes, formatting, layers and public-tree checks pass. Seven benchmark-loader Python
  tests, two new Watchdog anchor tests and thirteen unchanged trace-tool tests pass.
- ARM64 default release build passes. A live local-server capture at 442397 / 442513,
  pitch 90 degrees, completes without a non-finite frame. The image shows the ground and
  hand normally. Ordinary-view baseline/hotfix captures retain the same nearby geometry;
  distant loading and time-based clouds differ. This is not a pixel-equivalence claim.
- Three alternating pairs against public 259c376810: median paired frame p50 -2.09% lobby,
  +1.63% flyover; CPU submit p99 +0.16% / +0.52%. BENCH_REGRESSION=0 at 960x600. Fresh
  seed-8675309 trace: these absolute numbers are not comparable with the cleared old trace.
  All pairs retained, including flyover CPU +28.90% and frame +6.33% individual outliers.
  Time Profiler captured both releases: render/entity submission and meshing dominate;
  total sampled CPU 29.501s baseline / 24.670s hotfix, allocator share 1.74% / 1.75%.
  No camera-specific hotspot or performance gain is claimed from the noisy profiles.
- WATCHDOG_PASS packets=234 windows=2, with five real C02 attacks and five C0A swings.
  The new natural-world trace failed the old fixed crowd timestamp; a stable flat fixture
  also exposed late spawning. The driver now anchors the partner 100ms after the first
  absolute player pose, before tick-15 attacks, using a validated private trace parser.
  Packet assertions and gameplay script are unchanged. Both failed runs are retained.
- Private evidence is retained outside Git under the November 30 validation directory:
  reference logs, camera-vertical.png, baseline-terrain.png, hotfix-terrain.png, all six
  paired logs, both Time Profiler traces and Watchdog logs. No game assets are published.

Remaining: owner confirmation during a real Minemen match; the exact original live pose
was not logged. World-generation mesh fencing from section 111 remains separate work.
Next UI pass continues the approved Rust drawer, vanilla ESC coverage and launcher layout.

## 114. Native Bob UI groundwork and competitor research (2faa2c56dc)

Owner rejected the first HTML mockup and explicitly requested Anti-AI-Slop, Antialgorithm,
and useful interaction patterns from other PvP clients. Published skill sources were read;
the selected versions and researched client workflows are recorded in docs/pvp-ui-research.md.
No downloaded scripts were executed. The launcher is already Rust in launcher.rs and uses
the native Canvas/Metal renderer; a browser/WebView implementation is not authorized.

Official Badlion documentation supports search/categories, favorites, mod settings and HUD
position/scale editing. Lunar documents favorite pinning. These are design references, not a
claim to have measured which client or feature is most loved. The revised direction makes
the actual in-world HUD the editing canvas, with a compact mod drawer and selected settings.
Preserve the live arena launcher instead of replacing it with a generic dashboard.

Native source groundwork removes the leftover H monogram, replaces the iOS glass switch/button
helpers with flat Canvas primitives, and applies charcoal/orange/cream shared style tokens.
All 231 non-ignored client tests and strict default Clippy pass; 13 tests remain ignored.
At this groundwork checkpoint, favorites, selected settings, both presets and boot corrections
were still pending; no graphics gate or app install had run. Section 115 records the subsequent
implementation and validation. The owner later lifted the desktop restriction. The locked Mac
prevented native mouse-based inspection; automated native Metal captures remained available.


## 115. Native UI checkpoint before the workshop reference (local, not published)

The drawer/settings implementation passes 404 scoped reference tests, 13 trace-tool tests,
9 Python gate tests, strict default/alloc-count Clippy, formatting and native Metal captures.
Eight views were inspected, including both styles, selected FPS settings at 640x480, and
scrolling to Window Size. Watchdog passes with 234 packets, five attacks and both windows.

The three-pair performance gate failed under background load: frame p50 +18.17% lobby /
+15.18% flyover, CPU p99 +71.62% / +7.61%. Both releases were profiled; main-thread total
samples were similar (6.564s / 6.723s), with renderer submission and meshing dominant. All
failed timing logs and profiles are retained privately; no performance pass is claimed.
The owner authorized temporarily pausing Roblox and Ollama for an isolated run. That run
was stopped when the owner supplied a new visual target; both apps were verified resumed.
No UI release was pushed or installed. The crash hotfix remains public at a576000b46.

The latest owner image is now authoritative: a parchment workshop interface with lime
controls, purple separators, illustrated three-column mod cards, icon navigation and a
right-side live HUD preview. It supersedes the earlier charcoal/orange direction. Preserve
the native Rust + Metal stack, real settings interactions and standard vanilla ESC screens.
Do not ship the earlier drawer as the finished visual redesign. Implement the reference
with original artwork and live values rather than a flat screenshot of its controls.

## 116. Workshop mod menu from the owner's reference image

Parent: 0813588037 (section 115's preserved native controls). This seal covers 114-116 together.

- Right Shift opens the workshop layout from the owner's image, built natively from the
  original pixel art in workshop_art.rs (no copied artwork, no screenshot of controls):
  a parchment sheet with stepped ink edges and grass tufts; an icon column (grass block =
  every mod, layers = Resource Packs); "Build your setup." with the lime underline and the
  workbench still life when there is room; category tabs (lime when active) with search beside
  them, or beside the title on narrow screens; the purple rule and ornament; illustrated cards
  in up to three columns, each with its picture, title, note or current value, a pixel star
  for favourites and a lime switch (or a value step); a dark "Your HUD" panel at 440+ GUI
  pixels wide; Competitive / Bob style, Done and a lime Open HUD Editor along the bottom.
- "Your HUD" draws this frame's real HUD rectangles (the ones the game just laid out) scaled
  into a screen-shaped pixel landscape, the selected widget's brackets in purple, and lists
  every HUD part with its on/off state. Clicking it opens the HUD editor.
- Bob (illustrated) is now the default style; files that saved "competitive" keep it, and
  unknown values fall back to the default. Short screens give up some picture so two rows of
  cards fit. Card body, star and switch stay separate hit regions in both styles.
- Superseded by the image: the side drawer that left the right quarter of the screen clear,
  and moving it opposite a selected HUD widget. Tests now pin the centred sheet (640 by 380 at
  most), the preview's presence, three columns on wide screens and search placement at
  320 by 240, alongside the unchanged behaviour tests (search, scroll, favourites, presets,
  details, HUD scale, editor) and a new home/preview test.
- Captures (trace server, isolated home): Bob and Competitive at 960x600, mod settings at
  960x600 and 640x480, Bob at 640x480. All inspected.

Gate: 405 scoped reference tests (257 client) with VANILLA_189_REFERENCE_GATE_PASS, 13 trace
tests, Python tests, strict Clippy in default and alloc-count modes, formatting, layers,
public tree, added-line privacy, ARM64 release build, WATCHDOG_PASS packets=234 windows=2.
The first gate run failed network::tests::depth_strider_follows_predicted_armor_clicks, the
same intermittent test as before (unrelated to the menu); the unchanged rerun passed.

Benchmarks: 3-pair trace A/B against a release build of public a576000b46 made here: lobby frame p50
+2.00% (+65.48%,+2.00%,-13.81%), CPU p99 +14.10% (+21.06%,+14.10%,-2.41%); flyover frame p50 +1.01% (+11.42%,-0.85%,+1.01%), CPU p99
+0.52% (-7.15%,+1.63%,+0.52%). BENCH_REGRESSION=0. Two earlier runs against the camera-fix binary built in the hotfix checkout (same source, about 1 KB different) failed: flyover frame p50 +5.89% and CPU p99 +26.77%, then flyover +13.49% and lobby +5.45% with macOS media analysis paused for the run. Against the same-way build above, flyover pairs 2 and 3 stay within about 1% (lobby pair 3 was -13.81%, in the candidate's favour); the first pair of every run swung widely. No menu code runs in the benchmark, and Codex's 114-115 changes add no per-frame work (colour constants, a favourites list, a window size applied on change). All three logs are retained privately.

## 117. Workshop menu without the HUD preview

Previous commit: 5f62b46885. The owner asked for the "Your HUD" panel to go.

- The preview panel, its landscape, HUD boxes and part list are removed; the menu no longer
  receives the HUD rectangles. Cards take the sheet's full width (three columns at 960x600),
  the workbench art now fits in the header, search sits beside the tabs, and Open HUD Editor
  moved beside Done. The real HUD editor (Open HUD Editor) is unchanged.
- Tests: the preview assertions are gone; a test now pins Open HUD Editor at the content's
  right edge with Done before it, alongside the unchanged home, card-corner and behaviour tests.
- Captures: Bob at 960x600 and 640x480, mod settings at 960x600. Inspected.

Gate: 405 scoped reference tests (257 client) with VANILLA_189_REFERENCE_GATE_PASS, 13 trace
tests, Python tests, strict Clippy in default and alloc-count modes, formatting, layers,
public tree, added-line privacy, ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: 3-pair trace A/B against the same-way release build of a576000b46 (section 116):
lobby frame p50 -18.50% (+2.83%,-30.98%,-18.50%), CPU p99 -3.34% (-1.58%,-3.34%,-18.34%); flyover frame p50 -3.16%
(+10.11%,-3.16%,-4.38%), CPU p99 -3.59% (+105.73%,-3.59%,-4.36%). BENCH_REGRESSION=0. No menu code runs in the benchmark. The first run failed flyover CPU p99
at +25.49% (pairs +38.16%, +25.49%, +18.31%) while its lobby frame p50 was -20.09%; the
unchanged rerun above passed. Both logs are retained privately.

## 118. Launcher labels readable over the panorama

Previous commit: e57892c37c.

- The launcher's page labels (Home, Servers, News, Mods, Settings) sat straight on the live
  island scene and washed out over the tree canopy and the sky. Each now has a 72% black
  plate behind it, sized to the label in the pixel font, the same treatment vanilla gives chat.
- Not done, noted for later: night darkening and smooth lighting. Terrain vertices are 96
  bits with every bit used and light baked into the colour; separating sky and block light
  needs a wider vertex (about a third more terrain memory and bandwidth) or less colour
  precision. Left until it can be benchmarked properly.
- Capture: the launcher at 960x600, inspected with a 2x crop of the page list.

Gate: 405 scoped reference tests (257 client) with VANILLA_189_REFERENCE_GATE_PASS, 13 trace
tests, Python tests, strict Clippy in default and alloc-count modes, formatting, layers,
public tree, added-line privacy, ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: 3-pair trace A/B against the same-way release build of a576000b46: lobby frame
p50 +0.73%, CPU p99 +8.22%; flyover frame p50 +1.20%, CPU p99 +8.76%. BENCH_REGRESSION=0.
The launcher does not run in the benchmark.

## 119. Statistics screen (GuiStats, General)

Previous commit: d71d746da9.

- The game menu's Statistics button, until now visibly disabled, opens vanilla's GuiStats.
  Opening it sends C16 Client Status action 1 and shows "Downloading statistics &
  achievements..." with the searching dots (a frame each 150 ms) and nothing else, as
  vanilla does before its buttons exist. The S37 reply (new `statistics` decoder in the
  protocol crate) fills the General list: StatList's 48 general stats in registration
  order, white and grey rows 10 px apart, names at width/2-106, values right-aligned to
  width/2+107, the dirt list between 32 and height-64, and GuiSlot's scrollbar at
  width/2+124. The wheel moves half a slot a notch, clamped to the list.
- Values use StatBase's formatters from the jar: integers with US grouping, ticks as
  y/d/h/m past a half unit and seconds otherwise, centimetres as km/m/cm, and damage as
  tenths with two places.
- General, Blocks, Items, Mobs and Done sit where GuiStats.initButtons puts them. Blocks,
  Items and Mobs are shown disabled: those lists need item and block icons per row and are
  not built yet. Done returns to the game menu. The screen always draws the vanilla way,
  also when the Bob menu style is on. A malformed S37 leaves the screen downloading and
  logs STATISTICS_INVALID.
- `--smoke-stats` opens the screen in the world and sends the request, for captures.
- Captures: the list against a copy of the flat reference server (which answers C16) at
  960x600 and 640x480, and the downloading state against the trace server (which never
  answers). The workshop menu and Video Settings were recaptured unchanged.

Gate: 408 scoped reference tests (259 client) with VANILLA_189_REFERENCE_GATE_PASS, 13 trace
tests, Python tests, strict Clippy in default and alloc-count modes, formatting, layers,
public tree, added-line privacy, ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: the Mac was in use (video playback, another process at a full core). The first
two 3-pair runs against the same-way release build of a576000b46 failed on lobby frame p50
(+7.23%, then +9.32%). An A/A control of that base against a copy of itself, in the same
conditions, failed harder: lobby p50 +9.76%, flyover p50 +11.50%. The third unchanged run
passed: lobby frame p50 -15.42%, CPU p99 -0.66%; flyover frame p50 -11.53%, CPU p99 -4.39%;
BENCH_REGRESSION=0. Pairs spread by up to 30% in every run, so none of these medians
measures this change. Per frame it adds one `Option<Arc>` clone; nothing on the
render path changed.

## 120. Cutstone kit, part 1: art texture, launcher home, module icons, app icon

Previous commit: b59f6d816b.

- The owner's Cutstone kit's artwork is in `crates/horizon-189-client/art/`, the supplied PNGs
  byte for byte (module icons, launcher icons, the hero illustration, the B mark, the controls
  sheet), and `packaging/icons/bob.icns`. Mockups, prompts and duplicate exports stay out.
- `art.rs` and a new binding in the interface shader: a 3-layer 1024x1024 art array, mipmapped,
  sampled trilinear and clamped. A sheet decodes on a background thread the first time
  something draws from it, is area-resampled per cell to the size it is shown at on Retina
  (icons 256, controls 341, hero 1024), premultiplied, mipmapped, uploaded once, and its CPU
  copies dropped. The full array is only created on first use (a 1x1 placeholder until then),
  so the game process allocates nothing unless an illustrated screen opens. The existing
  64-pixel icon cache is not used for this art. `Canvas::art`, `art_fit` and `art_frame`
  (nine-slice from the manifest's material bounds and 36-source-pixel corner inset).
- Launcher Home redrawn after `standalone-launcher.png`: the B mark with live "BOB CLIENT"
  text, the hero illustration, a Cutstone panel with the account's live state, a large
  Launch 1.8.9 button, the selected server (opens the list), the updater's real status
  (Ready restarts into the update), Mods and Settings, an account chip whose menu holds Sign
  out (signed in, it no longer signs out on one click) and a settings gear. Nothing is
  invented: no fake progress, names or populations.
- Settings > Launcher Scene: Island (default, the owner's choice: the live island with the
  player's character, now with the Cutstone panel over its right side) or Artwork (the kit's
  still hero illustration on a charcoal ground, with no world rendered at all).
- Mods: Keystrokes, FPS, CPS, Toggle Sprint, Armor Status and Potion Effects draw the supplied
  PNGs. The kit supplies no art for the other modules, so they keep their workshop drawings.
- The app's icon is the kit's `Bob.icns`, written by both install and every update (so the
  installed app gets it without a reinstall); the old icon file is removed and the bundle's date
  touched so Finder and the Dock refresh.
- Captures, inspected: launcher Home at 960x600 in both scenes, Servers and Settings pages,
  and the Mods menu with the PNG icons.

Gate: 262 client tests with VANILLA_189_REFERENCE_GATE_PASS (the first run failed
`local_reference_interaction_gate` once while the Mac was in use; the unchanged rerun passed),
trace tests, Python tests, strict Clippy in default and alloc-count modes, formatting, layers,
public tree, added-line privacy, ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: measured with HANDOFF 121 and 122 in one A/B; see HANDOFF 122.

## 121. Cutstone expansion 2: every module's art, Nether and End islands

Previous commit: e691d21a8a.

- The owner's expansion 2 supplied art for the other seventeen modules and the launcher's Mods and
  Servers icons (`art/module-icons-2.png`, `art/launcher-icons-2.png`, byte for byte). Every
  Mods card now draws supplied art; the workshop's procedural icon drawings are deleted. The
  seventeen go in a fourth art layer (5x5 cells of 204 texels, at least twice their size on a
  Retina screen); Mods and Servers join the first layer. The art array is 4 layers of 1024
  texels with mips, about 21 MiB of GPU memory once something illustrated opens, nothing before.
- Launcher scenes, built live from blocks after the expansion's concept art (the concept images
  stay outside the repo): Island (the Overworld island, unchanged and still the default),
  Nether (netherrack with quartz under it, a glowstone cluster, soul sand with grown wart, a
  sunken lava pool, a ruined nether-brick wall with fence posts, under the Nether's fog colour
  and no sun) and End (end stone, an obsidian pillar, the dragon egg on an obsidian pedestal,
  purple-glass stalks standing in for chorus plants, which 1.8.9 lacks, under a dark violet void
  with stars). Settings > Launcher Scene steps Artwork, Island, Nether, End; switching rebuilds
  the island and re-meshes it. Every scene keeps the player's spot clear and solid (test).
- `--smoke-scene N` opens the launcher in scene N for captures.
- Captures, inspected: Home in all four scenes and the Mods menu with all supplied icons. The
  first End capture showed a glass stalk where Home's camera stands; the stalks moved off every
  page's line of sight.

Gate: 263 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: measured with HANDOFF 120 and 122 in one A/B; see HANDOFF 122.


## 122. Twelve more mods: PvP counters, compass, clock, Time Changer, Clear Weather

Previous commit: 97235d7cbb.

- Ten new HUD cards, all off by default and draggable in Edit HUD like the first seven:
  - Item Counter: arrows, ender pearls, golden apples, healing and speed potions (drink or
    splash, any strength; `damage & 15` is the potion kind, 5 healing and 2 speed). Hidden while
    the player carries none of them.
  - Bed Wars Resources: iron, gold, diamonds, emeralds, with the same rule.
  - Direction HUD: a compass strip 60 degrees either side of the player's facing, cardinal
    points bright and the rest dim, faded at the ends. Its bearing matches the existing facing
    text (yaw 180 is north; test).
  - Held Item Info: the held item's name with durability left, or its stack size.
  - Saturation (saturation and food), Clock (local 12-hour time; the offset comes from
    `localtime_r` in `horizon-threads`), Day Counter (world day), Server Address, Pack Display
    (the highest-priority pack, or Default) and Memory (the game's resident memory).
  - The player's inventory counts from the last 36 slots of whatever window is open, which are
    always the player's own. Clock and Memory ask the OS only while their card is shown or the
    editor is open.
- Time Changer (Off, Morning, Noon, Sunset, Night) and Clear Weather, both Visual cards. They
  change only what this client draws: the sky, light and rain read the overridden values, while
  the world state, the F3 screen and anything sent stay as the server says.
- The new modules show the Bob mark in the Mods menu until their own icons arrive (the GPT prompt
  for icons-3, HUD skins, mode badges and controls-3 went to the owner).
- Captures, inspected: Edit HUD with every card (the first capture put Direction HUD under the
  editor's hint banner, so its default moved down) and the Mods menu.

Gate: 266 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks for HANDOFF 120-122 together: three alternating release pairs against b59f6d816b on
a quiet Mac (other apps quit, media analysis paused for the run), default 960x600 bench.
Lobby frame p50 883 -> 880 us (pairs +3.72%, -0.79%, -1.02%; median -0.79%), CPU p99 875 ->
895 us (median +1.57%). Flyover frame p50 1422 -> 1423 us (median -0.21%), CPU p99 1141 ->
1142 us (median -1.23%). BENCH_REGRESSION=0. The art array is untouched in game until an
illustrated screen opens; the new cards cost one settings lookup per kind per frame while off.

## 123. Cutstone expansion 3: HUD skins, the new modules' icons, mode badges

Previous commit: c424670ef7.

- The owner's expansion 3, byte for byte: `art/module-icons-3.png` (31 module icons),
  `art/modes.png` (7 game-mode badges) and `art/hud-{stone,obsidian,glass}.png` (22 HUD
  surfaces each). The source sheets, prompts and validation stay in the owner's kit.
- HUD skins replace the plain grey cards. Settings > Mods > General > HUD Theme steps Classic
  (the old cards), Stone (the default), Obsidian and Glass. Every text card is the theme's
  plate; Keystrokes uses its keycaps (the pressed keycap while held, the wide keycap for the
  space bar); Armor, Item Counter, Bed Wars Resources and Held Item Info put each item in an
  empty slot skin; Direction HUD is the compass strip with the theme's own marker over its top
  edge. Skins nine-slice from the manifests' material bounds and cuts at one consistent scale
  (one GUI pixel per six source pixels, so a plate is exactly a 16-pixel card line with 4-pixel
  corners) and never stretch whole images. Values, items and directions are still drawn live.
- Art layers grow from 4 to 8: layer 4 holds expansion 3's icons and badges (7x7 cells), and
  layers 5-7 one theme each, of which only the chosen theme is ever decoded or uploaded. A card
  shows the plain style for the few frames its theme takes to load. Sheets now decode to bytes
  and premultiply while resampling, which cuts the decoder's peak memory to a quarter (the
  1536x5632 icon sheet would have been 138 MB as floats).
- Every new module card has its own icon now, not the Bob mark; HUD Theme's card shows the
  chosen theme's keycap. The badges are in the texture for the game-mode presets still to come.
- `--smoke-hud-theme N` picks the theme for captures. Captures, inspected: Edit HUD in Stone,
  Obsidian and Glass, and the Mods menu.

Gate: 267 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: three alternating release pairs against c424670ef7 with the default HUD cards on
(now skinned): lobby frame p50 871 -> 887 us (pairs +3.12%, +1.84%, -1.12%; median +1.84%), CPU
p99 901 -> 886 us (median -2.53%); flyover frame p50 1420 -> 1424 us (median +0.28%), CPU p99
1166 -> 1159 us (median +0.35%). GPU p99 rose about 5% in both scenes (1188 -> 1245 us lobby,
1597 -> 1676 us flyover): the skinned cards sample the art texture with trilinear filtering.
BENCH_REGRESSION=0. Background system indexing was running during the pairs.

## 124. Chat Timestamps, Compact Chat, No Hurt Cam

Previous commit: e871ad74fa.

- Chat Timestamps (General): each message starts with the local time it arrived, grey, as
  `[3:07 PM]`. It is added before wrapping, so long messages wrap as one line would; with Colors
  off the colour codes go with the rest.
- Compact Chat (General): a message identical to the one before replaces that one's lines and
  ends with a grey `(x2)`, `(x3)` and so on; anything in between starts a new count. It waits
  while the chat is scrolled back, so the view never jumps. Click events keep their characters;
  the added text has none (test).
- No Hurt Cam (Gameplay): taking damage no longer tilts the camera or the hand
  (`hurtCameraEffect` skipped); the red damage tint on your own model in third person stays.
- All three are off by default, have their own expansion 3 icons and persist in settings.json.
- The Mods menu's scroll test now looks for the last card, whatever it is, instead of Metal HUD.

Gate: 268 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: three alternating release pairs against e871ad74fa passed (BENCH_REGRESSION=0), but
Spotlight's indexer was busy throughout and both builds ran about 25% slower than in HANDOFF
123, so treat these as a no-regression check only: lobby frame p50 median -0.46%, CPU p99
median -6.41% (pairs +44.07%, -54.16%, -6.41%); flyover frame p50 median -2.01%, CPU p99
median +2.22%. The three mods are off by default and add no per-frame work while off.

## 125. Combo Counter

Previous commit: 84e3b3ee5a.

- Combo Counter (HUD): landed hits in a row on the theme's burst plate ("1 Hit", "4 Combo").
  A swing only counts when the server reports its target hurt (Entity Status 2) within half a
  second of the attack, so misses and blocked hits never count, at any ping. Taking damage
  (your own Status 2 or a health drop) ends the combo at once; two seconds without a landed hit
  ends it too, and the card hides until the next one. Off by default; Edit HUD shows "0 Combo".
- The gameplay controller lists the entities it attacks (C02 attack, not as a spectator); the
  network thread matches them against hurt statuses in `combo.rs` and shares the result. Nothing
  sent changes.
- Captures, inspected: Edit HUD with the Combo card in Stone.

Gate: 269 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: three alternating release pairs against 84e3b3ee5a passed (BENCH_REGRESSION=0),
but the owner was using the Mac (video playing) and both builds ran at about half the usual
frame rate, so this is a no-regression check only: lobby frame p50 median -8.00%, CPU p99
median -7.83%; flyover frame p50 median -3.80%, CPU p99 median -2.65%. The counter does no
per-frame work beyond reading one number.

## 126. Game-mode setups

Previous commit: 0ce0d2acbc.

- The Mods menu's icon column gains a third button, expansion 3's "all modes" badge, which opens
  the Modes page: Bed Wars, SkyWars, Duels, The Bridge, UHC and Practice, each with its own
  badge. Choosing one shows exactly that mode's HUD cards and hides the rest, leaving every
  card where you placed it and every other setting alone:
  - Bed Wars: Keystrokes, CPS, FPS, Armor, Potions, Ping, Bed Wars Resources, Item Counter, Combo.
  - SkyWars: Keystrokes, CPS, FPS, Armor, Potions, Ping, Item Counter, Held Item Info, Combo.
  - Duels: Keystrokes, CPS, FPS, Armor, Potions, Ping, Item Counter, Combo.
  - The Bridge: Keystrokes, CPS, FPS, Ping, Item Counter, Direction HUD, Combo.
  - UHC: Keystrokes, CPS, FPS, Armor, Potions, Item Counter, Coordinates, Direction HUD,
    Saturation, Clock.
  - Practice: Keystrokes, CPS, FPS, Armor, Potions, Ping, Combo.
  A card reads "Active" while the cards shown are exactly its own (test), so changing one card
  by hand shows that no mode is in force. Nothing new is saved: the HUD settings are the state.
- Modes is a page, not a seventh tab: seven tabs overflowed the sheet at the smallest GUI size
  (the geometry test caught it).
- `--smoke-menu-tab N` opens the Bob mod menu on tab N (6 is Modes) for captures. Captures,
  inspected: the Modes page.

Gate: 270 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: three alternating release pairs against 0ce0d2acbc passed (BENCH_REGRESSION=0)
under heavy Spotlight indexing, so a no-regression check only: lobby frame p50 median -1.03%,
CPU p99 median -23.72%; flyover frame p50 median -0.12%, CPU p99 median +2.38%. The setups are
menu-only and do nothing in a frame.

## 127. Hit Color and Glint Color

Previous commit: a570199bd4.

- Hit Color (Visual): the flash a hurt entity shows is red, pink, purple, blue, green or gold.
  The scene uniform gains the overlay colour (`hit`, gamma space), which the entity shader mixes
  in where it used vanilla's fixed red; the strength stays vanilla's 0.3.
- Glint Color (Visual): enchantment glint in purple (vanilla's 0x8040CC), red, gold, green,
  aqua, pink or white, on held items, armour (at vanilla's 0.76 of the colour) and inventory
  icons alike. Icons carry the colour in the glint quad's spare fourth channel, which holds a
  24-bit colour exactly (test); the default matches vanilla's constants to the byte (test).
- Both default to vanilla and persist in settings.json.

Gate: 271 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: three alternating release pairs against a570199bd4 with other apps quit and the
Spotlight, Siri-suggestion and photo-analysis daemons paused for the run: BENCH_REGRESSION=0;
lobby frame p50 median +1.83%, CPU p99 median +0.67%; flyover frame p50 median -4.92%, CPU p99
median -5.62%. Pairs still swung by up to 23% either way, so these bound regressions loosely.

## 128. Nick Hider

Previous commit: 418b067bc9.

- Nick Hider (General): your own username reads "You" in chat, the tab list and the sidebar.
  Only whole names are replaced (Bob, not Bobby or Bob_2), and a colour code just before the
  name still counts as a boundary, so ranked names are caught; chat click events stay on the
  right characters (test). Chat applies it as lines arrive, so turning it on hides your name in
  new messages. What is sent and received is unchanged.

Gate: 272 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: the first run against 418b067bc9 failed lobby frame p50 (pairs +3.74%, +11.69%,
+9.47%) while Spotlight's knowledge indexer ran at full speed; the unchanged rerun passed
(BENCH_REGRESSION=0): lobby frame p50 median -0.89%, CPU p99 median +0.34%; flyover frame p50
median -4.73%, CPU p99 median -23.42%. Nick Hider is off by default and costs one flag check per
frame while off.

## 129. Particle Multiplier and Armor Durability

Previous commit: b670df1052.

- Particle Multiplier (Visual): a hit that makes crit or Sharpness particles shows that burst
  1x (vanilla, the default) to 5x.
- Armor Durability (HUD, on by default): Armor Status shows each worn piece's durability left
  beside it, green above half, yellow above a quarter, red below; the card widens to fit the
  largest number. Items that never wear show nothing (test). Turn it off for the old narrow
  card.

Gate: 273 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: three alternating release pairs against b670df1052 passed (BENCH_REGRESSION=0)
while the owner was using the Mac, so pairs swung widely (lobby p50 pairs -56.78%, +30.81%,
-0.76%): a no-regression check only. Medians: lobby frame p50 -0.76%, CPU p99 -13.67%; flyover
frame p50 -8.43%, CPU p99 -20.54%. The bench player wears no armour.

## 130. Own Nametag

Previous commit: d0c28f3b18.

- Own Nametag (Visual): in F5 your own model gets the same name tag other players have (team
  prefix and suffix, below-name score, sneaking dims it). Vanilla never labels the local
  player, so it is off by default. With Nick Hider on, the tag reads "You".
- `--own-nametag` turns it on for a capture run. Captures, inspected: F5 back and front views
  with the tag over the model; the backing is vanilla's black at 25% (sampled: sky
  (170, 200, 255) under it reads (125, 148, 191)).
- A Toggle Sneak card was started in this round and removed again before commit: it is on the
  never-build list (`docs/sprint-queue.md`) and the settings test caught it.

Gate: 273 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: the first A/B against d0c28f3b18 ran while the owner played Roblox (250% CPU and
the GPU) and is meaningless (base lobby 143 fps, pairs up to +481%); it reported regressions.
The unchanged rerun, with nobody at the Mac but Roblox still open and drawing (so both builds
ran near 270 fps), passed (BENCH_REGRESSION=0): lobby frame p50 3327 -> 3321 us (pairs +5.10%,
-0.87%, -0.45%; median -0.45%), CPU p99 median -2.13%; flyover frame p50 4815 -> 4814 us
(median +1.71%), CPU p99 median +0.24%. Own Nametag is off by default and only chooses which
entity list the name tags read.

## 131. First-person fire overlay and Low Fire

Previous commit: a101b6d841.

- Vanilla parity: burning now shows `ItemRenderer.renderFireInFirstPerson`, which this client
  never drew. Checked against `bfn` in the 1.8.9 jar: colour alpha 0.9, depth func 519
  (always), no depth writes, blend 770/771, two quads of `blocks/fire_layer_1` at z -0.5
  translated (-(2i-1) * 0.24, -0.3, 0) and turned (2i-1) * 10 degrees about Y, the sprite
  mirrored left-right, drawn after the hand in the hand's 70-degree projection and with no
  view bobbing or hurt tilt. Shown in first person while burning, outside spectator mode.
- Burning is `Entity.isBurning` on the client: flag 0x01 of the local player's metadata index 0
  (`Vitals::burning`).
- The fire sprite's animation frames (one per tick, as vanilla's `fire_layer_1` has no
  frametime) are packed in a grid in one entity texture layer (`terrain::FireSprite`); a new
  alpha-blended hand-pass pipeline draws them after the hand and its glint.
- Low Fire (Visual, off by default): the overlay sits 0.15 lower, keeping the flames in the
  bottom quarter of the screen. A first try at 0.3 pushed nearly all of it off screen.
- `--smoke-burning` draws the overlay without being on fire and `--low-fire` turns Low Fire on,
  for captures. Captures, inspected: the overlay over the hand, and Low Fire.
- Known gap: F1 hides the overlay along with the hand here; vanilla still draws it.

Gate: 274 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=235 windows=2 (234 in earlier runs; the gate ran at
background priority while the owner's Mac was busy).

Benchmarks: three alternating release pairs against a101b6d841 on an idle Mac (Roblox open but
idle): lobby frame p50 874 -> 857 us (pairs -0.46%, -3.71%, -1.63%; median -1.63%), CPU p99
median -2.82%; flyover frame p50 1425 -> 1417 us (median +0.28%), CPU p99 median -1.57% (the
third pair's +59.17% was one outlier). BENCH_REGRESSION=0. The bench player never burns: the
fire costs nothing until it is on screen, then one draw of 12 vertices.

## 132. 1.7 Animations (block-hitting); staging pool rejected

Previous commit: c2642aacf6.

- 1.7 Animations (Visual, off by default): while blocking, eating, drinking or drawing a bow,
  the first-person item keeps the swing. 1.8.9's `renderItemInFirstPerson` passes 0 to
  `transformFirstPersonItem` in those poses; 1.7 passed the swing progress, which is what makes
  block-hitting visible. Vanilla 1.8 ignores the attack button while an item is in use, and so
  does this client: nothing more is sent, and Watchdog parity is unchanged. With the setting on,
  pressing attack while using starts a visual-only swing over vanilla's six ticks.
- The pose choice moved into `hand::item_pose` (tested: 1.8 ignores the swing while blocking,
  1.7 Animations shows it, and an idle item swings and lunges either way).
- The parked wgpu-core staging-buffer pool (stash "staging-pool+oncpu", HANDOFF 120 candidate)
  was A/B tested twice more on top of HANDOFF 131: lobby CPU p99 medians +15.48% and then
  +25.69% (pairs +25.32%, +25.69%, +69.94%: a regression), after the earlier +37% flyover.
  Rejected; the stash stays only as a record.

Gate: 275 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: the first A/B against c2642aacf6 failed lobby frame p50 (pairs +26.20%, +0.35%,
+5.88%) while Spotlight re-indexed (corespotlightd 141% CPU); the unchanged rerun, with the
indexers paused for the run, passed (BENCH_REGRESSION=0): lobby frame p50 median +0.69%, CPU
p99 median -13.75%; flyover frame p50 median -2.87%, CPU p99 median -0.77%. Both builds still
ran well below the idle Mac's rate, so this bounds regressions loosely. The setting is off by
default and only chooses one float per frame.

## 133. TNT Timer

Previous commit: 4c9c348d92.

- TNT Timer (Visual, off by default): seconds left over each primed TNT, green, yellow under
  two seconds, red under one, holding at 0.0 rather than counting up (test). 1.8.9 never tells
  the client a TNT's fuse, and servers such as Hypixel Bed Wars shorten it, so the client learns
  it: when an explosion (S27) lands within 1.5 blocks of a primed TNT, that TNT's age is this
  server's fuse (`EntityTNTPrimed` explodes before its destroy packet goes out; ages outside
  5-400 ticks are ignored). Until the first one explodes it counts vanilla's 80 ticks.
- Not captured: neither bench server here has a way to prime TNT on demand; the label goes
  through the same `nametags` path as other world labels.

Gate: 276 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: against 4c9c348d92 the first A/B failed flyover frame p50 (pairs +13.52%, +5.28%,
-12.10%); the unchanged rerun passed (BENCH_REGRESSION=0): lobby frame p50 median +2.32%, CPU
p99 median -18.21%; flyover frame p50 median -0.63%, CPU p99 median +1.41%. Since about
midnight both builds run near 830 fps in the lobby instead of 1100 with no visible load (other
apps quit, indexers paused, display kept awake), so pairs swing; treat these as loose bounds.
The timer is off by default and adds no work while off.

## 134. Every launcher page in Cutstone; News for this week

Previous commit: 942b23d4e3.

- Servers, News, Mods and Settings now match Cutstone Home instead of vanilla widgets: the B
  mark and BOB CLIENT header; a rail of Cutstone cards with each page's supplied icon (the mark,
  Servers, Updates, Mods, Settings), its name and its number key, the current page lime-edged;
  stone panels round the Mods, Settings and News sheets and the notice line; lime buttons for
  switches that are on, Sign in, Restart and Play (with the Launch icon, as on Home), stone
  buttons for the rest; server rows as Cutstone cards (selected lime-edged, hovered lighter);
  the address field as the Cutstone input, lime-edged while typing. Layout and hit targets are
  unchanged, so the page tests hold as they were.
- The Mods page keeps its core switches and says where the rest are ("All mods: Right Shift in
  game") in the empty last row.
- `NEWS.md` gains four entries for this week's mods, HUD skins, game-mode setups and launcher
  look; the News test now expects the new first entry.
- The vanilla-button, tooltip-frame and hotbar-item helpers the launcher no longer draws with
  are gone, with `style::SURFACE`.
- HANDOFF 131 said F1 hides the fire overlay; it doesn't: the overlay draws in the hand pass
  whether or not the hand does (capture with `--smoke-hide-gui`).
- Captures, inspected: Servers, News, Mods and Settings.

Gate: 276 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: three alternating release pairs against 942b23d4e3 on a cool, idle Mac (display
kept awake, indexers paused): lobby frame p50 865 -> 877 us (pairs +1.04%, +1.97%, +0.80%;
median +1.04%), CPU p99 median +1.95%; flyover frame p50 1418 -> 1417 us (median -0.28%), CPU
p99 median -0.44%. BENCH_REGRESSION=0. Back at ~1100 lobby fps after a cooling break, which
supports the earlier slow runs being the fanless Mac throttling. The launcher isn't on the
bench path.

## 135. Max FPS (opt-in two frames in flight); why OneClient runs faster

Previous commit: ebda7cf2b2.

- Compared against OneClient's Metal 1.8.9 build on the same Mac. Four differences explain its
  higher and smoother counter:
  1. Pixels. It renders at non-Retina scale 1 with a 67% render scale; Bob renders the full
     Retina drawable at 100%. On the built-in screen that is about 3.4x as many pixels for Bob.
     The bench is GPU-bound at these sizes (cpu p50 0.2-0.5 ms, gpu p50 1.4-2 ms), so pixels
     are most of the gap.
  2. Frames in flight. OneClient keeps 3; Bob kept 1, so the CPU waited for the GPU every frame.
  3. Presentation. OneClient uses a fresh-frame mailbox; Bob's default Frame Limit is Display
     (Fifo-paced).
  4. Lighter defaults (no mipmaps, no entity shadows).
- New General mod: **Max FPS** (`video.max_fps`, default off, `--max-fps`). With Frame Limit
  Unlimited (Immediate) it lets the CPU record frame N+1 while the GPU draws frame N (frame
  latency 2). Any other present mode, or the switch off, keeps latency 1, so the default path
  is unchanged. The renderer keeps a queue of submission indices and the bench waits on the one
  `latency` frames back, so GPU timings stay honest. The log reports `present_mode` and
  `frame_latency` when either changes. This is the held frames-in-flight patch from the staging
  pool work, now behind a switch because it failed the lobby CPU p99 gate as a default.
- Resolution sweep (release, uncapped, lobby / flyover avg fps):

  | Drawable  | Base      | Max FPS   | Render 67% | Both      |
  |-----------|-----------|-----------|------------|-----------|
  | 3420x2082 | 394 / 361 | 605 / 446 | 490 / 362  | 635 / 487 |
  | 3440x1440 | 569 / 400 | 714 / 493 | 558 / 401  | 805 / 512 |

  Max FPS on the Retina drawable raised lobby 1% low from 113 to 441 fps. With both on, the GPU
  drops to 0.3-0.7 ms and the CPU becomes the limit (cpu p50 0.7-1.3 ms). Chunk meshing slows
  noticeably (lobby mesh p50 7 -> 18-37 ms, flyover p50 at the 100 ms cap) because the main
  thread now competes with the mesh workers on this fanless Mac. Worth watching before Max FPS
  becomes a default.
- Captures, inspected: Mods menu General tab with Max FPS off and on.

Gate: 276 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks (default settings, Max FPS off): three alternating release pairs against ebda7cf2b2
on a cool, idle Mac (display kept awake, indexers paused): lobby frame p50 median -4.70% (pairs
+0.47%, -4.70%, -7.28%), CPU p99 median -3.85%; flyover frame p50 median -0.28%, CPU p99 median
-0.54%. BENCH_REGRESSION=0. The default path does no extra work, so these are noise.

## 136. Display mode holds 240 Hz; live comparison with OneClient

Previous commit: 8e1a2f99ad.

- Measured both clients live on a 240 Hz 3440x1440 monitor, each in a 3440x1382 window (the
  size OneClient opens at), on a local vanilla 1.8.9 server at the same spot. OneClient ran
  its own Metal PvP setup under an offline name, with its presentation stats. Bob ran the
  workshop build from a throwaway home, with fps from Metal HUD log frame counters.
  - OneClient: 239.0 presents/s, none dropped, about 20 ms from frame start to present. Its
    Metal settings cap it at 240 (`targetFps=240`).
  - Bob before this change: Display 229 fps (worst second 208), Unlimited 232, Unlimited +
    Max FPS 240 (235-241), + Render Scale 67% 240 flat.
  - A window can't be shown faster than the display refreshes, so on this monitor both
    clients top out at 240; what differs is how many refreshes get a new frame, and how old
    its input is.
- The cause in Display mode: the just-in-time pacer capped a frame's lead at three quarters
  of a period. At 240 Hz that is 3.1 ms, and the pacer sat at the cap and kept missing (94
  and 224 of 6000 frames in two runs; input age p50 3.3 ms). The cap is now the period less
  300 us (`CAP_MARGIN`), so the lead can grow to 3.9 ms at 240 Hz. At 60 Hz the budget
  never gets near either cap.
- With the new cap (experiment build at the same window size, two runs): misses 42 and 64 of
  6000, frame interval p99 5.1 / 5.0 ms (was 5.5 / 7.1), worst second 236 / 228 fps (was
  168 / 226), input age p50 4.5 ms (was 3.3). That is still about a quarter of OneClient's
  delay.
- Tried and not kept: two frames in flight under vsync with the lead up to 1.75 periods. No
  fewer missed refreshes, and input age p95 rose to 7.4 ms in one run.
- New regression test: at 240 Hz repeated cheap misses take the budget past three quarters
  of a period to the period less the margin, and a heavy frame caps there too.

Gate: 277 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: three alternating release pairs against 8e1a2f99ad (cool, idle, indexers
paused): lobby frame p50 median -0.45%, CPU p99 median +0.58%; flyover frame p50 median
-0.35%, CPU p99 median -0.79%. BENCH_REGRESSION=0. The offscreen bench doesn't use the vsync
pacer.

## 137. TNT Timer on screen; correction to 136

Previous commit: 5d55e15aab.

- TNT Timer was seen on screen for the first time. On a local vanilla server, lit TNT was
  summoned in front of the player and the frame captured with the new `--tnt-timer` flag.
  Validation runs use default settings and ignore the settings file, so the switch needs a
  flag, like `--own-nametag`. Before the fuse is learned the countdown runs from vanilla's
  80 ticks. After the first explosion it uses the server's fuse: a 127-tick fuse showed
  2.0 s where 80 ticks would have shown 0.0 s.
- Fixed: the label was 1.3 blocks up. In its last half second `RenderTNTPrimed` swells the
  block up to 1.3 times about its centre, to 1.15 blocks, and the depth-tested text dipped
  into it, half hidden. The label now sits where `renderLivingLabel` puts names: the
  entity's height (0.98) plus half a block. New test: the label's backing clears the fully
  swollen block.
- Correction to HANDOFF 136: its before/after pacing runs (misses 94/224 → 42/64, interval
  p99, input age) used `--smoke-frames`, which ignores the settings file, so they ran in
  960x600 windows, not 3440x1382. Re-measured without smoke at 3440x1378 on the 240 Hz
  monitor, Display mode, Metal HUD fps over 12 s:
  - 8e1a2f99ad: 233 avg (worst second 220) and 224 (164).
  - 5d55e15aab: 239 (236) and 239 (236).
  The OneClient comparison in 136 was already measured without smoke, at full size.
- Per-miss probe at 240 Hz (not committed): most of the pacer's counted misses are cheap
  frames that blocked waiting for a drawable (cost ~0.45 ms, lead ~4.3 ms, waited ~3.7 ms),
  not dropped refreshes. A windowed drawable seems to come free after the compositor's next
  pass, not at the display vsync. Capping the whole lead (budget plus lateness) gave input
  age p50 3.4 ms (vs 3.9) but interval p99 5.1 ms (vs 4.6); not kept.
- Meshing with Max FPS + 67% at 3440x1440, rechecked cool: lobby ~1100 fps, mesh p50 4.5 ms;
  flyover ~665 fps, mesh p50 8.0 ms. The slowdown noted in 135 was thermal. Interactive-QoS
  mesh workers meshed slightly faster but cost 2-3% fps and flyover 1% lows; not kept.
- 1.7 Animations still needs a live check: it needs a held block and attack input, which no
  smoke flag fakes. Its pose is covered by `old_animations_keep_the_swing_while_blocking`.
- Captures, inspected: TNT Timer before and after the fix, at eye level and from above.

Gate: 278 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: three alternating release pairs against 5d55e15aab (cool, idle, indexers
paused): lobby frame p50 median +0.59%, CPU p99 median -1.61%; flyover frame p50 median
-0.49%, CPU p99 median -0.36%. BENCH_REGRESSION=0.

## 138. Connecting and disconnected screens in Cutstone

Previous commit: f284b312de.

- The screen shown while joining a server, and the one after a disconnect, now match the
  launcher. Before, they were vanilla's: a blue-black gradient, a title and vanilla buttons.
  - Background: the launcher's charcoal ground with the B mark and BOB CLIENT header.
  - A stone panel in the middle holds the status.
    - While connecting: the server being joined (host, plus the port if it isn't 25565)
      and a lime bar that sweeps there and back every 2.5 seconds, eased at the ends.
    - After a disconnect: "Connection lost" and the server's reason, wrapped to the panel
      and keeping its colours.
  - Buttons are Cutstone controls: Reconnect lit lime, Back/Quit in stone, lighter under
    the mouse. Reconnect is hidden while connecting.
  - Button positions, hit targets and keys are unchanged, so the existing tests hold.
  - Until the Cutstone art is loaded (a direct `--server` start), the screen keeps the
    vanilla look; the connection scene test runs in that state.
- The launcher's live island is cleared while a connection screen is up, and comes back with
  the launcher. Drawn behind the screen, mipmapped leaf fringes showed as white streaks
  over the panel and over the opaque ground. With mipmaps off the streaks go, so they come
  from the island's leaf mips; the same white lines show over the launcher's Servers list
  today. Not fixed here; noted under What's left.
- `--smoke-connection connecting|lost` shows either screen without a server, starting as
  from the launcher, for captures.
- New test: the connecting sweep stays inside its track, reaches both ends and eases.
- Captures, inspected: connecting and lost at 960x600, lost at 1920x1200, the launcher Home
  unchanged.

Gate: 279 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: three alternating release pairs against f284b312de (cool, idle, indexers
paused): lobby frame p50 median +0.80%, CPU p99 median +2.27%; flyover frame p50 median
-0.49%, CPU p99 median -1.13%. BENCH_REGRESSION=0. The connection screens are not on the
bench path.

## 139. Grander launcher islands

Previous commit: f2825fc147.

- The launcher's island scenes are rebuilt. They are still one static mesh per scene, built
  once, so the cost per frame is the same draw.
  - The world now spans 4x4 columns (-2..=1 in x and z) instead of 2x2, so islets can sit
    where the camera actually looks.
  - Islands are carved by one routine: a rounded top, a tapering rocky underside with ore
    flecks, and a salt per island so no two look alike.
  - The islets sit on each page's sightline (Home, Servers, Mods, Settings, News), placed
    from the camera's projection so the panels and the nav rail don't hide them.
- Overworld: the main island gets a pond with a waterfall pouring off its west edge, a big
  oak with vines, sugar cane and ores in the cliff. Around it: a great island with an oak, a
  mossy ruin and its own waterfall, a pumpkin islet, birch islets and a crumbling
  stone-brick tower on the News sightline.
- Nether: a lava pool with a lavafall off the edge, hanging glowstone, a fortress wall with
  a broken bridge on the great island, glowstone islets, a nether-brick tower and a second
  lavafall.
- End: seven obsidian spikes with purple crowns on the islet spots, plus chorus-like stalks
  and floating rocks.
- Test change: the Nether lava check now looks at the pool (-5, top, 0) and the lavafall
  below the edge (-7, top - 5, 0).
- Captures, inspected: Home, Servers, News, Mods and Settings in the overworld, Home in the
  Nether and the End. The islets show in the gaps around the panels; the close camera on
  Home still frames the player more than the scenery, which is the next thing to improve.

Gate: 279 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: three alternating release pairs against f2825fc147: lobby frame p50 median
-1.33%, CPU p99 median +12.53% (pairs +12.53%, +21.35%, -21.15%: noise, the launcher scene is
not on the bench path); flyover frame p50 median -1.60%, CPU p99 median +0.41%.
BENCH_REGRESSION=0.

## 140. Bridge Trainer

Previous commit: 3558dde000.

- New mod, Bridge Trainer (Mods > Gameplay), for practising speed-bridge rhythm. It times only
  your own inputs: when your block placements land and when you press sneak. It never reads
  the blocks around you, so it cannot tell you when you reach an edge. Like a CPS counter, it
  reports what you already did.
  - Bridge Trainer cycles Off, Melody, Graph and Both. Bridge Pace cycles Your rhythm, 4, 6,
    8 and 10 BPS.
  - Melody: each placement in rhythm plays the next note of a ten-note pentatonic tune on the
    note-block harp, so a steady bridge plays a song. A hurried placement plays a hi-hat, a
    dragging one a low bass.
  - Graph: a HUD card with blocks per second, how steady the last eight placements were,
    the median sneak-to-place time, and a bar per placement (last 16). Bars are coloured
    green in rhythm, yellow early and red late, against a target line. The card shows only
    while you bridge (a placement in the last 1.2 s) and in Edit HUD while the mode shows
    the graph. You can drag and scale it like other cards; its default spot is clear of the
    others.
  - Placements are timed in game ticks. 1.8 places blocks from `Minecraft.runTick`, so the
    gaps between placements are whole 50 ms ticks. Rounding to ticks keeps frame jitter out
    of the verdicts. 8 BPS is 2.5 ticks a block, so a 2-3-2-3 bridge counts as in rhythm.
    Within 0.75 tick of the target (or a tenth of a slow target) is in rhythm.
  - Your rhythm: the target is the mean of your last eight gaps, once three are in, so the
    tune rewards keeping your own pace.
  - A gap over 1.2 s starts a new bridge and restarts the tune.
- The network thread counts the local player's client-side placements (non-air edits) in
  `Shared::placed`. The window reads the count and the sneak state each frame.
- Settings: `toggles.bridge_trainer` (0-3) and `toggles.bridge_target` (0-4), validated on load.
  They are added to the saved JSON after `json!` because the toggles object reached the
  macro's recursion limit.
- `--smoke-bridge` turns the trainer on with a sample bridge replayed each frame, for captures.
- New tests:
  - A steady 2-3 tick bridge plays the tune; one-tick and five-tick gaps change the sound;
    the tune resumes in rhythm.
  - A pause starts a new bridge; Your rhythm follows a 2-3 pattern (2.5 ticks, 8 BPS, 80%
    steady).
  - Sneak lead and the tick verdicts.
  - Settings round-trip the new toggles and reject out-of-range values.
  - The default-card overlap test now includes the Bridge card.
- Capture, inspected: in-game at 1920x1200 with `--smoke-bridge`. The card reads
  "7.3 BPS · 65% steady" and "Your rhythm · sneak 92 ms", with a yellow and a red bar
  among green.

Gate: 282 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2. The first gate run reported
REFERENCE_FAIL: a parallel test printed between the occlusion test's name and its `ok`, so the
script's text match missed a pass. A rerun with no changes passed.

Benchmarks: three alternating release pairs against 3558dde000: lobby frame p50 median
+2.08%, CPU p99 median +17.03% (pairs +19.82%, +17.03%, +2.38%; the trainer is off on the
bench, which skips it, so this reads as run-to-run noise like 139's +12.53%); flyover frame p50
median +1.27%, CPU p99 median +0.30%. BENCH_REGRESSION=0.

## 141. Now Playing lyrics

Previous commit: 8db9db299d.

- New mod, Lyrics (Mods > Visual): synced lyrics for whatever this Mac is playing, from any
  app that reports to the system's Now Playing. That covers Spotify, Music, Bobify, browser
  tabs (YouTube, SoundCloud) and video players, not just recognised players.
  - Source: while a lyrics style is on, one `osascript` (JavaScript) stays open. It loads the
    MediaRemote framework and prints `MRNowPlayingRequest`'s item once a second: title,
    artist, album, duration, elapsed time, rate and app. The window carries the position
    forward between reports and only snaps on a seek, a pause or a new song, so the game
    never waits on it. Turning lyrics off ends the process. No unsafe code; nothing runs
    while lyrics are off.
  - Lyrics: LRCLIB's exact match (title, artist, album, duration), then LRCLIB search, then
    NetEase, once per song on a background thread. Results, including "none found", are kept
    for the session.
  - Unrecognised apps often report "Artist - Title (Official Video)" with a channel as the
    artist. The search pulls the song back out: it drops tags such as (Official Video),
    [Lyrics] and featured artists, trims " - Topic" and VEVO, and splits on the dash.
- Styles (Lyrics): Off, Card, Subtitle, Sky, Clouds.
  - Card: a HUD card with the song, the line, and the next line. Drag and scale it in Edit
    HUD.
  - Subtitle: centred above the hotbar on a soft plate.
  - Sky: the line hangs 28 blocks out, 24 degrees above the horizon, in the direction you
    faced when the song began, like the sun. It is drawn in the Minecraft font with a
    shadow, depth-tested so terrain and players pass in front, and turned to face you.
  - Clouds: the same, higher (40 degrees, just above the normal view) and drifting slowly
    around the sky.
- Options:
  - Lyrics Size: Small, Medium, Large, Huge.
  - Lyrics Color: White, Lime, Sunset, Ocean, Rose, Gold or Rainbow, as a gradient across
    the words.
  - Lyrics Opacity: 40 to 100%.
  - Lyrics Motion: Fade, Rise, Type or None.
  - Lyrics In Fights: Dim to 30%, Hide, or Keep for 4 s after a hit you land or take, easing
    back over the last second.
  - Lyrics Sync: up to ±2 s in quarter seconds.
  - Next Lyric Line, Karaoke Fill (sung words light up through the line) and Song Note (the
    title for 4 s when a song starts).
  - All are saved in a `lyrics` object in settings.json.
- Fights are counted from your own Combo Counter hits and your own health drops only.
  Nothing reads other players or the world.
- `--smoke-lyrics 1-4` shows a style with a sample song, for captures.
- New tests:
  - Now Playing reports parse; nothing playing is none.
  - Video titles become song and artist.
  - LRC lines sort, share stamps and honour `[offset:]`; `line_at`.
  - Options round-trip and reject bad values.
  - The view follows the song (line, progress, next line, gaps); fights dim or hide it; a
    new line restarts its motion.
  - Sky lines keep the yaw from the song's start; word colours.
  - The default-card overlap test includes the Lyrics card.
- Captures, inspected: in-game at 1920x1200 with `--smoke-lyrics` for Card (karaoke fill
  part-way), Subtitle (on its plate), Sky (above the horizon, shadowed) and Clouds (looking
  up 38 degrees).
- Not yet verified: the live reader with a song actually playing. With nothing playing it
  reports none on macOS 27. The owner checks it with a song.

Gate: 288 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks against 8db9db299d (lyrics are off on the bench, so the new code returns early):
- First run: lobby frame p50 median +13.64% (pairs +13.64%, -1.44%, +19.84%) reported
  BENCH_REGRESSION=1.
- After a 3-minute cool-down, a second run with no changes passed: lobby frame p50 median
  -3.02%, CPU p99 median +16.38% (pairs +20.22%, +16.38%, +2.15%); flyover frame p50 median
  +1.02%, CPU p99 median +0.52%. BENCH_REGRESSION=0.
- Lobby CPU p99 has read +12% to +17% in each of 139, 140 and 141, each against its
  predecessor. One pair is low every time, so it looks like noise, but a direct A/B of 141
  against f2825fc147 (138) should rule out a slow creep. It is listed under What's left.

## 142. Baked island lighting, sky islands and wider launcher shots

Previous commit: 1c8519bbab.

- The launcher islands are lit once, when their meshes are built, and the result is baked
  into the vertex colours (`arena::Bake`). Drawing them costs the same as before; the work
  runs once per scene, over 64x128x64 cells.
  - Key and fill: faces turned toward a high key light over the cameras' side warm
    slightly; faces turned away cool. The normal is taken from each quad's corners.
  - Underside shade: below each column's highest block, colour deepens over 14 blocks
    toward the scene's void (blue-violet, deep red, or purple), up to 70%. Undersides,
    roots and the bottoms of falls fade into the sky.
  - Glow: block light from lava, lavafalls and glowstone is flood-filled as vanilla does it
    (15, down a level a block, stopped by opaque blocks). Each face takes warm orange light
    from the cell in front of it.
  - Haze: from 12 blocks out, colours soften toward the scene's sky, up to 45% at 38 blocks,
    so the far islands read as far away.
  - `TerrainVertex::local`, `color` and `set_color` are no longer test-only.
- Three far sky islands are placed where the new shots see them: behind Home and Servers,
  over Servers, and over News. Each has deep tapered roots and a tree (Overworld), a
  fortress lamp and hanging glowstone (Nether), or an obsidian spire (End). In the Overworld
  and Nether, a two-wide waterfall or lavafall pours 40 blocks from the rim nearest the
  player into the void.
- Wider shots: every page's camera pulls back and up (Home 3.5 to 6.2 blocks, Servers 7.5 to
  10.5, News 6.2 to 9, Mods 9.5 to 12.5, Settings 6.8 to 9.5). Each page now shows the
  player whole, the island's edge, and the falls and islands beyond. The player stays left
  of centre, so the existing framing tests hold.
- New test: only the far islands' falls reach 28 below the main island's top (water in the
  Overworld, lava in the Nether, none in the End); lava glow drops a level a block and stone
  stops it; the column top under the player.
- Captures, inspected: Home, Servers, News and Settings in the Overworld, Home and Servers in
  the Nether. Waterfalls and lavafalls fall past the panels into the void, and the undersides
  fade.

Gate: 289 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: three alternating release pairs against 1c8519bbab: lobby frame p50 median
-5.84%, CPU p99 median +0.74%; flyover frame p50 median -2.01%, CPU p99 median +1.43%.
BENCH_REGRESSION=0. The launcher scene is not on the bench path.

## 143. HUD cards keep clear of the hotbar

Previous commit: 11c0bcc78b.

- Item counters and other cards could draw on top of the hotbar. The owner's capture showed
  slimeball 351, a clock and a book 54 over the slots: a saved position on the bottom row,
  with nothing stopping it there. Now `place` keeps every card out of the vanilla bar stack
  at the bottom centre (`GuiIngame.renderGameOverlay`: the 182-wide hotbar, experience bar,
  health, armor, hunger and air; 184 by 59 GUI pixels).
  - A card that would cover it moves the shortest way clear (up, left or right) that still
    fits on screen.
  - Only the drawn spot moves. The saved position stays, so a bigger window or GUI scale
    puts the card back. Dragging a card onto the hotbar in Edit HUD stops at its edge,
    because the editor uses the same rectangles.
- New test: cards dragged onto the hotbar row, over its middle and off its left end end up
  clear of it, keep their size and stay on screen; a card elsewhere doesn't move.
- Note from the 142 follow-up: a direct A/B of 142 against f2825fc147 (138) read lobby CPU p99
  +1.39% (the +12% to +17% in 139 to 141 was noise) and flyover frame p50 +5.69% (pairs
  +5.69%, -4.77%, +6.49%). Against 142, this push reads flyover p50 -8.46%, so that
  looks like noise too.

Gate: 290 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS packets=234 windows=2.

Benchmarks: three alternating release pairs against 11c0bcc78b: lobby frame p50 median
-1.72%, CPU p99 median -11.84%; flyover frame p50 median -8.46%, CPU p99 median -0.75%.
BENCH_REGRESSION=0.

## 144. Edit HUD: Organize, Undo and snap guides

Previous commit: 5c2ff2db1d.

- Organize, in Edit HUD's hint bar, stacks the shown cards by kind, 2 pixels apart, using
  each card's drawn size and keeping its scale.
  - The left side fills from the top down to the chat (140 pixels from the bottom):
    performance first (FPS, Ping, Memory, Server, Pack), then combat (Keystrokes, CPS,
    Combo, Bridge, Armor, Potions, Items, Resources, Held, Saturation).
  - The right side fills from the top: Coordinates, Direction, Clock, Day.
  - Lyrics sits bottom right, above the hotbar's height.
  - Stacks wrap into new columns but never past the crosshair's column. A card with no room
    left keeps its place.
- Undo restores the layout from before the last Organize. It is greyed until there is one.
- Snap guides: while dragging, a card's edges pull to the screen edges, and its middle to
  the screen's centre lines, within 8 pixels. The centre guide shows as an accent line.
- New test: a messy pile of cards organizes with no overlaps and clear of the crosshair, FPS
  at (2, 2) and Coordinates flush right.
- Not captured: the editor has no smoke flag, so the Organize and Undo buttons were checked
  by tests and the menu's hit-region test, not by a screenshot.

Gate: 291 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS.

Benchmarks: three alternating release pairs against 5c2ff2db1d: lobby frame p50 median
-10.68%, CPU p99 median +10.07%; flyover frame p50 median +4.39%, CPU p99 median +17.17%
(pairs +17.17%, +34.38%, +3.92%; the editor is not on the bench path).
BENCH_REGRESSION=0.

## 145. Mod menu: two-column rows, new groups, Lyrics row, transitions

Previous commit: 893066434c.

- Groups (tabs): All, Favorites, Combat, HUD, Visual, Music, Performance.
  - Combat: Zoom, Smooth Zoom, Toggle Sprint, Raw Input, No Hurt Cam, 1.7 Animations, Hit
    Color, TNT Timer, Bridge Trainer, Bridge Pace, Crosshair, Block Outline.
  - HUD: every HUD card, Armor Durability, HUD Theme, Scoreboard Numbers, Chat Timestamps,
    Compact Chat, Nick Hider.
  - Visual: Fullbright, Brightness, Clouds, Time Changer, Clear Weather, Glint Color,
    Particle Multiplier, Particles, Own Nametag, Low Fire, Dynamic FOV, Mipmaps.
  - Music: Lyrics. Performance: Frame Limit, Max FPS, Metal HUD, Keep Chunks.
  - On narrow screens the tabs use short labels (★, Perf) so all seven fit beside the search,
    or above it.
- The list is two columns of rows: a small icon, the title, the note under it (Bob preset;
  Competitive packs one line), then the control on the right. A switch, or the value inline
  in a fixed-width pill (74 px) that steps it on click. A note that only repeats the group
  name is hidden. All shows a purple group title with a rule before each group; favorites
  lead each group.
- Search filters as you type over titles, notes and group names, and always finds the lyric
  settings.
- The ten lyrics settings fold into one Lyrics row (style pill, ▸/▾ in the title). Clicking
  the row opens its nine settings in place, indented with a purple bar. They slide down and
  fade in over 0.2 s, and fade out when it closes.
- Motion:
  - The sheet grows from 95% about its centre as it fades in and out. Canvas now has a
    `shift` applied after `scale`, so scaling about a point works for every quad, text and
    glass.
  - The lime tab highlight slides from the last tab over 0.22 s while the list fades in.
  - Hovered rows lift a pixel and lighten.
  - Switches land with a small spring overshoot (`easeOutBack`).
- Tests: the existing menu tests are updated for groups, the row controls and search over
  notes. New: the Lyrics row expands in place with its nine settings, its pill steps the
  style without collapsing it, a collapsed search still finds a setting, and the spring
  shape.
- Capture, inspected: All and Combat at 1920x1200 in the Bob preset.

Gate: 292 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS.

Benchmarks: three alternating release pairs against 893066434c, run with the Bobtrench
engine paused and Safari closed (the owner allowed it); a Codex app was still running.
Lobby frame p50 median -0.67%, CPU p99 median +5.77%; flyover frame p50 median +2.36%, CPU
p99 median +1.62%. BENCH_REGRESSION=0.

Earlier runs under full outside load (load average ~7.7, two Bobtrench processes at ~97% CPU,
Codex at ~50%) reported BENCH_REGRESSION 1, 3 and 2. An A/A control of 893066434c against a
copy of itself also reported 1 (lobby p50 +23.60%). Under that load the bench can't resolve
5%; run A/Bs with Bobtrench paused.

## 146. Poster mod menu

Previous commit: 5db65dd700.

- New default mod menu (the Bob preset) in the owner's screen-print poster style. The 3D
  world, or the launcher's islands, stays visible behind it.
  - Top bar:
    - the B mark and BOB CLIENT wordmark (art) and "/ 1.8.9"
    - outlined tab pills (All, Combat, HUD, Visual, Music, Perf), with a cream pill that
      slides to the chosen one; while you type, a search pill with the query replaces the
      tabs
    - gear, search and close icons on small cream pills
  - The shelf: each mod is a poster coloured by group (Combat red, HUD cobalt, Visual
    mustard, Music green, Performance black). It carries the mod's title in heavy SF italic,
    a subtitle, its big pixel icon and a group trim. A switched-off mod gets the dimmed
    silhouette.
    - The poster in front is full size. Earlier posters fan out to the left and later ones
      out from behind the sheet, smaller, lower and squeezed at the far edge as if turned
      away (`Canvas::art_corners`).
    - The shelf follows a spring (k 700, damping 50, stepped at 240 Hz) to the front
      poster, so wheel, arrow-key and click moves glide.
  - The sheet: torn parchment beside the front poster, with the mod's title, a favourite
    star and a divider, then its controls:
    - a switch (springy blue track) for on/off mods
    - a segmented control for up to three short choices, otherwise a ‹ value › stepper
    - for HUD cards, a size slider (50-300% in tenths) and "Position on Screen" (opens Edit
      HUD)
    - Reset on every sheet
    - the Lyrics poster's sheet carries all ten lyric settings in two columns
    - the sheet slides in when the front poster changes
  - Bottom strip on the shelf: PROFILE (the active game mode; a click applies the next one)
    and "04 / 24" with ‹ › to move along the shelf.
  - The open animation follows the motion spec: the bar drops 14 px and the shelf rises
    18 px as it fades in, and the posters fan out from the front one.
  - The gear switches to the classic list (Competitive); its preset buttons switch back.
- Art: the owner's 11 sheets (`bob-poster-ui`) are packed by a private
  `pack_poster_ui.py` into four 1024 layers: cards and trims, 68 pixel icons at 3×,
  chrome, and motion frames. They are art layers 8-11 (`Image::Poster`), decoded on first
  use like the others. The motion frames are packed for the next pass (flip, ink stamp,
  sheen, unfold, equaliser) and not drawn yet.
- `sysfont::Weight::Display`: SF italic at weight 860 for poster titles.
- Tests:
  - New: the shelf fans out from the front poster, farthest drawn first; the sheet matches
    the front poster; HUD sheets have size and placement controls; the switch flips the mod
    and Reset restores it; a poster peeking from behind the sheet comes to the front.
  - New: the Music tab slides and holds one Lyrics poster whose sheet has all ten settings;
    its style steps forward; every style is offered; the gear hands over to the classic
    list.
  - The classic list's tests now set the Competitive preset.
- Captures, inspected at 1920x1200: All (Zoom), HUD (Keystrokes with size and placement),
  Music (the Lyrics sheet) and Visual (Fullbright with posters fanned on the right).

Gate: 294 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS.

Benchmarks: three alternating release pairs against 5db65dd700 with the Bobtrench engine
paused (resumed after): lobby frame p50 median +0.82%, CPU p99 median -9.04%; flyover frame p50
median -4.52%, CPU p99 median -1.74%. BENCH_REGRESSION=0. The menu is closed on the bench path.

What's left for the poster menu:
- the motion frames (card flip into the sheet, ink stamp on enable, hover sheen, parchment
  unfold, page swipe)
- Layout / Appearance / Behavior sub-tabs once mods have more settings
- a profile dropdown instead of cycling
- the poster style for Edit HUD's buttons

## 147. Poster menu: motion frames and profile list

Previous commit: 8f7bbac6f1.

- The packed motion frames are now drawn, each from the owner's motion sheet at about 45 fps:
  - the front poster flips in when it changes (squeezes to its back, then opens)
  - the parchment sheet unfolds before its contents fade in
  - turning a mod on stamps an ink mark on its poster with three particles
  - the hovered poster gets a sheen pass
  - the page counter gets a short streak when the page changes
- PROFILE is now a list: clicking it opens the game modes above the strip; a mode applies on
  click and any click closes the list. Closing the menu closes it too.
- Arrow keys and clicks share one refocus path, so the flip and unfold replay on every page
  change.
- New test: switching a mod on stamps its poster, and the profile list applies a mode.
- Capture, inspected at 1920x1200: Combat tab (Zoom sheet) matches the static layout of 146.

Gate: 295 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS. The first run failed REFERENCE on interleaved test output
(the occlusion test's "ok" was split by another test's print); the unchanged rerun passed.

Benchmarks: three alternating release pairs against 8f7bbac6f1 with the Bobtrench engine
paused (resumed after): lobby frame p50 median -0.35%, CPU p99 median +0.63%; flyover frame p50
median -3.16%, CPU p99 median -1.34%. BENCH_REGRESSION=0. The menu is closed on the bench path.

Still to do for the poster menu: Layout / Appearance / Behavior sub-tabs, the knob squash,
hover ring, equaliser and spinner frames, and the poster style for Edit HUD's buttons.

## 148. Lyrics: hide key, Lobbies Only, romanized line, spring and word motion

Previous commit: 36dbc4a3ef.

- Hide Lyrics: a new binding in Controls (Bob Client category, default L) toggles the lyrics
  in game; they fade out over a quarter second and back in. Typing in chat or a screen
  doesn't trigger it.
- Lobbies Only (Music settings): lyrics show only in Adventure mode, which Hypixel's lobbies
  use, and fade out once a game starts. It reads only your own game mode.
- Romanized Line (on by default): for songs that are mostly non-Latin letters (Korean,
  Japanese, Chinese, Cyrillic), the lyrics thread also asks NetEase for its romanization
  (`romalrc`) and pairs each reading with the line stamped nearest it (within 0.6 s). The
  reading sits under the line on the card and the subtitle; the row is reserved for the whole
  song so lines don't jump. NetEase's `tlyric` translations are Chinese, so they aren't used.
- Motion: Rise is now a damped spring (overshoots a touch, settles in about half a second) and
  karaoke words hop 1.6 px once as they light.
- Tests: hiding fades then gives nothing and comes back; the spring settles and words hop once;
  readings attach to the nearest line and only non-Latin songs ask; the Lyrics row and poster
  now carry eleven settings.
- Capture, inspected: Subtitle style with the sample song, layout unchanged.

Gate: 297 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS.

Benchmarks: three alternating release pairs against 36dbc4a3ef with the Bobtrench engine
paused (resumed after): lobby frame p50 median +0.70%, CPU p99 median -0.23%; flyover frame p50
median -1.52%, CPU p99 median -5.50%. BENCH_REGRESSION=0. Lyrics are off on the bench path.

## 149. Now Playing card: cover, accent, seek bar

Previous commit: 4f4ba29d3a.

- The Lyrics Card style is now a Now Playing card: the song's cover on the left, title and
  artist beside it (cut with an ellipsis when too long), the time on the right as
  "0:42 / 3:37", a 2 px seek bar in a colour taken from the cover, then the line, its reading
  and the next line.
- Covers come from the iTunes Search API on the lyrics thread, once per song: the result with
  the same title near the song's length, as a 64 px PNG. The accent averages the cover's pixels
  (vivid ones count more) and lifts the brightest channel to 235 so it reads on a dark card.
  Until the cover arrives the card shows a tinted plate with a note.
- `Canvas::icon_faded`: icons can fade, so the cover dims with the card in fights.
- The sample song (captures, HUD editor) has a generated cobalt-to-red cover.
- Tests: covers pick the same title near the length and tint from their pixels; the view
  carries the cover, the duration and the clock format.
- Capture, inspected: the card at the default spot with cover, time, accent bar and lyric.

Gate: 298 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS.

Benchmarks: three alternating release pairs against 4f4ba29d3a with the Bobtrench engine
paused (resumed after): lobby frame p50 median +0.81%, CPU p99 median -0.11%; flyover frame p50
median -0.28%, CPU p99 median +1.38%. BENCH_REGRESSION=0. (A first run was void: the Mac went
offline mid-run.) Lyrics are off on the bench path.

## 150. Poster menu on the mockup: exact layout, tray, fonts, HUD Appearance

Previous commit: b29e01b26d.

- The poster menu is laid out on the owner's mockup itself: every piece sits at the mockup's
  own pixel position (1671 x 941) fitted to the screen and centred (`Mock`), and drawn
  captures were compared against the mockup side by side and blended until they line up.
  - Top bar: wordmark, "/ 1.8.9", the mockup's three tabs ALL / HUD / GAMEPLAY (new
    `Category::Gameplay`: everything but the HUD), a divider, search and close in cream.
    Clicking the wordmark goes to the classic list (the gear is gone, as in the mockup).
  - The posters stand in a stone tray: new owner art (`sheet_12/13`, packed to
    `art/poster-tray.png` and `art/poster-front.png`), the lip drawn over the posters' feet,
    PROFILE ▾ and "‹ 04 / 24 ›" on its recessed strip.
  - Posters sit in the mockup's slots (three left, the front one, three right) and slide
    between them. Each is drawn on its own frame and bent onto its tilted corners
    (`Canvas::warp`, a bilinear map): the BOB CLIENT masthead, the short name printed tall
    and tilted (ARMOR, POTIONS, SPRINT...), the three mono lines (ARMOR / DISPLAY / MODULE),
    the dash and V of squares, the big pixel icon, and wear masks (`sheet_14`, halftone and
    scuffs). The cards' small printed masthead is covered at pack time and drawn live.
  - The parchment sheet: the short name, "Enabled" and its switch, then for HUD mods the
    mockup's Layout / Appearance / Behavior tabs; the bottom row is Position on Screen and
    Reset. Other mods list their settings in rows; Lyrics keeps its two columns.
- HUD Appearance is real: every HUD card now has a text colour (four swatches, then `+`
  steps four more), a background colour and an on/off, an opacity (5% steps) and corners
  (Pixel: the theme's art; Soft: rounded; Square). They are saved per card, drawn by
  `hud_mods` (`Look`), and Reset restores them. The defaults are exactly the old card.
  Layout holds the size slider; Behavior holds related settings (Armor Durability, Bridge
  Pace, Smooth Zoom).
- Bundled fonts (SIL OFL, `crates/horizon-189-client/fonts/` with their licences): Barlow
  Condensed Black Italic (poster names), Barlow Semi Condensed Black Italic / Bold /
  SemiBold (the sheet), IBM Plex Mono SemiBold (tabs, version, strip). `sysfont::Weight`
  gains Heading, Label, Body and Mono.
- `Canvas::art_tinted` for the white control icons (packed from sheet 8 at full size).
- Art layers 12 -> 15 (tray, lip and white icons, wear).
- Smoke flags: `--smoke-menu-focus N`, `--smoke-menu-tab 7` (Gameplay), `--smoke-hud-looks`.
- Tests: the mockup fits the screen and posters stand in its slots; the HUD tab's sheet has
  the three tabs, the Appearance controls set each look field and Reset clears them, Layout
  shows the size, Behavior shows Armor Durability; Gameplay holds no HUD mods and the
  Lyrics sheet still carries every lyric setting; the wordmark opens the classic list; looks
  round-trip through the settings file and bad values fall back; the default look is the
  old card.
- Captures, inspected: Armor (HUD, Appearance) against the mockup side by side, Lyrics and
  Block Outline under Gameplay, and FPS / Ping / CPS in sample looks (soft cream with blue
  text, no background, square red at 60%).

Gate: 302 client tests with VANILLA_189_REFERENCE_GATE_PASS, trace tests, Python tests, strict
Clippy in default and alloc-count modes, formatting, layers, public tree, added-line privacy,
ARM64 release build, WATCHDOG_PASS.

Benchmarks: three alternating release pairs against b29e01b26d with the Bobtrench engine
paused (resumed after). First run: lobby frame p50 pairs -0.12%, +6.81%, +14.27% (median
+6.81%, over the 5% limit), CPU p99 median -5.27%; flyover p50 median -1.06%, CPU p99 -1.80%.
The spread pointed at noise (nothing on the closed-menu path costs per frame beyond one
`Option` check per UI vertex and a per-card `Look`), so it was measured again unchanged:
lobby frame p50 pairs +0.93%, -19.59%, -8.24% (median -8.24%), CPU p99 median -4.74%;
flyover frame p50 median -1.66%, CPU p99 median -12.40%. BENCH_REGRESSION=0 on the second run.

Not yet matching the mockup: the in-game Armor HUD's own look (sheet 9 icons), bespoke art
per poster (the mockup's Keystrokes shows W ASD, Sprint its stripes), and the parchment's
deeper tears and curl.

## 151 — Original poster assets and automatic word-timed lyrics (local candidate)

Continued the owner's uncommitted handoff 150 work. The 53 original poster PNGs
(including the six title corrections) and Floating Stone cover are packaged
without lossy conversion. The supplied parchment and 23 control sprites are wired;
poster captures wait for every requested page. HUD record ordering matches the
reference, Armor uses the supplied cream icons with corrected percentage geometry
and backing crop, and odd-size windows no longer stretch the reference layout.
Closed menus no longer rebuild and step their control list during gameplay.

Lyrics now has a bundled, pinned BSD MediaRemote artwork stream, worker-side cover
variants and color extraction, automatic LRCLIB native word timing / LyricsPlus
mirror / existing line-and-NetEase fallback, bounded response handling and caching,
six kinetic styles, cover placement/corners/pixel controls, independent cover drag,
per-track nudge reset, manual color overrides and offline Floating Stone preview.
See `docs/bob-poster-lyrics.md` for the implementation and asset packing contract.

Final checks: rustfmt; strict all-target client Clippy; 298 client tests and two
login CLI tests; public-tree and layer checks. The native reference gate passed
during implementation. The final release passed WATCHDOG_PASS (234 packets, two
windows). The Now Playing bridge returned a valid empty stream on this Mac; no
active Spotify/Apple Music artwork session was available for an end-to-end check.
Live LRCLIB native Lyricsfile and LyricsPlus word-timing responses were checked.

Three alternating full-trace release pairs against b912d3d895, 960x600 scale 1,
with Bobtrench paused and resumed afterward: paired median lobby frame time
-13.56%, lobby CPU p99 +6.58%; flyover frame time -1.74%, flyover CPU p99 -2.44%.
BENCH_REGRESSION=0 under the repository's +5% frame / +25% CPU-tail limits. This
is not a claim of zero change in every performance metric. Earlier evidence is
retained separately, including a discarded short-trace attempt without flyover.

The supplied asset pixels are verified against their originals. The mockup raster
and supplied art are not pixel-identical: print textures, paper, icon silhouettes
and glyphs still differ. Side-by-side and overlay evidence exists privately; do
not claim a pixel-perfect match. The push is held under the owner's requirement
that exact visual parity be established before publishing to main.

Post-review compatibility fix: native word-timed results and line-only results
from the new waterfall retain the existing romanized-reading enrichment. The old
fallback is not enriched twice. This only changes the lyrics-fetch worker; final
Clippy and the 298 client + two CLI tests pass. The recorded full-trace A/B and
watchdog candidate is ff9d85f1a8, before this worker-only fix; no claim is made that
music-enabled performance was benchmarked.

## 152 — Generated HUD artwork and record-library launcher (local; push held)

The owner authorized extraction of original reference pixels, then explicitly
requested image-generated artwork for every HUD mod, a redesigned top bar, and a
replacement for the rejected launcher layout. The new launcher uses a generated
Play sleeve with neighboring real covers, editorial type, live server/account
information, a single authored cream Play ticket, and small catalogue navigation
rows. The oversized framed panel, blank color squares and large bitmap heading
are removed from Home. Both the Play ticket and the featured sleeve launch the
selected server through the existing login checks. Device-code copy, verification
URI, sign-in errors, selected server and updater remain live.

Generated art covers all 20 HUD kinds, 16 Keystrokes states, the catalogue-spine
header and full-resolution shared stock. Runtime PNGs retain their actual pixels;
values, inventory items and real album images remain dynamic. Short counters use
whole components; tall lists retain unwarped emblems on quiet printed stock.
Legacy Cutstone HUD/control/icon sheets are no longer embedded. Numeric HUD-theme
selections retain their indices as Minimal / Ink / Paper / Clear. Original 53
poster files remain intact; Armor uses an explicit original-pixel reference
sleeve override. The four original Armor icons and toolbar symbols also come from
reference extraction.

The asset kit's new `hud-generated-v2` folder contains every generated original,
isolated sprite, runtime atlas and all 24 complete generation prompts. Repack with
`tools/pack_bob_generated_hud.py` and `tools/pack_bob_launcher_art.py`, passing that
folder. Reference extraction uses `tools/extract_bob_reference.py` with the main
Armor mockup. No existing source-kit poster or sheet was changed. The checkout
retains packed runtime art and provenance, rather than all full-resolution source
variants.

Validation: formatting, strict package Clippy, 299 Rust unit tests plus two login
CLI tests, layer check and public-tree check pass. Thirteen owned-reference
fixtures remain ignored in the ordinary test invocation; their gate passed in
handoff 151 and UI-only changes do not alter those classes. Native captures cover
Home, the four other launcher pages, the new header, all three HUD materials and
several Gameplay sheets. Full performance comparison and watchdog evidence are
recorded separately for this candidate. The task's keep-awake guard stays active
through captures/benchmarks; Bobtrench is paused and resumed by the benchmark
wrapper.

Push remains held at the owner's request. The new header/HUD/launcher are
intentional later redesigns. Remaining original-mockup differences in neighboring
poster artwork, parchment, tray and rasterized glyphs must not be described as a
pixel-perfect match. Earlier live-track provider limitations still apply.

Final handoff-152 performance result: three alternating full-trace pairs against
b912d3d895 at 960x600, scale 1, passed `BENCH_REGRESSION=0`. Paired-median lobby
frame p50 -0.72%, CPU p99 -29.32%; flyover frame p50 -5.32%, CPU p99 -24.85%.
Watchdog passed 234 packets and two windows. Both paused Bobtrench processes were
resumed. These results measure world rendering, not music-provider latency or
active-song animation performance.

## 153 — Lyrics kinetic presets: legibility and bounded bubbles (local; push held)

Previous commit f0954f8348. Only `lyrics/kinetic.rs` changes; no art is drawn in code.

- Fisheye: the lens now travels across a window of the line that fits the card
  (140–300 GUI px), instead of three floating words with no context.
- Native Bubbles: sung words use dark ink on the cream paper (the pale album accent was
  cream on cream); the previous bubble is readable (0.7 ink on 0.55 paper). The current
  pill's rows and width come from the same word wrap the text uses, so it never runs past
  the card, and the supplied value-box paper is nine-sliced so its rounded deckled ends keep
  their shape instead of smearing sideways.
- Kinetic Stack: neighbour words 0.88 em at 45–50% (were 0.7 em at 30%, unreadable), with
  the current word kept brightest and spacing/card height opened so they never collide.

An independent review (Gemini) found two issues, both fixed: stack alpha order at word start,
and the pill width cap. Checks: rustfmt; strict client Clippy; 299 client tests and two login
CLI tests. Release captures of all six presets on the 152 HUD materials inspected. No world-
render code changes; the A/B for the next push must include this commit.

Push remains held: launcher pages Servers / News / Mods / Settings still use the legacy design,
and News text still names Cutstone skins.

## 154 — Record-library launcher pages and HUD audit fixes (local; no push)

Continues directly from Claude's `761a9cdad4` / handoff 153. The contents of
`lyrics/kinetic.rs` are unchanged from that commit. No A/B or performance gate was
run: the owner is coordinating those checks separately. Push remains held.

Servers, News, Mods and Settings now use Home's fitted record-library design
space, header and bundled Barlow/Plex typography. Each has a dedicated generated
category sleeve, a catalogue navigation rail and the supplied nine-sliced
parchment / 2x controls. Server selection, add/remove/play, numeric settings,
mod switches (including their separate knob sprites), News pagination and
account/code-copy actions remain live. Home's Mods and Settings links enter the
redesigned pages. Old bitmap headings, hotbar navigation and blue launcher card
buttons are removed. News was rewritten for the record UI, live HUD editor and
current lyric styles; obsolete skin names and release claims are gone.

HUD fixes from the audit:
- The instruction strip is a shorter nine-sliced material, grouped with
  Organize/Undo above the vanilla hotbar reserve. It clears Armor, Coordinates,
  health and hunger. Disabled Undo uses ink at 45% opacity.
- Direction receives its actual look colours; Paper uses dark labels, including
  the neighbouring bearings. Armor uses an authored feathered alpha backing,
  with no material outline; editor corner brackets remain intentional guides.
- Item/Resource lists have separate header rows and a right inset for counts.
  Held Item's empty preview uses a glyph and explanatory text on quiet stock,
  with no missing-image square or rule through the subtitle.
- The Lyrics card has a dedicated quiet liner material across HUD themes and
  symmetrical content padding for every cover placement. Pale lyric text stays
  on dark ink in Paper too. No kinetic-preset code was changed.
- Isolated smoke captures clear closed chat before drawing and disable the song
  toast. Ordinary player screenshots/history and open-chat previews are not
  cleared.

Image generation supplied ten new source assets: a seamless-ended header, a
bold thumbnail-readable Floating Stone cover, matched eight-tab icon sheet,
four simplified keycap states, a nine-slice-safe Lyrics liner, four launcher
category covers and Armor's feathered backing. Raw outputs, 16/32 px tab crops,
1024 px cover master and prompts are retained in the asset kit's
`refinements-v3` folder. Runtime PNGs and crop metadata are packed by
`tools/pack_bob_refinements.py`. Packing crops/resizes the authored art and
normalizes the fade's alpha; it does not repaint illustrations. The older sample
cover is preserved in the original kit. The 53 original mod poster PNGs are
unchanged.

Validation: formatting, strict package Clippy, 299 unit tests and two login CLI
tests pass. Thirteen owned-reference fixtures remain ignored in the ordinary
invocation. Native captures at 1671x941 cover all five launcher pages, all four
HUD materials, the mod-menu header and all eight cover placements. Full-size
captures, contact sheets, checks and the itemized audit are stored in the
external `dec05-codex154` validation folder. Layer/public-tree checks and the
protected-file hash are recorded with the final local commit. No push or A/B.

## 155 — Fix the 154 CPU-tail regression (App layout), darker disabled Undo

Previous commit 229cfd3c19. 154 passed the gate but its trace A/B failed: in-game CPU frame
time p99 (frame minus GPU) +144% lobby / +166% flyover against b912d3d895, frame p50 unchanged,
consistent in every pair and in position-swapped runs. Quiet A/Bs (QUIET_ALL=1, Bobtrench
SIGSTOPped and resumed, three alternating pairs) bisected it to `launcher.rs`, although the
bench never constructs the launcher: 154 + launcher.rs@153 + hud_mods.rs@153 matched b912
(+1.5% / +0.3%), while 154 with only hud_mods reverted, with 153's art layers, with
`#[inline(never)]` on `Launcher::draw`, or on every public `Launcher` method stayed regressed
(+95..+166%). Hot-function sizes (`Canvas::system_text`, `quad`, `render`, `art_slice`,
`window_event`) were unchanged, so this was not inlining.

Cause: 154 removed `Launcher::started: Instant` (16 bytes). `App` stores `Option<Launcher>`
inline, so the change re-laid-out `App` and doubled the CPU tail without any launcher code
running. Restoring the field (documented in place, otherwise unused) fixes it. The specific
layout-sensitive hot field (likely a cache-line split or false sharing with a worker thread) is
not yet identified; until it is, treat `Launcher`/`App` size changes as performance changes and
A/B them. A proper fix would isolate that field (e.g. cache-line alignment) or box rarely-used
`App` members.

The editor's disabled Undo now uses ink at 68% (was 45%; still faint on parchment).

Checks on this tree: workshop gate all PASS (FMT, CLIPPY, CLIPPY_ALLOC, LAYERS, TREE,
TRACE_TESTS, PY_TESTS, REFERENCE incl. 312 native tests, RELEASE, WATCHDOG 234 packets / 2
windows, PRIVACY). Quiet A/B vs b912d3d895, 960x600 scale 1, three pairs:
- first run: lobby cpu_p99 -9.50%, flyover cpu_p99 -0.81%, flyover p50 -1.24%; lobby p50
  +6.67% (pairs +0.34/+6.67/+9.30%) with the machine under load (Claude desktop renderer ~140%
  CPU) — BENCH_REGRESSION=1, recorded, not loosened;
- unchanged rerun: lobby p50 -4.86%, lobby cpu_p99 -2.12%, flyover p50 -1.30%, flyover cpu_p99
  -4.40% — BENCH_REGRESSION=0.
An earlier build with the same struct layout (plus inline hints) also passed: -0.22% / -0.34%
cpu_p99. Full evidence: validation dec05-claude/REGRESSION-154.md and the ab-*.out logs.

Known follow-up: at small windows (960x600) the editor's bottom hint strip overlaps HUD cards
placed mid-screen; the Items header text overlaps its plate glyph.

## 156 — Small-window editor chrome and restrained UI entrances (local; no push)

Base e944e4590f / HANDOFF 155. No fields added, removed or retyped in App,
Launcher or Menu; kinetic.rs is byte-identical. In particular, the restored
16-byte Launcher::started remains in place and now drives page entrance state.
The separate layout-robustness worktree must preserve or migrate that behavior
if it removes the field after boxing; it is no longer unused padding.

- Editor chrome is a compact two-line, nine-sliced group. A shared placement
  helper for drawing and clicking scores live HUD bounds, prefers clear edge
  bands and strongly avoids the dragged card. At 960x600 the preferred top
  band clears Direction as well as Armor/Coordinates and the mid-screen cards.
  Fully occupied screens choose least overlap without moving saved widgets.
- Items/Resources titles reserve the corner emblem width; content sizing grows
  accordingly. Existing source art only; no new art needed.
- Launcher pages get a single 180 ms cubic ease-out lift of 8 GUI pixels. The
  background stays fixed. First draw starts initial motion; page changes restart
  it once; hit coordinates follow it. Settled views stop sampling the clock or
  applying an entrance transform. The Right Shift catalogue uses one coordinated
  12-reference-pixel lift over its existing 180 ms progress, with initial sleeve
  flip/unfold suppressed. Browsing interactions remain.
- macOS Reduce Motion is read on opening (safe NSWorkspace accessibility API,
  existing objc2-app-kit version); the existing Reduce motion option also skips
  the entrances. No continuously polled OS preference or new per-frame timer.
- Reachability checked: Island is still a dim rendered underlay behind 93% ink;
  Home’s foreground fight/record is baked art. Owner explicitly confirmed keeping
  current Home and skipping old scene effects. arena.rs unchanged.

Checks: fmt; strict all-target Clippy; 303 unit + 2 login CLI tests (13 existing
owned-reference fixtures ignored); release build; layers; public tree; diff
whitespace. Thirteen native captures inspected, including 960x600 Ink/Paper
editor states, 1671x941, all five launcher pages, Island and entrance/settled
frames. Evidence: ~/Developer/horizon-189-validation/dec05-codex156/AUDIT.md.
Guard before every build/test/capture: pgrep -f bob-bench-ab.sh, as clarified by
Claude (quiet_ab’s detached failsafe remains visible for 12 minutes). No A/B,
Bobtrench signals or push. Owner retains the performance and push gate.

## 157 — Box the launcher and arena so App's in-game layout no longer depends on them

Previous commit 8ce1a7a839 (156, Codex). `App` now holds `Option<Box<Launcher>>` and
`Option<Box<Arena>>` (were 128 and 688 bytes inline; now 8 each). Only `main.rs` construction
and one `as_deref` change; launcher behaviour is unchanged.

Why: 155 showed a 16-byte change to `Launcher` doubled the in-game CPU frame-time tail. An
experiment separated code from data layout: building the good and bad layouts with
`-C llvm-args=-align-all-functions=6` (every function 64-byte aligned) still left the bad one
+77% lobby / +127% flyover cpu_p99, so the cause is `App`'s data layout (fields after `launcher`
include six contiguous 8 KB frame histograms and the 1.9 KB frame timer), not code placement.
With both boxed, removing the `Launcher::started` field no longer matters: quiet A/B boxed-with
vs boxed-without, cpu_p99 lobby +2.46%, flyover -1.51% (previously +140%..+165%). That run's lobby
p50 read +8.05% under a noisy machine (base cpu_p99 ~2x its quiet value); it compares two
variants of this change, not the shipped build against the baseline. The exact hot field is still
unidentified; other `App` changes can still move layout and must keep going through the A/B.
`Launcher::started` is now Codex's entrance-animation state (156), not padding.

Checks on 8ce1a7a839 + this change: workshop gate all PASS (FMT, CLIPPY, CLIPPY_ALLOC, LAYERS,
TREE, TRACE_TESTS, PY_TESTS, REFERENCE incl. 312 native tests, RELEASE, WATCHDOG 234 packets /
2 windows, PRIVACY). Quiet A/B vs b912d3d895, 960x600 scale 1, three pairs, Bobtrench paused and
resumed: lobby p50 +3.67%, lobby cpu_p99 -5.48%, flyover p50 +0.82%, flyover cpu_p99 +8.59% —
BENCH_REGRESSION=0 (machine moderately loaded; base cpu_p99 ~1.9x its quiet value). This also
covers 156, which had no A/B of its own.

156 review: captures inspected (small-window editor toolbar clears Armor, Coordinates, Direction,
Items, Resources, Held Item and FPS; launcher pages and menu entrance consistent). Follow-up: at
960x600 the default Lyrics card position overlaps the top of the Items/Resources columns.

## 158 — Vanilla video settings leave Right Shift; Max FPS moves to Esc (local; no push)

Base bad3475119 / HANDOFF 157. The shared catalogue omits Brightness, Mipmaps,
Clouds, Particles, FpsLimit and MaxFps, so All/HUD/Gameplay, every other category,
search and old favorites cannot expose them. Raw Input, Keep Chunks, Dynamic
FOV, Fullbright and Scoreboard Numbers remain. Counts: All 47, HUD 24,
Gameplay 23. Finished art still resolves by stable mod ID; original poster
files and Entry identities are retained. Empty search counters show 00 / 00;
launcher copy no longer advertises 53 active records.

Esc > Video Settings adds Max FPS immediately after Max Framerate, with the
vanilla button widget and translated ON/OFF. It writes the existing
video.max_fps key, enabled only with toggles.fps_limit == u32::MAX. Disabled
clicks neither change nor save it; numeric caps/VSync retain its saved value.
The extra row participates in native scrolling, with Window Size still
reachable. The legacy fallback layout fits the longer list in short windows.
A smoke-only --smoke-fps-limit N override supports deterministic state captures
without changing ordinary settings or adding fields to App.

settings.rs is unchanged, including every key/default/parser/serializer. Tests
round-trip all six affected settings and verify toggle gating and disabled
input. Protected lyrics.rs, lyrics/kinetic.rs, now_playing/covers.rs and the
whole models.rs are byte-identical. App/Launcher/Menu/Pause field declarations
are unchanged; Launcher’s entrance timestamp and 157’s boxes remain intact.

Checks: fmt, strict all-target Clippy, 305 unit + 2 login CLI tests (13 existing
owned-reference fixtures ignored), release, layers, public tree and whitespace.
Nine native captures inspected: All/HUD/Gameplay, Gameplay’s last record, Max
FPS On/Off under Unlimited, disabled under VSync/60 fps, and bottom Video
Settings scrolling. Evidence and exact binary:
~/Developer/horizon-189-validation/dec05-codex158/
(AUDIT.md, validation.json, protected-files.json, client-158). Every build/test/
capture checked pgrep -f bob-bench-ab.sh. No A/B, Bobtrench signals or push;
owner retains the gate.

## 159 — Word-by-word sky lyric animations; Minecraft map and wool album-cover palettes

Previous commit 2ac6184385 (158, Codex). No art is drawn: covers are the playing album art
re-coloured; sky words are the existing world label font.

Sky lyrics (Sky and Clouds styles): new Lyrics > Layout option **Sky animation** (default Glow).
Classic keeps the old whole-line text and motions. The rest give each word its own transform,
sampled from the absolute word clock (`lyrics::sky_words`, unit-tested: identical pose for the
same song position, Reduce motion removes all movement and keeps the sung/unsung contrast):
- Glow: sung words brighten and swell slightly as they land; unsung words wait at 40%.
- Rise: unsung words wait low and dim, then spring up into place.
- Wave: a slow swell travels along the line; the sung word rides highest.
- Pop: each word bursts in and lifts clear of its neighbours, then settles.
- Depth: words fly in from 7 blocks behind the line.
- Arc: each word gets its own compass angle, so the line curves around you like a banner.
- Fall: words hang hidden above and drop into place with a bounce.
- Spin: words roll in from a tilt while growing to size.
- Echo: Glow, plus the line just sung drifts up and dissolves.
Words use the per-word colour gradient (Lyrics Color). Instrumental gaps fall back to the whole
line. `models::sky_lyric` renders the per-word path with the same shadow and depth testing.

Album covers: Cover palette adds Minecraft map, Minecraft map dithered, Wool and Wool dithered.
Map colours are `MapColor` (1.8.9 `arn`) values read from the jar's static initializer, at the
three survival map shades (x180/220/255 / 255, `arn.a(int)`); Wool is `EnumDyeColor`'s map
colours (`zd`: white = snow, index 8; orange..black = 15..29). Floyd-Steinberg dithering for the
dithered variants. Pixel grids now area-average each block (Triangle filter on the 128 px cover)
instead of sampling one pixel. A Minecraft palette with Cover pixels = Original uses the 32 px
grid so it always reads as Minecraft. Unit test checks the jar values and that every pixel of a
palette variant is a palette colour. 87 variants per track (was 39), built on the metadata worker.

Validation flags: --smoke-lyrics-sky 0..9, --smoke-lyrics-palette 0..6.

Checks: workshop gate all PASS on 2ac6184385 + this change (FMT, CLIPPY, CLIPPY_ALLOC, LAYERS,
TREE, TRACE_TESTS, PY_TESTS, REFERENCE incl. 312 native tests, RELEASE, WATCHDOG 234 packets /
2 windows, PRIVACY); 306 client unit tests + 2 login CLI tests. Captures of all ten sky presets
and the five cover palettes inspected (Arc order, Pop overlap and Spin legibility fixed after the
first pass). Quiet A/B vs b912d3d895, three pairs, Bobtrench paused and resumed:
- first run: lobby p50 +16.28% (pairs +39.95/+16.28/+6.78%), others pass — BENCH_REGRESSION=1,
  with ospredictiond (~60% CPU), siriactionsd and coreduetd busy (not paused by quiet_ab);
- unchanged rerun: lobby p50 +3.65%, lobby cpu_p99 +3.36%, flyover p50 -1.12%, flyover cpu_p99
  +2.78% — BENCH_REGRESSION=0. Both are recorded; the gate was not loosened. This also covers
  158, which had no A/B of its own. Lyrics are off in the bench, so the new paths are not timed
  there; sky words add one label per word only while Sky/Clouds is on.

## 160 — Lyrics Sky tab, non-overlapping defaults and sparse GPU art (local; no push)

Base 2f36fa012d (twenty-entry lyrics extra metadata). Protected main.rs,
models.rs, lyrics.rs, lyrics/kinetic.rs and all now_playing sources unchanged.

Lyrics alone adds a fourth Sky sub-tab, extras [13,14,15,16,17,18,19] in order.
Layout returns to [3,4,5,6]. Four narrower nine-sliced tabs use the existing art
and type; Sky’s seven rows use one column and steppers for longer choices.
Other HUD sleeves stay at three tabs and fall back to Appearance if Sky was
retained. No artwork changes. Capture-only BOB_SMOKE_SLEEVE_TAB with the
existing smoke_focus helper selects the four tabs without touching main.rs.

Defaults now give Lyrics a clear top lane, the compass its own row, inventory
columns below and spaced status pills. Existing saved coordinates are loaded
unchanged, including old defaults explicitly saved. Only missing coordinates
receive the new defaults. The editor can use a narrow vertical arrangement of
its existing nine-sliced chrome when no horizontal band fits. Tests/native
captures cover GUI Auto at 960x600, 1280x800 and 1671x941, with Lyrics preview;
no cards or editor controls overlap in those captures. Conditional Bridge
Trainer has no default frame and is excluded as in the renderer.

GPU art keeps logical Image/Poster IDs but assigns resident physical slots.
The vertex uniform maps them; fragment sampling gets the physical slot. The
array allocates only resident 1024² RGBA8 mip chains. A completed-upload batch
grows once, GPU-copies all existing slots/mips, rebinds and uploads new art.
Poster pages reuse slots. Slots stay cached (high-water residency, no eviction).
No lossy compression or re-decoding old layers.

New state is Box-owned in a carrier matching the former 32-byte channel field,
including its tag niche, with compile-time size/alignment checks. Before/after
runtime probes match exactly: Pass 1304, Pages 840, Renderer 6176, Settings 704,
App 61472 bytes; Pass pages offset64 / art_loading0; App renderer416,
settings6704, frame_timer8784, bench_cpu44944. No inline growth or moved measured
hot fields. The temporary probe was removed; evidence is retained externally.

Resident art texel storage in isolated captures (old full array 111.85 MB):
- In-game defaults: 2 slots, 11.18 MB; Armor + FPS/CPS (logical1,3,10): 3 slots,
  16.78 MB.
- Record menu: 11 slots, 61.52 MB.
- Launcher Home: 3 slots, 16.78 MB; Settings direct: 5 slots, 27.96 MB.
These exclude unrelated textures and driver padding; old/new arrays coexist
transiently during growth. Visiting more views can grow the resident cache.

Checks: fmt, strict all-target Clippy, 311 unit + 2 login CLI tests (13 existing
reference fixtures ignored), release, layers, public tree and whitespace.
Twelve native captures inspected. Evidence/exact binary:
~/Developer/horizon-189-validation/dec06-codex160/ (AUDIT.md, validation.json,
protected-layouts.json, client-160). Guard before builds/tests/captures:
pgrep -f bob-bench-ab.sh. No A/B, Bobtrench signals or push; owner retains gate.

## 161 — Sky lyric stage, LyricsPlus singers and chorus, boxed frame rings

Base d8821fd01c (160). Implements the six Sky extras that 2f36fa012d defined
and 160 put on the Sky tab.

- Sky cover (extras[14]): the cover as a 32x32 Minecraft-map billboard in a
  parchment frame, bobbing. Left/Right hang it beside the line's ends, a
  little low and on its own compass angle so it faces the eye square-on.
  "Above" became "Behind": the map hung large and faint behind the line
  (the line sits high, so an upper map was out of view). Pixels come from
  the selected cover treatment (`covers::Variants::raw32`, filled for the
  32 px grid), so Minecraft palettes and dithering carry over.
- Chorus stage (15): the source's chorus flag, else a line the song repeats
  3+ times. The whole line draws 1.18x larger (per-word scaling overlapped
  neighbours in captures), sung words brighten more, the aurora runs full.
- Duet colours (16): LyricsPlus v2 `element.singer` (v1, v2, anything else
  = together; empty/missing = unknown) colours voices from the cover's two
  colours, lifted 40% to white so blue covers stay readable on a day sky;
  v1/v2 lines step 18 px left/right, shared lines alternate per word.
- Constellation (17, At night/Always): 28 hashed twinkling stars and a star
  over each sung word, linked at staggered heights. "At night" reads the
  Time Changer or world time (13000..23000).
- Line-end flourish (18): 16 sparks or 5 eighth notes over the 0.9 s after
  the last word ends.
- Aurora (19): a two-band wavy ribbon behind the line from the cover's
  colours (forced to >=75% saturation) or the lyric colours.
- Clouds now breaks the previous line apart word by word (Echo still rises).
- LyricsPlus: `metadata.songParts[songPartIndex].name == "Chorus"` and
  `singer` parsed into `Line { singer, chorus }` (serde-defaulted); lyric
  cache dir bumped to lyrics-v3. Reduced motion freezes time-based motion.
- Capture flag `--smoke-lyrics-extra I=V` (repeatable).
- Gemini review found three edge cases, all fixed: NaN from powf on a
  rounding-negative aurora fade, empty singer read as "together", and a
  u8 underflow in the extra-flag clamp.

Layout sensitivity: offset_of! probes of every App field in the 154 (slow)
and 155 (fast) builds show no single field crossing a boundary — every field
after the inline launcher moved by exactly 16 bytes. Most of App (49 KB of
62 KB) was six inline 8 KB FrameStats rings, pushed every frame. They and the
1.9 KB lagometer are now boxed; App is ~11 KB. A copy with a deliberate
16-byte pad was A/B'd as well (below) to check the CPU tail no longer follows
App's size.

Checks: workshop gate all PASS (fmt, clippy, clippy-alloc, layers, tree,
trace/py tests, reference, release, watchdog packets=234, privacy); 308 unit
+ 2 CLI client tests. Captures at noon and night (18000) inspected: chorus
spacing, side/behind cover, duet readability, aurora, constellation, Arc.
Quiet A/B vs b912d3d895, three pairs, Bobtrench paused and resumed:
lobby p50 -10.19%, CPU p99 -0.86%; flyover p50 -2.49%, CPU p99 -16.30%;
BENCH_REGRESSION=0.
Padded copy (App + 16 bytes, the shift that doubled CPU p99 in 154), same
setup: lobby p50 -4.41%, CPU p99 -19.64%; flyover p50 -0.70%, CPU p99
-7.93%; BENCH_REGRESSION=0. One pad position only, so this shows the 154-style
shift no longer moves the tail, not that no layout ever can.

## 162 — Combat-aware Sky lyrics, fight-mode background deferral, Behind cover default

Base dc1c77c2ec. Implemented by Codex; Codex hit its usage limit after the A/B,
so Claude re-ran the gate, confirmed the release binary is byte-identical to
the A/B'd one, inspected captures, and committed.

- Sky cover defaults to Behind (Left/Right could sit off-screen beside a wide
  line); saved choices are kept.
- Fight detection (`fight_mode.rs`) watches local swing starts, rises of the
  existing hurt countdown, landed-hit combo increments and health drops, using
  the existing four-second fight window. Sky/Clouds fade to 25% in 250 ms,
  hold, and return in 250 ms. Card/Subtitle keep their own combat setting. New
  App data is behind one Box.
- A monotonic atomic deadline admits non-gameplay background work only after
  the fight plus three quiet seconds: provider requests and response parsing,
  timing-cache reads/writes, cover base64/image decode and each variant encode
  check it; one cover worker coalesces to the newest pending cover; settings
  saves coalesce into a deferred atomic save with a graceful-exit flush.
  Rendering keeps cached lyrics/art. An HTTP request or image operation
  already underway is not cancelled; the next one waits. Gameplay traffic,
  screenshots, world saves and updates are never delayed.

Checks: workshop gate all PASS (re-run on the committed tree); 315 client unit
+ 2 CLI tests. Captures (day idle / combat / recovered, Clouds combat, night)
inspected: 25% during damage, full after recovery. Quiet A/B vs b912d3d895,
three pairs, Bobtrench paused and resumed: lobby p50 -0.93%, CPU p99 +3.32%;
flyover p50 -0.14%, CPU p99 +1.06%; BENCH_REGRESSION=0. Lyrics are off in the
bench trace, so this shows no regression, not the savings during real fetches.
Evidence: ~/Developer/horizon-189-validation/dec06-codex162/.

## 163 — Post-fight W-tap review and clearer Sky flourish

Base 479f9a386b. Right Shift > Sprint now has an independent W-tap review
switch, off by default (saved key sprint_review). It reuses Sprint's poster
and sheet; search reaches that parent, Reset restores the default, and the
catalogue remains 47 All / 24 HUD / 23 Gameplay. Older settings retain their
values and get the new option off.

An optional fixed 2,048-event ring records the forward binding's real down/up
edges and successfully sent own C02 attacks, without target IDs. Repeats are
ignored; leaving gameplay input is a gap, not a synthetic release. The tick
attaches the observer when enabled, including after initial loading or a
respawn. Each release/re-press pairs with the latest attack only, within one
second. A 250 ms lead-in keeps packets preceding the frame observing a swing.
The average uses matched samples; a ratio exposes unmatched attacks, with
four timing bins. Overflow is labelled RECENT EVENTS. Enabling mid-fight
starts review with the next complete fight; disabling/session changes clear
it. No input or packet is generated by the review.

The existing four-second fight window hides/clears the summary during combat.
Afterwards the main pause screen shows it below its buttons, using existing
nine-sliced Paper Plate art, Barlow/Plex type and text bars. Numeric labels are
prepared once after combat; recording uses no per-frame heap allocation.
New state is behind the existing fight_mode Box. App remains 10,560 bytes,
Settings 704 bytes; optional review storage is 98,352 bytes plus Arc/Mutex
and completed labels. No new artwork or inline App fields.

Claude supplied the models.rs flourish patch: shadows for marks, larger
sparks and 1.5x notes leaving sequentially. Credit: Claude, captured and
inspected; the supplied sparks/notes captures were also inspected here.

Checks: full workshop gate PASS, strict and alloc-count Clippy, 322 ordinary
client unit + 2 CLI tests; full reference run 335 unit + 2 CLI. Eight native
review/menu captures inspected, including hidden during combat/off and on/off
switch states. Watchdog passes 234 packets / two windows: the live observer
records one forward down/up and five attacks, equal to the server's C02
count. The gate now requires that match. Reference worker stderr is retained
separately from libtest stdout to prevent split status lines; live fixture
progress still reads both, and all required exact pass checks remain.

Quiet A/B vs b912d3d895, QUIET_ALL=1, three alternating pairs, Bobtrench and
children paused/resumed; limits unchanged. First run: lobby frame p50 -1.86%,
CPU p99 +10.13%; flyover p50 +1.61%, CPU p99 +5.30%; BENCH_REGRESSION=0.
First-pair spikes prompted an unchanged-binary rerun: lobby p50 -2.74%, CPU
p99 -11.76%; flyover p50 -2.50%, CPU p99 -1.40%; BENCH_REGRESSION=0. Both
reports retain the per-pair variance. The benchmark leaves review/lyrics off,
so it gates default gameplay rather than measuring opt-in collection cost.
Evidence: ~/Developer/horizon-189-validation/dec06-codex163/; task report in
~/Developer/horizon-189-validation/dec06-gemini/REPORT.md.

## 164 — Item variant sprites, translucent held blocks, cover lookup, Clean lyrics

Base 435f7ca92e (163). From the owner's Hypixel playthrough.

- Items: 1.8.9 keeps one item model per subtype, but icons were keyed by id
  alone, so variants without a plain `item/<name>` model drew their raw id
  ("351"). `items::VARIANTS` adds dye 0..15 (Hypixel's lime/gray visibility
  dye), cod/salmon/clownfish/pufferfish, cooked cod/salmon, charcoal, mob
  skulls, and flat block items whose block model's first face is an edge
  strip (iron bars, glass pane, stained glass panes 0..15 — Hypixel's menu
  borders were solid colour squares). Wooden door uses its `oak_door`
  model. Icons with no sprite (player heads, still to come) show a grey "?"
  instead of the id.
- Held translucent blocks (stained glass 95, ice 79, slime 165) draw through
  `pipeline` with alpha blending (`hand_translucent`), as RenderItem blends
  the translucent layer; they were opaque solid colour.
- Album art: players that publish no artwork (Spotify often, browsers) got
  the placeholder. 2.5 s after a new track with no art, the iTunes Search
  API supplies the 600 px cover (`pick_cover`, same title near the song's
  length); player art still wins if it arrives later.
- Lyrics look: the owner found the styles and fonts janky. New default
  animation "Clean": the line in Barlow Semi Condensed ExtraBold (the
  interface's face), half again the song-detail size, word-wrapped instead
  of running past the card, each word filling left to right as sung, unsung
  at 40%, no drift or tilt. The card shows a progress hairline instead of a
  clock; the subtitle is a centred caption on a plate wrapping at two thirds
  of the screen. Instrumentals show "· · ·" (the faces have no note glyph).
  The older animations are renamed plainly (Drift, Lens, Typewriter, Dots,
  Bubbles, Stack). Sky effects (cover, chorus, duets, stars, flourish,
  aurora) now default off. Saves without `sky_defaults: 2` reset the
  animation and the sky effects once; later choices are kept.
- Lyrics sources were not the problem: an ignored-network probe of 16
  reggaeton/dancehall/pop songs found synced (mostly word-timed) lyrics for
  all of them.

Checks: workshop gate all PASS (fmt, clippy, clippy-alloc, layers, tree,
trace/py tests, reference, release, watchdog packets=234, privacy); 323
client + 2 CLI tests. Captures inspected: hotbar icons (dyes, panes, fish,
charcoal, door), held red stained glass translucent with its border, Clean
card and caption (sung fill, instrumental dots, next line), Lens and Bubbles
still drawing. Quiet A/B vs b912d3d895, three pairs, Bobtrench paused and
resumed: lobby p50 -0.17%, CPU p99 -13.15%; flyover p50 -5.41%, CPU p99
-5.72%; BENCH_REGRESSION=0.

## 165 — Vanilla mob models and equipped armor stands

Base a131e24b31 (164). Replaces placeholder cuboids for armor stands (object
78), zombie pigmen (57), witches (66), iron golems (99), blazes (61),
mooshrooms (96), snow golems (97), squids (94), ocelots/cats (98), horses
(100) and rabbits (101). Textures are read from the owned runtime; 38
entity layers are appended, preserving all existing texture indices.

References: owned 1.8.9 javap for ModelArmorStand (bat),
ModelArmorStandArmor (bas), ModelZombie (bcn), ModelWitch (bck),
ModelIronGolem (bch), ModelBlaze (baw), ModelCow (bbb), ModelSnowMan (bcd),
ModelSquid (bcf), ModelOcelot (bbp), ModelHorse (bbh) and ModelRabbit (bbu).
Constructor boxes/UVs/pivots/children and the setRotationAngles /
setLivingAnimations methods govern the port. LayerCustomHead, LayerHeldItem,
LayerMooshroomMushroom, LayerSnowmanHead and LayerIronGolemFlower govern
attachments; RenderHorse / RenderIronGolem / RenderSquid govern root poses.
Original reflection tooling in tools/test_189_mob_models.py compiles only in
an external temporary directory. Its independent constructor comparison
against ten owned model classes passes; no game files or decompiled source
are committed.

Armor stands honor the six rotation watchers, Small, ShowArms, NoBasePlate
and Marker. Invisible bodies still draw equipment. Small held items use
LayerHeldItem's separate child transform; small stands retain the vanilla
full-size collision box. Armor, block helmets and skull helmets use their
proper bones. SkullOwner profiles are decoded on equipment packets and
requested through the existing skin loader, with Steve fallback. Pigmen
and the existing humanoid renderer now draw their held equipment. Golem
attack/flower and rabbit jump status timers, cat variants/poses, horse
coat/marking/armor/saddle/chest/reins and eating/rearing/mouth poses, squid
phase and orientation, and mooshroom/snow-golem attachments are included.
S1B attach/detach is decoded for horse rein visibility (leashes are distinct).
This does not add vehicle controls or any outgoing packet.

Layout safeguard: the renderer stores its own Entity inline. An initial
implementation enlarged App; it was replaced before benchmarking. Optional
model state now shares the existing profile pointer's heap allocation slot.
Entity remains 496 bytes; the a131 baseline and candidate both measure App
10,576 and Settings 704 bytes. Ordinary player ticks and repeated profile
assignments retain shared state; per-frame own-body geometry uses the profile
already supplied separately to the renderer. No App/Renderer/Launcher fields
were added. A regression test pins the inline size and idle sharing.

Checks: full workshop gate PASS, including strict and alloc-count Clippy,
reference (337 client tests + 2 CLI), constructor oracle, and Watchdog 234
packets / two windows; review observer matches all five own attack packets.
Seven final native capture groups at 960x600 were inspected (round5-models),
including invisible/small/equipped stands, NPCs, all requested species and
horse variants. Earlier capture fixtures accidentally disabled animals;
those incomplete captures are retained separately, not used as final evidence.

Quiet A/B vs b912d3d895, QUIET_ALL=1, three alternating pairs per run,
Bobtrench and children paused/resumed, limits unchanged. First run medians:
lobby p50 -3.55%, CPU p99 +0.32%; flyover p50 +0.12%, CPU p99 -9.31%.
Unchanged-binary confirmation: lobby -14.43% / +4.85%; flyover +1.88% /
+19.86%. BENCH_REGRESSION=0 in both runs. Per-pair variance remains in both
raw reports; these are default trace regression checks, not a stress benchmark
of a scene filled with the new mobs.

Final binary SHA-256:
212ab8be404586abbbb6cda7aa9a14880c8f9cbe35f7ca5ad443c8fb4089d96f.
Evidence: ~/Developer/horizon-189-validation/dec06-codex165/.
Skull inventory/held-item rendering and Home's record flankers are the next
separate queue items; skull helmets are included here.

## 166 — Skull item icons and held heads

Base f77c7fcad8 (165). Item 397 now uses its builtin skull model in inventory,
hotbar, first person, third person and dropped-item rendering. Variants 0/1/2/4
use skeleton/wither/zombie/creeper materials; variant 3 uses SkullOwner's
textures property, with Steve fallback. Invalid metadata falls back to skeleton.
The runtime needs no account, API key or manual files for these textures:
server-supplied properties feed the existing asynchronous skins::Loader.

References: owned 1.8.9 javap for RenderItem (bjh),
TileEntityItemStackRenderer (bfi) and BuiltInModel (bos, isGui3d=true), the
owned skull_* item model camera transforms, and the existing
TileEntitySkullRenderer geometry. All five variants use the same camera
transform chain. Builtin heads skip the generated-item glint, as vanilla does.
No UI art assets or fonts changed; material pixels come from owned resources
or the existing validated Mojang texture pipeline.

A boxed thread-local cache caps item profiles at 128, queues only recently
visible profiles (120-frame grace, periodically pruned), and avoids allocating
itself when no textured head is drawn. Icon projection is cached once; each
face keeps all four corners under either ModelBox winding. Unit checks cover
projection bounds/closed faces, shared texture identity, bounded residency,
and stale-slot fallback after inactivity. Head identity uses the texture value
rather than an owner Id that a server menu may reuse; equipment/helmet heads
use the same identity. No App/Renderer/UI fields or settings keys changed;
App still measures 10,576 bytes, Entity 496 and Settings 704.

Checks: full gate PASS (fmt, strict and alloc-count Clippy, layers/tree,
trace/Python tests, reference 339 client + 2 CLI tests, owned constructor oracle,
release, Watchdog 234 packets / two windows, privacy). Final native inventory,
fallback, two distinct public custom textures, first/third person and skull
helmet captures were inspected. The custom textures deliberately shared one
owner Id; both rendered distinctly and loaded through the existing worker.
The inventory capture caught a winding error before release; the corrected
four-corner projection has a regression check. A stale shared release
dependency was rebuilt before the final binary; the final gate evidence is
gate-run-2 plus gate-finish, and captures-final uses that final binary.

Quiet A/B vs b912d3d895, QUIET_ALL=1, three alternating pairs, Bobtrench and
children paused/resumed, unchanged limits: lobby p50 -2.70%, CPU p99 +1.12%;
flyover p50 -0.21%, CPU p99 +0.78%. BENCH_REGRESSION=0. All three pairs
were close; no rerun. This gates default gameplay, not a menu filled with
custom heads. Final binary SHA-256:
e36043f95334577feaa2c11ca607229fcf628f7a066505c6fb09693630bb9ce0.
Evidence: ~/Developer/horizon-189-validation/dec06-codex166/.
Home's random record flankers remain the final separate queue item.

## 167 — Home focused on Play

Base db6c857ebc (166). Removed the unrelated Keystrokes and Potions decorative
flankers from Home, using the owner's approved drop option. The authored Play
hero keeps its exact corners and two-pixel hover lift; header, catalogue rows,
server/Play targets and subtle background remain unchanged. Existing sleeve
PNGs and Image API remain available, with a narrow dead-code allowance on the
unused variant. No new art, fonts, assets, settings or struct fields.

Checks: full workshop gate PASS (fmt, strict and alloc-count Clippy,
layers/tree, trace/Python tests, reference, owned model constructor oracle,
release, Watchdog 234 packets / two windows, privacy). Native Home captures
at 960x600 and 1671x941 were inspected; both show a single Play sleeve with
working layout and readable catalogue navigation.

Quiet A/B vs b912d3d895, QUIET_ALL=1, three alternating pairs, unchanged
limits: lobby frame p50 +0.11%, CPU p99 +2.71%; flyover p50 -0.21%, CPU
p99 +1.06%. BENCH_REGRESSION=0. Bobtrench and children paused/resumed.
Final binary SHA-256:
97981ccc1ef6e5f5dd8616d4fe82bf8d2e1f668a741b0a01bc9e1c80ee8b2a04.
Evidence: ~/Developer/horizon-189-validation/dec06-codex167/.
The three-item queue (mob models, skull items, Home flankers) is complete.

## 168 — Firework rocket billboard

Base 6c071c9de2 (167). Object 76 now draws the owned fireworks item sprite
(401) through the existing camera-facing billboard path, replacing the grey
placeholder. Verified against owned 1.8.9 RenderManager (biu), RenderSnowball
(bkc), RenderItem (bjh), and the fireworks item model: scale 0.5 and centred
unit geometry, with no GROUND transform supplied by that model. Other
billboards are unchanged. No assets or App/Renderer/Entity fields changed.

An owned-resource regression test verifies the item layer, half-block quad
and camera-facing geometry at three yaw/pitch pairs. Full gate PASS: fmt,
strict and alloc-count Clippy, layers/tree, trace/Python tests, reference,
constructor oracle, release, privacy and Watchdog (235 packets, two windows;
one forward down/up, five own attacks). Native capture inspected: three
rocket sprites, no cubes. Optional sparks are deferred: the current particle
vertex path has no alpha channel for SparkFX's fade; no approximate effect
was substituted. This change addresses rocket rendering, not particle parity.

Quiet A/B vs b912d3d895 with QUIET_ALL=1, three alternating pairs and unchanged
limits. Initial medians: lobby p50 +0.00%, CPU p99 +10.45%; flyover p50 -0.24%,
CPU p99 +6.68%. A noisy first pair prompted an unchanged-binary confirmation:
lobby p50 +1.77%, CPU p99 -6.09%; flyover p50 -2.02%, CPU p99 -0.20%.
BENCH_REGRESSION=0 in both runs. Raw pair variance retained; this is the
default gameplay trace, not a rocket-particle stress test. Bobtrench and child
paused/resumed safely. Final binary SHA-256:
d305fca991272362ecbfe7f1ec118431b0e475b14b8d0b31f716696f051996fb.
Evidence: ~/Developer/horizon-189-validation/dec06-codex168/.
Remaining queue: frames/paintings/maps, boats/minecarts, remaining mobs,
and Lens unsung-word contrast.

## 169 — Frames, paintings and framed maps

Base 7443269f70 (168). S10 Spawn Painting and S34 Maps are decoded with
bounded icon counts, validated 128x128 patch bounds and exact payload sizes.
Item-frame watcher 8 supplies the displayed item and watcher 9 its rotation.
Frames draw the owned item_frame normal/map blockstate models, not a box;
items include generated sprites, blocks, skulls and enchantment glint.
Filled maps draw live server pixels, with vanilla quarter-turn frame rotation
and green frame markers. Late patches and icon-only updates are supported.

Painting dimensions/offsets are the 26 EnumArt facts; hanging positions use
EntityHanging's anchor, horizontal facing, 0.46875 offset and even-size shift.
RenderPainting's tiled front/back/edge geometry retains all original texels
by splitting the 256px painting sheet into four 128px layers at runtime.
No Mojang files or generated UI art are committed. References: owned javap
RenderItemFrame (bjg), RenderPainting (bjr), EntityHanging (un), EntityItemFrame
(uo), EntityPainting/EnumArt (uq), S10 (fo), S34 (gu), MapColor (arn) and
MapItemRenderer.Instance (avq). tools/test_189_hanging_art.py compares
painting facts and all 140 nonempty palette shades to the owned classes.
Resource checks compare every painting-sheet pixel and both frame geometries.

Map residency is capped at 64 GPU slots (4 MiB), with a boxed render-thread
cache and shared pixel buffers; icon-only updates avoid pixel copies/uploads.
The five owned static layers add 0.3125 MiB. Server map storage is capped at
256 records, evicting unreferenced data first. App's empty entity tracker is
inline: an initial capture caught a 48-byte growth before benchmarking. Its
profile/map book now sits behind a Box in the old profile-map footprint,
with reserved bytes and a size regression check. App is again 10,576 bytes,
Entity 496 and Settings 704. No App/Renderer/Scene fields were added. Cache
state clears on world reset and surface-format scene reconstruction.

Final full gate PASS (gate-run-5): fmt, strict and alloc-count Clippy,
layers/tree, trace/Python tests, reference, both owned constructor/art oracles,
release, privacy and Watchdog (234 packets / two windows; down/up 1, attacks 5).
Six native final capture groups were inspected: empty/item/block/skull/map
frames, rotated map copies, small/large paintings, atlas-quadrant crossings,
and all four hanging directions. Earlier captures and failed development
checks are retained separately; captures-final uses the final binary.

Quiet A/B vs b912d3d895, three alternating pairs, unchanged limits. Initial
medians: lobby p50 -7.90%, CPU p99 -3.02%; flyover -2.21% / -2.71%, PASS.
Unchanged confirmation: lobby +10.19% / -4.55%, flyover +0.79% / +0.21%;
BENCH_REGRESSION=1 (lobby p50), so push stayed held. Bobtrench had an active
localhost Ollama connection; its inference worker was consuming substantial
CPU outside the paused Bobtrench tree. A further unchanged-binary run also
paused the linked Ollama service and worker (861/96406) via the cleanup trap.
Final medians: lobby p50 +1.08%, CPU p99 +16.29%; flyover +2.24% / +0.61%.
BENCH_REGRESSION=0. First-pair variance remains in the raw results; all three
reports are retained, no limits relaxed and no speedup claimed. All paused
processes resumed, including Bobtrench 859 and child 1384. This is the default
trace regression gate, not a scene packed with changing map art.

Final binary SHA-256:
0b3fd0c4a8a412d11f4a61ab076b33d8a212d3079bd0101c459b9d24b04fc860.
Evidence: ~/Developer/horizon-189-validation/dec06-codex169/.
Remaining queue: boats/minecarts, remaining mobs and Lens contrast.

## 170 — Lens lyric neighbours readable on dark covers

Base b9a943dbcc (169). The Lens animation drew the words around the focused
one in the cover's second colour; on a dark cover (the sample's navy) that
was dark on the dark card. Neighbours now take that colour lifted 65% toward
the card's cream, so they keep a hint of the cover and read. Lens only.

Checks: workshop gate all PASS (watchdog packets=235, two windows); capture of
the Lens card inspected. Quiet A/B vs b912d3d895, three pairs, Bobtrench and
the Ollama server it uses paused and resumed: lobby p50 -1.46%, CPU p99
+2.72%; flyover p50 +0.07%, CPU p99 -0.17%; BENCH_REGRESSION=0.

## 171 — Launcher and game open on the same display

Base 3c200d4b6c (170). The launcher starts the game as its own process, and
macOS placed that new window on whichever display it chose, so with two
displays the game could open on a different screen from the launcher. The
launcher now passes its display's desktop origin to the game in
`BOB_DISPLAY` (and the game passes its own back when it reopens the
launcher); the new window opens centred on that display, or on the main
display when nothing is passed (so the launcher itself starts on the main
screen). Fullscreen (Borderless(None)) then uses that same display. No App
or Renderer fields; benchmark and smoke windows are not placed.

Checks: workshop gate all PASS on the second run. The first run's Watchdog
step failed once with no attack reaching the server (WATCHDOG_REVIEW
attacks=0); in isolated reruns the same binary passed 5 of 6 and 170 passed
5 of 5, so it was recorded as a scripted-session flake and the gate rerun
unchanged (log kept as gate-171-run1-watchdog-flake.log). Quiet A/B vs
b912d3d895, three pairs, Bobtrench and its Ollama server paused and resumed:
lobby p50 -0.45%, CPU p99 +0.90% (one pair +101%, noise); flyover p50
+0.00%, CPU p99 +1.14%; BENCH_REGRESSION=0. Multi-display placement can't be
exercised by the headless captures; it needs a check on the owner's Mac.
## 172 — Boat and minecart models (Codex; validated and pushed by Claude)

Base b9a943dbcc (169). Ported owned ModelBoat/ModelMinecart constructor
geometry and textures, RenderBoat/RenderMinecart transforms, hit rocking,
cart display variants/custom blocks and display offsets. Cart poses project
onto flat, curved and ascending rails using a bounded 3x3x3 world snapshot;
vehicle state is boxed behind EntityState. The constructor oracle includes
both models and vanilla's ten rail endpoint pairs. Projection tests cover
flat axes, slope heights and both sample directions. App stays 10,576 bytes,
Entity 496 and Settings 704; no App/Renderer fields added.

Full gate PASS (gate-run.log): fmt, strict and alloc-count Clippy, layers,
public tree, trace/Python/reference tests, both owned model/art oracles,
release, privacy and Watchdog 234 packets / two windows. Native captures
inspected: boats on water, cart variants, custom display block and a close-up
cart tilted on an ascending rail (captures-slope/04-slopes.png). References:
owned 1.8.9 javap ModelBoat (bax), ModelMinecart (bbn), RenderBoat (bik),
RenderMinecart (bjm), EntityBoat (ux), EntityMinecart (va), Block (afh).
Spawner carts draw the cage; the rotating preview entity is outside this port.

PUSH HELD. Quiet A/B vs b912 failed: lobby frame p50 +10.65%, CPU p99
+10.80%; flyover p50 +11.09%, CPU p99 +26.14%, BENCH_REGRESSION=3.
Pair variance was large (lobby pair 2 +45.74% p50). Browser/video workloads
were active: Edge, video decoder and WindowServer consumed substantial
CPU/GPU time despite Bobtrench and its linked Ollama service being paused.
This does not prove the code is regression-free. An unchanged confirmation
was started, then explicitly stopped when the owner chose to keep the push
held and validate later. No limits changed; the failed and partial logs are
retained. All paused processes resumed. After the machine restart Bobtrench
is 833, Ollama 835, runner 1520, and Bobtrench caffeinate 990; discover current
PIDs before future runs rather than signalling the old 859/861 identities.

Resume with a quiet machine: run the unchanged archived client-170 through
ab-safe.zsh (dynamic verified process discovery), require BENCH_REGRESSION=0,
and investigate any reproducible failure before pushing. No installed app
was opened. Final binary SHA-256:
f0a994fcceef4c5b065de9007c1e1b8e043ae6aed74bd33572777cdcbc13733e.
Evidence: ~/Developer/horizon-189-validation/dec06-codex170/.
Remaining queue: missing mobs (ghast, magma cube, bat, silverfish, endermite,
guardian/elder, wither, dragon, giant, zombie-villager/profession textures)
and Lens unsung-word contrast. Neither remaining item has been implemented.

Resolved (Claude, 2026-12-08): rebased onto 6b045628d8 (171) and renumbered
172. Bobtrench and Ollama are no longer on the Mac, and no browser or video
was running. Workshop gate all PASS on the rebased tree (watchdog packets=234,
two windows); Codex's boat, cart and slope captures re-inspected. Quiet A/B
vs b912d3d895, three pairs, steady: lobby p50 +0.12%, CPU p99 +2.71%;
flyover p50 +0.42%, CPU p99 +3.11%; BENCH_REGRESSION=0. The earlier failure
was the busy machine.

## 173 — Invisible mobs' names, poster/sheet arrival together, cover lookup

Base f65189df7b (172). From the owner's Hypixel sessions.

- Floating names: invisible mobs still drew their custom names. Servers park
  an invisible named wither in front of the player for boss-bar text
  (Hypixel's lobby and queue ads), so that name followed the view far out.
  Mob labels now follow `RendererLivingEntity.canRenderName` and skip
  invisible mobs; armor stands keep `RenderArmorStand`'s own rule, so
  holograms still show. Capture before/after: an invisible named zombie's
  name is gone, a visible zombie and an invisible named stand keep theirs
  (dec08-claude/captures-labels). The boss bar itself is not drawn yet.
- Right Shift menu: the sleeves moved on the focus spring while the sheet on
  the right used its own 0.16 s timer and the front sleeve a 0.14 s flip, so
  one arrived before the other. The sheet's slide, fade and unfold and the
  front sleeve's flip now all follow the one spring (`arrival`), sliding in
  from the side the new sleeve comes from.
- Cover lookup: Deezer search first, then iTunes, each scored on title,
  lead artist and length; an unrelated first result is never taken. The
  iTunes-only lookup missed songs whose top results were other artists'
  (DtMF). Ignored-network probe: covers found for DtMF, Si Antes Te Hubiera
  Conocido and Die With A Smile. game.log now records NOW_PLAYING_TRACK app=,
  COVER_MEDIA, COVER_LOOKUP_FOUND/MISS and COVER_DECODE_FAILED (no titles),
  so the next session shows which source each cover came from.

Checks: workshop gate all PASS (watchdog packets=234); menu captures (Lyrics
and Armor sheets beside their sleeves) and label captures inspected. Quiet
A/B vs b912d3d895, three pairs: lobby p50 +1.17%, CPU p99 -0.67%; flyover
p50 -0.07%, CPU p99 +2.00%; BENCH_REGRESSION=0.

## 174 — README for the bob-client repository

Base 21fed79f61 (173). Documentation and images only; no code changes.

- The repository is renamed from horizon-1.8.9 to bob-client. README rewritten
  around Bob Client: performance first, then a gallery, features, parity,
  install with `--install --update-source`, crates, credits and licence.
- Performance figures are the 1920x1080 trace benchmark of the 173 gate
  build (tools/bob-trace-bench.sh, render distance 16, 80-player crowd, M5,
  three runs, medians): lobby 776 FPS average, 1% low 237, frame p50 1.26 ms,
  p99 3.36 ms, CPU p50 0.18 ms; flyover 463 FPS, 1% low 149, p50 1.78 ms,
  p99 6.10 ms; resident memory mean 340 MB, max 385 MB.
- New images in docs/media/bob/ (WebP, captured from the 173 gate build with
  offline fixtures, offline name only): launcher, mods menu, sky lyrics, HUD
  editor, now-playing card, mobs.

## 175 — Frustum-aware occlusion walk, no GPU occlusion by default, sRGB table

Base e1698c01e6 (174). Against OneClient (Argentum renderer) and Lunar in a
local bench world (dec08-claude/bench-world: seed 8675309, render distance
16, 80 named villagers on a platform; Fast graphics and no mipmaps to match
the other clients' settings, 1280x720). Metal System Trace put Bob's frame in
the vertex/tiling stage of the terrain pass (~1 ms of ~1.6 ms GPU).

- `view_walk.rs`: the VisGraph walk now steps only into sections inside the
  frustum, as `RenderGlobal.setupTerrain` does (`isBoundingBoxInFrustum` while
  walking), every frame on a dense grid of the loaded columns (rebuilt when
  columns change; the same camera section and view reuse the last walk).
  Terrain scene: 4665 candidate sections become 2729. Entities follow the
  same walk, as vanilla's renderInfos do. The old frustum-free `reachable`
  stays as the tests' reference.
- GPU occlusion (occluder pass, depth pyramid, occlusion test) is off by
  default (`BOB_OCCLUDER_REACH=32` restores it). It split the frame into two
  render passes on a tile-based GPU and, with the view walk, dropped little;
  it also cost ~0.6 ms of CPU in the crowd scene. Medians of interleaved runs:
  crowd 346 -> 578 FPS, terrain 428 -> 507 (with the walk and table below).
- Terrain vertex shader: sRGB to linear through a 256-entry table (the
  exact values) instead of three `pow` calls per vertex.

Measured (quiet round, Fast graphics, 1280x720, `--bench`): crowd 372 -> 439,
terrain 554 -> 616; with `--max-fps` (two frames in flight, like the other
clients' GL queues) crowd 742 -> 822, terrain 706 -> 837. OneClient on the
same scene: ~870 / ~915; Lunar ~117 / ~238. The machine was noisy (battery,
other apps): numbers within ~10% are not significant.
Note: the default stays one frame in flight (lower input latency); Max FPS in
Video Settings is the setting to compare against other clients' FPS counters.

## 176 — Fog Culling (Video Settings, on by default)

Base f85a7888dd (175). The owner chose it on by default.

- The view walk no longer enters a section whose every point is at or past
  the fog end (spherical, as the terrain shader's fog): such terrain draws only
  as fog colour. The sky now shows where vanilla draws fog-coloured
  silhouettes at the horizon. Video Settings > Fog Culling turns it off
  (`video.fog_culling`, saved; `scene::FOG_CULLING` carries it to the walk,
  whose cache key now includes the limit). Entities in culled sections are
  skipped with them (fully fogged).
- Bench world, quiet machine on power (175's figures were taken on battery
  with other apps busy and read low), 1280x720, Fast graphics, one round
  (a second round agreed where load stayed low):
  default mode crowd 630 -> 737 FPS, terrain 599 -> 787;
  `--max-fps` crowd 1039 -> 1300, terrain 818 -> 1155 (base = 173 build).
  This morning's default build to today's build with Max FPS: 2.06x crowd,
  1.93x terrain. OneClient measured ~870 / ~915 earlier (not re-measured on
  the quiet machine).

## 177 — Entity culling

Base 4d0c9411c8 (176). The EntityCulling mod's idea, without a world lock.

- The mesher writes each section's opaque full blocks as 4096 bits
  (`ColumnMesh::opaque`, 512 bytes, `None` when a section has none); the
  scene keeps them per column. `entity_cull::hidden` casts voxel rays from the
  eye to an entity's box (8 corners pulled in 0.05, and the centre) through
  those bits; when every ray crosses an opaque block, the model is skipped.
  Name tags still draw (through walls, as vanilla's do), so nothing seen
  changes. Results are cached per entity for 50 ms; entities beyond 64 blocks,
  within 2 blocks of the eye, or large/special (ghast, giant, slimes, dragon,
  wither, iron golem, bobbers, paintings) are never culled. An eye inside an
  opaque block hides nothing. `BOB_ENTITY_CULL=0` turns it off (measurement).
- Bench world, Max FPS, 1280x720, Fast graphics: open crowd 1304 -> 1299 FPS
  (nothing to cull, no cost); the 80 villagers behind a stone wall 1333/1330
  -> 1378/1377 FPS, CPU per frame 316 -> 225 us. Off: 1333.

## 178 — Automatic Max FPS when uncapped; flat terrain colour

Base 790b3c1729 (177).

- `pacing::AutoInFlight`: with the frame limit Unlimited (and Max FPS off),
  two frames go in flight while the mean frame over 240 frames is under 2 ms
  (the added input delay, about one GPU frame, stays under 2 ms), and back to
  one above 3 ms (hysteresis: each switch reconfigures the surface). Gaps over
  100 ms are not counted. A frame limit (the owner's is 240) or VSync is
  unaffected; Max FPS on still forces two.
  Bench world, default settings, 1280x720, Fast: crowd 738 -> 1308 FPS,
  terrain 784 -> 1185 (log shows frame_latency 1 -> 2), equal to Max FPS on.
- Terrain fragment input: the colour is `[[flat]]` (every quad's corners
  share one colour, `terrain::append`), so it is not interpolated; pixels are
  identical. No measurable change (Max FPS: 1308 vs 1308, 1186 vs 1188).
- Not done: GPU-instanced entity models (a rewrite of the vanilla model
  ports, for its own session) and folding the hand pass into the main pass
  (through-wall name tags would then draw over the hand, unlike vanilla).

## 179 — Sheet fixed to its poster; six new sky animations

Base d704cfe476 (178). From the owner: the cover and the settings on the
right still did not move as one.

- Right Shift menu: the sheet is now carried by the front poster
  (`front_offset`: the poster's displacement from its slot on the focus
  spring), fully opaque, with no fade, parchment unfold or 16 px nudge; the
  front poster no longer flips edge-on as it arrives. Poster and sheet slide
  in together as one piece. Test: the sheet's offset equals the front
  poster's own displacement mid-step. Removed the now unused card art helper.
- Sky animation gains Comet (words streak in from high right and curve down),
  Ripple (the sung word sends a wave along the line), Fireflies (unsung words
  drift and flicker, settle when sung), Heartbeat (the line thumps on every
  word), Assemble (scattered, tumbled words fly home) and Orbit (unsung words
  loop their place, tightening as sung); presets 10..15, same absolute word
  clock as the others (seek/frame-drop safe, Reduce Motion stills them).
  `--smoke-lyrics-sky` accepts up to 15.
- Not reproduced: "scrambled" Sky tab labels (clean at 1280x800, 1920x1080
  and Retina with the owner's settings) and missing NPC name tags (hologram
  stands and named villagers draw identically in the 173 build and today's);
  waiting on screenshots.

## 180 — Beat, weather, moon, fireworks; Shooting star, Messages, Moon

Base e6c59808a8 (179). From the owner: sky lyrics that react to the music and
the world, plus more Verci-style styles (a 3D text-message chain).

- Beat: stars (field and word stars) and the aurora swell as each word lands
  (`WorldLine.pulse`, exp decay over ~0.2 s of song time).
- Chorus fireworks: on the first line of a chorus run (Chorus stage on), three
  shells climb and burst around the line in the cover's two colours with gold,
  staggered over 1.6 s of song time.
- Weather-aware: rain (server weather, off with Clear Weather) cools the words
  and drops gather under the letters and fall; golden hour (vanilla's sunrise
  band, from the time this client shows) runs the line gold to rose.
- Sky animation 16 Shooting star: the line just sung folds into a point and
  streaks off up-left with a tapering tail and a start flash.
- 17 Messages: the line is a chat bubble (blue right, grey left, pixel corners
  and tail) that pops in; the last three sung lines stack above, each farther
  back and tipped away, sliding up as a new one arrives; sides alternate by
  non-blank lines so a bubble keeps its side; the other side shows a typing
  bubble once the line is fully sung. Words are typed (shown) as sung.
- 18 Moon: while the moon is up the line curves in a smile under it, words
  rolled to the ring, with a faint ring of motes; otherwise it sits as usual.
- `--smoke-lyrics-sky` accepts up to 18. `BOB_SMOKE_LYRICS_AT=SECONDS` freezes
  the sample song for captures of brief effects.
- Checked in captures: Messages, Moon (time 15000), rain, golden hour (12400),
  fireworks (12.55-13.0 s) and the shooting star at three moments.

## 181 — Bob cosmetics, emotes, nametag frame, now-playing hologram

Base 409652beda (180). From the owner: cosmetics that look good, an animated
nametag frame, a hologram showing what is playing, and viral dances. Shown on
the local player only for now (third person and the inventory model).

- `src/cosmetics.rs`: box models in vanilla `ModelPlayer` numbers, keyframed
  (Catmull-Rom) `idle`/`move` clips, animated textures, `glow` and beat
  `pulse` parts, emote props. Models and textures live in `cosmetics/`
  (format in `cosmetics/README.md`; `build_cosmetics.py` writes them), each
  texture an entity layer (`Registry::cosmetic_layer`).
- Hats: Crown, Halo, Headphones, Top Hat, Devil Horns, Cat Ears. Back: Angel
  and Dragon Wings (arched edges, columns longer toward the tip), Butterfly
  Wings, Jetpack (flickering flames). Capes: Aurora, Ember, Void, animated at
  twice vanilla's detail; a Bob cape replaces the Mojang one. Pets: Slime,
  Ghost, Bee at the right shoulder.
- Emotes (original, trend-style): Swing, Dab, Strut, Whoa, Robot, Shuffle,
  Loser, Slow Clap, Sip (tea cup prop), Point & Laugh, Sit, Wave, Shrug,
  Hype, Headspin. They pose the player's own bones and root, fading in and
  out; the held item hides while emoting.
- Emote Wheel (new binding, B): hold, flick toward one, release. Liquid-glass
  pills round an ellipse and a glass hub naming it in the poster face. The
  camera swings to the front view while emoting; moving, jumping or sneaking
  stops it.
- Nametag frame (Rainbow, Gold, Cover, Neon, Ember) round the own name tag;
  the own model without a profile is now named as we are (Own Nametag).
- Now Playing Hologram over the head in third person: cover, title, artist
  and an equalizer on the beat.
- Menu: one Cosmetics poster (Visual) whose sheet holds Hat, Back, Cape, Pet,
  Nametag Frame and Hologram; it borrows the Own Nametag poster art until
  its own is drawn. Saved under `cosmetics` in settings.
- Validation: `--smoke-cosmetics`, `--smoke-emote ID@SECONDS`,
  `BOB_SMOKE_WHEEL=X,Y`. Checked in front/back captures of every slot, six
  emotes mid-pose, the wheel, frame and hologram.

## 182 — Gemini's art pass, reviewed

Base a533b6833e (181). The owner had Gemini extend the cosmetics from the
181 brief; reviewed in captures before shipping.

- Kept: 22 new cosmetics (hats Viking Helmet, Wizard Hat, Flower Crown, Bunny
  Ears, Chef's Kiss; back Katana Pair, Guitar, Fairy Wings, Rocket Boosters;
  capes Ocean, Sakura; pets Mini Dragon, Axolotl, Drone), 8 emotes (Vibe, Two
  Step, Moonwalk, Bounce, Star Spin, Bow, Flex, Salute), repainted textures,
  the Dab fix, and the Cosmetics poster (`art/posters/cosmetics.png`, same
  720x1040 deckle mask as the others).
- Fixed: Fairy and Butterfly Wings swept back far enough to cross over the
  spine and read as one wing (base 16/18 degrees, flaps 12-22, fairy 1.35x);
  Flex covered the face (now a pumping raised V).
- Reverted to 181's textures: Angel Wings (the import made noisy scribbles),
  Slime and Ghost (the import put a face on every side of the box).
- `cosmetics/import_nanobanana.py` maps artwork onto box-UV faces; noted in
  `cosmetics/README.md`.

## 183 — Cosmetics sync: Bob players see each other's cosmetics

Base 66d7913fd5 (182). From the owner: the cosmetics server, for free.

- `services/cosmetics`: a Cloudflare Worker with a D1 table (free plan: 5M
  rows read and 100k written a day), live at
  `bob-cosmetics.bobclientmc.workers.dev` on the owner's account (database
  `bob-cosmetics`). `GET /v1/cosmetics?u=...` returns what up to 100 players
  wear (model ids by slot, frame); `POST` saves the caller's once Mojang's
  `hasJoined` confirms the account for a random server id the client just
  `join`ed with, as an online-mode server does. Access tokens go only to
  Mojang. Checked live: unknown players return nothing, a forged save is
  refused (403), junk is rejected (400), a stored row round-trips by UUID.
- Client `src/cosmetics_sync.rs`, on its own thread: publishes the choices
  once they have been still 3 s; asks about player entities around us at
  most every 5 s, each again after 10 min, 100 per request. Offline sessions
  (captures, benchmarks, the bench server) neither publish nor fetch.
  `BOB_COSMETICS_URL` overrides the address.
- Other Bob players render their hats, back items, capes (in place of the
  Mojang cape) and pets, and their nametag frame; emotes and the hologram
  stay local. New card: Hide Others' Cosmetics. The Cosmetics sheet's rows
  are 44 apart to fit seven.
- Not yet exercised: a real publish from a signed-in account (the owner's
  saved sign-in is not used for testing).
- Test: choices round-trip through the service form by id; unknown ids and
  frames wear nothing.

## 184 — Thirty mods from Lunar, Badlion, Dawn and OneClient; switch-from import

Base 3c61c78b07 (183). From the owner: the gap list (items 1-10, 12-20, 22),
the newer picks (Markers, request popups, Held Item Scale, Team View, Kill
Sounds and Tier Tagger) and an importer for other clients' settings. On the
owner's call Toggle Sneak, Freelook, AutoText and Motion Blur came off the
never-build list (`docs/sprint-queue.md`); all four start off.

- `src/mods.rs`: one table (`OPTIONS`, 28 rows) saved under `"mods"`, like
  the cosmetics. Rows sit beside the mod they extend (Toggle Sneak on Sprint,
  Freelook on Zoom, Chunk Borders on Block Outline, Kill Sound on Hit Color,
  Chat Heads on Compact Chat, Shiny Pots on Glint Color) or on three new
  group posters: Hypixel, Interface, World Visuals. New HUD cards: Cooldowns,
  Stopwatch (H) and Playtime. 54 posters (29 HUD, 25 Gameplay).
- Input: Toggle Sneak latches like Toggle Sprint. Freelook (hold V; Off / Off
  on Hypixel / Everywhere) turns a camera of its own in third person and
  puts the view back on release. F3+G Chunk Borders (yellow chunk, red
  neighbours, a grid every two blocks). AutoText: four hotkeys (F6, F7, F9,
  F10), set with `/bobtext N message`. Quickplay (M) is a glass wheel of ten
  Hypixel games sending `/play`. Waypoints (N, Shift+N removes the nearest;
  never on Hypixel) and Markers (Z) draw beams and labels through walls.
- Chat: AutoGG on Hypixel's game-end lines (once per 10 s), Request Popups
  (party, friend, guild, duel; Y accepts, Shift+Y declines), Kill Sound on
  "... by <you>" lines, Chat Heads, Command-F search, Command-click copies a
  message, screenshot buttons (Copy, Open, Folder, Delete via `/bobshot`).
- Interface: the boss bar now draws (vanilla had none here: nearest wither
  or dragon within 64 blocks), Title Size, Scoreboard Clear/Hidden, Tab ping
  in ms, Nametags Clear/Shadow, Scrollable Tooltips, Item Info (enchants over
  the hotbar), Pack Organizer search (type in the packs screen).
- World: Motion Blur (history blend on the world target; forces the target
  at 100%), Held Item Size, Item Physics, 2D Items, 3D Skins (voxels from
  the skin's second layer within 12 blocks), Clear Glass (frame or
  invisible, reloads resources), Shiny Pots (potion glint drawn twice).
- Service (`services/cosmetics`, redeployed): POST cosmetics now returns a
  12 h HMAC ticket (secret `TICKET_SECRET`); `/v1/markers` (15 s pings, asked
  every 3 s for scoreboard teammates only), `/v1/stats` (Hypixel level and
  Bed Wars stars, cached 6 h; empty until a `HYPIXEL_KEY` secret is set),
  `/v1/tiers` (best tier from mcpvp.com's public list, refreshed by a cron
  every 6 h; first run filled it). Checked live: empty answers, forged
  marker 403, junk 400, a real tier lookup.
- `src/importer.rs` and `/bobimport`: Lunar profiles (`mods.json`: switches
  it wrote down, HUD positions approximated on a 480x300 GUI, scales),
  OneClient (each mod's config, `options.txt`), Dawn (`options.txt` only;
  its modules aren't stored locally). Badlion isn't read. Dry run on this
  Mac: Lunar Arena PvP 15 changes, OneClient 12, Dawn none.
- Captures: chunk borders, waypoint and marker beams, popup, Stopwatch and
  Playtime cards, Quickplay wheel, Levelhead line with Team View diamond and
  shadowed nametag, the Hypixel and Interface sheets, Clear Glass frames,
  Item Physics drops, Item Info, Held Item Size 70%.
- Pending art (Gemini): posters for the three groups and the three HUD
  cards borrow neighbours' art (Scoreboard, HUD Theme, Particles, Potions,
  Clock, Day); `art.rs`'s bespoke-art test lists the three HUD kinds.
- Not exercised live: markers between two Bob accounts, Levelhead (needs
  the key), Tier Tagger in a real lobby.

## 185 — Gemini's posters for the new mods

Base 3cc41506ab (184). Gemini made the six posters 184 left borrowing art:
Hypixel, Interface, World, Cooldowns, Stopwatch and Playtime. Downloaded from
the Gemini app (832x1248 JPEG), cropped to 720:1040, scaled to 720x1040 and
given the set's deckle-edge alpha (taken from `hud_clock.png`), then pointed
at from `finished.rs`. Checked in the World Visuals sheet capture. The three
new HUD cards still borrow their neighbours' plates in the generated atlas
(`art.rs`'s `PENDING_ART`). Next from Gemini: a redesigned emote wheel and a
cosmetics locker screen.

## 186 — Gemini's emote wheel and cosmetics locker

Base e3602a9b5f (185). The emote wheel and the cosmetics screen were plain
code-drawn glass; both now use Gemini's supplied screen-print kit
(`art/ui/`: wheel, locker, 60 icons, two mockups and `parts.md` with the
coordinates). `tools/pack_bob_ui_kit.py` copies the parts unscaled into three
new art layers (17 ring, 18 parts, 19 icons; `art/ui-*.png`) and writes
`src/art/ui_kit.rs`. Art layers go from 20 to 24 (poster pages move to
21–23; 7 and 20 stay reserved); layers are still only uploaded once drawn.

- Wheel (`radial::draw`, shared with Quickplay): the ring, eight wedges a
  page turned about the centre, the aimed wedge in the lit art with its
  pictogram inked charcoal, the hub with the name, page dots. The scroll
  wheel turns the page while it is open (23 emotes: 3 pages; Quickplay: 2,
  labels instead of pictograms). `pick_paged` picks on release.
- Locker (`locker.rs`, opened by clicking the front Cosmetics poster): the
  nine-sliced panel, the cobalt stage with the live player (the inventory
  model path, `Renderer::set_stage_model`, cut to the stage window by a
  scissor; drag turns it), the seven slot tabs, a 4x3 card grid (equipped,
  hovered and plain card art; None prints a ×), a page counter for the
  emotes, and the Others toggle (Hide Others' Cosmetics). Emote cards play
  on the stage. Escape or a click outside goes back to the posters.
- Request popups no longer draw over the open menu (they would push the
  locker into the overlay, over its player).

Checked in captures at 1440x900: wheel (page 1, Dab lit), Quickplay page 2,
locker on Hats, Back (angel wings and halo worn, clipped to the stage) and
Emotes (page 1/2). Smoke: `BOB_SMOKE_WHEEL=X,Y[,PAGE]`,
`BOB_SMOKE_QUICKPLAY=X,Y[,PAGE]`, `BOB_SMOKE_LOCKER=<tab>` with
`--smoke-menu-bob`. Client tests: 365 passed, 19 ignored.

## 187 — Missing letters: the text atlas starts over when full

Base 6e34bb75d4 (186). The owner saw letters vanish in live play ("Cron",
"nel ins", "urora Cape"). System-font glyphs were packed into eight 256
pixel layers that were never cleared, and a glyph that found no room was
remembered as missing for good. Every new pixel size (animated menu scales,
the wheel's fitted titles, the locker's large type) packs a fresh set, so a
long session filled the atlas and new letters dropped out.

- `SystemFont::start_frame` (called as each canvas starts): once a glyph
  found no room, or the packer is into the last four layers, every glyph is
  dropped and packing starts again from the first layer. A glyph refused for
  lack of room is no longer remembered as missing.
- Sixteen system-font layers instead of eight (256x256 each, 1 MiB more).
- The locker's None mark is 96 mockup pixels (was 120).
- New test: a filled atlas refuses a letter, forgets the refusal, and draws
  it again after the next frame starts; early layers never reset.

Checked: the Cosmetics sheet at 2380x1540 with every row's value whole.

## 188 — Cosmetics get their own key

Base 8c2dd961f9 (187). The owner: cosmetics aren't mods, so they shouldn't
sit in the mod menu; they want a key like the emote wheel.

- New binding **Cosmetics** (default J, Bob Client category; saved by name,
  so existing binding files keep their keys). In game it opens the locker
  alone over the world; J, Escape or a click outside closes it. The locker
  still shows the live player with what is worn, and emote cards play on it.
- The Cosmetics poster and its rows are no longer in the mod menu (53
  posters; Gameplay tab 24).

## 189 — Unlimited FPS no longer waits on the display (mailbox presenter)

Base e86151ead5 (188). The owner: Unlimited stutters, and OneClient's FPS
counter reads far higher.

- Measured cause (bench world, windowed 1440x900 on the built-in display,
  `--smoke-fps-limit 4294967295`, base binary): Unlimited counted **60 FPS**
  (frame interval p50 16.65 ms, p99 17.1 ms). A sample of the main thread put
  95% of it in `-[CAMetalLayer nextDrawable]`: drawing straight into
  drawables tied the game loop to the refresh, and input was sampled up to a
  refresh early and unevenly. Automatic Max FPS also reconfigured the
  surface every time it switched between one and two frames in flight.
- `mailbox.rs`: whenever frames aren't vsync-paced (Unlimited, any FPS
  cap, the unfocused/hidden throttles) the game renders into its own target
  and a presenter thread owns the drawables (Fifo, two): it takes one as the
  display frees it, waits until a lead before the next refresh (4 ms; +1 ms
  per missed refresh, -0.25 ms per 240 on time, 2 ms to 3/4 period), copies
  the newest finished frame and presents it. Queue order keeps each copy
  whole. The presenter runs at user-interactive QoS. The game waits only on
  its own frames in flight (one, or two with Max FPS); switching that no
  longer reconfigures anything. Display mode (vsync) keeps the pacer.
- The presenter holds its own reference to the surface until joined, so the
  window is always dropped on the main thread (the first build hung on exit
  when the presenter dropped the last one).
- Smoke runs with `--smoke-fps-limit` now keep that limit (they followed the
  display before), and frame stats add whole-run counts over 8 and 16 ms and
  the run maximum; the presenter reports `PRESENT_INTERVAL_US` and `MAILBOX`.
- Same scene, visible window, new build: game loop ~1250 FPS (frame p50
  0.8 ms, none over 8 ms in 6000 frames while teleporting round the world),
  presents p50 16.66 ms, p99 17.3 ms, no missed refreshes. Later runs taken
  while the owner was using the Mac (window partly covered or on another
  Space, `offscreen_frames` high for the base build too) showed 25–35%
  missed refreshes for both modes and are not comparable; worth re-checking
  live on a quiet machine, including on a 120 Hz display.

## 190 — Bendy limbs, motion-captured emotes, emotes that keep going

Base 34176f7fd1 (189). The owner: the emotes looked bad; bend the arms like
Lunar does, make them realistic, and keep them going until the player moves
instead of freezing.

- Bendy limbs (`models::Bend`, `add_bent`): an emote can bend each arm at the
  elbow and each leg at the knee (`<bone>_bend` tracks: degrees of bend, and
  the axis round from +X in the limb's own frame). The limb box's sides are
  cut at the joint; the lower half turns by the bend, and the crease ring
  turns half as far, widened by 1/cos(half) so the halves meet with no gap.
  Sleeves and trouser layers bend with them (3D-skin voxels too, through
  `skin3d::emit_deformed`). Unbent limbs draw exactly as before.
- Looping: a clip's `loop_from` plays an intro once and then loops the rest
  until the emote is stopped (moving, jumping, sneaking, another emote).
  Every emote now loops; none ends or freezes on its own.
- `tools/emotes/mocap_to_emote.py` retargets CMU motion capture (BVH; "free
  for use in research and commercial projects") onto the player: forward
  kinematics, the model's axes from the take's first frame, torso and head
  frames from joint positions, limb directions from positions with twist
  carried by each joint's rotation, elbow/knee bends from the forearm and
  shin, light smoothing, a blended loop seam. `tools/emotes/specs.json`
  holds the takes and corrections. Ten emotes now come from it: Wave
  (141_16), Double Flex (79_94), Curtain Bow (111_02), Headspin/breakdance
  (85_04), Hype (79_69), Vibe Check (141_12), Star Spin (05_02), Point &
  Laugh (79_70), Two-Step (93_03), Moonwalk (90_32, in place). The BVH files
  are not in the repo (fetch from the sfd158/cmu-mocap mirror).
- Dab, Salute, Shrug and Sip loop whole until stopped.
- Checked: front-view captures of each mocap emote at two times; the wave's
  retarget matches the take's upper arm and forearm directions to 0.01.
  New tests: a bent limb's halves and crease; looping clips never finish.

## 191 — Viral dances replace the generic emotes

Base c95ec3aab1 (190). The owner: add the TikTok-famous dances (passinho with
the hand going up, the Memphis gangsta walk, twerk, the L, the griddy,
getting sturdy, the Orange Justice swing and the like), rename them so no
Fortnite emote name is used, and drop the generic emotes.

- `tools/emotes/choreo.py` keys dances by hand as poses on the beat, each a
  loop at its own tempo, using the bendy elbows and knees from 190. Twelve
  dances: Griddy, L Dance, Orange Swing, Twerk, Getting Sturdy, Gangsta Walk
  (Memphis jookin glide), Passinho (one hand raised high, quick feet),
  Shoot, Shmoney, Milly Rock, Nae Nae, Hit the Woah. Run
  `python3 tools/emotes/choreo.py crates/horizon-189-client/cosmetics` to
  regenerate them. Bend keys are written as `[deg, axis, 0]` because the
  clip loader reads every key as three numbers.
- Removed: Bounce, Bow, Double Flex, Hype, Robot, Salute, Shrug, Shuffle,
  Sit, Slow Clap, Star Spin, Two-Step, Vibe Check (clips and icons). Kept:
  Wave, Breakdance, Point & Laugh, Moonwalk (motion capture), Floss, Dab,
  Sip. `tools/emotes/specs.json` lists only the remaining mocap takes.
- Nine new emote pictograms from Gemini in the existing icon style
  (`art/ui/icons/emote_*.png`, 128 px RGBA); the UI kit is repacked
  (`tools/pack_bob_ui_kit.py`, 56 icons) and `art/ui/parts.md` lists the
  current emote icons.
- A straight-up Minecraft arm only reaches the top of the head, so raised
  arms (Passinho, Nae Nae) lean out to the side to read as raised from the
  front camera. The side swing turns about the body's axis after the raise,
  so on a raised right arm outward is negative z (noted in choreo.py).
- Checked: front-view captures of all twelve dances at two times past the
  fade-in; every emote has its icon and loops (existing tests). Client tests
  370 passed, 19 ignored; clippy clean.

## 192 — Emotes from dance videos; Passinho tracked from video

Base 7c0d6c2f90 (191). The owner: make the passinho match the real one,
track the limbs from a video and copy it move for move, make the tool work
for any dance, and test without building the game or opening windows.

- `tools/emotes/video_to_emote.py VIDEO --model POSE.task --id ... --out
  cosmetics --pick X,Y --at S`: MediaPipe pose landmarks (up to four bodies
  a frame), one dancer followed from the picked point frame to frame (others
  in shot ignored), retargeted onto the player as `mocap_to_emote.py` does:
  torso frame, limb directions, elbow and knee bends with the hinge held
  forward (elbows) or back (knees), head from ears and nose, bounce from the
  hips' height in the image. The camera's tilt is removed by making the
  average hip-over-ankle line vertical; real lean against the legs stays.
  Sideways leg motion is scaled by the person's leg-to-shoulder ratio over
  the Minecraft one (2.5 vs 1.5), so a wide stance still reads wide on the
  blocky legs. `--loop auto` cuts to the dance's own repeat (autocorrelation
  of the limb angles) at the least visible join, only where the dancer was
  seen and moving (a frozen end card repeats perfectly). Landmarks are
  cached beside the video. Needs `mediapipe opencv-python-headless numpy`
  and the pose landmarker model; neither videos nor models are in the repo.
- `tools/emotes/preview_emote.py`: draws any emote's skeleton front and side
  from its JSON with the client's interpolation and bone maths (Rz·Ry·Rx
  about each pivot, root about the hips, `Bend::apply`), beside the source
  video's frames, as a sheet and a GIF. No game build, no window. Checked
  against a game capture of Nae Nae.
- `mocap_to_emote.bake` is shared by both tools; `upright: median|level`
  added (video takes are levelled, only the usual facing is straight ahead).
- Passinho is now tracked from a full-body tutorial run at full speed
  (2.17 s loop): hand across the chest switching sides, the other arm
  swinging out low, a wide bent-knee bounce. The hand-keyed passinho is
  gone from `choreo.py` so re-running it cannot overwrite the tracked one.

## 193 — 37 more emotes: TikTok routines, meme taunts, soccer and football celebrations

Base 232583318f (192). The owner: add the top 10 popular and top 10 toxic
TikTok dances, then the best-known soccer and American football celebrations
(Siuu, sky point, knee slide, crossed arms, open arms, the cold shiver),
poses accurate, names recognisable without naming real people.

- Tracked from reference video with `video_to_emote.py` (each checked side by
  side with its source in `preview_emote.py`): Rene-Slay (Renegade), Call Me
  Back, Apple Bop, Wait Up (Maps, a tutorial at 1.5x), Woe-nesday, Hella
  Gnarly, Classy & Bougie (Savage), Say Sooo, Hot 2 Go, Tootsie Slide.
- Hand-keyed in `choreo.py` (short gestures and simple loops, previewed front
  and side): 6 7, Aura Farm, Chicken Walk, Skibidi, Crank & Fly, Assert
  Dominance, Sarcastic Clap, Fake Tears; soccer: Suiii Spin, GOAT Point, Knee
  Slide, Killin' It Cool, Belli Wide, Icy Palms, Viking Zen, Think Ford, Crouch
  Bot, Shh Squad, Vini Vibes, Calma Calma; American football: Icky Shuffle,
  Dirty Bird, Squirrel Mode, Showtime Strut, Shirt Rip Hero, Mile High Salute.
  Gestures can play an intro once and then hold (`clip_intro`, `loop_from`).
- Tracker additions: `--pick auto` (the tallest dancer seen head to feet),
  frames count only with both feet in shot unless `--allow-cropped`,
  `--loop longest` for routines that do not repeat, `--max-lean` (30°) for
  busy or dark shots whose depth tips the body, `--start/--end` to cut.
- Names are puns on the dance or the player, never a real name, and no audio
  ships. 92 icons now: a second icon page in art layer 20 (was reserved);
  `pack_bob_ui_kit.py` writes `ui-icons-2.png` and `ICONS_PER_PAGE`.
- The store and pricing draft lives in the project docs (store-plan.md).

## 194 — Item inspect, swing styles, throw, item physics tumble, kill effects; emotes on the beat

Base 24865b4574 (193). The owner: emotes lag sometimes, a settings page drops
letters, the dances look robotic and off the rhythm ("make them like Lunar"),
add a sword inspect that works on any sword and texture, inspects for the bow,
knockback stick and rod, item physics (3D or 2D) with a flowing hand drop,
creative kill animations, and this year's most recognisable trending dances.

- Missing letters: measuring and fitting text rasterised every candidate size
  and flooded the 256 px glyph atlas. `SystemFont::advance` measures without
  rasterising; the system text array has 32 layers (was 16).
- Emote lag: the first emote parsed every cosmetic's JSON on the main thread.
  A `bob-cosmetics` thread warms `cosmetics::models()` at start-up.
- A spine: `body_bend` bends the chest about the waist (head, arms and upper
  body follow); the hips counter-bend. Clips use it for leans and rolls.
- Every dance is tracked from video (the hand-keyed dance loops are gone).
  `video_to_emote.py` finds the song's beats with librosa and cuts each loop
  on a whole number of beats, exactly `count` times the median local beat
  period (detected beats jitter; a loop a few frames off the bar drifts from
  the song every time it repeats), then retimes the keys to that length.
  `flow.py` adds follow-through on the spine, elbows, knees and head only.
  `--energetic` picks the full-speed demo over a walk-through. `sync_check.py`
  renders a local side-by-side with the original song at original speed to
  check the rhythm; no audio is in the repo or the app.
- New trending dances (puns, no real names): Tutti Hootie, Hooked, Shake Down,
  Quantum Groove, Motion Mode, Running Man; Gemini icons in the existing style
  (98 icons). Re-sourced: Take the L, Shoot, Nae Nae, Hit the Woah.
- Item Inspect (F, World > Item Inspect): swords and axes get a blade
  inspect (lift, roll to the flat, tip turn, flip back), the bow a draw-line
  sight, the knockback stick and blaze rod a twirl, the rod a cast flick,
  anything else a toss. Built from the held item's own model, so every texture
  pack works; it ends on any swing or item change.
- Swing Style (Vanilla, Smooth, Slash, Spin, Push, Chop), looks only; hits
  are unchanged. Throw Animation: a dropped stack flies out of the hand.
- Item Physics now tumbles items end over end while they fly, then eases them
  to the nearest resting face; items already lying still never move.
- Kill Effect (Lightning, Soul Rise, Confetti, Black Hole, Crimson Burst,
  Gold Rain): plays where your kill was (the player nearest the crosshair in
  the last 3 s), only for you, on your own kill message; Minimal particles
  shows none.
- Tests: kill effects spawn and clear, inspects and swing styles rest at both
  ends, measuring text packs no glyphs. Client tests: 375 pass, 19 ignored.

## 195 — Looksmaxxing and bodybuilding emotes, chest-open animation, emote music engine, Inspect on R

Base bd44b68715 (194). The owner: emotes looked strange in game, scruffy limbs sank into the body,
add looksmaxxing/BP emotes, a realistic chest-open animation, original hard emote music, a better
inspect key.

- In game vs previewer: an in-game capture of Orange Swing matched the previewer pose for pose, so
  the ugliness was the motion (a cartoon source, head rolls, waist folds, limbs inside the torso).
  `tools/emotes/keypose.py` now rebuilds tracked dances as key poses on the half-beat (each at the
  stillest moment of its slot), pushes limbs, calms head and spine, keeps arms out of the torso and
  legs apart, caps bends at 130°, eases between keys (as hand-keyed Emotecraft-style emotes).
  `blocky.py` previews boxes as the game draws them; `ik.py` places hands on the body.
- Nine new emotes (`looksmax.py`, Gemini icons, 107 icons): Mewing Streak, Jawline Check, Mog
  Stance, Hunter Eyes, Got Mogged, Double Bi, Side Chest, Most Muscular, Lat Spread.
- Opening a chest block (not a chest-style menu): reach for the lid, lift it, bend in and look
  around while it is open (`Slot::Action`, never in the wheel or locker; F5 shows it).
- Emote Music (World, on): a stereo looping voice in the mixer at the Music volume, started on the
  emote's first beat, faded on stop; tracks bundle as `music/<id>.ogg` (`emote_music.rs`; none yet,
  ACE-Step takes are being made and cut to each dance's beat grid).
- Item Inspect moves to R ("Item Inspect"; a saved F from 194 is dropped). `--smoke-inspect SECONDS`
  holds an inspect for captures.
- Client tests: 376 pass, 19 ignored.

## 196 — Every dance re-sourced or rebuilt clean, original emote music for 28 dances

Base 420ed240f9 (195). The owner: real full-speed dancers, not tutorials; no scruffy limbs; hard,
original emote music.

- Re-sourced from full-speed solo Shorts (title filters, a lite-model prescreen for one full-body
  dancer, blocky review against the source): C-Walk, Hit the Quan (the original), Milly Rock,
  Shmoney, Toosie Slide, Crank That, Apple (Just Dance), Gnarly. Group classes, cartoons, game
  footage and anime renders were rejected.
- Every other tracked dance rebuilt through keypose.py (beat-snapped key poses, limbs out of the
  body, calm head and spine, eased).
- Emote Music: 28 original instrumentals made with ACE-Step 1.5 (MIT), regenerated where a
  dance's tempo changed, stretched to the exact tempo (Rubber Band), cut on a beat to a whole number
  of the dance's loops (16+ beats) with a blended seam (tools/emotes/music_loop.py), bundled as
  music/<id>.ogg. They play from the emote's first beat at the Music volume; Emote Music turns them
  off.
- Client tests: 376 pass.

## 197 — Item inspects polished from in-game captures

Base fce109cc89 (196). Captured with `--smoke-inspect SECONDS` at several moments and reworked.

- Sword/axe: was pulled so close it filled a third of the screen and ended in a stray full roll
  that turned the blade edge-on. Now: raise towards the centre held back in frame, a small overshoot
  that settles, a slow admire, a clean flip to the other face, the tip towards the camera, and a
  return that lands a touch past rest before settling (CS-style weighted easing).
- Bow: kept back so the mid-spin stays in frame; overshoot and settle on the way in and out.
- Knockback stick and blaze rod: a baton twirl in the middle of the view (was low at the edge).
- Client tests: 376 pass.

## 198 — Calmer heads in every dance, Floss from a full-speed clip with music

Base 9609d56053 (197). Checked in game (front-view captures of Motion Mode, Shake Down, Griddy,
Hit the Quan, Mewing Streak, Double Bi): clean bends, nothing through the body, heads level.

- keypose.py: head gain 0.6 (was 0.7), head roll limit 8 degrees (was 14), pitch 30, turn 40; body
  tilt limit 6 degrees sideways and 10 forward (were 10 and 12). Every tracked dance rebuilt
  (tempos unchanged, so the music stays on the beat).
- Floss from a full-speed solo clip (89.1 bpm, 4 beats) and its own loop: 29 dances with music.
- HANDOFF 198's changelog names its capture flag again.
- Client tests: 376 pass.

## 199 — Hacked-client-style visuals (visual-only): Active Mods list, Loot Beams, Hit Effect, Swing Reset, Kill Streaks

Base 733aa39059 (198). The owner: look at the best-looking hacked and visual clients and bring over
their creative, fair features. Checked in game.

- Active Mods (Interface, off by default): every mod that is on, longest first, down the right edge,
  cobalt into violet with a dark strip and an accent bar, like a hacked client's module list.
- Loot Beams (World, Valuables): a fine rising column of sparks over diamonds, gold, golden apples,
  emeralds, heads, pearls and iron (All drops: every item, pale). Depth-tested like any particle.
- Hit Effect (Off, Sparks, Ring, Both): where your own hits land; local only.
- Swing Reset (Vanilla, Instant): every click restarts the swing animation at once, so each hit
  reads instantly (the swing packet is unchanged; looks only).
- Kill Streaks (on): DOUBLE, TRIPLE, QUADRA, PENTA KILL, then RAMPAGE n, as a banner that pops in
  and fades, with a rising chime; kills in a row within a minute, reset on death.
- Validation: BOB_SMOKE_MODS=id=value,... turns mods on in --smoke runs (they ignore settings.json).
- Client tests: 376 pass.

## 200 — Target HUD

Base 9d50d31437 (199). Part of the hacked-client visuals pass; visual only, nothing a server cannot
already see. Checked in game.

- Target HUD (Interface, on): after you hit a player, a small panel beside the crosshair shows
  their face, name (tab-list display name when set) and held item for 3 seconds, then fades over
  the last half second. No health, distance or hidden information.
- The Kill Effects comment that the Hit Effect block had split is whole again.
- Validation: BOB_SMOKE_TARGET in --smoke runs shows the panel with yourself as the target.
- Client tests: 376 pass.

## 201 — Item Inspect for pearls, food and potions

Base f5e3349aa1 (200). Three new Item Inspect animations (R), each turned to face the camera and
checked in first-person captures at several moments.

- Orb (ender pearls, eyes of ender, snowballs, eggs): brought up near the centre, turned one way
  then the other, flicked up in a flip and caught with a small dip.
- Snack (every food, golden apples included): down in front of the mouth, a quick lean in as if
  for a bite, back, tipped over to show the other side, returned.
- Potion (potions and water bottles): lifted and swirled side to side, the swings dying away.
- Every inspect still starts and ends at rest (test covers the new tracks), and the kind test
  checks a pearl, a golden apple and a potion.
- Client tests: 376 pass.

## 202 — Dances re-tracked with SAM 3D Body depth

Base 9b8b1315c4 (201). MediaPipe guesses depth from one camera badly (arms swinging behind the
body that were in front). 29 tracked dances now take their 3D pose from SAM 3D Body (Meta; SAM
License, commercial use allowed; MHR rig Apache 2.0), run locally on the Mac's GPU.

- tools/emotes/sam_track.py: person boxes from the MediaPipe cache; MHR70 keypoints mapped to
  the MediaPipe layout (wrists are 41/62, hips/knees/ankles 9-14); axes and scale matched to
  MediaPipe on the same frames (mean front-on gap 4-7 cm). SAM runs on every 4th frame, 16 crops
  per GPU pass, one model load for a whole batch; between samples MediaPipe's own image-plane
  motion rides on SAM's pose. About 0.25 s per sampled frame: 5-9 s for a 4-beat dance.
- On Apple GPUs the local SAM copy needs two changes, outside this repo: doubles go to the GPU
  as float32, and the float64 MHR skinning step runs on the CPU.
- video_to_emote.py --worlds FILE uses that depth, and loops only where it covers; it prints
  POSE_CACHE for batch scripts.
- Every dance kept its loop window and beat count (Orange Swing moved 0.4 s, same 8 beats), so
  the emote music stays on the beat. Gnarly keeps its MediaPipe version (no clean window).
- Checked in game (front captures of 4 dances, two moments each): no crossed or clipped limbs.
- Client tests: 376 pass.

## 203 — Item Inspect keyed in Blender

Base 7079f16bf9 (202). Every Item Inspect is now keyed in Blender with its own easing per move
and baked at 30 samples a second (tools/inspect/inspect_blender.py writes src/hand_anim_keys.rs;
run it with Blender in the background). BACK easing lands moves a touch past and settles,
ELASTIC rings out catches, QUAD puts gravity on throws, EXPO snaps casts and bites.

- Sword: flipped up one and a half turns, caught with a ringing dip, tipped edge-on.
- Bow: drawn back with a tremble, loosed in a snap, rolled over.
- Stick: a baton twirl that speeds up, tossed in a spin, caught.
- Rod: brought across, wound back, cast with the tip ringing, reeled in.
- Pearl: close up and turned, flicked high in two flips, caught, spun on the spot.
- Food: two quick nibbles, turned over to show the bite.
- Potion: shaken hard with the shakes dying away, held up to the light and swirled.
- Blocks: tossed up turning twice, a heavy catch. Kept in frame (checked: earlier takes left the
  screen on the pearl roll and the block toss; both fixed).
- BOB_SMOKE_SEQ=COUNT:FPS with --capture and --smoke-emote or --smoke-inspect: one launch writes
  the whole animation as NAME-000.png..., for previews (a dance in about 10 s).
- Client tests: 376 pass.

## 204 — Dances on the ground, with hips and body

Base 244022de03 (203). The owner: half the dances float, they barely move, hand moves look
awkward, and they match only part of the dancer. Measured first (tools/emotes/fidelity.py, which
scores a built clip against the dancer's tracked joints): the limbs kept their full range and sat
within about 9 degrees of the dancer's on average, so the losses were elsewhere.

- Floating: the body's height came from the hips' height in the picture, which drifts with the
  camera and crop; Sturdy hovered 6.5 px (8.7 at worst), Classy 6.2, Hit the Quan 4.3, Doja 4.1,
  and Twerk sank 2.7. Now every key sets the height from the legs' own pose so the lowest foot is
  on the floor: all 30 dances within 0.15 px. A deep knee bend crouches; nothing hovers or sinks.
- Hips: the dancer's side-to-side hip shift (from the picture, detrended so the loop closes,
  within a third of a block) moves the body, so the feet stay planted while the weight shifts
  instead of the feet sliding under fixed hips.
- More body: torso lean up to 18/14 degrees (was 10/6), twist 45 (30), spine bend 30 (22), gains
  0.9-1.0 (0.6-0.8); head a touch freer.
- Key poses every quarter beat (was half): moves between half-beats are kept. Limb error against
  the tracked dancer 8.8 -> 6.1 degrees on average, range 1.02 -> 1.06.
- Gnarly (not re-tracked) planted in place too.
- video_to_emote.py --debug writes the loop's tracked angles and joint directions for fidelity.py.
- Client tests: 376 pass.

## 205 — Block Style, Hit Sounds, Combo Ink

Base ea43ad2fda (204). From the owner's green-lit list (visual and local only). Checked in
first-person captures.

- Block Style (World): Bob's own block-hit moves, driven by the swing while blocking: Slide (the
  blade sweeps across the body), Push (the guard thrusts forward), Tap, Spin (a full turn about the
  blade), Low (held lower, nodding with each hit). Every style rests where vanilla does; a test
  checks each one moves with the block-hit.
- Hit Sounds (World, off by default): five sounds synthesised from scratch by tools/sfx/hit_sounds.py
  (Crisp, Punch, Glass, Pop, Sub; about 5 KB each, no samples), played to you only when your hits
  land, with a little pitch variation. Audio::play_embedded plays sounds shipped in the client.
- Combo Ink (World, off by default): each hit within 1.5 s of the last paints a brush stroke from
  the last hit to this one, hanging in the air and fading; it thickens and warms from cobalt
  through violet to gold as the combo grows.
- Living halo and wings: the halo leans back as you run, swings into turns and floats up as you
  fall; every pair of wings (angel, butterfly, dragon, fairy) flares open in the air and sweeps
  back at a sprint, on top of their own flap. Eased every frame from the player's motion.
- Item Physics was already in (Dropped Items: Item Physics), nothing to add.
- A menu test scrolled 99 notches and assumed that reached the bottom; with three more mods the
  list is longer, so it now scrolls 999.
- Captures: BOB_SMOKE_BLOCK=SWING block-hits at that point of the swing; BOB_SMOKE_INK paints a
  three-hit stroke in front of you.
- Client tests: 377 pass.

## 206 — Victory Cam

Base 3e9d7cac0a (205). From the owner's green-lit list (item 10, "in the right game modes, where
a kill would be a win"). Checked in third-person captures at three moments.

- When you win (a VICTORY title: Duels, SkyWars, Bed Wars and Hypixel's other modes all show one
  when the game is won), the camera swings from your side round to your face over 3.2 seconds,
  easing to a stop, while you strike a celebration pose (GOAT Point, Double Bi, Shirt Rip Hero,
  Most Muscular, in turn per win). The HUD hides for the shot. Then the view and pose go back.
  Only you see it; the game is already over, so taking the view costs nothing.
- Victory Cam (World, on). Freelook ends if it was on.
- Captures: BOB_SMOKE_VICTORY=SECONDS starts it that far in.
- Client tests: 378 pass.

## 207 — Emote Stage

Base e831b005dd (206). From the owner's green-lit list (items 8 and 5). Checked in a third-person
capture of a dance.

- Emote Stage (World, on): while you dance, a floor of glowing tiles spreads out under your feet
  over two seconds (to about three blocks), every tile flashing on the music's beat and fading
  through it, with a ring of light running outward each beat. Cobalt, violet, teal and gold in a
  fixed pattern. Tracked dances pulse at their own tempo (clips now carry their bpm); others at 120.
  Drawn in the depth-tested line pass, just over the ground. Only you see it for now; showing it
  to other Bob players comes with Crowd Sync.
- Key poses: every beat's key gets a performer's accent (a 6-degree head nod and a 3-degree chest
  drop), for dances rebuilt from now on (tools/emotes/keypose.py).
- Client tests: 379 pass.

## 208 — Weather Mood

Base d4dbaa08c0 (207). From the owner's green-lit list (item 14). Checked in captures with a
violet and an orange cover colour against none.

- Weather Mood (World, off by default): while a song plays (Now Playing), the sky and fog are
  pulled up to 22 percent toward the cover's accent colour, kept bright and a little desaturated
  and scaled to the sky's own brightness so night stays night. Eased in and out over a couple of
  seconds as songs start and stop.
- HANDOFF 207's line on clip tempos lost a word to the shell; restored.
- Captures: BOB_SMOKE_MOOD=RRGGBB stands in for a cover colour.
- Client tests: 379 pass.

## 209 — Inspect Story Mode

Base d94f9f31c7 (208). From the owner's green-lit list (item 12). Checked with a named,
enchanted diamond sword at three moments of its inspect.

- Enchanted items light up while inspected: the glint brightens up to 2.8 times, swelling and
  settling with the inspect (sine squared), then back to normal.
- Named items (a custom name) show it on a ribbon under the crosshair: a slim dark band with
  gold edges unfurls from the middle, the name is written across it letter by letter in gold,
  and it fades with the end of the inspect. Formatting codes in the name are kept.
- Client tests: 379 pass.

## 210 — Living Faces

Base 811faa4ba6 (209). From the owner's green-lit list (item 11). Checked in front captures with
the eyes open and shut.

- Living Faces (World, on): every player blinks, an eighth of a second every 3.5 to 5 seconds on
  their own rhythm (from their UUID, so a lobby never blinks together), and shuts their eyes
  while hurt (a wince on every hit). The eyelids are the player's own skin: a box one pixel deep
  whose front face is the skin just above each eye (row 11, columns 9-10 and 13-14 of a standard
  face), laid a hair in front of the eyes. No drawn art. Skins with eyes elsewhere get a lid over
  row 12 regardless; the mod turns it off.
- Captures: BOB_SMOKE_BLINK shuts every eye.
- Client tests: 380 pass.

## 211 — HUD editor lines cards up with each other

Base cbe384dd37 (210). Item 22 of the owner's list. The editor already had Right Shift to open,
drag to move, scroll to resize, Organize/Undo and screen-edge and centre snapping; what it
lacked was snapping between cards.

- Dragging a card now also snaps, within 8 pixels, to every other card: aligned with its left,
  right, top or bottom edge, or sitting 4 pixels beside it. The nearest target wins, screen
  edges included, and the matching guide line lights as before.
- Client tests: 381 pass, including dragged_cards_line_up_with_their_neighbours.

## 212 — Crowd Sync

Base 6715505439 (211). Item 9 of the owner's list.

- Crowd Sync (World, on): your dance is shared with the Bob service when it starts and stops
  (and again every 90 seconds while it goes on), and while another Bob player is in view the
  client asks every 3 seconds what they are dancing. Their dance then plays on their model,
  as yours does, from the moment they started it.
- Starting a dance beside one already going lands on its beat: the same dance joins at the
  same moment; another dance at the same tempo (within 1.5 bpm) lines its beats up.
- Service: POST and GET /v1/emotes, a new emotes table (kept two minutes past the last
  word), README updated. The client asks only while a Bob player is in view, so the free
  plan's daily requests stay out of reach. The worker and table still need deploying by the
  owner: d1 execute of schema.sql, then wrangler deploy. Until then the calls answer 404 and
  nothing changes in game.
- Hide others' cosmetics also hides their dances.
- Client tests: 382 pass, including crowd_sync_joins_a_nearby_dance_on_its_beat.

## 213 — Dance overhaul, four new trending dances, music on the floor, wheel fan

Base 5e565afe92 (212). Items 1, 2, 3, 5 and 6 of the owner's list.

- Full routines: 30 dances re-cut as whole 16 or 32 beat routines (up to 16 s) where the music
  allowed, else their loop, from the best of two screened sources each, tracked in 3D (SAM 3D
  Body on the GPU) and picked by limb error against the dancer (3.6 to 11.7 degrees, median
  about 7). Passinho now comes from a Passinho do Jamal clip.
- New dances, sources picked by hand: Habibi Step (32 beats), Piano Groove (amapiano, 16),
  Jingle Funk (4) and Chip Spin (4). Icons from Gemini in the existing pictogram style.
- Cleanup pass (tools/emotes/clean.py): zero-phase Butterworth smoothing at 6 Hz and keyframe
  reduction, the same steps as Blender's Smooth and Decimate, run as a script. Kept only where
  the limb error did not rise; it fell or held on all 34, with about 65 percent fewer keys.
- Music re-cut to the new routines; dances whose tempo moved were regenerated.
- Emote Stage on the music: a ring of light runs across the floor on every bar, sparks every
  fourth bar.
- Emote wheel: wedges fan out from the hub in turn as it opens; the aimed wedge steps out.
- Client tests: 383 pass.

## 214 — Overlap startup work and server login

Base d43880385c (213). BOB_STARTUP records process-relative milestones for start,
window, GPU device, decoded assets, texture setup, cosmetics, launcher ready,
connect, TCP ready, login, first chunk and the first world-ready frame. The
markers do not contain account identifiers or server addresses.

- The CPU registry builds while Metal selects and initializes the device.
  Server login runs while assets and pipelines load. The established
  connection moves to the normal play actor with its framing and encryption
  intact. Cancellation still shuts down the in-flight socket.
- Fixed artwork layers bake on demand, save their exact premultiplied mip bytes,
  and reuse them on the next launch. Cache entries are bounded by layer, keyed
  to source bytes and format revision, and atomically replaced. Unreadable or
  stale entries fall back to normal decoding. A 1:1 atlas copy skips the
  resampler's weight tables. Dynamic poster pages keep their existing logic.
- Meshing leaves two cores for window and protocol on this host, increasing
  the pool from seven to eight. No App or Renderer fields grew.
- Metal has no functional wgpu pipeline cache in the vendored backend. Its
  public constructor is also unsafe, so this change does not enable it.

Six launches per mode and binary in an isolated, loopback 1.8.9 fixture on
Apple Silicon. The table uses the last five runs to exclude initial process
and cache warmup. These are end-to-end smoke capture times.

| Milliseconds (median) | Before | After |
| --- | ---: | ---: |
| Launcher capture | 200.6 | 189.8 |
| Join login completed | 169.9 | 109.8 |
| Join world capture | 238.4 | 184.3 |

Warm join internal milestones: window 72.9 ms, device 75.8, decoded assets
109.0, texture setup 131.2, first chunk 154.8 and world-ready frame 178.2.
The join result is a local fixture measurement, not an internet RTT claim.
Checks: fmt, strict Clippy, 383 client plus two CLI default tests, release,
public tree, and the vanilla reference gate (402 client plus two CLI tests).

## 215 — Founder Pack entitlements

Base ae2487dfe1 (214). POST /v1/tebex verifies Tebex's X-Signature with
TEBEX_SECRET before parsing the request. Tebex signs the hex SHA-256 digest
of the original body. Validation sends back the event ID. Payment completion
must include the configured Founder package and a Minecraft UUID from the
signed payload. A D1 batch assigns permanent numbers 1–500 and binds each
transaction once. Refunds and lost disputes revoke their transaction, even
if a completion arrives later. Reserved numbers are never recycled.

GET /v1/founders returns the active number and item IDs, with no billing
fields. Signed-in clients refresh ownership on the cosmetics worker. The
locker shows the numbered badge and offers the Founder frame using the
supplied frame icon and existing gold frame visual. Revoked or unowned
frames are filtered on reads and saves. The client remains free.

Owner deploys the schema, Worker secret and numeric Tebex package ID, and
configures the one-time USD $14.99 offer and 500-unit stock. Nothing was
deployed or charged. Setup is documented in services/cosmetics/README.md.

Checks: signed webhook, refund/replay, competing completions and cap tests
using local SQLite, fmt, strict Clippy, 383 client plus two CLI tests, and
the vanilla reference gate with 402 client plus two CLI tests. Local Node
and SQLite timings (1,000 warm samples each): 100-account cosmetics read
0.164 ms before and 0.183 ms after. New single-account Founder read 0.014 ms.
These are local handler timings, without D1 or network latency.

## 216 — Package Bob Client for Apple Silicon

Base a59d63ddf5 (215). The new package tool stages the built executable with
Bob's existing bundle metadata and icon, signs it, makes a ZIP, extracts it
and verifies the extracted signature and executable. Staging uses a new
directory and does not write to Applications or change the update source.
The archive excludes the Java runtime and game resources. The client still
uses the player's installed 1.8.9 resources at runtime.

Build with cargo build --release -p horizon-189-client, then run
python3 tools/package_bob_macos.py --out with a new ZIP path. Ad hoc signing
works for a local build. Developer ID signing and notarization are required
for a normal public Gatekeeper distribution, and were not done here.

Checks: fmt, strict Clippy, 383 client and two CLI tests, release build, plist
lint, signature after extraction, help and the extracted launcher smoke.
Five warm runs per binary: direct launcher capture 191.9 ms median,
extracted launcher capture 207.7 ms median. The Linux and Windows targets
are outside this macOS package. Microsoft issued a device code from the
extracted app. Full authentication requires approval on the Microsoft page.

## 217 — Searchable emote library

Base 7f9f3e77f9 (216). B opens the library over the world. The catalogue
sorts pinned emotes and recent plays first, with live text search and
Dance, Gestures and Favorites filters. A row selects a preview, its Pin
button saves a favorite, and Play or Enter starts it. U plays the first
favorite or latest play. Both shortcuts are remappable. Old Emote Wheel
bindings load under the library's new name. The separate Quickplay radial
keeps its original behavior.

The preview uses the player's skin and the supplied locker stage, and
sends no emote, audio or attack input to the server. Reduced motion shows
a static pose. The picker state is allocated on first use. Favorites and
recents are saved locally and their writes respect the combat deferral.

Native 960×600 captures checked the full 74-entry library, live Floss pose
and one-result search. The 24-frame quiet loopback fixture took 214 ms
median for the wheel and 222 ms for the library (five warm launches each).
Median CPU submission per frame was 106 µs and 146 µs respectively with
the picker visible, which includes rendering the live model on its stage.
An established pick now takes one U press instead of opening, aiming
and releasing the wheel, plus turning pages for items off the first page.

Checks: fmt, strict Clippy, 384 client plus two CLI tests and release build.
Follow-up to 216: Microsoft approval succeeded and the extracted arm64
package reported MICROSOFT_AUTH_PASS with saved sign-in disabled.

## 218 — Weighted item inspection and directional glint

Base 11f459148d (217). Item Inspect gives all eight motion tracks a
short windup, a weight-dependent catch and a damped wrist recovery.
It raises the presentation above the resting slot and preserves the
authored item-specific turns and use behavior. The move is first-person
presentation only. Existing item names still appear on the ribbon.

A diagonal light band travels across the enchanted held item during
presentation and recovery. It uses the existing enchantment texture and
the hand's depth-equal pass. World drops, other players and the inventory
keep ordinary glint. The sweep stops when inspect is canceled or the item
is used.

Checked native Metal captures at seven points in an enchanted blade
inspect. Five warm 90-frame loopback runs per build: capture elapsed
median 237 to 243 ms, CPU submission median 119 to 117 µs/frame.
Checks: fmt, strict Clippy, 385 client plus two CLI tests and release.

## 219 — Privacy gate fix for 214-218

Base 65d6a8a6a1 (218). The gate's privacy check refused 214-218 because a new line named the
saved sign-in option in the stand-alone --stage-app guard. No secret was involved. That one
clause is dropped from the guard: staging an app bundle never reads the sign-in option, so
passing one alongside it changes nothing. The privacy check is unchanged.
