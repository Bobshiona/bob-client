//! `KeyBinding`s the Controls screen remaps: vanilla 1.8.9's keyboard
//! bindings by category, plus this client's Zoom. Mouse buttons keep
//! attack, use and pick block. Keys save by their LWJGL names, as
//! `options.txt` shows them in the Controls list.
use winit::keyboard::KeyCode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bind {
    Forward,
    Left,
    Back,
    Right,
    Jump,
    Sneak,
    Sprint,
    Drop,
    Inventory,
    Hotbar(u8),
    Chat,
    PlayerList,
    Command,
    Screenshot,
    Perspective,
    Zoom,
    Lyrics,
    Emote,
    Freelook,
    Waypoint,
    Marker,
    Quickplay,
    Stopwatch,
    /// Opens the cosmetics locker.
    Cosmetics,
    /// Item Inspect: shows off the held item.
    Inspect,
    /// AutoText's hotkeys, 0 to `mods::AUTO_TEXTS - 1`.
    AutoText(u8),
    EmoteQuickPlay,
}

/// Every binding in the Controls list's order.
pub const ALL: [Bind; 38] = [
    Bind::Forward,
    Bind::Left,
    Bind::Back,
    Bind::Right,
    Bind::Jump,
    Bind::Sneak,
    Bind::Sprint,
    Bind::Drop,
    Bind::Inventory,
    Bind::Hotbar(0),
    Bind::Hotbar(1),
    Bind::Hotbar(2),
    Bind::Hotbar(3),
    Bind::Hotbar(4),
    Bind::Hotbar(5),
    Bind::Hotbar(6),
    Bind::Hotbar(7),
    Bind::Hotbar(8),
    Bind::Chat,
    Bind::PlayerList,
    Bind::Command,
    Bind::Screenshot,
    Bind::Perspective,
    Bind::Zoom,
    Bind::Lyrics,
    Bind::Emote,
    Bind::Freelook,
    Bind::Waypoint,
    Bind::Marker,
    Bind::Quickplay,
    Bind::Stopwatch,
    Bind::Cosmetics,
    Bind::Inspect,
    Bind::AutoText(0),
    Bind::AutoText(1),
    Bind::AutoText(2),
    Bind::AutoText(3),
    Bind::EmoteQuickPlay,
];

pub fn listed() -> &'static [Bind] {
    &ALL
}

impl Bind {
    pub fn index(self) -> usize {
        match self {
            Bind::Forward => 0,
            Bind::Left => 1,
            Bind::Back => 2,
            Bind::Right => 3,
            Bind::Jump => 4,
            Bind::Sneak => 5,
            Bind::Sprint => 6,
            Bind::Drop => 7,
            Bind::Inventory => 8,
            Bind::Hotbar(slot) => 9 + usize::from(slot.min(8)),
            Bind::Chat => 18,
            Bind::PlayerList => 19,
            Bind::Command => 20,
            Bind::Screenshot => 21,
            Bind::Perspective => 22,
            Bind::Zoom => 23,
            Bind::Lyrics => 24,
            Bind::Emote => 25,
            Bind::Freelook => 26,
            Bind::Waypoint => 27,
            Bind::Marker => 28,
            Bind::Quickplay => 29,
            Bind::Stopwatch => 30,
            Bind::Cosmetics => 31,
            Bind::Inspect => 32,
            Bind::AutoText(slot) => 33 + usize::from(slot.min(3)),
            Bind::EmoteQuickPlay => 37,
        }
    }

