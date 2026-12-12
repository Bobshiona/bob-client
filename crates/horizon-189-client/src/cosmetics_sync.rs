//! Bob cosmetics sync: publishes what the local player wears and fetches
//! what other Bob players around them wear, from the cosmetics service
//! (`services/cosmetics`), on a thread of its own. The same thread shares
//! Markers with Bob teammates and fetches Levelhead stats and tier tags.
//!
//! Publishing proves the account the way an online-mode server does: the
//! client calls Mojang's session `join` with a random server id, and the
//! service asks Mojang's `hasJoined` for the account's UUID. The access
//! token goes only to Mojang. Offline sessions publish and fetch nothing.
use horizon_auth::Session;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

const SERVICE: &str = "https://bob-cosmetics.bobclientmc.workers.dev/v1/cosmetics";
/// Choices are published once they have been still this long.
const SETTLE: Duration = Duration::from_secs(3);
/// A player's cosmetics are asked for again after this long.
const STALE: Duration = Duration::from_secs(600);
/// At most one fetch this often.
const FETCH_EVERY: Duration = Duration::from_secs(5);
/// The service takes this many players per request.
const BATCH: usize = 100;

/// Teammates' markers are asked for this often while any are around (the
/// service's free plan allows 100,000 requests a day in all).
const MARKERS_EVERY: Duration = Duration::from_secs(3);
/// Stats and tiers per player, asked again after this long.
const STATS_STALE: Duration = Duration::from_secs(1800);
/// Other Bob players' dances are asked for this often while one is in view.
const EMOTES_EVERY: Duration = Duration::from_secs(3);
/// A dance still going is said again this often (the service keeps it two
/// minutes).
const EMOTE_AGAIN: Duration = Duration::from_secs(90);

fn service() -> String {
    std::env::var("BOB_COSMETICS_URL").unwrap_or_else(|_| SERVICE.to_owned())
}

/// The service's other routes, beside `/v1/cosmetics`.
fn route(name: &str) -> String {
    let base = service();
    let root = base.strip_suffix("/cosmetics").unwrap_or(&base);
    format!("{root}/{name}")
}

