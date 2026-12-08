<p align="center">
  <img src="docs/media/bob/launcher.webp" alt="The Bob Client launcher: a blue PLAY poster, Hypixel as the server and a Play button" width="100%">
</p>

<h1 align="center">Bob Client</h1>

<p align="center">
  <b>A Minecraft 1.8.9 PvP client written from scratch in Rust, drawn with Apple Metal.</b><br>
  No Java, no LWJGL, no OpenGL, no Forge. One native program for Apple Silicon Macs.
</p>

## 776 FPS in an 80-player fight

Measured on an Apple M5 MacBook at 1920×1080, render distance 16, replaying a recorded session with an
80-player fighting crowd. Median of three runs, uncapped, built from the current `main`.

| Scene | Average FPS | 1% low | Frame time p50 | Frame time p99 |
| --- | --: | --: | --: | --: |
| Lobby, crowd fighting | **776** | 237 | 1.26 ms | 3.36 ms |
| Flying across new chunks at 16 blocks/s | **463** | 149 | 1.78 ms | 6.10 ms |

In the lobby the CPU spends 0.18 ms on a typical frame. The whole client stays around **340 MB** of memory,
385 MB at its peak in the same run.

Where that comes from:

- **No JVM.** No garbage collector pauses, no warm-up, no multi-gigabyte heap to tune.
- **Metal, directly.** Terrain, entities and UI render through wgpu's Metal backend, and chunk meshing runs
  on its own thread, so a chunk arriving never holds up a frame.
- **Frames are paced, not spammed.** The renderer presents in step with the display and tracks how old your
  input is, so the frame you see is the newest one. On a 60 Hz screen the counter reads 60; what drops is
  the frame cost, and that is the delay between your click and the screen.
- **Fights come first.** Lyrics and cover-art lookups and settings saves wait until a fight is over.

Every performance change is A/B benchmarked against the build before it, and a change that costs more than
5% at the median does not ship. The method and every result are logged in [HANDOFF.md](HANDOFF.md).
[`tools/bob-trace-bench.sh`](tools/bob-trace-bench.sh) runs the same benchmark against a session you record
yourself with [`tools/bob-trace-record.sh`](tools/bob-trace-record.sh).

## What it looks like

<p align="center">
  <img src="docs/media/bob/mods-menu.webp" alt="The mods menu: a shelf of poster cards for Sprint, Keystrokes, Armor, Potions, Crosshair and Zoom, with the Armor settings open" width="100%">
</p>

<p align="center"><sub>The mods menu. Every mod is a poster on the shelf; scroll through all 47 and each one's
settings unfold beside it.</sub></p>

<p align="center">
  <img src="docs/media/bob/lyrics-sky.webp" alt="A synced lyric line hanging in the night sky above the world, with the keystrokes HUD at the side" width="49%">
  <img src="docs/media/bob/hud-editor.webp" alt="The HUD editor with armor, coordinates, clock, compass, items, resources, saturation, combo, memory, FPS, CPS and ping widgets" width="49%">
</p>

<p align="center"><sub>Left: lyrics in the sky, behind the world, so players and blocks pass in front of them.
Right: the HUD editor. Drag a widget to move it, scroll to resize it, Organize to tidy them all.</sub></p>

<p align="center">
  <img src="docs/media/bob/now-playing.webp" alt="The now-playing card with cover art, the song title and the current synced lyric line" width="60%">
</p>

<p align="center"><sub>Now playing, from Spotify, Apple Music, a browser tab or anything else your Mac reports,
with synced lyrics and cover art.</sub></p>

<p align="center">
  <img src="docs/media/bob/mobs.webp" alt="A snow golem, mooshroom, blaze, zombie pigman, iron golem, witch and villager rendered by the client" width="100%">
</p>

<p align="center"><sub>Every image on this page was rendered by the client itself and read back from its Metal
surface.</sub></p>

## What you get

**For PvP**
- Keystrokes, CPS, armor, potion and combo HUDs, hit color, no hurt cam, low fire, 1.7 animations, toggle
  sprint, zoom with smooth zoom, and your own crosshair and block outline.
- A bridge trainer and pace display for practice, a TNT timer for Bed Wars, and a nick hider.
- Raw mouse input with vanilla sensitivity, and keyboard state checked against macOS so keys never stick.

