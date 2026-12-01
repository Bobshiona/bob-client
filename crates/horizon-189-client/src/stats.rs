//! The General statistics: `StatList`'s general stats in registration order
//! and `StatBase`'s formatters, for the Statistics screen.

/// How a statistic's value reads (`IStatType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `simpleStatType`: the integer with US grouping.
    Simple,
    /// `timeStatType`: ticks as years, days, hours, minutes or seconds.
    Time,
    /// `distanceStatType`: centimetres as km, m or cm.
    Distance,
    /// `field_111202_k`: tenths (damage in half hearts).
    Tenths,
}

use Kind::{Distance as D, Simple as S, Tenths as T, Time as M};

/// `StatList`'s general statistics in order: id, translation key, kind.
pub const GENERAL: [(&str, &str, Kind); 48] = [
    ("stat.leaveGame", "stat.leaveGame", S),
    ("stat.playOneMinute", "stat.playOneMinute", M),
    ("stat.timeSinceDeath", "stat.timeSinceDeath", M),
    ("stat.walkOneCm", "stat.walkOneCm", D),
    ("stat.crouchOneCm", "stat.crouchOneCm", D),
    ("stat.sprintOneCm", "stat.sprintOneCm", D),
    ("stat.swimOneCm", "stat.swimOneCm", D),
    ("stat.fallOneCm", "stat.fallOneCm", D),
    ("stat.climbOneCm", "stat.climbOneCm", D),
    ("stat.flyOneCm", "stat.flyOneCm", D),
    ("stat.diveOneCm", "stat.diveOneCm", D),
    ("stat.minecartOneCm", "stat.minecartOneCm", D),
    ("stat.boatOneCm", "stat.boatOneCm", D),
    ("stat.pigOneCm", "stat.pigOneCm", D),
    ("stat.horseOneCm", "stat.horseOneCm", D),
    ("stat.jump", "stat.jump", S),
    ("stat.drop", "stat.drop", S),
    ("stat.damageDealt", "stat.damageDealt", T),
    ("stat.damageTaken", "stat.damageTaken", T),
    ("stat.deaths", "stat.deaths", S),
    ("stat.mobKills", "stat.mobKills", S),
    ("stat.animalsBred", "stat.animalsBred", S),
    ("stat.playerKills", "stat.playerKills", S),
    ("stat.fishCaught", "stat.fishCaught", S),
    ("stat.junkFished", "stat.junkFished", S),
    ("stat.treasureFished", "stat.treasureFished", S),
    ("stat.talkedToVillager", "stat.talkedToVillager", S),
    ("stat.tradedWithVillager", "stat.tradedWithVillager", S),
    ("stat.cakeSlicesEaten", "stat.cakeSlicesEaten", S),
    ("stat.cauldronFilled", "stat.cauldronFilled", S),
    ("stat.cauldronUsed", "stat.cauldronUsed", S),
    ("stat.armorCleaned", "stat.armorCleaned", S),
    ("stat.bannerCleaned", "stat.bannerCleaned", S),
    (
        "stat.brewingstandInteraction",
        "stat.brewingstandInteraction",
        S,
    ),
    ("stat.beaconInteraction", "stat.beaconInteraction", S),
    ("stat.dropperInspected", "stat.dropperInspected", S),
    ("stat.hopperInspected", "stat.hopperInspected", S),
    ("stat.dispenserInspected", "stat.dispenserInspected", S),
    ("stat.noteblockPlayed", "stat.noteblockPlayed", S),
    ("stat.noteblockTuned", "stat.noteblockTuned", S),
    ("stat.flowerPotted", "stat.flowerPotted", S),
    (
        "stat.trappedChestTriggered",
        "stat.trappedChestTriggered",
        S,
    ),
    ("stat.enderchestOpened", "stat.enderchestOpened", S),
    ("stat.itemEnchanted", "stat.itemEnchanted", S),
    ("stat.recordPlayed", "stat.recordPlayed", S),
    ("stat.furnaceInteraction", "stat.furnaceInteraction", S),
    (
        "stat.craftingTableInteraction",
        "stat.workbenchInteraction",
        S,
    ),
    ("stat.chestOpened", "stat.chestOpened", S),
];

