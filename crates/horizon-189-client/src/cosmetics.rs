//! Bob cosmetics: box models worn on the player, their keyframed animation,
//! and emotes that pose the player's own limbs.
//!
//! A cosmetic is a JSON file in `cosmetics/` with a texture beside it. Its
//! numbers are vanilla `ModelPlayer`'s: pixels, y down, the face toward -z,
//! each part's `pivot` relative to the bone it is attached to (the head's
//! pivot is the neck, the body's the top of the spine, an arm's its
//! shoulder, `root` the model's origin 24 px above the feet), `rotation` in
//! degrees about that pivot (Z, then Y, then X, as `ModelRenderer`), and each
//! cube's `origin` relative to its part's pivot with `uv` its box-UV corner
//! on the texture. See `cosmetics/README.md`.
use glam::{Mat4, Vec3};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};
use std::time::Instant;

/// Where a cosmetic is worn; one of each at a time.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    Hat,
    Back,
    Cape,
    Pet,
    Emote,
    /// Body animations the client plays on its own (opening a chest); not
    /// offered in the wheel or the locker.
    Action,
}

/// A player bone a part hangs from.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Bone {
    #[default]
    Root,
    Head,
    Body,
    RightArm,
    LeftArm,
    RightLeg,
    LeftLeg,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Cube {
    pub uv: [f32; 2],
    pub origin: [f32; 3],
    pub size: [u8; 3],
    #[serde(default)]
    pub inflate: f32,
    #[serde(default)]
    pub mirror: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Part {
    pub name: String,
    /// A player bone, unless `parent` names another part.
    #[serde(default)]
    pub attach: Bone,
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub pivot: [f32; 3],
    #[serde(default)]
    pub rotation: [f32; 3],
    /// Uniform scale about the pivot, for detail finer than a pixel.
    #[serde(default = "one")]
    pub scale: f32,
    #[serde(default)]
    pub cubes: Vec<Cube>,
    /// Full bright, unaffected by face shading.
    #[serde(default)]
    pub glow: bool,
    /// Swells a little on the music's beat.
    #[serde(default)]
    pub pulse: bool,
    /// Shown only while this clip plays (emote props).
    #[serde(default)]
    pub only_in: Option<String>,
}

fn one() -> f32 {
    1.0
}

fn yes() -> bool {
    true
}

/// `[seconds, [x, y, z]]`.
pub type Key = (f32, [f32; 3]);

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Track {
    #[serde(default)]
    pub rotation: Vec<Key>,
    #[serde(default)]
    pub position: Vec<Key>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Clip {
    pub length: f32,
    #[serde(default = "yes", rename = "loop")]
    pub looping: bool,
    /// Tracks by part name, or for emotes by player bone (`head`, `body`,
    /// `right_arm`, `left_arm`, `right_leg`, `left_leg`, `root`).
    #[serde(default)]
    pub tracks: HashMap<String, Track>,
    /// Emotes: after the clip's end, play on from here to the end again and
    /// again, until the player moves (an intro, then a loop).
    #[serde(default)]
    pub loop_from: Option<f32>,
    /// Tracked dances: the music's tempo.
    #[serde(default)]
    pub bpm: Option<f32>,
}

impl Clip {
    /// Where the clip is `t` seconds after it started.
    fn at(&self, t: f32) -> f32 {
        match self.loop_from {
            Some(from) if t > self.length && from < self.length => {
                from + (t - from).rem_euclid((self.length - from).max(1e-3))
            }
            _ => t,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Model {
    pub id: String,
    pub name: String,
    pub slot: Slot,
    /// The texture's file name in `cosmetics/`; omitted for emotes without
    /// props.
    #[serde(default)]
    pub texture: Option<String>,
    #[serde(default)]
    pub parts: Vec<Part>,
    /// `idle` always plays; `move` blends in with walking speed; an emote
    /// plays `emote`.
    #[serde(default)]
    pub clips: HashMap<String, Clip>,
    /// An animated texture: `frames` copies of the UV layout, each
    /// `frame_size` apart, left to right then down, at `fps`.
    #[serde(default)]
    pub frames: u8,
    #[serde(default)]
    pub frame_size: [f32; 2],
    #[serde(default)]
    pub fps: f32,
}

impl Model {
    /// The UV shift for this moment's texture frame.
    fn frame_shift(&self, seconds: f32) -> [f32; 2] {
        if self.frames < 2 || self.fps <= 0.0 {
            return [0.0; 2];
        }
        let frame = (seconds * self.fps) as u32 % u32::from(self.frames);
        let across = ((128.0 / self.frame_size[0].max(1.0)) as u32).max(1);
        [
            (frame % across) as f32 * self.frame_size[0],
            (frame / across) as f32 * self.frame_size[1],
        ]
    }
}

macro_rules! files {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!("../cosmetics/", $name, ".json")))),*]
    };
}
macro_rules! images {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_bytes!(concat!("../cosmetics/", $name)) as &[u8])),*]
    };
}