    /// `KeyBinding.keyDescription`, a translation key (Zoom has none).
    pub fn description(self) -> String {
        match self {
            Bind::Forward => "key.forward".into(),
            Bind::Left => "key.left".into(),
            Bind::Back => "key.back".into(),
            Bind::Right => "key.right".into(),
            Bind::Jump => "key.jump".into(),
            Bind::Sneak => "key.sneak".into(),
            Bind::Sprint => "key.sprint".into(),
            Bind::Drop => "key.drop".into(),
            Bind::Inventory => "key.inventory".into(),
            Bind::Hotbar(slot) => format!("key.hotbar.{}", slot + 1),
            Bind::Chat => "key.chat".into(),
            Bind::PlayerList => "key.playerlist".into(),
            Bind::Command => "key.command".into(),
            Bind::Screenshot => "key.screenshot".into(),
            Bind::Perspective => "key.togglePerspective".into(),
            Bind::Zoom => "Zoom".into(),
            Bind::Lyrics => "Hide Lyrics".into(),
            Bind::Emote => "Emote Library".into(),
            Bind::EmoteQuickPlay => "Quick Play Emote".into(),
            Bind::Freelook => "Freelook".into(),
            Bind::Waypoint => "Add Waypoint".into(),
            Bind::Marker => "Place Marker".into(),
            Bind::Quickplay => "Quickplay".into(),
            Bind::Stopwatch => "Stopwatch".into(),
            Bind::Cosmetics => "Cosmetics".into(),
            Bind::Inspect => "Item Inspect".into(),
            Bind::AutoText(slot) => format!("AutoText {}", slot + 1),
        }
    }

    /// `KeyBinding.keyCategory`.
    pub fn category(self) -> &'static str {
        match self {
            Bind::Forward
            | Bind::Left
            | Bind::Back
            | Bind::Right
            | Bind::Jump
            | Bind::Sneak
            | Bind::Sprint => "key.categories.movement",
            Bind::Drop | Bind::Inventory | Bind::Hotbar(_) => "key.categories.inventory",
            Bind::Chat | Bind::PlayerList | Bind::Command => "key.categories.multiplayer",
            Bind::Screenshot | Bind::Perspective => "key.categories.misc",
            Bind::Zoom
            | Bind::Lyrics
            | Bind::Emote
            | Bind::EmoteQuickPlay
            | Bind::Freelook
            | Bind::Waypoint
            | Bind::Marker
            | Bind::Quickplay
            | Bind::Stopwatch
            | Bind::Cosmetics
            | Bind::Inspect
            | Bind::AutoText(_) => "Bob Client",
        }
    }

    /// `GameSettings`' default key.
    pub fn default_key(self) -> KeyCode {
        match self {
            Bind::Forward => KeyCode::KeyW,
            Bind::Left => KeyCode::KeyA,
            Bind::Back => KeyCode::KeyS,
            Bind::Right => KeyCode::KeyD,
            Bind::Jump => KeyCode::Space,
            Bind::Sneak => KeyCode::ShiftLeft,
            Bind::Sprint => KeyCode::ControlLeft,
            Bind::Drop => KeyCode::KeyQ,
            Bind::Inventory => KeyCode::KeyE,
            Bind::Hotbar(slot) => DIGITS[usize::from(slot.min(8))],
            Bind::Chat => KeyCode::KeyT,
            Bind::PlayerList => KeyCode::Tab,
            Bind::Command => KeyCode::Slash,
            Bind::Screenshot => KeyCode::F2,
            Bind::Perspective => KeyCode::F5,
            Bind::Zoom => KeyCode::KeyC,
            Bind::Lyrics => KeyCode::KeyL,
            Bind::Emote => KeyCode::KeyB,
            Bind::EmoteQuickPlay => KeyCode::KeyU,
            Bind::Freelook => KeyCode::KeyV,
            Bind::Waypoint => KeyCode::KeyN,
            Bind::Marker => KeyCode::KeyZ,
            Bind::Quickplay => KeyCode::KeyM,
            Bind::Stopwatch => KeyCode::KeyH,
            Bind::Cosmetics => KeyCode::KeyJ,
            Bind::Inspect => KeyCode::KeyR,
            Bind::AutoText(slot) => {
                [KeyCode::F6, KeyCode::F7, KeyCode::F9, KeyCode::F10][usize::from(slot.min(3))]
            }
        }
    }
}

const DIGITS: [KeyCode; 9] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];

