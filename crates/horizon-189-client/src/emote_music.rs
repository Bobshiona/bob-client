//! Bob's emote music: original loops, one per dance, each a whole number of
//! the dance's own loops at its tempo (tools/emotes/music.py writes them to
//! `music/<id>.ogg`). Played only for the local player while emoting, at the
//! Music volume, when Emote Music is on.

macro_rules! tracks {
    ($($id:literal),* $(,)?) => {
        &[$(($id, include_bytes!(concat!("../music/", $id, ".ogg")) as &[u8])),*]
    };
}

const TRACKS: &[(&str, &[u8])] = tracks![
    "emote_apple",
    "emote_call_back",
    "emote_chip_spin",
    "emote_classy",
    "emote_doja_groove",
    "emote_floss",
    "emote_gangsta_walk",
    "emote_gnarly",
    "emote_griddy",
    "emote_habibi_step",
    "emote_hit_the_quan",
    "emote_hootie_frutti",
    "emote_hot_to_go",
    "emote_jingle_funk",
    "emote_lottery",
    "emote_maps",
    "emote_milly_rock",
    "emote_motion_party",
    "emote_nae_nae",
    "emote_orange_swing",
    "emote_passinho",
    "emote_piano_groove",
    "emote_running_man",
    "emote_shake_dat",
    "emote_shmoney",
    "emote_shoot",
    "emote_skibidi",
    "emote_slide_right",
    "emote_sturdy",
    "emote_superman_that",
    "emote_take_l",
    "emote_twerk",
    "emote_wednesday",
    "emote_woah",
];

/// The music for emote `id`, if it has any.
pub fn get(id: &str) -> Option<&'static [u8]> {
    TRACKS
        .iter()
        .find(|(name, _)| *name == id)
        .map(|(_, bytes)| *bytes)
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_track_names_a_known_emote_and_decodes_as_ogg() {
        for (id, bytes) in super::TRACKS {
            assert!(
                crate::cosmetics::by_id(id).is_some(),
                "{id} has music but no emote"
            );
            assert!(bytes.starts_with(b"OggS"), "{id} is not an OGG file");
        }
    }
}