/// Every cosmetic and emote, by file name.
const FILES: &[(&str, &str)] = files![
    // Hats.
    "crown",
    "halo",
    "headphones",
    "top_hat",
    "horns",
    "cat_ears",
    "viking_helmet",
    "wizard_hat",
    "flower_crown",
    "bunny_ears",
    "chef_kiss",
    // Back.
    "angel_wings",
    "dragon_wings",
    "butterfly_wings",
    "jetpack",
    "katana_pair",
    "guitar",
    "fairy_wings",
    "rocket_boosters",
    // Capes.
    "cape_aurora",
    "cape_ember",
    "cape_void",
    "cape_ocean",
    "cape_sakura",
    // Pets.
    "pet_slime",
    "pet_ghost",
    "pet_bee",
    "pet_dragon",
    "pet_axolotl",
    "pet_drone",
    // Emotes: viral dances, then taunts.
    "emote_griddy",
    "emote_take_l",
    "emote_orange_swing",
    "emote_twerk",
    "emote_sturdy",
    "emote_gangsta_walk",
    "emote_passinho",
    "emote_habibi_step",
    "emote_piano_groove",
    "emote_jingle_funk",
    "emote_chip_spin",
    "emote_shoot",
    "emote_shmoney",
    "emote_milly_rock",
    "emote_nae_nae",
    "emote_woah",
    "emote_floss",
    "emote_dab",
    "emote_moonwalk",
    "emote_breakdance",
    "emote_laugh",
    "emote_tea",
    "emote_wave",
    // TikTok routines (tracked from video).
    "emote_lottery",
    "emote_call_back",
    "emote_apple",
    "emote_maps",
    "emote_wednesday",
    "emote_gnarly",
    "emote_classy",
    "emote_doja_groove",
    "emote_hot_to_go",
    "emote_slide_right",
    // Looksmaxxing and bodybuilding poses (hand-keyed, tools/emotes/looksmax.py).
    "emote_mewing",
    "emote_jawline",
    "emote_mog_stance",
    "emote_hunter_eyes",
    "emote_got_mogged",
    "emote_double_bi",
    "emote_side_chest",
    "emote_most_muscular",
    "emote_lat_spread",
    "action_chest_open",
    // 2026 trends (tracked from video, cut on the beat).
    "emote_hootie_frutti",
    "emote_addicted",
    "emote_shake_dat",
    "emote_hit_the_quan",
    "emote_motion_party",
    "emote_running_man",
    // Meme loops and taunts.
    "emote_six_seven",
    "emote_aura_farm",
    "emote_chicken_walk",
    "emote_skibidi",
    "emote_superman_that",
    "emote_assert_dominance",
    "emote_sarcastic_clap",
    "emote_fake_tears",
    // Soccer celebrations.
    "emote_siuu",
    "emote_sky_point",
    "emote_knee_slide",
    "emote_arms_crossed",
    "emote_open_arms",
    "emote_ice_cold",
    "emote_zen_mode",
    "emote_big_brain",
    "emote_robot",
    "emote_shush",
    "emote_samba",
    "emote_calma",
    // American football celebrations.
    "emote_shuffle_spike",
    "emote_dirty_bird",
    "emote_squirrel_dance",
    "emote_high_step",
    "emote_rip_the_shirt",
    "emote_mile_high_salute",
];

/// Textures, by file name.
pub const TEXTURES: &[(&str, &[u8])] = images![
    "crown.png",
    "halo.png",
    "headphones.png",
    "top_hat.png",
    "horns.png",
    "cat_ears.png",
    "viking_helmet.png",
    "wizard_hat.png",
    "flower_crown.png",
    "bunny_ears.png",
    "chef_kiss.png",
    "angel_wings.png",
    "dragon_wings.png",
    "butterfly_wings.png",
    "jetpack.png",
    "katana_pair.png",
    "guitar.png",
    "fairy_wings.png",
    "rocket_boosters.png",
    "cape_aurora.png",
    "cape_ember.png",
    "cape_void.png",
    "cape_ocean.png",
    "cape_sakura.png",
    "pet_slime.png",
    "pet_ghost.png",
    "pet_bee.png",
    "pet_dragon.png",
    "pet_axolotl.png",
    "pet_drone.png",
    "props.png",
];

/// All models, parsed once. A file that fails to parse is reported and left
/// out rather than taking the client down.
pub fn models() -> &'static [Model] {
    static MODELS: OnceLock<Vec<Model>> = OnceLock::new();
    MODELS.get_or_init(|| {
        FILES
            .iter()
            .filter_map(|(name, json)| match serde_json::from_str::<Model>(json) {
                Ok(model) => Some(model),
                Err(error) => {
                    eprintln!("COSMETIC_INVALID {name} {error}");
                    None
                }
            })
            .collect()
    })
}

/// The models in one slot, in file order (the menu's choices after "None").
pub fn in_slot(slot: Slot) -> impl Iterator<Item = &'static Model> {
    models().iter().filter(move |m| m.slot == slot)
}

pub fn by_id(id: &str) -> Option<&'static Model> {
    models().iter().find(|m| m.id == id)
}

/// The menu's cosmetic cards: saved key and title.
pub const OPTIONS: [(&str, &str); 7] = [
    ("cosmetic_hat", "Hat"),
    ("cosmetic_back", "Back"),
    ("cosmetic_cape", "Cape"),
    ("cosmetic_pet", "Pet"),
    ("cosmetic_frame", "Nametag Frame"),
    ("cosmetic_hologram", "Now Playing Hologram"),
    ("cosmetic_hide_others", "Hide Others' Cosmetics"),
];

/// Nametag frame styles, after "None".
pub const FOUNDER_FRAME: u8 = 6;
pub const FRAMES: [&str; 7] = [
    "None", "Rainbow", "Gold", "Cover", "Neon", "Ember", "Founder",
];