enum Job {
    Publish(Arc<Session>, serde_json::Value),
    Founder(u128),
    Fetch(Vec<u128>),
    Marker(String, [i32; 3]),
    Markers(String, Vec<u128>),
    Stats(Vec<u128>),
    Tiers(Vec<u128>),
    Emote(String, &'static str),
    Emotes(String, Vec<u128>),
}

const FOUNDER_POLL: Duration = Duration::from_secs(300);
const FOUNDER_MAX_AGE: Duration = Duration::from_secs(600);

#[derive(Default)]
struct FounderState {
    account: u128,
    asked: Option<Instant>,
    owned: Option<(u16, Instant)>,
}
static FOUNDER: Mutex<FounderState> = Mutex::new(FounderState {
    account: 0,
    asked: None,
    owned: None,
});

/// The local account's recently verified Founder number.
pub fn founder_number() -> Option<u16> {
    let state = FOUNDER.lock().ok()?;
    let (number, heard) = state.owned?;
    (heard.elapsed() < FOUNDER_MAX_AGE).then_some(number)
}

fn request_founder(jobs: &mpsc::Sender<Job>, account: u128, now: Instant) {
    let Ok(mut state) = FOUNDER.lock() else {
        return;
    };
    if state.account != account {
        *state = FounderState {
            account,
            ..FounderState::default()
        };
    }
    if state
        .asked
        .is_none_or(|asked| now.saturating_duration_since(asked) >= FOUNDER_POLL)
        && jobs.send(Job::Founder(account)).is_ok()
    {
        state.asked = Some(now);
    }
}

fn fetch_founder(agent: &ureq::Agent, account: u128) -> Result<(), String> {
    #[derive(serde::Deserialize)]
    struct Entitlement {
        number: Option<u16>,
    }
    let value = agent
        .get(&route("founders"))
        .query("u", &format!("{account:032x}"))
        .call()
        .map_err(http_error)?
        .into_json::<Entitlement>()
        .map_err(|error| error.to_string())?;
    if let Ok(mut state) = FOUNDER.lock()
        && state.account == account
    {
        state.owned = value
            .number
            .filter(|n| (1..=500).contains(n))
            .map(|n| (n, Instant::now()));
    }
    Ok(())
}

/// What the service has said about other players, read by the renderer.
#[derive(Default)]
pub struct Known {
    /// Hypixel network level and Bed Wars stars.
    pub stats: HashMap<u128, (f32, u32)>,
    /// Best tier list rank, such as `HT2`.
    pub tiers: HashMap<u128, String>,
    /// Teammates' markers: where and how old (ms) when heard.
    pub markers: HashMap<u128, ([i32; 3], Instant)>,
}

static KNOWN: Mutex<Option<Known>> = Mutex::new(None);
/// The latest ticket from the service: proof of this account for markers.
static TICKET: Mutex<Option<String>> = Mutex::new(None);

/// Read what is known; `f` runs with the lock held.
pub fn known<T>(f: impl FnOnce(&Known) -> T) -> T {
    let mut guard = KNOWN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    f(guard.get_or_insert_with(Known::default))
}

fn learn(f: impl FnOnce(&mut Known)) {
    let mut guard = KNOWN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    f(guard.get_or_insert_with(Known::default));
}

/// Teammates and others to ask about this frame.
pub struct Around<'a> {
    /// The joined address.
    pub server: &'a str,
    /// Players in the same scoreboard team: their markers are fetched.
    pub teammates: Vec<u128>,
    /// Whether Levelhead or Tier Tagger is on.
    pub stats: bool,
    pub tiers: bool,
    /// Crowd Sync: share this player's dance and fetch Bob players' dances.
    pub crowd: bool,
}

pub struct Sync {
    jobs: mpsc::Sender<Job>,
    published: Option<serde_json::Value>,
    /// The latest choices and when they last changed.
    pending: Option<(serde_json::Value, Instant)>,
    asked: HashMap<u128, Instant>,
    last_fetch: Option<Instant>,
    marker_poll: Option<Instant>,
    stats_asked: HashMap<u128, Instant>,
    tiers_asked: HashMap<u128, Instant>,
    /// The joined address, for markers this player places.
    server: String,
    /// The dance last told to the service, and when.
    shared_emote: (Option<&'static str>, Option<Instant>),
    emote_poll: Option<Instant>,
}

impl Sync {
    pub fn new() -> Self {
        let (jobs, rx) = mpsc::channel::<Job>();
        let _ = std::thread::Builder::new()
            .name("bob-cosmetics".into())
            .spawn(move || {
                let agent = ureq::AgentBuilder::new()
                    .timeout(Duration::from_secs(8))
                    .build();
                for job in rx {
                    match job {
                        Job::Publish(session, wear) => match publish(&agent, &session, &wear) {
                            Ok(()) => eprintln!("COSMETICS_PUBLISHED"),
                            Err(error) => eprintln!("COSMETICS_PUBLISH_FAILED {error}"),
                        },
                        Job::Founder(account) => {
                            if let Err(error) = fetch_founder(&agent, account) {
                                eprintln!("FOUNDER_FETCH_FAILED {error}");
                            }
                        }
                        Job::Fetch(ids) => {
                            if let Err(error) = fetch(&agent, &ids) {
                                eprintln!("COSMETICS_FETCH_FAILED {error}");
                            }
                        }
                        Job::Marker(server, at) => {
                            if let Err(error) = share_marker(&agent, &server, at) {
                                eprintln!("MARKER_SHARE_FAILED {error}");
                            }
                        }
                        Job::Markers(server, ids) => {
                            if let Err(error) = fetch_markers(&agent, &server, &ids) {
                                eprintln!("MARKER_FETCH_FAILED {error}");
                            }
                        }
                        Job::Stats(ids) => {
                            if let Err(error) = fetch_stats(&agent, &ids) {
                                eprintln!("STATS_FETCH_FAILED {error}");
                            }
                        }
                        Job::Tiers(ids) => {
                            if let Err(error) = fetch_tiers(&agent, &ids) {
                                eprintln!("TIERS_FETCH_FAILED {error}");
                            }
                        }
                        Job::Emote(server, id) => {
                            if let Err(error) = share_emote(&agent, &server, id) {
                                eprintln!("EMOTE_SHARE_FAILED {error}");
                            }
                        }
                        Job::Emotes(server, ids) => {
                            if let Err(error) = fetch_emotes(&agent, &server, &ids) {
                                eprintln!("EMOTE_FETCH_FAILED {error}");
                            }
                        }
                    }
                }
            });
        Self {
            jobs,
            published: None,
            pending: None,
            asked: HashMap::new(),
            last_fetch: None,
            marker_poll: None,
            stats_asked: HashMap::new(),
            tiers_asked: HashMap::new(),
            server: String::new(),
            shared_emote: (None, None),
            emote_poll: None,
        }
    }

