//! Bob cosmetics sync: publishes what the local player wears and fetches
//! what other Bob players around them wear, from the cosmetics service
//! (`services/cosmetics`), on a thread of its own.
//!
//! Publishing proves the account the way an online-mode server does: the
//! client calls Mojang's session `join` with a random server id, and the
//! service asks Mojang's `hasJoined` for the account's UUID. The access
//! token goes only to Mojang. Offline sessions publish and fetch nothing.
use horizon_auth::Session;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher};
use std::sync::{Arc, mpsc};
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

fn service() -> String {
    std::env::var("BOB_COSMETICS_URL").unwrap_or_else(|_| SERVICE.to_owned())
}

enum Job {
    Publish(Arc<Session>, serde_json::Value),
    Fetch(Vec<u128>),
}

pub struct Sync {
    jobs: mpsc::Sender<Job>,
    published: Option<serde_json::Value>,
    /// The latest choices and when they last changed.
    pending: Option<(serde_json::Value, Instant)>,
    asked: HashMap<u128, Instant>,
    last_fetch: Option<Instant>,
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
                        Job::Fetch(ids) => {
                            if let Err(error) = fetch(&agent, &ids) {
                                eprintln!("COSMETICS_FETCH_FAILED {error}");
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
    agent
        .post(&service())
        .send_json(serde_json::json!({
            "name": session.profile.username,
            "serverId": server_id,
            "wear": wear,
        }))
        .map_err(|e| match e {
            ureq::Error::Status(code, _) => format!("HTTP {code}"),
            other => other.kind().to_string(),
        })?;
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