/// A card's choices: "None" then the slot's cosmetics by name.
pub fn choices(option: usize) -> &'static [&'static str] {
    static CHOICES: OnceLock<Vec<Vec<&'static str>>> = OnceLock::new();
    let all = CHOICES.get_or_init(|| {
        let slot = |slot: Slot| {
            std::iter::once("None")
                .chain(in_slot(slot).map(|m| &*Box::leak(m.name.clone().into_boxed_str())))
                .collect()
        };
        vec![
            slot(Slot::Hat),
            slot(Slot::Back),
            slot(Slot::Cape),
            slot(Slot::Pet),
            FRAMES.to_vec(),
            vec!["Off", "On"],
            vec!["Off", "On"],
        ]
    });
    all.get(option).map_or(&[], Vec::as_slice)
}

/// The saved cosmetic choices, one per `OPTIONS` card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Choices {
    pub values: [u8; OPTIONS.len()],
}

impl Choices {
    pub fn loadout(&self) -> Loadout {
        let [hat, back, cape, pet, ..] = self.values;
        Loadout {
            hat,
            back,
            cape,
            pet,
        }
    }

    /// The nametag frame style, 0 none.
    pub fn frame(&self) -> u8 {
        let style = self.values[4];
        if style == FOUNDER_FRAME && crate::cosmetics_sync::founder_number().is_none() {
            0
        } else {
            style
        }
    }

    pub fn hologram(&self) -> bool {
        self.values[5] != 0
    }

    /// Other Bob players' cosmetics stay hidden.
    pub fn hide_others(&self) -> bool {
        self.values[6] != 0
    }

    /// The next choice on a card.
    pub fn cycle(&mut self, option: usize) {
        let mut n = choices(option).len().max(1);
        if option == 4 && crate::cosmetics_sync::founder_number().is_none() {
            n -= 1;
        }
        self.values[option] = ((usize::from(self.values[option]) + 1) % n) as u8;
    }

    pub fn parse(value: Option<&serde_json::Value>) -> Self {
        let mut out = Self::default();
        for (i, (key, _)) in OPTIONS.iter().enumerate() {
            let n = choices(i).len().max(1);
            if let Some(v) = value
                .and_then(|v| v.get(key))
                .and_then(serde_json::Value::as_u64)
            {
                out.values[i] = (v as usize % n) as u8;
            }
        }
        out
    }

    pub fn to_json(self) -> serde_json::Value {
        serde_json::Value::Object(
            OPTIONS
                .iter()
                .zip(self.values)
                .map(|((key, _), v)| ((*key).to_owned(), serde_json::Value::from(v)))
                .collect(),
        )
    }
}

/// What the local player wears: an index into `in_slot` per slot, 0 none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Loadout {
    pub hat: u8,
    pub back: u8,
    pub cape: u8,
    pub pet: u8,
}

impl Loadout {
    fn worn(&self) -> impl Iterator<Item = &'static Model> {
        [
            (Slot::Hat, self.hat),
            (Slot::Back, self.back),
            (Slot::Cape, self.cape),
            (Slot::Pet, self.pet),
        ]
        .into_iter()
        .filter_map(|(slot, choice)| {
            usize::from(choice)
                .checked_sub(1)
                .and_then(|i| in_slot(slot).nth(i))
        })
    }
}

/// The now-playing hologram's contents.
#[derive(Clone, Debug, Default)]
pub struct Hologram {
    pub title: String,
    pub artist: String,
    /// The cover, 32 x 32 RGB (empty until it arrives).
    pub pixels: Vec<u8>,
    pub accent: [f32; 3],
}