    /// Shares a marker with Bob teammates, once a ticket is in hand.
    pub fn share_marker(&self, at: [i32; 3]) {
        if !self.server.is_empty() {
            let _ = self.jobs.send(Job::Marker(self.server.clone(), at));
        }
    }

    /// Markers, stats and tiers for the players around, at their own pace.
    pub fn tick_social(&mut self, now: Instant, around: Around<'_>, players: &[u128]) {
        self.server = crate::waypoints::server_key(around.server);
        if TICKET.lock().map(|t| t.is_some()).unwrap_or(false)
            && !around.teammates.is_empty()
            && self
                .marker_poll
                .is_none_or(|at| now.duration_since(at) >= MARKERS_EVERY)
        {
            self.marker_poll = Some(now);
            let ids = around.teammates.into_iter().take(BATCH).collect();
            let _ = self.jobs.send(Job::Markers(self.server.clone(), ids));
        }
        let ticket = TICKET.lock().map(|t| t.is_some()).unwrap_or(false);
        if ticket && around.crowd {
            let dancing = crate::cosmetics::playing();
            let (shared, when) = self.shared_emote;
            let again =
                dancing.is_some() && when.is_none_or(|at| now.duration_since(at) >= EMOTE_AGAIN);
            if dancing != shared || again {
                self.shared_emote = (dancing, Some(now));
                let _ = self
                    .jobs
                    .send(Job::Emote(self.server.clone(), dancing.unwrap_or("")));
            }
        }
        if around.crowd
            && self
                .emote_poll
                .is_none_or(|at| now.duration_since(at) >= EMOTES_EVERY)
        {
            let bobs: Vec<u128> = players
                .iter()
                .copied()
                .filter(|&id| id != 0 && crate::cosmetics::is_bob(id))
                .take(BATCH)
                .collect();
            if !bobs.is_empty() {
                self.emote_poll = Some(now);
                let _ = self.jobs.send(Job::Emotes(self.server.clone(), bobs));
            }
        }
        let due = |asked: &mut HashMap<u128, Instant>| -> Vec<u128> {
            let ids: Vec<u128> = players
                .iter()
                .copied()
                .filter(|&id| id != 0)
                .filter(|id| {
                    asked
                        .get(id)
                        .is_none_or(|at| now.duration_since(*at) >= STATS_STALE)
                })
                .take(BATCH)
                .collect();
            for &id in &ids {
                asked.insert(id, now);
            }
            ids
        };
        if around.stats {
            let ids = due(&mut self.stats_asked);
            if !ids.is_empty() {
                let _ = self.jobs.send(Job::Stats(ids));
            }
        }
        if around.tiers {
            let ids = due(&mut self.tiers_asked);
            if !ids.is_empty() {
                let _ = self.jobs.send(Job::Tiers(ids));
            }
        }
    }

