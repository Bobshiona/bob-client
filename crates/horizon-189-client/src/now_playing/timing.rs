//! Zero-account timing waterfall. Native timestamps are kept, never relabelled
//! estimates. Cached line timing remains available if word services are down.
use super::{Line, Track, agent, fetch_lines, get_json, parse_lrc};
use serde_json::Value;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Word {
    pub text: String,
    pub start: f64,
    pub end: f64,
}

fn number(v: &Value, key: &str) -> Option<f64> {
    v.get(key)?.as_f64().filter(|v| v.is_finite() && *v >= 0.0)
}

/// LRCLIB Lyricsfile uses absolute milliseconds, including word starts.
pub fn lyricsfile(text: &str) -> Option<Vec<Line>> {
    let v: Value = serde_yaml_ng::from_str(text).ok()?;
    let offset = v
        .pointer("/metadata/offset_ms")
        .and_then(Value::as_f64)
        .unwrap_or(0.0)
        / 1000.0;
    let mut out = Vec::new();
    for l in v.get("lines")?.as_array()?.iter().take(4000) {
        let start = number(l, "start_ms")? / 1000.0 - offset;
        let mut words = Vec::new();
        if let Some(ws) = l.get("words").and_then(Value::as_array) {
            for w in ws.iter().take(1000) {
                let Some(start) = number(w, "start_ms") else {
                    continue;
                };
                words.push(Word {
                    text: w.get("text")?.as_str()?.to_owned(),
                    start: start / 1000.0 - offset,
                    end: number(w, "end_ms").unwrap_or(start) / 1000.0 - offset,
                });
            }
        }
        let text = if words.is_empty() {
            l.get("text")?.as_str()?.to_owned()
        } else {
            words.iter().map(|w| w.text.as_str()).collect()
        };
        out.push(Line {
            start: start.max(0.0),
            text,
            romanized: String::new(),
            words,
            ..Default::default()
        });
    }
    finish(out)
}

/// LyricsPlus v2's `time`, `duration`, and `syllabus` are milliseconds.
pub fn lyricsplus(v: &Value) -> Option<Vec<Line>> {
    let v = v.get("data").filter(|x| x.is_object()).unwrap_or(v);
    // `metadata.songParts[i].name` ("Verse", "Chorus", ...) by `element.songPartIndex`.
    let parts: Vec<String> = v
        .pointer("/metadata/songParts")
        .and_then(Value::as_array)
        .map(|parts| {
            parts
                .iter()
                .take(200)
                .map(|p| {
                    p.get("name")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned()
                })
                .collect()
        })
        .unwrap_or_default();
    let mut out = Vec::new();
    for l in v.get("lyrics")?.as_array()?.iter().take(4000) {
        let start = number(l, "time")? / 1000.0;
        let mut words = Vec::new();
        if let Some(ws) = l.get("syllabus").and_then(Value::as_array) {
            for w in ws.iter().take(1000) {
                if w.get("isBackground").and_then(Value::as_bool) == Some(true) {
                    continue;
                }
                let Some(at) = number(w, "time") else {
                    continue;
                };
                words.push(Word {
                    text: w.get("text")?.as_str()?.to_owned(),
                    start: at / 1000.0,
                    end: (at + number(w, "duration").unwrap_or(0.0)) / 1000.0,
                });
            }
        }
        let text = l
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let element = l.get("element");
        let singer = match element
            .and_then(|e| e.get("singer"))
            .and_then(Value::as_str)
        {
            Some("v1") => 1,
            Some("v2") => 2,
            Some("") | None => 0,
            Some(_) => 3,
        };
        let chorus = element
            .and_then(|e| e.get("songPartIndex"))
            .and_then(Value::as_u64)
            .and_then(|i| parts.get(i as usize))
            .is_some_and(|name| name == "Chorus");
        out.push(Line {
            start,
            text,
            romanized: String::new(),
            words,
            singer,
            chorus,
        });
    }
    finish(out)
}

fn finish(mut lines: Vec<Line>) -> Option<Vec<Line>> {
    lines.retain(|l| l.start.is_finite() && l.start >= 0.0);
    lines.sort_by(|a, b| a.start.total_cmp(&b.start));
    for i in 0..lines.len() {
        let end = lines.get(i + 1).map_or(lines[i].start + 5.0, |l| l.start);
        let ws = &mut lines[i].words;
        ws.retain(|w| {
            w.start.is_finite() && w.end.is_finite() && w.start >= 0.0 && !w.text.is_empty()
        });
        ws.sort_by(|a, b| a.start.total_cmp(&b.start));
        for j in 0..ws.len() {
            if ws[j].end <= ws[j].start {
                ws[j].end = ws
                    .get(j + 1)
                    .map_or(end, |w| w.start)
                    .max(ws[j].start + 0.04);
            }
        }
    }
    (!lines.is_empty()).then_some(lines)
}

fn native(lines: &[Line]) -> bool {
    lines.iter().any(|l| !l.words.is_empty())
}

