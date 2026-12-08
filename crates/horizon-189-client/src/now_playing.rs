//! Now Playing: what this Mac is playing, from any app that reports to the
//! system's Now Playing (Spotify, Music, a browser tab, SoundCloud, a video
//! player), and its synced lyrics.
//!
//! One `osascript` stays open while lyrics are on and prints the system's
//! now-playing item once a second; the position is carried forward between
//! reports, so the game never waits on it. Lyrics come from LRCLIB, then
//! NetEase, and the cover from the iTunes Search API, once per song, on
//! their own thread.
mod bridge;
pub mod covers;
pub mod timing;

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Reads `MRNowPlayingRequest` through the MediaRemote framework, which
/// `osascript` may still load, and prints title, artist, album, duration,
/// elapsed seconds, rate and app, tab-separated, every second.
const SCRIPT: &str = r#"
function run() {
  ObjC.import('Foundation');
  $.NSBundle.bundleWithPath('/System/Library/PrivateFrameworks/MediaRemote.framework/').load;
  const R = $.NSClassFromString('MRNowPlayingRequest');
  const out = $.NSFileHandle.fileHandleWithStandardOutput;
  const clean = (s) => String(s).replace(/[\t\n\r]/g, ' ');
  let previousArt = "";
  let previousTrack = "";
  while (true) {
    let line = 'NONE';
    try {
      const item = R.localNowPlayingItem;
      if (item && !item.isNil()) {
        const info = item.nowPlayingInfo;
        const v = (k) => { const x = info.valueForKey(k); return (x && !x.isNil()) ? clean(x.js) : ''; };
        let app = '';
        try { app = clean(R.localNowPlayingPlayerPath.client.displayName.js); } catch (e) {}
        let art = '';
        try { const d = info.valueForKey('kMRMediaRemoteNowPlayingInfoArtworkData'); if (d && !d.isNil()) art = String(d.base64EncodedStringWithOptions(0).js); } catch (e) {}
        const track = v('kMRMediaRemoteNowPlayingInfoTitle') + v('kMRMediaRemoteNowPlayingInfoAlbum');
        const changedArt = art !== previousArt || track !== previousTrack ? art : '';
        previousTrack = track;
        previousArt = art;
        line = [v('kMRMediaRemoteNowPlayingInfoTitle'), v('kMRMediaRemoteNowPlayingInfoArtist'),
          v('kMRMediaRemoteNowPlayingInfoAlbum'), v('kMRMediaRemoteNowPlayingInfoDuration'),
          item.metadata.calculatedPlaybackPosition, v('kMRMediaRemoteNowPlayingInfoPlaybackRate'),
          app, changedArt].join('\t');
      }
    } catch (e) { line = 'NONE'; }
    out.writeData($(line + '\n').dataUsingEncoding($.NSUTF8StringEncoding));
    delay(1);
  }
}
"#;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub album: String,
    /// Seconds; 0 when the app doesn't say (some browser players).
    pub duration: f64,
    /// The app playing it, as the system names it.
    pub app: String,
}

impl Track {
    pub fn key(&self) -> String {
        format!(
            "{}\u{1}{}\u{1}{}\u{1}{}",
            self.artist.to_lowercase(),
            self.title.to_lowercase(),
            self.album.to_lowercase(),
            self.duration.round()
        )
    }
}

/// One timed lyric line; an empty `text` is an instrumental gap.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Line {
    pub start: f64,
    pub text: String,
    /// The line in Latin letters (NetEase's romanization), or empty.
    pub romanized: String,
    /// Absolute song timestamps; empty means line timing only.
    pub words: Vec<timing::Word>,
    /// Who sings it, from LyricsPlus `element.singer`: 0 unknown, 1 and 2 the
    /// two voices (`v1`, `v2`), 3 together (`v1000` or any group agent).
    #[serde(default)]
    pub singer: u8,
    /// Part of a chorus: LyricsPlus `songParts` names it, or the line repeats
    /// three or more times in a song without part names.
    #[serde(default)]
    pub chorus: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Lyrics {
    Loading,
    Missing,
    Ready(Arc<Vec<Line>>),
}

/// The song's cover, small, and a colour taken from it.
#[derive(Debug)]
pub struct Art {
    /// Names the cover across frames (the UI keeps it by this).
    pub key: u64,
    /// A 64-pixel PNG.
    pub png: Vec<u8>,
    /// 0xRRGGBB, bright enough to read on a dark card.
    pub accent: u32,
    pub variants: covers::Variants,
}