/// `StatBase.decimalFormat` ("########0.00"): two places, half-even.
fn two_places(value: f64) -> String {
    let scaled = value * 100.0;
    let floor = scaled.floor();
    let fraction = scaled - floor;
    let rounded = if (fraction - 0.5).abs() < 1e-9 {
        if floor % 2.0 == 0.0 {
            floor
        } else {
            floor + 1.0
        }
    } else {
        scaled.round()
    };
    format!("{:.2}", rounded / 100.0)
}

/// Java's `Double.toString` for the plain values the formatters print.
fn java_double(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.1}")
    } else {
        format!("{value}")
    }
}

/// `NumberFormat.getIntegerInstance(Locale.US)`: thousands separated by commas.
fn grouped(value: i32) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    if value < 0 { format!("-{out}") } else { out }
}

/// `IStatType.format` for `kind`.
pub fn format(kind: Kind, value: i32) -> String {
    let v = f64::from(value);
    match kind {
        Kind::Simple => grouped(value),
        Kind::Time => {
            let seconds = v / 20.0;
            let minutes = seconds / 60.0;
            let hours = minutes / 60.0;
            let days = hours / 24.0;
            let years = days / 365.0;
            if years > 0.5 {
                format!("{} y", two_places(years))
            } else if days > 0.5 {
                format!("{} d", two_places(days))
            } else if hours > 0.5 {
                format!("{} h", two_places(hours))
            } else if minutes > 0.5 {
                format!("{} m", two_places(minutes))
            } else {
                format!("{} s", java_double(seconds))
            }
        }
        Kind::Distance => {
            let metres = v / 100.0;
            let km = metres / 1000.0;
            if km > 0.5 {
                format!("{} km", two_places(km))
            } else if metres > 0.5 {
                format!("{} m", two_places(metres))
            } else {
                format!("{value} cm")
            }
        }
        Kind::Tenths => two_places(v * 0.1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_follow_stat_base() {
        assert_eq!(format(Kind::Simple, 1_234_567), "1,234,567");
        assert_eq!(format(Kind::Simple, 0), "0");
        assert_eq!(format(Kind::Simple, -1_000), "-1,000");
        // Ticks: 30 s, then minutes past half a minute, hours, days.
        assert_eq!(format(Kind::Time, 600), "30.0 s");
        assert_eq!(format(Kind::Time, 210), "10.5 s");
        assert_eq!(format(Kind::Time, 1_200), "1.00 m");
        assert_eq!(format(Kind::Time, 72_000), "1.00 h");
        assert_eq!(format(Kind::Time, 20 * 60 * 60 * 36), "1.50 d");
        // Centimetres: whole cm, then metres, then kilometres.
        assert_eq!(format(Kind::Distance, 40), "40 cm");
        assert_eq!(format(Kind::Distance, 12_345), "123.45 m");
        assert_eq!(format(Kind::Distance, 250_000), "2.50 km");
        // Tenths: 7 half hearts of damage dealt reads 0.70.
        assert_eq!(format(Kind::Tenths, 7), "0.70");
        assert_eq!(two_places(0.125), "0.12");
        assert_eq!(two_places(0.135), "0.14");
        // Ids are unique; only the crafting table's name key differs.
        let ids: Vec<_> = GENERAL.iter().map(|(id, _, _)| *id).collect();
        for (i, id) in ids.iter().enumerate() {
            assert!(!ids[i + 1..].contains(id));
        }
        let renamed: Vec<_> = GENERAL.iter().filter(|(id, key, _)| id != key).collect();
        assert_eq!(renamed.len(), 1);
    }
}