/// Smooth weighted timing for a line without native word timestamps. This is
/// an estimate only; long words receive more time and all ends stay bounded.
pub fn estimated(line: &Line, end: f64) -> Vec<Word> {
    if !line.words.is_empty() {
        return line.words.clone();
    }
    let words: Vec<_> = line.text.split_whitespace().collect();
    let total: usize = words.iter().map(|s| s.chars().count().max(2)).sum();
    let span = (end - line.start).clamp(0.1, 15.0);
    let mut at = line.start;
    words
        .into_iter()
        .map(|s| {
            let next = at + span * s.chars().count().max(2) as f64 / total.max(1) as f64;
            let word = Word {
                text: format!("{s} "),
                start: at,
                end: next,
            };
            at = next;
            word
        })
        .collect()
}

fn cache_path(track: &Track) -> Option<PathBuf> {
    use std::hash::{Hash, Hasher};
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    track.key().hash(&mut hash);
    track.album.hash(&mut hash);
    track.duration.round().to_bits().hash(&mut hash);
    let home = std::env::var_os("HORIZON_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Caches/BobClient"))
        })?;
    Some(
        // v3: lines carry singer and chorus; older caches refetch once.
        home.join("lyrics-v3")
            .join(format!("{:016x}.json", hash.finish())),
    )
}

fn cached(track: &Track) -> Option<Vec<Line>> {
    let path = cache_path(track)?;
    if path.metadata().ok()?.len() > 2 << 20 {
        return None;
    }
    // Retry a line-only record after a day to pick up new native word timing.
    let age = path
        .metadata()
        .ok()?
        .modified()
        .ok()?
        .elapsed()
        .ok()?
        .as_secs();
    let lines: Vec<Line> = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    if age > if native(&lines) { 30 * 86400 } else { 86400 } {
        return None;
    }
    finish(lines)
}

fn save(track: &Track, lines: &[Line]) {
    crate::fight_mode::wait();
    if let Some(path) = cache_path(track)
        && let Some(dir) = path.parent()
    {
        let _ = std::fs::create_dir_all(dir);
        if let Ok(bytes) = serde_json::to_vec(lines) {
            crate::fight_mode::wait();
            let temp = path.with_extension("tmp");
            if std::fs::write(&temp, bytes).is_ok() {
                let _ = std::fs::rename(temp, path);
            }
        }
    }
}

pub(super) fn fetch(track: &Track) -> Option<Vec<Line>> {
    crate::fight_mode::wait();
    // Optional passive override; the automatic waterfall never requires it.
    if let Some(path) = cache_path(track).map(|p| p.with_extension("yaml"))
        && path.metadata().is_ok_and(|m| m.len() <= 2 << 20)
        && let Ok(text) = std::fs::read_to_string(path)
        && let Some(lines) = lyricsfile(&text)
    {
        return Some(lines);
    }
    if let Some(lines) = cached(track) {
        return Some(lines);
    }
    let agent = agent();
    let (title, artist) = super::search_terms(track);
    if title.is_empty() {
        return None;
    }
    let mut fallback = None;
    let mut request = agent
        .get("https://lrclib.net/api/get")
        .query("track_name", &title)
        .query("artist_name", &artist);
    if !track.album.is_empty() {
        request = request.query("album_name", &track.album);
    }
    if track.duration > 0.0 {
        request = request.query("duration", &track.duration.round().to_string());
    }
    if let Some(v) = get_json(request) {
        if v.get("hasWordSync").and_then(Value::as_bool) == Some(true)
            && let Some(lines) = v
                .get("lyricsfile")
                .and_then(Value::as_str)
                .and_then(lyricsfile)
            && native(&lines)
        {
            return Some(resolved(track, lines));
        }
        fallback = v
            .get("syncedLyrics")
            .and_then(Value::as_str)
            .map(parse_lrc)
            .filter(|l| !l.is_empty());
    }
    if let Some(Value::Array(records)) = get_json(
        agent
            .get("https://lrclib.net/api/search")
            .query("track_name", &title)
            .query("artist_name", &artist),
    ) {
        for v in records.iter().filter(|v| {
            track.duration <= 0.0
                || number(v, "duration").is_some_and(|d| (d - track.duration).abs() < 5.0)
        }) {
            if v.get("hasWordSync").and_then(Value::as_bool) == Some(true)
                && let Some(lines) = v
                    .get("lyricsfile")
                    .and_then(Value::as_str)
                    .and_then(lyricsfile)
                && native(&lines)
            {
                return Some(resolved(track, lines));
            }
            if fallback.is_none() {
                fallback = v
                    .get("syncedLyrics")
                    .and_then(Value::as_str)
                    .map(parse_lrc)
                    .filter(|l| !l.is_empty());
            }
        }
    }
    // Mirrors listed by the upstream YouLy+ client. No key, cookie or account.
    for base in [
        "https://lyricsplus.prjktla.workers.dev",
        "https://lyricsplus.binimum.org",
        "https://lyricsplus.prjktla.my.id",
    ] {
        let request = agent
            .get(&format!("{base}/v2/lyrics/get"))
            .set("X-Client-Package", "BobClient/1.8.9")
            .query("title", &title)
            .query("artist", &artist)
            .query("album", &track.album)
            .query("duration", &track.duration.to_string());
        if let Some(lines) = get_json(request).as_ref().and_then(lyricsplus) {
            if native(&lines) {
                return Some(resolved(track, lines));
            }
            if fallback.is_none() {
                fallback = Some(lines);
            }
        }
    }
    if let Some(lines) = fallback {
        Some(resolved(track, lines))
    } else {
        // The existing fallback already attempts reading enrichment.
        let lines = fetch_lines(track)?;
        save(track, &lines);
        Some(lines)
    }
}