/// The song now, with its position carried forward to this instant.
#[derive(Clone, Debug)]
pub struct Now {
    pub track: Track,
    pub position: f64,
    pub playing: bool,
    pub lyrics: Lyrics,
    pub art: Option<Arc<Art>>,
}

#[derive(Default)]
struct State {
    track: Option<Track>,
    position: f64,
    at: Option<Instant>,
    playing: bool,
    cache: HashMap<String, Lyrics>,
    fetched: HashMap<String, Instant>,
    covers: HashMap<String, Arc<Art>>,
    pending_art: Option<(String, String)>,
    cover_busy: bool,
}

pub struct Player {
    state: Arc<Mutex<State>>,
    child: Arc<Mutex<Option<Child>>>,
    stop: Arc<AtomicBool>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// One report line, or `None` when nothing is playing.
pub fn parse_report(line: &str) -> Option<(Track, f64, bool)> {
    let f: Vec<&str> = line.trim_end_matches(['\r', '\n']).split('\t').collect();
    if f.len() < 7 || f[0].trim().is_empty() {
        return None;
    }
    let num = |s: &str| {
        s.trim()
            .replace(',', ".")
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
    };
    let track = Track {
        title: f[0].trim().to_owned(),
        artist: f[1].trim().to_owned(),
        album: f[2].trim().to_owned(),
        duration: num(f[3]).unwrap_or(0.0).max(0.0),
        app: f[6].trim().to_owned(),
    };
    let position = num(f[4]).unwrap_or(0.0).max(0.0);
    let playing = num(f[5]).is_some_and(|rate| rate > 0.0);
    Some((track, position, playing))
}

impl Player {
    pub fn start() -> Self {
        let state = Arc::new(Mutex::new(State::default()));
        let child = Arc::new(Mutex::new(None));
        let stop = Arc::new(AtomicBool::new(false));
        let (s, c, halt) = (state.clone(), child.clone(), stop.clone());
        let _ = std::thread::Builder::new()
            .name("now-playing".into())
            .spawn(move || watch(&s, &c, &halt));
        Self { state, child, stop }
    }