/// The local player's cosmetics and emote, read by the model renderer.
#[derive(Default)]
struct Own {
    uuid: u128,
    loadout: Loadout,
    emote: Option<(&'static Model, Instant)>,
    /// The music's beat, 1 as a word lands (`lyrics::WorldLine::pulse`).
    beat: f32,
    /// Nametag frame style (`FRAMES`), 0 none.
    frame: u8,
    hologram: Option<Hologram>,
    /// Other Bob players' cosmetics, from the cosmetics service.
    remote: HashMap<u128, Remote>,
    /// Other Bob players' dances and when each started (Crowd Sync).
    others: HashMap<u128, (&'static Model, Instant)>,
    hide_others: bool,
}

/// Another Bob player's cosmetics: what they wear and their nametag frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Remote {
    pub loadout: Loadout,
    pub frame: u8,
}

impl Own {
    /// What `uuid` wears and its frame: ours, or another Bob player's.
    fn wearing(&self, uuid: u128) -> Option<(Loadout, u8)> {
        if uuid == 0 {
            None
        } else if uuid == self.uuid {
            Some((self.loadout, self.frame))
        } else if self.hide_others {
            None
        } else {
            self.remote.get(&uuid).map(|r| (r.loadout, r.frame))
        }
    }
}

/// Record (or forget) another Bob player's cosmetics.
pub fn set_remote(uuid: u128, remote: Option<Remote>) {
    if let Ok(mut own) = own().write() {
        match remote {
            Some(remote) => own.remote.insert(uuid, remote),
            None => own.remote.remove(&uuid),
        };
    }
}

/// Record (or forget) the dance another Bob player is doing.
pub fn set_remote_emote(uuid: u128, emote: Option<(&str, Instant)>) {
    if let Ok(mut own) = own().write() {
        match emote.and_then(|(id, at)| Some((by_id(id).filter(|m| m.slot == Slot::Emote)?, at))) {
            Some(dance) => own.others.insert(uuid, dance),
            None => own.others.remove(&uuid),
        };
    }
}

/// Whether `uuid` is another Bob player (the service knows what they wear).
pub fn is_bob(uuid: u128) -> bool {
    own().read().is_ok_and(|own| own.remote.contains_key(&uuid))
}

/// Crowd Sync: when another Bob player is already dancing, a new dance
/// starts on their beat. The same dance joins theirs at the same moment;
/// another dance at the same tempo lines its beats up with theirs.
fn crowd_start(own: &Own, model: &Model, now: Instant) -> Instant {
    let tempo = |m: &Model| m.clips.get("emote").and_then(|c| c.bpm);
    let mine = tempo(model);
    let pick = own
        .others
        .values()
        .filter(|(m, at)| !finished(m, now.saturating_duration_since(*at).as_secs_f32()))
        .min_by_key(|(m, _)| u8::from(m.id != model.id));
    match pick {
        Some((m, at)) if m.id == model.id => *at,
        Some((m, at)) => match (mine, tempo(m)) {
            (Some(a), Some(b)) if (a - b).abs() < 1.5 && a > 30.0 => {
                let beat = 60.0 / a;
                let into = now.saturating_duration_since(*at).as_secs_f32() % beat;
                now.checked_sub(std::time::Duration::from_secs_f32(into))
                    .unwrap_or(now)
            }
            _ => now,
        },
        None => now,
    }
}

/// The service's form of what is worn: model ids by slot and the frame.
pub fn wear_json(choices: &Choices) -> serde_json::Value {
    let id = |slot: Slot, choice: u8| {
        usize::from(choice)
            .checked_sub(1)
            .and_then(|i| in_slot(slot).nth(i))
            .map_or("", |m| m.id.as_str())
    };
    let l = choices.loadout();
    serde_json::json!({
        "hat": id(Slot::Hat, l.hat),
        "back": id(Slot::Back, l.back),
        "cape": id(Slot::Cape, l.cape),
        "pet": id(Slot::Pet, l.pet),
        "frame": choices.frame(),
    })
}

/// Another player's cosmetics from the service; unknown ids wear nothing.
pub fn remote_from_json(value: &serde_json::Value) -> Remote {
    let choice = |slot: Slot, key: &str| {
        let id = value
            .get(key)
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        in_slot(slot)
            .position(|m| !id.is_empty() && m.id == id)
            .map_or(0, |i| (i + 1).min(255) as u8)
    };
    Remote {
        loadout: Loadout {
            hat: choice(Slot::Hat, "hat"),
            back: choice(Slot::Back, "back"),
            cape: choice(Slot::Cape, "cape"),
            pet: choice(Slot::Pet, "pet"),
        },
        frame: value
            .get("frame")
            .and_then(serde_json::Value::as_u64)
            .filter(|&f| (f as usize) < FRAMES.len())
            .map_or(0, |f| f as u8),
    }
}

fn own() -> &'static RwLock<Own> {
    static OWN: OnceLock<RwLock<Own>> = OnceLock::new();
    OWN.get_or_init(RwLock::default)
}

/// Called once a frame with the local player's UUID, choices, the music's
/// beat and what the hologram shows.
pub fn set_own(uuid: u128, choices: &Choices, beat: f32, hologram: Option<Hologram>) {
    if let Ok(mut own) = own().write() {
        own.uuid = uuid;
        own.loadout = choices.loadout();
        own.beat = beat;
        own.frame = choices.frame();
        own.hologram = hologram.filter(|_| choices.hologram());
        own.hide_others = choices.hide_others();
        if own
            .emote
            .is_some_and(|(model, start)| finished(model, start.elapsed().as_secs_f32()))
        {
            own.emote = None;
        }
    }
}

/// Start an emote by id (or stop with `None`).
pub fn play(id: Option<&str>) {
    if let Ok(mut own) = own().write() {
        let now = Instant::now();
        own.emote = id
            .and_then(by_id)
            .filter(|m| m.slot == Slot::Emote)
            .map(|m| (m, crowd_start(&own, m, now)));
    }
}

/// Play an action clip (`Slot::Action`) unless an emote is playing; `None`
/// ends the action if it is still the one playing.
pub fn play_action(id: Option<&str>) {
    if let Ok(mut own) = own().write() {
        match id.and_then(by_id).filter(|m| m.slot == Slot::Action) {
            Some(model) => {
                if own.emote.is_none_or(|(m, _)| m.slot == Slot::Action) {
                    own.emote = Some((model, Instant::now()));
                }
            }
            None => {
                if own.emote.is_some_and(|(m, _)| m.slot == Slot::Action) {
                    own.emote = None;
                }
            }
        }
    }
}

/// Hold an emote at `seconds` in (captures). Called every frame.
pub fn freeze(id: &str, seconds: f32) {
    if let Ok(mut own) = own().write() {
        own.emote = by_id(id).filter(|m| m.slot == Slot::Emote).map(|m| {
            let start = Instant::now()
                .checked_sub(std::time::Duration::from_secs_f32(seconds.max(0.0)))
                .unwrap_or_else(Instant::now);
            (m, start)
        });
    }
}

/// Whether `uuid` is the local player.
pub fn is_own(uuid: u128) -> bool {
    uuid != 0 && own().read().is_ok_and(|own| own.uuid == uuid)
}

/// The nametag frame style for `uuid` (ours or another Bob player's) and
/// the beat.
pub fn own_frame(uuid: u128) -> Option<(u8, f32)> {
    let own = own().read().ok()?;
    let (_, frame) = own.wearing(uuid)?;
    (frame != 0).then_some((frame, own.beat))
}

/// The local player's hologram and the beat, for `uuid`.
pub fn own_hologram(uuid: u128) -> Option<(Hologram, f32)> {
    let own = own().read().ok()?;
    if own.uuid != uuid || uuid == 0 {
        return None;
    }
    own.hologram.clone().map(|h| (h, own.beat))
}

