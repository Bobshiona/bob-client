//! Waypoints (saved spots per server) and Markers (short pings a Bob
//! teammate sees). Both draw as a beam and a label through walls; the
//! renderer gets them as `Beacon`s.
use serde_json::{Value, json};

/// A saved spot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waypoint {
    /// The address it was made on, as joined (`host[:port]`), lowercase.
    pub server: String,
    pub name: String,
    pub at: [i32; 3],
    /// An index into `COLOURS`.
    pub colour: u8,
}

pub const COLOURS: [[f32; 3]; 6] = [
    [0.33, 0.85, 1.0],
    [1.0, 0.72, 0.25],
    [0.55, 1.0, 0.45],
    [1.0, 0.42, 0.62],
    [0.78, 0.6, 1.0],
    [1.0, 1.0, 0.55],
];

/// At most this many are kept per server.
pub const PER_SERVER: usize = 32;

pub fn parse(value: Option<&Value>) -> Vec<Waypoint> {
    let Some(list) = value.and_then(Value::as_array) else {
        return Vec::new();
    };
    list.iter()
        .filter_map(|w| {
            let at = w.get("at")?.as_array()?;
            let coord = |i: usize| {
                at.get(i)?
                    .as_i64()
                    .filter(|v| v.abs() <= 30_000_000)
                    .map(|v| v as i32)
            };
            Some(Waypoint {
                server: w.get("server")?.as_str()?.chars().take(255).collect(),
                name: crate::mods::clean_text(w.get("name")?.as_str()?)
                    .chars()
                    .take(32)
                    .collect(),
                at: [coord(0)?, coord(1)?, coord(2)?],
                colour: w
                    .get("colour")
                    .and_then(Value::as_u64)
                    .map_or(0, |c| (c as usize % COLOURS.len()) as u8),
            })
        })
        .take(PER_SERVER * 16)
        .collect()
}

pub fn to_json(list: &[Waypoint]) -> Value {
    Value::from(
        list.iter()
            .map(|w| json!({"server": w.server, "name": w.name, "at": w.at, "colour": w.colour}))
            .collect::<Vec<_>>(),
    )
}

/// The key a server's waypoints file under.
pub fn server_key(address: &str) -> String {
    address.trim().to_ascii_lowercase()
}

/// Adds a waypoint at `at`, named by its number on this server.
pub fn add(list: &mut Vec<Waypoint>, server: &str, at: [i32; 3]) -> String {
    let key = server_key(server);
    let here = list.iter().filter(|w| w.server == key).count();
    if here >= PER_SERVER
        && let Some(oldest) = list.iter().position(|w| w.server == key)
    {
        list.remove(oldest);
    }
    let name = format!("Waypoint {}", here + 1);
    list.push(Waypoint {
        server: key,
        name: name.clone(),
        at,
        colour: (here % COLOURS.len()) as u8,
    });
    name
}

/// Removes this server's waypoint nearest `at`, returning its name.
pub fn remove_nearest(list: &mut Vec<Waypoint>, server: &str, at: [f64; 3]) -> Option<String> {
    let key = server_key(server);
    let index = list
        .iter()
        .enumerate()
        .filter(|(_, w)| w.server == key)
        .min_by(|(_, a), (_, b)| distance(a.at, at).total_cmp(&distance(b.at, at)))
        .map(|(i, _)| i)?;
    Some(list.remove(index).name)
}

fn distance(w: [i32; 3], at: [f64; 3]) -> f64 {
    (0..3)
        .map(|a| (f64::from(w[a]) + 0.5 - at[a]).powi(2))
        .sum::<f64>()
        .sqrt()
}

/// Something to draw: a beam up from `at` and a label over it.
#[derive(Clone, Debug, PartialEq)]
pub struct Beacon {
    pub at: [f64; 3],
    pub label: String,
    pub colour: [f32; 3],
    /// 0 to 1: markers fade out at the end of their life.
    pub alpha: f32,
}

/// This server's waypoints as beacons, labelled with their distance.
pub fn beacons(list: &[Waypoint], server: &str, eye: [f64; 3]) -> Vec<Beacon> {
    let key = server_key(server);
    list.iter()
        .filter(|w| w.server == key)
        .map(|w| Beacon {
            at: w.at.map(|v| f64::from(v) + 0.5),
            label: format!("{} ({}m)", w.name, distance(w.at, eye).round() as i64),
            colour: COLOURS[usize::from(w.colour) % COLOURS.len()],
            alpha: 1.0,
        })
        .collect()
}

/// How long a marker shows, in seconds.
pub const MARKER_LIFE: f32 = 12.0;

/// A ping: where, who placed it, and when.
#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    pub at: [i32; 3],
    pub by: String,
    pub placed: std::time::Instant,
}

pub fn marker_beacon(marker: &Marker, eye: [f64; 3], now: std::time::Instant) -> Option<Beacon> {
    let age = now.saturating_duration_since(marker.placed).as_secs_f32();
    (age < MARKER_LIFE).then(|| Beacon {
        at: marker.at.map(|v| f64::from(v) + 0.5),
        label: format!(
            "{} ({}m)",
            marker.by,
            distance(marker.at, eye).round() as i64
        ),
        colour: [1.0, 0.36, 0.3],
        alpha: ((MARKER_LIFE - age) / 2.0).clamp(0.0, 1.0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waypoints_round_trip_per_server() {
        let mut list = Vec::new();
        assert_eq!(
            add(&mut list, "Play.Example.net", [1, 64, -3]),
            "Waypoint 1"
        );
        add(&mut list, "other.net", [0, 0, 0]);
        add(&mut list, "play.example.net", [100, 70, 100]);
        let back = parse(Some(&to_json(&list)));
        assert_eq!(back, list);
        let here = beacons(&list, "play.example.net", [1.5, 64.5, -2.5]);
        assert_eq!(here.len(), 2);
        assert_eq!(here[0].label, "Waypoint 1 (0m)");
        assert_eq!(
            remove_nearest(&mut list, "play.example.net", [99.0, 70.0, 99.0]).as_deref(),
            Some("Waypoint 2")
        );
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn junk_and_overflow_are_bounded() {
        let junk = serde_json::json!([{"server": "a", "name": "x", "at": [1, 2]},
            {"server": "a", "name": "y§c", "at": [1, 2, 99999999999i64]},
            {"server": "a", "name": "ok", "at": [1, 2, 3], "colour": 99}]);
        let parsed = parse(Some(&junk));
        assert_eq!(parsed.len(), 1);
        assert!(usize::from(parsed[0].colour) < COLOURS.len());
        let mut list = Vec::new();
        for i in 0..40 {
            add(&mut list, "s", [i, 0, 0]);
        }
        assert_eq!(list.len(), PER_SERVER);
    }

    #[test]
    fn markers_fade_and_expire() {
        let now = std::time::Instant::now();
        let m = Marker {
            at: [0, 0, 0],
            by: "Bob".into(),
            placed: now,
        };
        assert!(marker_beacon(&m, [0.0; 3], now).is_some());
        let late = now + std::time::Duration::from_secs_f32(MARKER_LIFE - 0.5);
        assert!(marker_beacon(&m, [0.0; 3], late).unwrap().alpha < 0.5);
        let gone = now + std::time::Duration::from_secs_f32(MARKER_LIFE + 0.1);
        assert!(marker_beacon(&m, [0.0; 3], gone).is_none());
    }
}