    /// The song playing now, if any.
    pub fn now(&self) -> Option<Now> {
        let state = lock(&self.state);
        let track = state.track.clone()?;
        let since = state
            .at
            .filter(|_| state.playing)
            .map_or(0.0, |at| at.elapsed().as_secs_f64());
        let mut position = state.position + since;
        if track.duration > 0.0 {
            position = position.min(track.duration);
        }
        let key = track.key();
        let lyrics = state.cache.get(&key).cloned().unwrap_or(Lyrics::Loading);
        let art = state.covers.get(&key).cloned();
        Some(Now {
            track,
            position,
            playing: state.playing,
            lyrics,
            art,
        })
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(mut child) = lock(&self.child).take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn watch(state: &Arc<Mutex<State>>, child: &Mutex<Option<Child>>, stop: &AtomicBool) {
    crate::fight_mode::wait();
    let bridge = bridge::Bridge::prepare();
    let mut last_art: Option<(String, u64)> = None;
    while !stop.load(Ordering::Relaxed) {
        let mut command = bridge.as_ref().map_or_else(
            || {
                let mut c = Command::new("/usr/bin/osascript");
                c.args(["-l", "JavaScript", "-e", SCRIPT]);
                c
            },
            bridge::Bridge::command,
        );
        let spawned = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let Ok(mut process) = spawned else {
            std::thread::sleep(Duration::from_secs(30));
            continue;
        };
        let Some(stdout) = process.stdout.take() else {
            return;
        };
        *lock(child) = Some(process);
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            if stop.load(Ordering::Relaxed) {
                return;
            }
            let (parsed, artwork) = if bridge.is_some() {
                match bridge::report(&line) {
                    Some((t, p, playing, art)) => (Some((t, p, playing)), art),
                    None => (None, None),
                }
            } else {
                (
                    parse_report(&line),
                    line.split('\t').nth(7).map(str::to_owned),
                )
            };
            let cover_key = parsed.as_ref().map(|(t, _, _)| t.key());
            report(state, parsed);
            if let (Some(key), Some(data)) = (cover_key, artwork.as_deref())
                && !data.trim().is_empty()
                && data.len() < 12_000_000
            {
                use std::hash::{Hash, Hasher};
                let mut hash = std::collections::hash_map::DefaultHasher::new();
                data.hash(&mut hash);
                let fingerprint = (key.clone(), hash.finish());
                if last_art.as_ref() == Some(&fingerprint) {
                    continue;
                }
                last_art = Some(fingerprint);
                eprintln!("COVER_MEDIA bytes={}", data.len() * 3 / 4);
                queue_cover(state, key, data.trim().to_owned());
            }
        }
        if let Some(mut process) = lock(child).take() {
            let _ = process.kill();
            let _ = process.wait();
        }
        // The reader died (or was refused): try again later, quietly.
        for _ in 0..20 {
            if stop.load(Ordering::Relaxed) {
                return;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    }
}

/// One cover worker; metadata reports keep flowing while it waits. Newer
/// artwork replaces queued work, rather than building every skipped cover.
fn queue_cover(state: &Arc<Mutex<State>>, key: String, data: String) {
    let mut s = lock(state);
    s.pending_art = Some((key, data));
    if s.cover_busy {
        return;
    }
    s.cover_busy = true;
    let shared = state.clone();
    drop(s);
    let spawned = std::thread::Builder::new()
        .name("cover-preparation".into())
        .spawn(move || {
            use base64::Engine;
            crate::scheduling::apply("cover-preparation", crate::scheduling::Class::Utility);
            loop {
                crate::fight_mode::wait();
                let pending = {
                    let mut s = lock(&shared);
                    match s.pending_art.take() {
                        Some(p) => Some(p),
                        None => {
                            s.cover_busy = false;
                            None
                        }
                    }
                };
                let Some((key, data)) = pending else {
                    return;
                };
                let art = base64::engine::general_purpose::STANDARD
                    .decode(data)
                    .ok()
                    .and_then(|bytes| covers::prepare(&bytes, &key));
                if art.is_none() {
                    eprintln!("COVER_DECODE_FAILED");
                }
                if let Some(art) = art {
                    let mut s = lock(&shared);
                    if s.covers.len() >= 32 {
                        s.covers.clear();
                    }
                    s.covers.insert(key, Arc::new(art));
                }
            }
        });
    if spawned.is_err() {
        lock(state).cover_busy = false;
    }
}

fn report(state: &Arc<Mutex<State>>, report: Option<(Track, f64, bool)>) {
    let mut s = lock(state);
    let Some((track, position, playing)) = report else {
        s.track = None;
        return;
    };
    let key = track.key();
    // Carried-forward time within a third of a second of the report keeps
    // the line timing steady; anything else (a seek, a new song) snaps.
    let predicted =
        s.at.filter(|_| s.playing)
            .map_or(s.position, |at| s.position + at.elapsed().as_secs_f64());
    let same = s.track.as_ref().is_some_and(|t| t.key() == key);
    if !same || playing != s.playing || (predicted - position).abs() > 0.35 {
        s.position = position;
        s.at = Some(Instant::now());
    }
    s.playing = playing;
    let retry = matches!(s.cache.get(&key), Some(Lyrics::Missing))
        && s.fetched
            .get(&key)
            .is_some_and(|t| t.elapsed().as_secs() > 600);
    if !s.cache.contains_key(&key) || retry {
        if s.cache.len() > 64 {
            s.cache.clear();
            s.fetched.clear();
        }
        s.fetched.insert(key.clone(), Instant::now());
        s.cache.insert(key.clone(), Lyrics::Loading);
        let state = state.clone();
        let wanted = track.clone();
        let _ = std::thread::Builder::new()
            .name("lyrics".into())
            .spawn(move || {
                crate::fight_mode::wait();
                let found =
                    timing::fetch(&wanted).map_or(Lyrics::Missing, |l| Lyrics::Ready(Arc::new(l)));
                lock(&state).cache.insert(key.clone(), found);
            });
    }
    if !same {
        // Which player is reporting, for the cover diagnostics (no titles).
        eprintln!("NOW_PLAYING_TRACK app={}", track.app);
        art_fallback(state, track.clone(), track.key());
    }
    s.track = Some(track);
}

/// Players that publish no artwork (Spotify often doesn't through
/// MediaRemote, nor do most browsers): after a short wait for the player's
/// own art, look the song up on the iTunes Search API and use its cover.
/// The player's art still wins if it arrives later.
fn art_fallback(state: &Arc<Mutex<State>>, track: Track, key: String) {
    let state = state.clone();
    let _ = std::thread::Builder::new()
        .name("cover-lookup".into())
        .spawn(move || {
            std::thread::sleep(Duration::from_millis(2500));
            let waiting = |s: &State| {
                !s.covers.contains_key(&key)
                    && s.pending_art.as_ref().is_none_or(|(k, _)| *k != key)
                    && s.track.as_ref().is_some_and(|t| t.key() == key)
            };
            if !waiting(&lock(&state)) {
                return;
            }
            let (title, artist) = search_terms(&track);
            if title.is_empty() {
                return;
            }
            let agent = agent();
            let term = format!("{artist} {title}");
            // Deezer first (its catalogue covers Latin and dancehall well),
            // then the iTunes Search API. Both need no key or account.
            let deezer = get_json(
                agent
                    .get("https://api.deezer.com/search")
                    .query("q", &term)
                    .query("limit", "15"),
            )
            .and_then(|found| pick_deezer(&found, &title, &artist, track.duration));
            let url = deezer.or_else(|| {
                get_json(
                    agent
                        .get("https://itunes.apple.com/search")
                        .query("term", &term)
                        .query("entity", "song")
                        .query("limit", "15"),
                )
                .and_then(|found| pick_cover(&found, &title, &artist, track.duration))
            });
            let Some(url) = url else {
                eprintln!("COVER_LOOKUP_MISS");
                return;
            };
            crate::fight_mode::wait();
            let Ok(response) = agent.get(&url).call() else {
                return;
            };
            let mut bytes = Vec::new();
            if response
                .into_reader()
                .take(8 << 20)
                .read_to_end(&mut bytes)
                .is_err()
            {
                return;
            }
            if !waiting(&lock(&state)) {
                return;
            }
            use base64::Engine;
            eprintln!("COVER_LOOKUP_FOUND bytes={}", bytes.len());
            let data = base64::engine::general_purpose::STANDARD.encode(&bytes);
            queue_cover(&state, key, data);
        });
}

/// Lowercase letters and digits only, for loose title and artist matching.
fn plain(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The best of a search's (title, artist, seconds, cover URL) candidates:
/// it must share the title (or the artist, at the song's length); the
/// artist and a length within six seconds break ties.
fn best_cover(
    candidates: impl Iterator<Item = (String, String, f64, String)>,
    title: &str,
    artist: &str,
    duration: f64,
) -> Option<String> {
    let (want_title, want_artist) = (plain(title), plain(artist));
    // The lead artist alone: "Bad Bunny, Jhayco" matches "Bad Bunny".
    let lead = plain(artist.split([',', '&']).next().unwrap_or(artist));
    candidates
        .filter_map(|(t, a, seconds, url)| {
            let (t, a) = (plain(&t), plain(&a));
            let same_title = !want_title.is_empty()
                && (t == want_title || t.starts_with(&want_title) || want_title.starts_with(&t));
            let same_artist = !lead.is_empty() && (a.contains(&lead) || want_artist.contains(&a));
            let near = duration <= 0.0 || seconds <= 0.0 || (seconds - duration).abs() < 6.0;
            if !(same_title || same_artist && near) || url.is_empty() {
                return None;
            }
            let score = 4 * u8::from(same_title) + 2 * u8::from(same_artist) + u8::from(near);
            Some((score, url))
        })
        .max_by_key(|(score, _)| *score)
        .map(|(_, url)| url)
}

/// Deezer search results' best cover, at 1000 pixels.
pub fn pick_deezer(
    found: &serde_json::Value,
    title: &str,
    artist: &str,
    duration: f64,
) -> Option<String> {
    let text = |v: &serde_json::Value, k: &str| {
        v.get(k)
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_owned()
    };
    best_cover(
        found.get("data")?.as_array()?.iter().map(|r| {
            (
                text(r, "title"),
                r.get("artist").map_or(String::new(), |a| text(a, "name")),
                r.get("duration")
                    .and_then(serde_json::Value::as_f64)
                    .unwrap_or(0.0),
                r.get("album")
                    .map_or(String::new(), |a| text(a, "cover_xl")),
            )
        }),
        title,
        artist,
        duration,
    )
}

/// iTunes Search results' best cover, at 600 pixels.
pub fn pick_cover(
    found: &serde_json::Value,
    title: &str,
    artist: &str,
    duration: f64,
) -> Option<String> {
    let text = |v: &serde_json::Value, k: &str| {
        v.get(k)
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_owned()
    };
    let url = best_cover(
        found.get("results")?.as_array()?.iter().map(|r| {
            (
                text(r, "trackName"),
                text(r, "artistName"),
                r.get("trackTimeMillis")
                    .and_then(serde_json::Value::as_f64)
                    .map_or(0.0, |ms| ms / 1000.0),
                text(r, "artworkUrl100"),
            )
        }),
        title,
        artist,
        duration,
    )?;
    url.rfind("100x100bb")
        .map(|at| format!("{}600x600bb.jpg", &url[..at]))
}

/// A colour from the cover: its pixels averaged, vivid ones counting
/// more, lifted to read on a dark card.
pub fn accent(png_bytes: &[u8]) -> Option<u32> {
    let decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let step = match (info.color_type, info.bit_depth) {
        (png::ColorType::Rgb, png::BitDepth::Eight) => 3,
        (png::ColorType::Rgba, png::BitDepth::Eight) => 4,
        _ => return None,
    };
    let (mut sum, mut weight) = ([0.0f32; 3], 0.0f32);
    for p in buf[..info.buffer_size()].chunks_exact(step) {
        let [r, g, b] = [p[0], p[1], p[2]].map(f32::from);
        let w = r.max(g).max(b) - r.min(g).min(b) + 8.0;
        sum = [sum[0] + r * w, sum[1] + g * w, sum[2] + b * w];
        weight += w;
    }
    let avg = sum.map(|c| c / weight.max(1.0));
    let top = avg[0].max(avg[1]).max(avg[2]).max(1.0);
    let [r, g, b] = avg.map(|c| (c / top * 235.0).max(70.0) as u32);
    Some(r << 16 | g << 8 | b)
}

/// Title and artist to search with. Browser and video players often report
/// "Artist - Title (Official Video)" as the title and a channel as the
/// artist; this pulls the song back out.
pub fn search_terms(track: &Track) -> (String, String) {
    let mut title = strip_extras(&track.title);
    let mut artist = track
        .artist
        .trim_end_matches(" - Topic")
        .trim_end_matches("VEVO")
        .trim()
        .to_owned();
    // Music apps report clean titles; a dash there is part of the name
    // ("Song - Remastered 2011").
    let music_app = ["Spotify", "Music", "Bobify", "TIDAL", "Deezer"].contains(&track.app.as_str());
    if music_app {
        if let Some((song, extra)) = title.split_once(" - ")
            && extra.to_lowercase().contains("remaster")
        {
            title = song.to_owned();
        }
    } else if let Some((left, right)) = title.split_once(" - ").or_else(|| title.split_once(" – "))
    {
        let (left, right) = (left.trim().to_owned(), right.trim().to_owned());
        let channel = artist.is_empty()
            || !left.to_lowercase().contains(&artist.to_lowercase())
                && !artist.to_lowercase().contains(&left.to_lowercase());
        if artist.is_empty() || channel || left.eq_ignore_ascii_case(&artist) {
            artist = left;
            title = right;
        }
    }
    (strip_extras(&title), artist)
}

/// Drops bracketed tags such as "(Official Video)" or "[Lyrics]" and
/// featured artists.
fn strip_extras(text: &str) -> String {
    const TAGS: [&str; 12] = [
        "official",
        "video",
        "audio",
        "lyric",
        "visualizer",
        "music video",
        "hd",
        "4k",
        "mv",
        "remaster",
        "explicit",
        "clean",
    ];
    let mut out = String::new();
    let mut depth = 0;
    let mut group = String::new();
    for c in text.chars() {
        match c {
            '(' | '[' => {
                depth += 1;
                group.clear();
            }
            ')' | ']' if depth > 0 => {
                depth -= 1;
                let lower = group.to_lowercase();
                if !TAGS.iter().any(|t| lower.contains(t))
                    && !lower.starts_with("feat")
                    && !lower.starts_with("ft")
                {
                    out.push_str(&format!("({group})"));
                }
            }
            _ if depth > 0 => group.push(c),
            _ => out.push(c),
        }
    }
    for cut in [" feat. ", " ft. ", " feat ", " ft "] {
        if let Some(at) = out.to_lowercase().find(cut) {
            out.truncate(at);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `[mm:ss.xx]` lines (several stamps may share a line) and `[offset:ms]`.
pub fn parse_lrc(text: &str) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut offset = 0.0;
    for raw in text.lines() {
        let mut rest = raw.trim();
        let mut starts = Vec::new();
        while let Some(stripped) = rest.strip_prefix('[') {
            let Some(end) = stripped.find(']') else { break };
            let tag = &stripped[..end];
            rest = &stripped[end + 1..];
            if let Some(ms) = tag.strip_prefix("offset:") {
                offset = ms.trim().parse::<f64>().unwrap_or(0.0) / 1000.0;
            } else if let Some((m, s)) = tag.split_once(':')
                && let (Ok(m), Ok(s)) = (
                    m.trim().parse::<f64>(),
                    s.trim().replace(',', ".").parse::<f64>(),
                )
            {
                starts.push(m * 60.0 + s);
            }
        }
        let text = rest.trim().to_owned();
        for start in starts {
            lines.push(Line {
                start,
                text: text.clone(),
                romanized: String::new(),
                words: Vec::new(),
                ..Default::default()
            });
        }
    }
    for line in &mut lines {
        line.start = (line.start - offset).max(0.0);
    }
    lines.sort_by(|a, b| a.start.total_cmp(&b.start));
    lines
}

/// The line sung at `position`: its index, if the song has started.
pub fn line_at(lines: &[Line], position: f64) -> Option<usize> {
    lines
        .partition_point(|l| l.start <= position)
        .checked_sub(1)
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(8))
        .user_agent("BobClient/1.8.9 (synced lyrics)")
        .build()
}

fn get_json(request: ureq::Request) -> Option<serde_json::Value> {
    crate::fight_mode::wait();
    static BACKOFF: std::sync::OnceLock<Mutex<HashMap<String, Instant>>> =
        std::sync::OnceLock::new();
    let backoff = BACKOFF.get_or_init(Mutex::default);
    let host = request.url().split('/').nth(2)?.to_owned();
    if lock(backoff)
        .get(&host)
        .is_some_and(|until| *until > Instant::now())
    {
        return None;
    }
    let response = match request.call() {
        Ok(response) => response,
        Err(ureq::Error::Status(429 | 503, response)) => {
            let seconds = response
                .header("Retry-After")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(60)
                .clamp(1, 3600);
            lock(backoff).insert(host, Instant::now() + Duration::from_secs(seconds));
            return None;
        }
        Err(_) => return None,
    };
    crate::fight_mode::wait();
    let mut body = String::new();
    response
        .into_reader()
        .take(2 << 20)
        .read_to_string(&mut body)
        .ok()?;
    crate::fight_mode::wait();
    serde_json::from_str(&body).ok()
}

/// LRCLIB's exact match, then its search, then NetEase.
fn fetch_lines(track: &Track) -> Option<Vec<Line>> {
    let agent = agent();
    let (title, artist) = search_terms(track);
    if title.is_empty() {
        return None;
    }
    let near = |d: Option<f64>| {
        track.duration <= 0.0 || d.is_none_or(|d| (d - track.duration).abs() < 5.0)
    };
    let synced = |v: &serde_json::Value| {
        v.get("syncedLyrics")
            .and_then(serde_json::Value::as_str)
            .map(parse_lrc)
            .filter(|l| !l.is_empty())
    };
    if !artist.is_empty() {
        let mut get = agent
            .get("https://lrclib.net/api/get")
            .query("track_name", &title)
            .query("artist_name", &artist);
        if !track.album.is_empty() {
            get = get.query("album_name", &track.album);
        }
        if track.duration > 0.0 {
            get = get.query("duration", &format!("{}", track.duration.round() as i64));
        }
        if let Some(lines) = get_json(get).as_ref().and_then(synced) {
            return Some(with_readings(
                &agent,
                lines,
                &title,
                &artist,
                track.duration,
            ));
        }
    }
    let search = agent
        .get("https://lrclib.net/api/search")
        .query("q", &format!("{artist} {title}"));
    if let Some(serde_json::Value::Array(found)) = get_json(search) {
        let pick = found
            .iter()
            .filter(|v| near(v.get("duration").and_then(serde_json::Value::as_f64)))
            .find_map(synced);
        if let Some(lines) = pick {
            return Some(with_readings(
                &agent,
                lines,
                &title,
                &artist,
                track.duration,
            ));
        }
    }
    netease(&agent, &title, &artist, track.duration).map(|(mut lines, readings)| {
        add_readings(&mut lines, &readings);
        lines
    })
}

/// Mostly non-Latin letters (Korean, Japanese, Chinese, Cyrillic…): worth
/// asking NetEase for a reading.
pub fn needs_readings(lines: &[Line]) -> bool {
    let (mut letters, mut other) = (0usize, 0usize);
    for c in lines.iter().flat_map(|l| l.text.chars()) {
        if c.is_alphabetic() {
            letters += 1;
            // Latin, with its accents, stops at U+024F.
            if u32::from(c) > 0x24F {
                other += 1;
            }
        }
    }
    letters > 0 && other * 10 > letters * 3
}

fn with_readings(
    agent: &ureq::Agent,
    mut lines: Vec<Line>,
    title: &str,
    artist: &str,
    duration: f64,
) -> Vec<Line> {
    if needs_readings(&lines)
        && let Some((_, readings)) = netease(agent, title, artist, duration)
    {
        add_readings(&mut lines, &readings);
    }
    lines
}

/// Each sung line takes the reading stamped nearest it, within 0.6 s
/// (the two sources' timings differ a little).
pub fn add_readings(lines: &mut [Line], readings: &[Line]) {
    for line in lines.iter_mut().filter(|l| !l.text.is_empty()) {
        let nearest = readings
            .iter()
            .filter(|r| !r.text.is_empty() && (r.start - line.start).abs() < 0.6)
            .min_by(|a, b| {
                (a.start - line.start)
                    .abs()
                    .total_cmp(&(b.start - line.start).abs())
            });
        if let Some(reading) = nearest {
            line.romanized = reading.text.clone();
        }
    }
}

/// NetEase's synced lyric and its romanization (empty when it has none).
fn netease(
    agent: &ureq::Agent,
    title: &str,
    artist: &str,
    duration: f64,
) -> Option<(Vec<Line>, Vec<Line>)> {
    let search = agent
        .get("https://music.163.com/api/search/get")
        .set("Referer", "https://music.163.com/")
        .query("s", &format!("{artist} {title}"))
        .query("type", "1")
        .query("limit", "10");
    let found = get_json(search)?;
    let songs = found.get("result")?.get("songs")?.as_array()?;
    for song in songs.iter().take(4) {
        let ms = song
            .get("duration")
            .and_then(serde_json::Value::as_f64)
            .unwrap_or(0.0);
        if duration > 0.0 && ms > 0.0 && (ms / 1000.0 - duration).abs() > 5.0 {
            continue;
        }
        let Some(id) = song.get("id").and_then(serde_json::Value::as_i64) else {
            continue;
        };
        let url = format!("https://music.163.com/api/song/lyric?id={id}&lv=1&rv=-1&yv=1");
        let lyric = get_json(agent.get(&url).set("Referer", "https://music.163.com/"));
        let part = |key: &str| {
            lyric
                .as_ref()
                .and_then(|v| v.get(key)?.get("lyric")?.as_str().map(parse_lrc))
        };
        if let Some(lines) = lyric
            .as_ref()
            .and_then(|v| v.get("yrc")?.get("lyric")?.as_str())
            .and_then(timing::yrc)
        {
            return Some((lines, part("romalrc").unwrap_or_default()));
        }
        if let Some(lines) = part("lrc").filter(|l| l.len() > 3) {
            return Some((lines, part("romalrc").unwrap_or_default()));
        }
    }
    None
}

#[cfg(test)]
mod cover_probe {
    use super::*;
    #[test]
    #[ignore = "network"]
    fn lookup_supplies_a_cover() {
        let state = Arc::new(Mutex::new(State::default()));
        for (artist, title, duration) in [
            ("Bad Bunny", "DtMF", 237.0),
            ("KAROL G", "Si Antes Te Hubiera Conocido", 195.0),
            ("Lady Gaga", "Die With A Smile", 251.0),
        ] {
            let track = Track {
                title: title.into(),
                artist: artist.into(),
                album: String::new(),
                duration,
                app: "com.spotify.client".into(),
            };
            report(&state, Some((track.clone(), 1.0, true)));
            let mut got = false;
            for _ in 0..80 {
                std::thread::sleep(Duration::from_millis(100));
                if lock(&state).covers.contains_key(&track.key()) {
                    got = true;
                    break;
                }
            }
            println!("COVER_PROBE {artist} - {title}: {got}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_parse_and_nothing_playing_is_none() {
        let (track, position, playing) =
            parse_report("Song\tBand\tRecord\t201.5\t12.25\t1\tSpotify").unwrap();
        assert_eq!(
            (track.title.as_str(), track.app.as_str()),
            ("Song", "Spotify")
        );
        assert_eq!((track.duration, position, playing), (201.5, 12.25, true));
        let (browser, _, paused) = parse_report("A - B\t\t\t\t3\t0\tChrome").unwrap();
        assert_eq!((browser.duration, paused), (0.0, false));
        assert!(parse_report("NONE").is_none());
        assert!(parse_report("\t\t\t\t\t\t").is_none());
    }

    #[test]
    fn video_titles_become_song_and_artist() {
        let track = |title: &str, artist: &str| Track {
            title: title.into(),
            artist: artist.into(),
            ..Track::default()
        };
        assert_eq!(
            search_terms(&track(
                "Daft Punk - Get Lucky (Official Video) ft. Pharrell",
                "DaftPunkVEVO"
            )),
            ("Get Lucky".into(), "Daft Punk".into())
        );
        assert_eq!(
            search_terms(&track("Blinding Lights [Lyrics]", "The Weeknd - Topic")),
            ("Blinding Lights".into(), "The Weeknd".into())
        );
        assert_eq!(
            search_terms(&track("Heat Waves (Slowed)", "Glass Animals")),
            ("Heat Waves (Slowed)".into(), "Glass Animals".into())
        );
    }

    #[test]
    fn lrc_lines_sort_share_stamps_and_honour_offset() {
        let lines = parse_lrc(
            "[ar:x]\n[offset:500]\n[00:10.50][00:30.00]Chorus\n[00:05.00]Verse\n[00:20.00]\n",
        );
        let starts: Vec<f64> = lines.iter().map(|l| l.start).collect();
        assert_eq!(starts, vec![4.5, 10.0, 19.5, 29.5]);
        assert_eq!(lines[0].text, "Verse");
        assert_eq!(lines[2].text, "");
        assert_eq!(line_at(&lines, 3.0), None);
        assert_eq!(line_at(&lines, 10.0), Some(1));
        assert_eq!(line_at(&lines, 99.0), Some(3));
    }

    #[test]
    fn covers_pick_the_same_title_near_the_length_and_tint_from_their_pixels() {
        let found = serde_json::json!({"results": [
            {"trackName": "Blueming (Live)", "trackTimeMillis": 250_000,
             "artworkUrl100": "https://a/x.jpg/100x100bb.jpg"},
            {"trackName": "Other", "trackTimeMillis": 217_000,
             "artworkUrl100": "https://a/o.jpg/100x100bb.jpg"},
            {"trackName": "blueming", "trackTimeMillis": 217_400,
             "artworkUrl100": "https://a/b.jpg/100x100bb.jpg"},
        ]});
        assert_eq!(
            pick_cover(&found, "Blueming", "IU", 217.0)
                .as_deref()
                .map(|url| url.replace("600x600bb.jpg", "64x64bb.png"))
                .as_deref(),
            Some("https://a/b.jpg/64x64bb.png")
        );
        assert!(pick_cover(&serde_json::json!({"results": []}), "x", "y", 0.0).is_none());
        // A same-named song by someone else loses to the artist's own, and
        // an unrelated result is never taken just for being first.
        let deezer = serde_json::json!({"data": [
            {"title": "DtMF Bad Bunny", "duration": 180, "artist": {"name": "D'SH!T"},
             "album": {"cover_xl": "https://d/x.jpg"}},
            {"title": "DtMF", "duration": 237, "artist": {"name": "Bad Bunny"},
             "album": {"cover_xl": "https://d/b.jpg"}},
        ]});
        assert_eq!(
            pick_deezer(&deezer, "DtMF", "Bad Bunny", 237.0).as_deref(),
            Some("https://d/b.jpg")
        );
        let unrelated = serde_json::json!({"data": [
            {"title": "Bipolar", "duration": 252, "artist": {"name": "Chanell"},
             "album": {"cover_xl": "https://d/c.jpg"}},
        ]});
        assert!(pick_deezer(&unrelated, "DtMF", "Bad Bunny", 237.0).is_none());
        let mut png_bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut png_bytes, 2, 1);
            encoder.set_color(png::ColorType::Rgb);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            // A red pixel and a grey one: the red one counts most.
            writer.write_image_data(&[200, 30, 30, 90, 90, 90]).unwrap();
        }
        let tint = accent(&png_bytes).unwrap();
        assert_eq!(tint >> 16, 235, "lifted so its brightest channel is 235");
        assert!(tint & 0xFF < 120 && (tint >> 8) & 0xFF < 120);
        assert!(accent(b"not a png").is_none());
    }

    #[test]
    fn readings_attach_to_the_nearest_line_and_only_non_latin_songs_ask() {
        let mut lines = parse_lrc("[00:01.00]사랑해\n[00:04.00]\n[00:06.00]너만\n");
        assert!(needs_readings(&lines));
        assert!(!needs_readings(&parse_lrc("[00:01.00]Canción de amor\n")));
        let readings = parse_lrc("[00:01.30]saranghae\n[00:04.00]gap\n[00:09.00]neoman\n");
        add_readings(&mut lines, &readings);
        let got: Vec<&str> = lines.iter().map(|l| l.romanized.as_str()).collect();
        assert_eq!(
            got,
            ["saranghae", "", ""],
            "the gap stays bare, 3 s is too far"
        );
    }
}