/// Whether the local player wears a Bob cape (the Mojang cape steps aside).
pub fn wears_cape(uuid: u128) -> bool {
    own()
        .read()
        .is_ok_and(|own| own.wearing(uuid).is_some_and(|(l, _)| l.cape != 0))
}

/// The emote playing, if any.
/// The emote playing and when it started.
pub fn playing_since() -> Option<(&'static str, Instant)> {
    own()
        .read()
        .ok()?
        .emote
        .filter(|(m, _)| m.slot == Slot::Emote)
        .map(|(m, at)| (m.id.as_str(), at))
}

/// Emote Stage's timing: seconds the dance has played, and how far through
/// the current beat it is (0 on the beat). Dances without a tempo pulse at
/// 120 a minute.
pub fn stage_timing() -> Option<(f32, f32)> {
    let own = own().read().ok()?;
    let (model, at) = own.emote.filter(|(m, _)| m.slot == Slot::Emote)?;
    let bpm = model
        .clips
        .get("emote")
        .and_then(|c| c.bpm)
        .unwrap_or(120.0)
        .max(30.0);
    let seconds = at.elapsed().as_secs_f32();
    Some((seconds, (seconds * bpm / 60.0).fract()))
}

/// The beat the local dance is on, counted from its start (120 a minute
/// for dances without a tempo).
pub fn dance_beat() -> Option<u32> {
    let own = own().read().ok()?;
    let (model, at) = own.emote.filter(|(m, _)| m.slot == Slot::Emote)?;
    let bpm = model
        .clips
        .get("emote")
        .and_then(|c| c.bpm)
        .unwrap_or(120.0)
        .max(30.0);
    Some((at.elapsed().as_secs_f32() * bpm / 60.0) as u32)
}

/// The emote playing (actions such as opening a chest are not emotes).
pub fn playing() -> Option<&'static str> {
    playing_since().map(|(id, _)| id)
}

fn finished(model: &Model, seconds: f32) -> bool {
    model.clips.get("emote").is_none_or(|clip| {
        !clip.looping && clip.loop_from.is_none() && seconds > clip.length + FADE_OUT
    })
}

const FADE_IN: f32 = 0.15;
const FADE_OUT: f32 = 0.25;

/// A Catmull-Rom sample of `keys` at `t`, wrapping when the clip loops.
fn sample(keys: &[Key], t: f32, length: f32, looping: bool) -> Option<[f32; 3]> {
    let (first, last) = (keys.first()?, keys.last()?);
    if keys.len() == 1 || t <= first.0 && !looping {
        return Some(first.1);
    }
    if t >= last.0 && !looping {
        return Some(last.1);
    }
    let n = keys.len();
    // The segment containing t; with a loop, the last key joins the first
    // over the gap to `length`.
    let i = keys.iter().rposition(|k| k.0 <= t).unwrap_or(n - 1);
    let j = if i + 1 < n {
        i + 1
    } else if looping {
        0
    } else {
        i
    };
    let (t0, t1) = (
        keys[i].0,
        if j > i { keys[j].0 } else { keys[j].0 + length },
    );
    let span = (t1 - t0).max(1e-4);
    let u = ((if t < t0 { t + length } else { t } - t0) / span).clamp(0.0, 1.0);
    let at = |k: isize| {
        let index = if looping {
            (i as isize + k).rem_euclid(n as isize) as usize
        } else {
            (i as isize + k).clamp(0, n as isize - 1) as usize
        };
        Vec3::from(keys[index].1)
    };
    let (p0, p1, p2, p3) = (at(-1), at(0), at(1), at(2));
    let (u2, u3) = (u * u, u * u * u);
    let v = 0.5
        * ((2.0 * p1)
            + (-p0 + p2) * u
            + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * u2
            + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * u3);
    Some(v.to_array())
}

/// A clip's rotation (degrees) and position (pixels) for one track at `t`.
fn pose(clip: &Clip, name: &str, t: f32) -> Option<([f32; 3], [f32; 3])> {
    let track = clip.tracks.get(name)?;
    let t = if clip.looping {
        t.rem_euclid(clip.length.max(1e-3))
    } else {
        t
    };
    let rotation = sample(&track.rotation, t, clip.length, clip.looping).unwrap_or([0.0; 3]);
    let position = sample(&track.position, t, clip.length, clip.looping).unwrap_or([0.0; 3]);
    Some((rotation, position))
}

/// An emote's pose of the player's own bones this frame, with its weight
/// (fading in and out).
pub struct EmotePose {
    clip: &'static Clip,
    t: f32,
    pub weight: f32,
    pub props: &'static Model,
}

impl EmotePose {
    /// The emote's rotation for a bone, radians, if it animates it.
    pub fn bone(&self, bone: &str) -> Option<[f32; 3]> {
        pose(self.clip, bone, self.t).map(|(r, _)| r.map(f32::to_radians))
    }

    /// A limb's bend (`<bone>_bend` tracks: degrees of bend, and the bend
    /// axis in degrees round from +X), in radians.
    pub fn bend(&self, track: &str) -> Option<(f32, f32)> {
        pose(self.clip, track, self.t).map(|(r, _)| (r[0].to_radians(), r[1].to_radians()))
    }

    /// The whole body's offset (pixels) and rotation (radians).
    pub fn root(&self) -> Option<([f32; 3], [f32; 3])> {
        pose(self.clip, "root", self.t).map(|(r, p)| (p, r.map(f32::to_radians)))
    }
}