/// Keys a binding may take and their LWJGL names.
const NAMES: &[(KeyCode, &str)] = &[
    (KeyCode::KeyA, "A"),
    (KeyCode::KeyB, "B"),
    (KeyCode::KeyC, "C"),
    (KeyCode::KeyD, "D"),
    (KeyCode::KeyE, "E"),
    (KeyCode::KeyF, "F"),
    (KeyCode::KeyG, "G"),
    (KeyCode::KeyH, "H"),
    (KeyCode::KeyI, "I"),
    (KeyCode::KeyJ, "J"),
    (KeyCode::KeyK, "K"),
    (KeyCode::KeyL, "L"),
    (KeyCode::KeyM, "M"),
    (KeyCode::KeyN, "N"),
    (KeyCode::KeyO, "O"),
    (KeyCode::KeyP, "P"),
    (KeyCode::KeyQ, "Q"),
    (KeyCode::KeyR, "R"),
    (KeyCode::KeyS, "S"),
    (KeyCode::KeyT, "T"),
    (KeyCode::KeyU, "U"),
    (KeyCode::KeyV, "V"),
    (KeyCode::KeyW, "W"),
    (KeyCode::KeyX, "X"),
    (KeyCode::KeyY, "Y"),
    (KeyCode::KeyZ, "Z"),
    (KeyCode::Digit0, "0"),
    (KeyCode::Digit1, "1"),
    (KeyCode::Digit2, "2"),
    (KeyCode::Digit3, "3"),
    (KeyCode::Digit4, "4"),
    (KeyCode::Digit5, "5"),
    (KeyCode::Digit6, "6"),
    (KeyCode::Digit7, "7"),
    (KeyCode::Digit8, "8"),
    (KeyCode::Digit9, "9"),
    (KeyCode::F1, "F1"),
    (KeyCode::F2, "F2"),
    (KeyCode::F3, "F3"),
    (KeyCode::F4, "F4"),
    (KeyCode::F5, "F5"),
    (KeyCode::F6, "F6"),
    (KeyCode::F7, "F7"),
    (KeyCode::F8, "F8"),
    (KeyCode::F9, "F9"),
    (KeyCode::F10, "F10"),
    (KeyCode::F11, "F11"),
    (KeyCode::F12, "F12"),
    (KeyCode::Space, "SPACE"),
    (KeyCode::Tab, "TAB"),
    (KeyCode::CapsLock, "CAPITAL"),
    (KeyCode::ShiftLeft, "LSHIFT"),
    (KeyCode::ShiftRight, "RSHIFT"),
    (KeyCode::ControlLeft, "LCONTROL"),
    (KeyCode::ControlRight, "RCONTROL"),
    (KeyCode::AltLeft, "LMENU"),
    (KeyCode::AltRight, "RMENU"),
    (KeyCode::SuperLeft, "LMETA"),
    (KeyCode::SuperRight, "RMETA"),
    (KeyCode::Backquote, "GRAVE"),
    (KeyCode::Minus, "MINUS"),
    (KeyCode::Equal, "EQUALS"),
    (KeyCode::BracketLeft, "LBRACKET"),
    (KeyCode::BracketRight, "RBRACKET"),
    (KeyCode::Backslash, "BACKSLASH"),
    (KeyCode::Semicolon, "SEMICOLON"),
    (KeyCode::Quote, "APOSTROPHE"),
    (KeyCode::Comma, "COMMA"),
    (KeyCode::Period, "PERIOD"),
    (KeyCode::Slash, "SLASH"),
    (KeyCode::Enter, "RETURN"),
    (KeyCode::Backspace, "BACK"),
    (KeyCode::ArrowUp, "UP"),
    (KeyCode::ArrowDown, "DOWN"),
    (KeyCode::ArrowLeft, "LEFT"),
    (KeyCode::ArrowRight, "RIGHT"),
    (KeyCode::Numpad0, "NUMPAD0"),
    (KeyCode::Numpad1, "NUMPAD1"),
    (KeyCode::Numpad2, "NUMPAD2"),
    (KeyCode::Numpad3, "NUMPAD3"),
    (KeyCode::Numpad4, "NUMPAD4"),
    (KeyCode::Numpad5, "NUMPAD5"),
    (KeyCode::Numpad6, "NUMPAD6"),
    (KeyCode::Numpad7, "NUMPAD7"),
    (KeyCode::Numpad8, "NUMPAD8"),
    (KeyCode::Numpad9, "NUMPAD9"),
];