    /// Once a frame: publish settled changes to the local player's choices,
    /// and ask about players not asked about lately. `session` is `None`
    /// offline.
    pub fn tick(
        &mut self,
        now: Instant,
        session: Option<&Arc<Session>>,
        choices: &crate::cosmetics::Choices,
        players: impl Iterator<Item = u128>,
    ) {
        let Some(session) = session else {
            return;
        };
        request_founder(&self.jobs, session.profile.uuid, now);
        let wear = crate::cosmetics::wear_json(choices);
        if self.published.as_ref() != Some(&wear) {
            match &self.pending {
                Some((pending, since)) if *pending == wear => {
                    if now.duration_since(*since) >= SETTLE {
                        let _ = self.jobs.send(Job::Publish(session.clone(), wear.clone()));
                        self.published = Some(wear);
                        self.pending = None;
                    }
                }
                _ => self.pending = Some((wear, now)),
            }
        }
        if self
            .last_fetch
            .is_some_and(|last| now.duration_since(last) < FETCH_EVERY)
        {
            return;
        }
        let own = session.profile.uuid;
        let due: Vec<u128> = players
            .filter(|&id| id != own && id != 0)
            .filter(|id| {
                self.asked
                    .get(id)
                    .is_none_or(|at| now.duration_since(*at) >= STALE)
            })
            .take(BATCH)
            .collect();
        if due.is_empty() {
            return;
        }
        for &id in &due {
            self.asked.insert(id, now);
        }
        self.last_fetch = Some(now);
        let _ = self.jobs.send(Job::Fetch(due));
    }
}

fn publish(agent: &ureq::Agent, session: &Session, wear: &serde_json::Value) -> Result<(), String> {
    let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
    hasher.write_u128(session.profile.uuid);
    let server_id = format!("{:016x}{:016x}", hasher.finish(), {
        hasher.write_u64(0xB0B);
        hasher.finish()
    });
    session.join(&server_id).map_err(|e| e.to_string())?;
    let answer: serde_json::Value = agent
        .post(&service())
        .send_json(serde_json::json!({
            "name": session.profile.username,
            "serverId": server_id,
            "wear": wear,
        }))
        .map_err(http_error)?
        .into_json()
        .map_err(|e| e.to_string())?;
    if let Some(ticket) = answer.get("ticket").and_then(serde_json::Value::as_str)
        && let Ok(mut slot) = TICKET.lock()
    {
        *slot = Some(ticket.to_owned());
    }
    Ok(())
}

fn http_error(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, _) => format!("HTTP {code}"),
        other => other.kind().to_string(),
    }
}

fn share_marker(agent: &ureq::Agent, server: &str, at: [i32; 3]) -> Result<(), String> {
    let ticket = TICKET
        .lock()
        .ok()
        .and_then(|t| t.clone())
        .ok_or("no ticket yet")?;
    agent
        .post(&route("markers"))
        .send_json(serde_json::json!({"ticket": ticket, "server": server, "at": at}))
        .map_err(http_error)?;
    Ok(())
}

fn share_emote(agent: &ureq::Agent, server: &str, id: &str) -> Result<(), String> {
    let ticket = TICKET
        .lock()
        .ok()
        .and_then(|t| t.clone())
        .ok_or("no ticket yet")?;
    agent
        .post(&route("emotes"))
        .send_json(serde_json::json!({"ticket": ticket, "server": server, "emote": id}))
        .map_err(http_error)?;
    Ok(())
}