/// The emote `uuid` is doing this frame: the local player's, or another
/// Bob player's (Crowd Sync).
pub fn emote_for(uuid: u128) -> Option<EmotePose> {
    let own = own().read().ok()?;
    if uuid == 0 {
        return None;
    }
    let (model, start) = if own.uuid == uuid {
        own.emote?
    } else if own.hide_others {
        return None;
    } else {
        *own.others.get(&uuid)?
    };
    let clip = model.clips.get("emote")?;
    if own.uuid != uuid && finished(model, start.elapsed().as_secs_f32()) {
        return None;
    }
    let t = start.elapsed().as_secs_f32();
    let fade_in = (t / FADE_IN).min(1.0);
    let fade_out = if clip.looping || clip.loop_from.is_some() {
        1.0
    } else {
        ((clip.length + FADE_OUT - t) / FADE_OUT).clamp(0.0, 1.0)
    };
    let ease = |x: f32| x * x * (3.0 - 2.0 * x);
    Some(EmotePose {
        clip,
        t: clip.at(t).min(clip.length),
        weight: ease(fade_in.min(fade_out)),
        props: model,
    })
}

/// The player's bone matrices this frame, from `models::player`.
pub struct Bones {
    pub root: Mat4,
    pub head: Mat4,
    pub body: Mat4,
    pub right_arm: Mat4,
    pub left_arm: Mat4,
    pub right_leg: Mat4,
    pub left_leg: Mat4,
}

impl Bones {
    fn get(&self, bone: Bone) -> Mat4 {
        match bone {
            Bone::Root => self.root,
            Bone::Head => self.head,
            Bone::Body => self.body,
            Bone::RightArm => self.right_arm,
            Bone::LeftArm => self.left_arm,
            Bone::RightLeg => self.right_leg,
            Bone::LeftLeg => self.left_leg,
        }
    }
}

/// What drives the idle and move clips.
pub struct Motion {
    /// Seconds, for looping idle clips.
    pub seconds: f32,
    /// Walking speed 0..1 (`limbSwingAmount`).
    pub walk: f32,
    /// The player is sneaking.
    pub sneaking: bool,
    /// Blocks a tick: across the ground, and up (negative falling).
    pub speed: f32,
    pub rise: f32,
    /// Body turn, degrees a tick (positive turning right).
    pub turn: f32,
}

/// Living cosmetics: a halo that leans back as you run, swings into turns
/// and floats up as you fall; wings that flare open in the air and tuck
/// back at a sprint. Eased every frame so the 20-a-second ticks never show.
#[derive(Clone, Copy, Default)]
struct React {
    speed: f32,
    rise: f32,
    turn: f32,
    at: Option<std::time::Instant>,
}

fn react(motion: &Motion) -> React {
    use std::sync::{LazyLock, Mutex};
    static STATE: LazyLock<Mutex<React>> = LazyLock::new(|| Mutex::new(React::default()));
    let Ok(mut s) = STATE.lock() else {
        return React::default();
    };
    let now = std::time::Instant::now();
    let dt =
        s.at.map_or(0.0, |at| now.duration_since(at).as_secs_f32().min(0.1));
    s.at = Some(now);
    let k = 1.0 - (-dt * 9.0).exp();
    s.speed += (motion.speed - s.speed) * k;
    s.rise += (motion.rise - s.rise) * k;
    s.turn += (motion.turn - s.turn) * k;
    *s
}

/// Degrees (rotation) and pixels (offset) a living part adds this frame.
fn alive(slot: Slot, name: &str, r: React) -> ([f32; 3], [f32; 3]) {
    let air = (r.rise.abs() * 8.0).clamp(0.0, 1.0);
    let run = (r.speed * 3.5).clamp(0.0, 1.0);
    if slot == Slot::Hat && name == "halo" {
        return (
            [
                -run * 14.0 + r.rise * 30.0,
                0.0,
                (r.turn * 0.6).clamp(-18.0, 18.0),
            ],
            [0.0, (-r.rise * 6.0).clamp(-1.5, 1.5), 0.0],
        );
    }
    if slot == Slot::Back && name.starts_with("wing") {
        let side = if name.starts_with("wing_r") {
            1.0
        } else {
            -1.0
        };
        // Open in the air, swept back at a sprint.
        return (
            [0.0, side * (air * 34.0 - run * 10.0), side * air * 22.0],
            [0.0; 3],
        );
    }
    ([0.0; 3], [0.0; 3])
}

/// A part's box in `models::add`'s terms.
pub struct Emit {
    pub matrix: Mat4,
    /// With the texture frame's UV shift applied.
    pub cube: Cube,
    pub layer: u32,
    pub glow: bool,
}

