//! S37 Statistics (`S37PacketStatistics`): the server's reply to C16
//! Client Status action 1.
use crate::{invalid, read_string, read_varint};
use std::io::{self, Cursor};

/// The statistic ids (`stat.walkOneCm`, `achievement.openInventory`) and
/// values in packet order. Like `readPacketData`, a VarInt count then each
/// name (at most 32767 units) and its VarInt value.
pub fn decode(fields: &[u8]) -> io::Result<Vec<(String, i32)>> {
    let input = &mut Cursor::new(fields);
    let count = read_varint(input)?;
    // Each entry takes at least two bytes: an empty name and a value.
    if count < 0 || count as u64 * 2 > fields.len() as u64 {
        return Err(invalid("Invalid statistics count"));
    }
    let mut out = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let name = read_string(input, 32767)?;
        let value = read_varint(input)?;
        out.push((name, value));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{write_string, write_varint};

    #[test]
    fn statistics_decode_like_s37_packet_statistics() {
        let mut fields = Vec::new();
        write_varint(&mut fields, 2);
        write_string(&mut fields, "stat.walkOneCm", 32767).unwrap();
        write_varint(&mut fields, 12_345);
        write_string(&mut fields, "stat.deaths", 32767).unwrap();
        write_varint(&mut fields, -1);
        assert_eq!(
            decode(&fields).unwrap(),
            [
                ("stat.walkOneCm".to_owned(), 12_345),
                ("stat.deaths".to_owned(), -1)
            ]
        );
        // An empty reply, a negative count and a count the bytes cannot hold.
        assert!(decode(&[0]).unwrap().is_empty());
        let mut negative = Vec::new();
        write_varint(&mut negative, -1);
        assert!(decode(&negative).is_err());
        assert!(decode(&[100, 0]).is_err());
        // A truncated entry is an error, not a partial list.
        assert!(decode(&fields[..fields.len() - 1]).is_err());
    }
}
