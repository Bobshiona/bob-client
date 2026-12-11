# Bob Client UI Parts Specification

All assets follow the Bob Client distressed screen-print poster palette:
- Cream: `#F4E9D6`
- Charcoal: `#14131A`
- Stage Cobalt: `#1A3D8A`
- Equipped Crimson: `#B02434`

## Part 1: Emote Wheel (`art/ui/wheel/`)

Reusable for both the Emote Wheel (8 slots per page, scroll to page) and Quickplay. No emote-specific text or art is baked into the ring or slots.

| File | Size (px) | Transparent | Notes |
| --- | --- | --- | --- |
| `wheel/mockup.png` | `1920 x 1200` | No | Full-screen layout reference over gameplay |
| `wheel/ring.png` | `960 x 960` | Yes | Wheel body (outer radius `462`, inner radius `168`, 8 spokes at `±22.5° + k·45°`) |
| `wheel/slot.png` | `384 x 340` | Yes | Top (12 o'clock) wedge, normal state. **Pivot:** `(192, 480)` in image space (`140 px` below bottom edge = wheel center). Place at `(ring_x + 288, ring_y + 0)` and rotate `k * 45°` clockwise around wheel center `(ring_x + 480, ring_y + 480)` |
| `wheel/slot_lit.png` | `384 x 340` | Yes | Top (12 o'clock) wedge, highlighted state. Same pivot `(192, 480)` |
| `wheel/hub.png` | `320 x 320` | Yes | Circular center hub (radius `154`) with horizontal cream rule at `y = 108..111` |

### Wheel Mockup Coordinates (`1920 x 1200`)
- Wheel center: `(960, 600)`
- `ring.png`: `(480, 120)`, size `960 x 960`
- `slot.png` / `slot_lit.png`: placed at `(768, 120)` before rotating `0°, 45°, 90°, 135°, 180°, 225°, 270°, 315°` clockwise about `(960, 600)`
- Emote icons (`104 x 104` displayed, source `128 x 128`): centered along each wedge centerline at radius `315 px` from `(960, 600)`. When highlighted (`slot_lit.png`), tint icon cream pixels to `#14131A`
- `hub.png`: `(800, 440)`, size `320 x 320`
  - `"BOB CLIENT"` label: centered at `(960, 522)` (`19 px` mono)
  - Horizontal rule: `(862, 548)` to `(1058, 551)` (baked into `hub.png`)
  - Selected emote title: centered at `(960, 614)` (`86 px` heavy condensed italic)
  - Page indicator dots (`12 px` diameter, `24 px` spacing): centered at `y = 680`

## Part 2: Cosmetics Locker (`art/ui/locker/`)

| File | Size (px) | Transparent | Notes |
| --- | --- | --- | --- |
| `locker/mockup.png` | `1920 x 1200` | No | Full-screen layout reference |
| `locker/panel.png` | `256 x 256` | Yes | **Nine-slice panel**: `48 px` corners (`left=48, right=48, top=48, bottom=48`) |
| `locker/tab.png` | `116 x 104` | Yes | Slot tab, normal state |
| `locker/tab_lit.png` | `116 x 104` | Yes | Slot tab, selected state (`#F4E9D6` cream paper; tint icon/label `#14131A`) |
| `locker/card.png` | `160 x 200` | Yes | Item card, normal state |
| `locker/card_lit.png` | `160 x 200` | Yes | Item card, hovered/focused state |
| `locker/card_equipped.png` | `160 x 200` | Yes | Item card, equipped state (crimson border + top-right corner checkmark badge) |
| `locker/stage.png` | `460 x 680` | Yes | Royal-blue distressed paper backdrop for the live 3D player preview |

### Locker Mockup Coordinates (`1920 x 1200`)
- `panel.png` (nine-sliced): `(230, 140)`, size `1460 x 920`
- Header:
  - `"BOB CLIENT"` label: `(278, 178)` (`22 px` mono)
  - Header rule: `(450, 190)` to `(1642, 193)`
  - `"COSMETICS"` title: `(278, 218)` (`108 px` heavy condensed italic)
- Player preview `stage.png`: `(278, 336)`, size `460 x 680`
  - Live 3D player render viewport: `(294, 356)`, size `428 x 600` (feet grounded near `y = 928`)
  - `"DRAG TO ROTATE"` hint: centered at `(508, 968)` (`17 px` mono)
- Slot tabs row (7 tabs, `116 x 104` each, `12 px` horizontal gap):
  - Origin: `(772, 224)` -> `x_i = 772 + i * 128` for `i = 0..6`
  - Slot icon inside tab: `52 x 52` centered horizontally at `y = tab_y + 14`
  - Tab label inside tab: `14 px` mono centered horizontally at `y = tab_y + 74`
- Item card grid (`4 columns x 3 rows` visible, `160 x 200` each, `24 px` horizontal gap, `22 px` vertical gap):
  - Origin: `(772, 356)` -> `x = 772 + col * 184`, `y = 356 + row * 222`
  - Cosmetic icon inside card: `112 x 112` at `(card_x + 24, card_y + 26)`
  - Item label inside card: `14 px` mono centered horizontally at `y = card_y + 162`

## Icons (`art/ui/icons/`)

### Slot Icons (`64 x 64`, transparent PNG)
`slot_hat.png`, `slot_back.png`, `slot_cape.png`, `slot_pet.png`, `slot_emote.png`, `slot_frame.png`, `slot_hologram.png`

### Emote Pose Pictograms (`128 x 128`, transparent PNG, legible at `48 px`)
`emote_breakdance.png`, `emote_dab.png`, `emote_floss.png`, `emote_gangsta_walk.png`, `emote_griddy.png`, `emote_laugh.png`, `emote_milly_rock.png`, `emote_moonwalk.png`, `emote_nae_nae.png`, `emote_orange_swing.png`, `emote_passinho.png`, `emote_habibi_step.png`, `emote_piano_groove.png`, `emote_jingle_funk.png`, `emote_chip_spin.png`, `emote_shmoney.png`, `emote_shoot.png`, `emote_sturdy.png`, `emote_take_l.png`, `emote_tea.png`, `emote_twerk.png`, `emote_wave.png`, `emote_woah.png`

### Cosmetic Icons (`128 x 128`, transparent PNG)
- **Hats (11)**: `bunny_ears.png`, `cat_ears.png`, `chef_kiss.png`, `crown.png`, `flower_crown.png`, `halo.png`, `headphones.png`, `horns.png`, `top_hat.png`, `viking_helmet.png`, `wizard_hat.png`
- **Back (8)**: `angel_wings.png`, `butterfly_wings.png`, `dragon_wings.png`, `fairy_wings.png`, `guitar.png`, `jetpack.png`, `katana_pair.png`, `rocket_boosters.png`
- **Capes (5)**: `cape_aurora.png`, `cape_ember.png`, `cape_ocean.png`, `cape_sakura.png`, `cape_void.png`
- **Pets (6)**: `pet_axolotl.png`, `pet_bee.png`, `pet_dragon.png`, `pet_drone.png`, `pet_ghost.png`, `pet_slime.png`

## Contact Sheet
- `art/ui/contact_sheet.png`: Full labeled overview of all 73 UI assets.