/// Every cube the local player's cosmetics and emote props draw this frame,
/// or nothing for anyone else.
pub fn worn(
    uuid: u128,
    bones: &Bones,
    motion: &Motion,
    layer: &dyn Fn(&str) -> Option<u32>,
    emote: Option<&EmotePose>,
) -> Vec<Emit> {
    let Ok(own) = own().read() else {
        return Vec::new();
    };
    let Some((loadout, _)) = own.wearing(uuid) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for model in loadout.worn() {
        // Capes fold back further while sneaking, as vanilla's does.
        let idle = model.clips.get("idle");
        let walk = model.clips.get("move");
        let tuck = if model.slot == Slot::Cape && motion.sneaking {
            -25.0
        } else {
            0.0
        };
        let sway = |name: &str| -> ([f32; 3], [f32; 3]) {
            let a = idle.and_then(|c| pose(c, name, motion.seconds));
            let b = walk.and_then(|c| pose(c, name, motion.seconds));
            match (a, b) {
                (Some((ra, pa)), Some((rb, pb))) => {
                    let w = motion.walk.clamp(0.0, 1.0);
                    (lerp3(ra, rb, w), lerp3(pa, pb, w))
                }
                (Some(x), None) | (None, Some(x)) => x,
                (None, None) => ([0.0; 3], [0.0; 3]),
            }
        };
        let living = react(motion);
        let parts = |name: &str| -> ([f32; 3], [f32; 3]) {
            let (r, p) = sway(name);
            let (dr, dp) = alive(model.slot, name, living);
            (
                if name == "cape" {
                    [r[0] + tuck, r[1], r[2]]
                } else {
                    [r[0] + dr[0], r[1] + dr[1], r[2] + dr[2]]
                },
                [p[0] + dp[0], p[1] + dp[1], p[2] + dp[2]],
            )
        };
        let show = Show {
            beat: own.beat,
            clip: None,
            shift: model.frame_shift(motion.seconds),
        };
        emit_model(model, bones, &parts, &show, layer, &mut out);
    }
    if let Some(emote) = emote {
        let model = emote.props;
        let parts = |name: &str| pose(emote.clip, name, emote.t).unwrap_or(([0.0; 3], [0.0; 3]));
        let show = Show {
            beat: own.beat,
            clip: Some("emote"),
            shift: [0.0; 2],
        };
        emit_model(model, bones, &parts, &show, layer, &mut out);
    }
    out
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// How a model shows this frame: the beat, the clip whose props are out,
/// and the texture frame's UV shift.
#[derive(Clone, Copy)]
struct Show<'a> {
    beat: f32,
    clip: Option<&'a str>,
    shift: [f32; 2],
}

fn emit_model(
    model: &Model,
    bones: &Bones,
    animate: &dyn Fn(&str) -> ([f32; 3], [f32; 3]),
    show: &Show<'_>,
    layer: &dyn Fn(&str) -> Option<u32>,
    out: &mut Vec<Emit>,
) {
    let Show { beat, clip, shift } = *show;
    let Some(layer) = model.texture.as_deref().and_then(layer) else {
        return;
    };
    let mut placed: HashMap<&str, Mat4> = HashMap::new();
    // Parents come before children in the file.
    for part in &model.parts {
        if part
            .only_in
            .as_deref()
            .is_some_and(|only| Some(only) != clip)
        {
            continue;
        }
        let parent = match &part.parent {
            Some(name) => match placed.get(name.as_str()) {
                Some(&m) => m,
                None => continue,
            },
            None => bones.get(part.attach),
        };
        let (rotation, offset) = animate(&part.name);
        let r = [0, 1, 2].map(|i| (part.rotation[i] + rotation[i]).to_radians());
        let pulse = if part.pulse { 1.0 + 0.12 * beat } else { 1.0 };
        // `parent` is in model pixels (the bone matrices carry 1/16).
        let matrix = parent
            * Mat4::from_translation(Vec3::from(part.pivot) + Vec3::from(offset))
            * Mat4::from_rotation_z(r[2])
            * Mat4::from_rotation_y(r[1])
            * Mat4::from_rotation_x(r[0])
            * Mat4::from_scale(Vec3::splat(part.scale * pulse));
        placed.insert(part.name.as_str(), matrix);
        for &cube in &part.cubes {
            let mut cube = cube;
            cube.uv = [cube.uv[0] + shift[0], cube.uv[1] + shift[1]];
            out.push(Emit {
                matrix,
                cube,
                layer,
                glow: part.glow,
            });
        }
    }
}

/// The emote the wheel points at on `page`, from the mouse travel since it
/// opened.
pub fn wheel_pick(aim: [f64; 2], page: usize) -> Option<&'static str> {
    let emotes: Vec<&Model> = in_slot(Slot::Emote).collect();
    crate::radial::pick_paged(aim, emotes.len(), page).map(|i| emotes[i].id.as_str())
}

