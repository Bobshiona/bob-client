//! Bob's emote music: original loops, one per dance, each a whole number of
//! the dance's own loops at its tempo (tools/emotes/music.py writes them to
//! `music/<id>.ogg`). Played only for the local player while emoting, at the
//! Music volume, when Emote Music is on.

macro_rules! tracks {
    ($($id:literal),* $(,)?) => {
        &[$(($id, include_bytes!(concat!("../music/", $id, ".ogg")) as &[u8])),*]
    };
}

const TRACKS: &[(&str, &[u8])] = tracks![];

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