**Around the game**
- A launcher that signs in with your Microsoft account, opens on the same screen as the game and puts
  Hypixel one click away.
- Synced lyrics as a card, subtitles, in the sky or along the clouds, with cover art for the song that is
  playing.
- Resource packs, skins and capes, clouds, weather, shadows and particles the way 1.8.9 draws them.
- Settings profiles, and an app that updates itself from this repository when you open it.

Only Hypixel-allowed features are included: nothing shows reach, tracks other players for you or automates
input.

## Built like the real 1.8.9

Bob Client is not a mod on top of Minecraft. It is a new program that speaks the 1.8.9 protocol, so every
behaviour has been rebuilt and checked against the original game:

- **Movement** is a line-by-line port of 1.8.9's player tick: its sine table, float rounding, sprint and
  sneak rules, step-up, ladders, water, ice, slime, flight and knockback. An official 1.8.9 server
  re-simulates every move and flags none of them.
- **Collision** matches the official server jar on all 52,488 stair neighbour configurations.
- **Blocks and items** come from your own copy of the game: all 198 block IDs and 2,557 blockstates, biome
  tints, translucency, item icons and their damage-value variants such as dyes and stained glass.
- **Entities**: players with armor and held items, nametags that follow vanilla's visibility rules, mobs,
  boats, minecarts, item frames, paintings, maps, fireworks, skulls, banners, chests and signs.

Game assets are read from your local Minecraft install at run time and are never part of this repository.

## Install

You need an Apple Silicon Mac, the Xcode command-line tools, [Rust](https://rustup.rs) and your own copy of
Minecraft: Java Edition with version 1.8.9 installed once from the official launcher.

```sh
git clone https://github.com/Bobshiona/bob-client.git
cd bob-client
cargo build --release -p horizon-189-client --target aarch64-apple-darwin
target/aarch64-apple-darwin/release/horizon-189-client --install \
  --update-source https://github.com/Bobshiona/bob-client.git
```

That puts **Bob Client.app** in your Applications folder. Open it, sign in and press Play. When this
repository changes, the app rebuilds itself the next time you open it, in place, without leaving an old
copy behind.

Sign-in uses a Microsoft device code. Minecraft access tokens stay in memory, the Microsoft refresh token
stays in your macOS Keychain, and no token is ever written to a log.

<details>
<summary>Running from the terminal</summary>

```sh
# Offline, against a local 1.8.9 server in offline mode:
target/aarch64-apple-darwin/release/horizon-189-client --offline --username Steve --server 127.0.0.1

# Signed in:
target/aarch64-apple-darwin/release/horizon-189-client --login --server mc.hypixel.net
```

`--help` lists every option.
</details>

## How it is put together

| Crate | Role |
| --- | --- |
| `horizon-protocol-47` | Transport, encryption, compression, login and play packets |
| `horizon-world-189` | Chunks, skylight, block registry, blockstates, entity tracking |
| `horizon-physics-189` | Collision shapes and the local player tick |
| `horizon-assets-189` | Reads models and textures from your own 1.8.9 jar |
| `horizon-auth` | Microsoft, Xbox Live and Minecraft sign-in |
| `horizon-189-client` | Window, launcher, input, network, meshing, Metal renderer, mods and HUD |

The client crate forbids `unsafe` code.

## Credits and licence

Bob Client began as a fork of [horizon-rust/horizon](https://github.com/horizon-rust/horizon), a Rust
rewrite of modern Minecraft, and keeps its licence: GNU LGPL-3.0 ([LICENSE](LICENSE), with the GPL-3.0 text
in [LICENSES/](LICENSES)) and the [third-party notices](THIRD_PARTY_NOTICES.md). The 1.8.9 client is new
work in the `horizon-*-189`, `horizon-protocol-47`, `horizon-auth` and `horizon-client-platform` crates; the
rest of the workspace is Horizon's, described in its [original README](docs/horizon-upstream-README.md). Bob
Client is not affiliated with or endorsed by the Horizon project or Hypixel.

<sub>NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT. Minecraft is a
trademark of Mojang Synergies AB; its code and assets belong to Mojang and Microsoft under the
[Minecraft EULA](https://www.minecraft.net/en-us/eula).</sub>
