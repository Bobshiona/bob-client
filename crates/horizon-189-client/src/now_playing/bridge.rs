//! Read-only, setup-free macOS bridge. Embedded bytes are extracted into a
//! private directory for this process; Drop kills the reader before removal.
use std::path::PathBuf;

#[cfg(target_os = "macos")]
const LIB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/BobMediaRemote.dylib"));
const SCRIPT: &str = r#"use strict; use warnings; use DynaLoader;
$ENV{MEDIAREMOTEADAPTER_OPTION_no_diff} = '';
$ENV{MEDIAREMOTEADAPTER_OPTION_micros} = '';
$ENV{MEDIAREMOTEADAPTER_OPTION_debounce} = '150';
my $handle = DynaLoader::dl_load_file($ARGV[0], 0) or die DynaLoader::dl_error();
my $symbol = DynaLoader::dl_find_symbol($handle, 'adapter_stream_env') or die DynaLoader::dl_error();
my $function = DynaLoader::dl_install_xsub('BobClient::stream', $symbol);
&$function();
"#;

pub struct Bridge {
    dir: PathBuf,
}
impl Bridge {
    #[cfg(target_os = "macos")]
    pub fn prepare() -> Option<Self> {
        use std::io::Write;
        use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("bob-mediaremote-{}-{nonce}", std::process::id()));
        std::fs::DirBuilder::new().mode(0o700).create(&dir).ok()?;
        let bridge = Self { dir };
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(bridge.dir.join("reader.dylib"))
            .ok()?;
        file.write_all(LIB).ok()?;
        Some(bridge)
    }
    #[cfg(not(target_os = "macos"))]
    pub fn prepare() -> Option<Self> {
        None
    }
    pub fn command(&self) -> std::process::Command {
        let mut c = std::process::Command::new("/usr/bin/perl");
        c.args(["-e", SCRIPT]).arg(self.dir.join("reader.dylib"));
        c
    }
}
impl Drop for Bridge {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

pub fn report(line: &str) -> Option<(super::Track, f64, bool, Option<String>)> {
    let v: serde_json::Value = serde_json::from_str(line).ok()?;
    let p = v.get("payload")?;
    let text = |key| {
        p.get(key)
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_owned()
    };
    let title = text("title");
    if title.is_empty() {
        return None;
    }
    let number = |key| {
        p.get(key)
            .and_then(serde_json::Value::as_f64)
            .filter(|v| v.is_finite())
            .unwrap_or(0.0)
    };
    let elapsed = if p.get("elapsedTimeMicros").is_some() {
        number("elapsedTimeMicros") / 1_000_000.0
    } else {
        number("elapsedTime")
    };
    // Adapter timestamp is Unix seconds. Carry position from metadata time,
    // rather than introducing a full polling interval of lyric latency.
    let playing = p
        .get("playing")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs_f64();
    let stamp = number("timestampEpochMicros") / 1_000_000.0;
    let position = elapsed
        + if playing && stamp > 0.0 {
            (now - stamp).clamp(0.0, 10.0)
        } else {
            0.0
        };
    Some((
        super::Track {
            title,
            artist: text("artist"),
            album: text("album"),
            duration: if p.get("durationMicros").is_some() {
                number("durationMicros") / 1_000_000.0
            } else {
                number("duration")
            },
            app: text("bundleIdentifier"),
        },
        position.max(0.0),
        playing,
        p.get("artworkData")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_media_is_none_and_cover_bytes_follow_the_active_track() {
        assert!(report(r#"{"payload":{}}"#).is_none());
        let r=report(r#"{"payload":{"title":"Floating Stone","artist":"Bob Client","elapsedTime":2.5,"playing":false,"artworkData":"YWJj"}}"#).unwrap();
        assert_eq!(r.0.title, "Floating Stone");
        assert_eq!(r.1, 2.5);
        assert!(!r.2);
        assert_eq!(r.3.as_deref(), Some("YWJj"));
    }
}