/// The emote wheel over the game: eight pictograms a page.
pub fn draw_wheel(canvas: &mut crate::ui::Canvas<'_>, aim: [f64; 2], page: usize) {
    let choices: Vec<crate::radial::Choice<'_>> = in_slot(Slot::Emote)
        .map(|m| crate::radial::Choice {
            name: m.name.as_str(),
            icon: crate::art::ui_icon(&m.id),
        })
        .collect();
    crate::radial::draw(canvas, aim, &choices, page, "Emotes");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halo_leans_into_running_and_wings_open_in_the_air() {
        let still = React::default();
        assert_eq!(alive(Slot::Hat, "halo", still), ([0.0; 3], [0.0; 3]));
        let running = React {
            speed: 0.28,
            ..React::default()
        };
        assert!(alive(Slot::Hat, "halo", running).0[0] < -10.0);
        let falling = React {
            rise: -0.4,
            ..React::default()
        };
        let (right, _) = alive(Slot::Back, "wing_r", falling);
        let (left, _) = alive(Slot::Back, "wing_l", falling);
        assert!(right[1] > 20.0 && left[1] < -20.0, "{right:?} {left:?}");
        // Other parts and slots never move.
        assert_eq!(alive(Slot::Back, "cape", falling), ([0.0; 3], [0.0; 3]));
    }

    #[test]
    fn every_cosmetic_parses_and_has_its_texture() {
        assert_eq!(models().len(), FILES.len(), "a cosmetic failed to parse");
        for model in models() {
            if let Some(texture) = &model.texture {
                assert!(
                    TEXTURES.iter().any(|(name, _)| name == texture),
                    "{} names a missing texture {texture}",
                    model.id
                );
            }
            for part in &model.parts {
                if let Some(parent) = &part.parent {
                    let index = model.parts.iter().position(|p| &p.name == parent);
                    let own = model.parts.iter().position(|p| p.name == part.name);
                    assert!(index < own, "{}: {} before its parent", model.id, part.name);
                }
            }
            if model.slot == Slot::Emote {
                assert!(
                    model.clips.contains_key("emote"),
                    "{} has no emote",
                    model.id
                );
            }
            for (name, clip) in &model.clips {
                assert!(clip.length > 0.0, "{}:{name} has no length", model.id);
                for track in clip.tracks.values() {
                    for keys in [&track.rotation, &track.position] {
                        assert!(
                            keys.windows(2).all(|w| w[0].0 < w[1].0),
                            "{}:{name} keys out of order",
                            model.id
                        );
                        assert!(keys.iter().all(|k| k.0 <= clip.length + 1e-3));
                    }
                }
            }
        }
    }

    #[test]
    fn crowd_sync_joins_a_nearby_dance_on_its_beat() {
        use std::time::Duration;
        let dances: Vec<&'static Model> = models()
            .iter()
            .filter(|m| m.slot == Slot::Emote && m.clips["emote"].bpm.is_some())
            .collect();
        let first = dances[0];
        let now = Instant::now() + Duration::from_secs(60);
        let theirs = now - Duration::from_millis(2300);
        let mut own = Own::default();
        // Nobody dancing: start now.
        assert_eq!(crowd_start(&own, first, now), now);
        // The same dance: join it at the same moment.
        own.others.insert(7, (first, theirs));
        assert_eq!(crowd_start(&own, first, now), theirs);
        // Another dance at the same tempo: its beats line up.
        let bpm = first.clips["emote"].bpm.unwrap_or(120.0);
        if let Some(other) = dances
            .iter()
            .find(|m| m.id != first.id && (m.clips["emote"].bpm.unwrap_or(0.0) - bpm).abs() < 1.0)
        {
            let start = crowd_start(&own, other, now);
            let beat = 60.0 / other.clips["emote"].bpm.unwrap_or(120.0);
            let mine = now.duration_since(start).as_secs_f32() / beat;
            let ours = now.duration_since(theirs).as_secs_f32() / beat;
            assert!(((mine - ours).fract().abs()).min(1.0 - (mine - ours).fract().abs()) < 0.02);
        }
        // A remote dance shows on that player only.
        own.uuid = 1;
        assert!(own.others.contains_key(&7) && !own.others.contains_key(&1));
    }

    #[test]
    fn emotes_with_a_loop_start_play_on_until_stopped() {
        let clip = Clip {
            length: 4.0,
            looping: false,
            tracks: HashMap::new(),
            loop_from: Some(1.0),
            bpm: None,
        };
        assert_eq!(clip.at(3.0), 3.0);
        assert!((clip.at(4.5) - 1.5).abs() < 1e-4);
        assert!((clip.at(10.0) - 1.0).abs() < 1e-4);
        // Every emote now loops or holds a loop: none ends on its own.
        for model in models().iter().filter(|m| m.slot == Slot::Emote) {
            let clip = &model.clips["emote"];
            assert!(clip.looping || clip.loop_from.is_some(), "{}", model.id);
            assert!(!finished(model, 60.0), "{}", model.id);
        }
    }

    #[test]
    fn samples_hit_their_keys_and_loop_smoothly() {
        let keys = [(0.0, [0.0; 3]), (1.0, [10.0, 0.0, 0.0]), (2.0, [0.0; 3])];
        assert_eq!(sample(&keys, 1.0, 2.0, true), Some([10.0, 0.0, 0.0]));
        let end = sample(&keys, 1.999, 2.0, true).unwrap()[0];
        let start = sample(&keys, 0.001, 2.0, true).unwrap()[0];
        assert!((end - start).abs() < 0.2, "{end} vs {start}");
        // Held at the ends when not looping.
        assert_eq!(sample(&keys, 5.0, 2.0, false), Some([0.0; 3]));
    }

    #[test]
    fn worn_choices_round_trip_through_the_service_by_id() {
        let mut choices = Choices::default();
        choices.values[..5].copy_from_slice(&[2, 1, 3, 2, 4]);
        let wear = wear_json(&choices);
        assert_eq!(wear["hat"], in_slot(Slot::Hat).nth(1).unwrap().id.as_str());
        let remote = remote_from_json(&wear);
        assert_eq!(remote.loadout, choices.loadout());
        assert_eq!(remote.frame, 4);
        // Ids this build lacks, and bad frames, wear nothing.
        let odd = remote_from_json(&serde_json::json!({"hat": "nope", "frame": 99}));
        assert_eq!(odd, Remote::default());
    }

    #[test]
    fn every_cosmetic_and_emote_has_its_supplied_icon() {
        // Actions (opening a chest) are never shown, so carry no icon.
        for model in models().iter().filter(|m| m.slot != Slot::Action) {
            assert!(crate::art::ui_icon(&model.id).is_some(), "{}", model.id);
        }
        for slot in ["hat", "back", "cape", "pet", "emote", "frame", "hologram"] {
            assert!(crate::art::ui_icon(&format!("slot_{slot}")).is_some());
        }
    }

    #[test]
    fn textures_fit_a_layer() {
        for (name, png) in TEXTURES {
            let image = image::load_from_memory(png).unwrap();
            assert!(image.width() <= 128 && image.height() <= 128, "{name}");
        }
    }
}