/// Keep the existing romanized reading when a native timing source wins.
/// This remains on the fetch worker, and already enriched results do not
/// trigger another lookup.
fn resolved(track: &Track, lines: Vec<Line>) -> Vec<Line> {
    let lines = if lines.iter().any(|l| !l.romanized.is_empty()) {
        lines
    } else {
        let (title, artist) = super::search_terms(track);
        super::with_readings(&agent(), lines, &title, &artist, track.duration)
    };
    save(track, &lines);
    lines
}

/// NetEase YRC keeps word starts and durations in absolute milliseconds.
pub fn yrc(text: &str) -> Option<Vec<Line>> {
    let mut lines = Vec::new();
    for raw in text.lines().take(4000) {
        let Some((head, mut tail)) = raw.strip_prefix('[').and_then(|s| s.split_once(']')) else {
            continue;
        };
        let Some((start, _)) = head.split_once(',') else {
            continue;
        };
        let Ok(start) = start.parse::<f64>() else {
            continue;
        };
        let mut words = Vec::new();
        while let Some(rest) = tail.strip_prefix('(') {
            let Some((timing, content)) = rest.split_once(')') else {
                break;
            };
            let mut nums = timing.split(',').filter_map(|n| n.parse::<f64>().ok());
            let (Some(at), Some(duration)) = (nums.next(), nums.next()) else {
                break;
            };
            let end = content.find('(').unwrap_or(content.len());
            words.push(Word {
                text: content[..end].to_owned(),
                start: at / 1000.0,
                end: (at + duration) / 1000.0,
            });
            tail = &content[end..];
        }
        if !words.is_empty() {
            lines.push(Line {
                start: start / 1000.0,
                text: words.iter().map(|w| w.text.as_str()).collect(),
                romanized: String::new(),
                words,
                ..Default::default()
            });
        }
    }
    finish(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn yrc_preserves_absolute_word_times_and_phrase_gaps() {
        let lines =
            yrc("[1000,2200](1000,300,0)Hello (2000,500,0)world\n[5000,1000](5000,1000,0)Again")
                .unwrap();
        assert_eq!(lines[0].words[1].start, 2.0);
        assert_eq!(lines[0].words[1].end, 2.5);
        assert_eq!(lines[1].start, 5.0);
    }
    #[test]
    fn native_timing_survives_yaml_and_word_ends_are_inferred() {
        let l = lyricsfile("lines:\n- text: Hello world\n  start_ms: 1000\n  words:\n  - text: 'Hello '\n    start_ms: 1000\n  - text: world\n    start_ms: 1700\n    end_ms: 2300\n").unwrap();
        assert_eq!(l[0].words[0].end, 1.7);
        assert_eq!(l[0].text, "Hello world");
        assert_eq!(estimated(&l[0], 4.0), l[0].words);
        assert!(lyricsfile("lines: invalid").is_none());
    }
    #[test]
    fn aggregator_milliseconds_and_estimated_words_stay_bounded() {
        let l = lyricsplus(&serde_json::json!({"lyrics":[{"time":1000,"text":"Hi there","syllabus":[{"time":1000,"duration":300,"text":"Hi "},{"time":1800,"duration":200,"text":"there"}]}]})).unwrap();
        // Shape of a real v2 response: `element.singer` and named song parts.
        let duet = lyricsplus(&serde_json::json!({
            "metadata": {"songParts": [{"name": "Verse"}, {"name": "Chorus"}]},
            "lyrics": [
                {"time": 1000, "text": "a", "element": {"singer": "v1", "songPartIndex": 0}},
                {"time": 2000, "text": "b", "element": {"singer": "v2", "songPartIndex": 1}},
                {"time": 3000, "text": "c", "element": {"singer": "v1000", "songPartIndex": 1}},
                {"time": 4000, "text": "d"}
            ]
        }))
        .unwrap();
        assert_eq!(
            duet.iter()
                .map(|l| (l.singer, l.chorus))
                .collect::<Vec<_>>(),
            [(1, false), (2, true), (3, true), (0, false)]
        );
        assert_eq!(l[0].words[1].start, 1.8);
        let mut plain = l[0].clone();
        plain.words.clear();
        let words = estimated(&plain, 3.0);
        assert_eq!(words.first().unwrap().start, 1.0);
        assert!((words.last().unwrap().end - 3.0).abs() < 1e-6);
        assert!(words.windows(2).all(|p| p[0].end == p[1].start));
    }
}