fn fetch_emotes(agent: &ureq::Agent, server: &str, ids: &[u128]) -> Result<(), String> {
    let found = get_map(
        agent,
        &route("emotes"),
        &[("s", server), ("u", &uuid_list(ids))],
    )?;
    let now = Instant::now();
    for &id in ids {
        let dance = found.get(&format!("{id:032x}")).and_then(|value| {
            let emote = value.get("emote").and_then(serde_json::Value::as_str)?;
            let age = value.get("age").and_then(serde_json::Value::as_u64)?;
            let started = now
                .checked_sub(Duration::from_millis(age.min(3_600_000)))
                .unwrap_or(now);
            Some((emote, started))
        });
        crate::cosmetics::set_remote_emote(id, dance);
    }
    Ok(())
}

fn uuid_list(ids: &[u128]) -> String {
    ids.iter()
        .map(|id| format!("{id:032x}"))
        .collect::<Vec<_>>()
        .join(",")
}

fn get_map(
    agent: &ureq::Agent,
    url: &str,
    query: &[(&str, &str)],
) -> Result<HashMap<String, serde_json::Value>, String> {
    let mut request = agent.get(url);
    for (k, v) in query {
        request = request.query(k, v);
    }
    request
        .call()
        .map_err(http_error)?
        .into_json()
        .map_err(|e| e.to_string())
}

fn fetch_markers(agent: &ureq::Agent, server: &str, ids: &[u128]) -> Result<(), String> {
    let found = get_map(
        agent,
        &route("markers"),
        &[("s", server), ("u", &uuid_list(ids))],
    )?;
    let now = Instant::now();
    learn(|known| {
        for (key, value) in &found {
            let Ok(id) = u128::from_str_radix(key, 16) else {
                continue;
            };
            let at = value.get("at").and_then(serde_json::Value::as_array);
            let age = value.get("age").and_then(serde_json::Value::as_u64);
            if let (Some(at), Some(age)) = (at, age)
                && let [Some(x), Some(y), Some(z)] =
                    [0, 1, 2].map(|i| at.get(i).and_then(serde_json::Value::as_i64))
            {
                let placed = now.checked_sub(Duration::from_millis(age.min(60_000)));
                known
                    .markers
                    .insert(id, ([x, y, z].map(|v| v as i32), placed.unwrap_or(now)));
            }
        }
    });
    Ok(())
}

fn fetch_stats(agent: &ureq::Agent, ids: &[u128]) -> Result<(), String> {
    let found = get_map(agent, &route("stats"), &[("u", &uuid_list(ids))])?;
    learn(|known| {
        for (key, value) in &found {
            let Ok(id) = u128::from_str_radix(key, 16) else {
                continue;
            };
            let level = value.get("level").and_then(serde_json::Value::as_f64);
            let bw = value
                .get("bw")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(0);
            if let Some(level) = level.filter(|l| l.is_finite() && *l >= 0.0) {
                known
                    .stats
                    .insert(id, (level as f32, bw.min(10_000) as u32));
            }
        }
    });
    Ok(())
}

fn fetch_tiers(agent: &ureq::Agent, ids: &[u128]) -> Result<(), String> {
    let found = get_map(agent, &route("tiers"), &[("u", &uuid_list(ids))])?;
    learn(|known| {
        for (key, value) in &found {
            if let (Ok(id), Some(tier)) = (u128::from_str_radix(key, 16), value.as_str())
                && tier.len() == 3
                && tier.chars().all(|c| c.is_ascii_alphanumeric())
            {
                known.tiers.insert(id, tier.to_owned());
            }
        }
    });
    Ok(())
}

fn fetch(agent: &ureq::Agent, ids: &[u128]) -> Result<(), String> {
    let query: Vec<String> = ids.iter().map(|id| format!("{id:032x}")).collect();
    let found: HashMap<String, serde_json::Value> = agent
        .get(&service())
        .query("u", &query.join(","))
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(code, _) => format!("HTTP {code}"),
            other => other.kind().to_string(),
        })?
        .into_json()
        .map_err(|e| e.to_string())?;
    for (&id, key) in ids.iter().zip(&query) {
        crate::cosmetics::set_remote(id, found.get(key).map(crate::cosmetics::remote_from_json));
    }
    Ok(())
}