/// `Keyboard.getKeyName`, or `None` for a key no binding may take.
pub fn name(key: KeyCode) -> Option<&'static str> {
    NAMES.iter().find(|(k, _)| *k == key).map(|(_, name)| *name)
}

pub fn parse(name: &str) -> Option<KeyCode> {
    NAMES.iter().find(|(_, n)| *n == name).map(|(k, _)| *k)
}

/// The bound keys, by `Bind::index`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bindings([KeyCode; ALL.len()]);

impl Default for Bindings {
    fn default() -> Self {
        Self(std::array::from_fn(|i| listed()[i].default_key()))
    }
}

impl Bindings {
    pub fn key(&self, bind: Bind) -> KeyCode {
        self.0[bind.index()]
    }

    pub fn set(&mut self, bind: Bind, key: KeyCode) {
        self.0[bind.index()] = key;
    }

    /// Whether `key` is `bind`'s key.
    pub fn is(&self, bind: Bind, key: KeyCode) -> bool {
        self.key(bind) == key
    }

    /// The hotbar slot `key` selects.
    pub fn hotbar(&self, key: KeyCode) -> Option<u8> {
        (0..9u8).find(|&slot| self.is(Bind::Hotbar(slot), key))
    }

    /// Another binding on the same key (the list shows both red).
    pub fn conflicts(&self, bind: Bind) -> bool {
        let key = self.key(bind);
        listed()
            .iter()
            .any(|&other| other != bind && self.key(other) == key)
    }

    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Name and key pairs for the settings file.
    pub fn to_pairs(self) -> Vec<(String, &'static str)> {
        listed()
            .iter()
            .map(|&bind| (bind.description(), name(self.key(bind)).unwrap_or("NONE")))
            .collect()
    }

    pub fn from_pairs<'a>(pairs: impl Iterator<Item = (&'a str, &'a str)>) -> Self {
        let mut bindings = Self::default();
        for (description, key) in pairs {
            let description = if description == "Emote Wheel" {
                "Emote Library"
            } else {
                description
            };
            if let (Some(&bind), Some(key)) = (
                listed().iter().find(|b| b.description() == description),
                parse(key),
            ) {
                bindings.set(bind, key);
            }
        }
        bindings
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_names_and_round_trip() {
        let mut bindings = Bindings::default();
        assert_eq!(bindings.key(Bind::Forward), KeyCode::KeyW);
        assert_eq!(bindings.key(Bind::Sneak), KeyCode::ShiftLeft);
        assert_eq!(bindings.hotbar(KeyCode::Digit3), Some(2));
        assert_eq!(name(KeyCode::ControlLeft), Some("LCONTROL"));
        assert_eq!(parse("SPACE"), Some(KeyCode::Space));
        assert!(!bindings.conflicts(Bind::Drop));
        bindings.set(Bind::Drop, KeyCode::KeyE);
        assert!(bindings.conflicts(Bind::Drop) && bindings.conflicts(Bind::Inventory));
        bindings.set(Bind::Forward, KeyCode::ArrowUp);
        let pairs = bindings.to_pairs();
        let back = Bindings::from_pairs(pairs.iter().map(|(d, k)| (d.as_str(), *k)));
        assert_eq!(back, bindings);
        assert!(!back.is_default());
        // Unknown names and keys leave the default.
        let odd = Bindings::from_pairs([("key.jump", "NOPE"), ("key.nope", "W")].into_iter());
        assert!(odd.is_default());
    }
}
