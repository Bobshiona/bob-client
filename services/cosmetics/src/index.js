import { FOUNDER_FRAME, activePayment, founderNumber, getFounders, postTebex } from "./founders.js";

// Bob Client service: cosmetics, markers, Levelhead stats and tier tags.
//
// GET  /v1/cosmetics?u=<uuid>,<uuid>,...  (up to 100, 32 hex digits each)
//      -> {"<uuid>": {"hat": "crown", "back": "", "cape": "", "pet": "", "frame": 2}, ...}
//      Players with nothing saved are left out.
// POST /v1/cosmetics  {"name": "<username>", "serverId": "<hash>", "wear": {...}}
//      The client first calls Mojang's session `join` with its own access
//      token and `serverId`, exactly as when joining an online-mode server;
//      here `hasJoined` confirms the account and gives its UUID. No token
//      ever reaches this service. The answer carries a ticket: proof of that
//      UUID for 12 hours, for the marker calls below.
//
// POST /v1/markers  {"ticket": "...", "server": "<host>", "at": [x, y, z]}
//      A ping, kept for 15 seconds.
// GET  /v1/markers?s=<host>&u=<uuid>,...
//      -> {"<uuid>": {"at": [x, y, z], "age": <ms>}}: pings by those players
//      on that server in the last 15 seconds. The client asks only about its
//      own teammates.
//
// POST /v1/emotes  {"ticket": "...", "server": "<host>", "emote": "<id>" or ""}
//      The emote the player started (or "" when it ends), kept 2 minutes;
//      the client says it again every 90 seconds while still dancing.
// GET  /v1/emotes?s=<host>&u=<uuid>,...
//      -> {"<uuid>": {"emote": "<id>", "age": <ms since it started>}}: for
//      Crowd Sync, which starts a dance on the beat of one nearby.
//
// GET  /v1/stats?u=<uuid>,...  -> {"<uuid>": {"level": 123.4, "bw": 512}}
//      Hypixel network level and Bed Wars stars, cached 6 hours. Needs the
//      HYPIXEL_KEY secret; without it nothing is fetched and the map is empty.
// GET  /v1/tiers?u=<uuid>,...  -> {"<uuid>": "HT1"}
//      The best tier on the public tier list (mcpvp.com), refreshed by the
//      scheduled handler every 6 hours.

const UUID = /^[0-9a-f]{32}$/;
const NAME = /^[A-Za-z0-9_]{1,16}$/;
const SERVER_ID = /^-?[0-9a-f]{1,40}$/;
const ID = /^[a-z0-9_]{0,32}$/;
const HOST = /^[a-z0-9.-]{1,253}(:[0-9]{1,5})?$/;
const SLOTS = ["hat", "back", "cape", "pet"];
const TICKET_LIFE = 12 * 3600 * 1000;
const MARKER_LIFE = 15 * 1000;
const EMOTE_LIFE = 120 * 1000;
const EMOTE = /^emote_[a-z0-9_]{1,40}$/;
const STATS_LIFE = 6 * 3600 * 1000;
const STATS_MISSES = 10;
const TIER_ORDER = ["HT1", "LT1", "HT2", "LT2", "HT3", "LT3", "HT4", "LT4", "HT5", "LT5"];

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const route = `${request.method} ${url.pathname}`;
    switch (route) {
      case "POST /v1/tebex":
        return postTebex(request, env);
      case "GET /v1/founders":
        return getFounders(url, env);
      case "GET /v1/cosmetics":
        return getCosmetics(url, env);
      case "POST /v1/cosmetics":
        return postCosmetics(request, env);
      case "GET /v1/markers":
        return getMarkers(url, env);
      case "POST /v1/markers":
        return postMarker(request, env);
      case "GET /v1/emotes":
        return getEmotes(url, env);
      case "POST /v1/emotes":
        return postEmote(request, env);
      case "GET /v1/stats":
        return getStats(url, env);
      case "GET /v1/tiers":
        return getTiers(url, env);
      case "GET /":
        return text("Bob Client service", 200);
      default:
        return text("Not found", 404);
    }
  },

  async scheduled(_event, env) {
    await refreshTiers(env);
  },
};

function uuids(url) {
  return [
    ...new Set(
      (url.searchParams.get("u") || "")
        .toLowerCase()
        .split(",")
        .filter((id) => UUID.test(id)),
    ),
  ].slice(0, 100);
}

function marks(list, from = 1) {
  return list.map((_, i) => `?${i + from}`).join(",");
}

async function getCosmetics(url, env) {
  const ids = uuids(url);
  const out = {};
  if (ids.length > 0) {
    const { results } = await env.DB.prepare(
      `SELECT cosmetics.uuid, wear, ${activePayment} AS founder_active
       FROM cosmetics LEFT JOIN founders AS founder ON founder.uuid = cosmetics.uuid
       WHERE cosmetics.uuid IN (${marks(ids)})`,
    )
      .bind(...ids)
      .all();
    for (const row of results) {
      try {
        const wear = JSON.parse(row.wear);
        if (!wear || typeof wear !== "object") continue;
        if (wear.frame === FOUNDER_FRAME && !row.founder_active) wear.frame = 0;
        out[row.uuid] = wear;
      } catch {
        // A bad row is skipped, never served.
      }
    }
  }
  return json(out, "public, max-age=60");
}

async function postCosmetics(request, env) {
  let body;
  try {
    body = await request.json();
  } catch {
    return text("Bad request", 400);
  }
  const { name, serverId, wear } = body || {};
  if (!NAME.test(name || "") || !SERVER_ID.test(serverId || "") || typeof wear !== "object") {
    return text("Bad request", 400);
  }
  const clean = {};
  for (const slot of SLOTS) {
    const id = typeof wear[slot] === "string" ? wear[slot] : "";
    if (!ID.test(id)) return text("Bad request", 400);
    clean[slot] = id;
  }
  const frame = Number.isInteger(wear.frame) ? wear.frame : 0;
  clean.frame = Math.max(0, Math.min(15, frame));

  const check = await fetch(
    "https://sessionserver.mojang.com/session/minecraft/hasJoined?username=" +
      encodeURIComponent(name) +
      "&serverId=" +
      encodeURIComponent(serverId),
  );
  if (check.status !== 200) return text("Not verified", 403);
  const profile = await check.json();
  const uuid = String(profile.id || "").toLowerCase();
  if (!UUID.test(uuid)) return text("Not verified", 403);

  if (clean.frame === FOUNDER_FRAME && !await founderNumber(env.DB, uuid)) clean.frame = 0;

  const nothing = SLOTS.every((slot) => clean[slot] === "") && clean.frame === 0;
  if (nothing) {
    await env.DB.prepare("DELETE FROM cosmetics WHERE uuid = ?1").bind(uuid).run();
  } else {
    await env.DB.prepare(
      "INSERT INTO cosmetics (uuid, wear, updated) VALUES (?1, ?2, ?3) " +
        "ON CONFLICT(uuid) DO UPDATE SET wear = ?2, updated = ?3",
    )
      .bind(uuid, JSON.stringify(clean), Date.now())
      .run();
  }
  const ticket = env.TICKET_SECRET ? await makeTicket(env, uuid) : null;
  return json({ ok: true, uuid, ticket }, "no-store");
}

// Tickets: "<uuid>.<expiry ms>.<hex HMAC-SHA256 of the two>".
async function hmac(env, message) {
  const key = await crypto.subtle.importKey(
    "raw",
    new TextEncoder().encode(env.TICKET_SECRET),
    { name: "HMAC", hash: "SHA-256" },
    false,
    ["sign"],
  );
  const sig = await crypto.subtle.sign("HMAC", key, new TextEncoder().encode(message));
  return [...new Uint8Array(sig)].map((b) => b.toString(16).padStart(2, "0")).join("");
}

async function makeTicket(env, uuid) {
  const body = `${uuid}.${Date.now() + TICKET_LIFE}`;
  return `${body}.${await hmac(env, body)}`;
}

async function checkTicket(env, ticket) {
  if (!env.TICKET_SECRET || typeof ticket !== "string" || ticket.length > 200) return null;
  const [uuid, expiry, sig] = ticket.split(".");
  if (!UUID.test(uuid || "") || !/^[0-9]{1,15}$/.test(expiry || "")) return null;
  if (Number(expiry) < Date.now()) return null;
  const want = await hmac(env, `${uuid}.${expiry}`);
  if (want.length !== (sig || "").length) return null;
  let diff = 0;
  for (let i = 0; i < want.length; i++) diff |= want.charCodeAt(i) ^ sig.charCodeAt(i);
  return diff === 0 ? uuid : null;
}

async function postMarker(request, env) {
  let body;
  try {
    body = await request.json();
  } catch {
    return text("Bad request", 400);
  }
  const { ticket, server, at } = body || {};
  const host = String(server || "").toLowerCase();
  const ok =
    HOST.test(host) &&
    Array.isArray(at) &&
    at.length === 3 &&
    at.every((v) => Number.isInteger(v) && Math.abs(v) <= 30000000);
  if (!ok) return text("Bad request", 400);
  const uuid = await checkTicket(env, ticket);
  if (!uuid) return text("Not verified", 403);
  const now = Date.now();
  await env.DB.batch([
    env.DB.prepare(
      "INSERT INTO markers (uuid, server, x, y, z, placed) VALUES (?1, ?2, ?3, ?4, ?5, ?6) " +
        "ON CONFLICT(uuid) DO UPDATE SET server = ?2, x = ?3, y = ?4, z = ?5, placed = ?6",
    ).bind(uuid, host, at[0], at[1], at[2], now),
    env.DB.prepare("DELETE FROM markers WHERE placed < ?1").bind(now - MARKER_LIFE),
  ]);
  return json({ ok: true }, "no-store");
}

async function getMarkers(url, env) {
  const host = String(url.searchParams.get("s") || "").toLowerCase();
  const ids = uuids(url);
  const out = {};
  if (HOST.test(host) && ids.length > 0) {
    const now = Date.now();
    const { results } = await env.DB.prepare(
      `SELECT uuid, x, y, z, placed FROM markers WHERE server = ?1 AND placed >= ?2 ` +
        `AND uuid IN (${marks(ids, 3)})`,
    )
      .bind(host, now - MARKER_LIFE, ...ids)
      .all();
    for (const row of results) {
      out[row.uuid] = { at: [row.x, row.y, row.z], age: now - row.placed };
    }
  }
  return json(out, "no-store");
}

async function postEmote(request, env) {
  let body;
  try {
    body = await request.json();
  } catch {
    return text("Bad request", 400);
  }
  const { ticket, server, emote } = body || {};
  const host = String(server || "").toLowerCase();
  const id = typeof emote === "string" ? emote : "";
  if (!HOST.test(host) || (id !== "" && !EMOTE.test(id))) return text("Bad request", 400);
  const uuid = await checkTicket(env, ticket);
  if (!uuid) return text("Not verified", 403);
  const now = Date.now();
  // A repeat of the dance already playing keeps its start, so the beat holds.
  await env.DB.batch([
    id === ""
      ? env.DB.prepare("DELETE FROM emotes WHERE uuid = ?1").bind(uuid)
      : env.DB.prepare(
          "INSERT INTO emotes (uuid, server, emote, started, seen) VALUES (?1, ?2, ?3, ?4, ?4) " +
            "ON CONFLICT(uuid) DO UPDATE SET started = CASE WHEN emote = ?3 AND server = ?2 " +
            "THEN started ELSE ?4 END, server = ?2, emote = ?3, seen = ?4",
        ).bind(uuid, host, id, now),
    env.DB.prepare("DELETE FROM emotes WHERE seen < ?1").bind(now - EMOTE_LIFE),
  ]);
  return json({ ok: true }, "no-store");
}

async function getEmotes(url, env) {
  const host = String(url.searchParams.get("s") || "").toLowerCase();
  const ids = uuids(url);
  const out = {};
  if (HOST.test(host) && ids.length > 0) {
    const now = Date.now();
    const { results } = await env.DB.prepare(
      `SELECT uuid, emote, started FROM emotes WHERE server = ?1 AND seen >= ?2 ` +
        `AND uuid IN (${marks(ids, 3)})`,
    )
      .bind(host, now - EMOTE_LIFE, ...ids)
      .all();
    for (const row of results) {
      out[row.uuid] = { emote: row.emote, age: now - row.started };
    }
  }
  return json(out, "no-store");
}

// Hypixel's network level from its experience (the formula Hypixel's own
// site uses): sqrt(2 * exp + 30625) / 50 - 2.5.
function networkLevel(exp) {
  return Math.sqrt(2 * Math.max(0, exp) + 30625) / 50 - 2.5;
}

async function getStats(url, env) {
  const ids = uuids(url);
  const out = {};
  if (ids.length === 0) return json(out, "no-store");
  const now = Date.now();
  const { results } = await env.DB.prepare(
    `SELECT uuid, level, bw, fetched FROM stats WHERE uuid IN (${marks(ids)})`,
  )
    .bind(...ids)
    .all();
  const fresh = new Set();
  for (const row of results) {
    if (now - row.fetched < STATS_LIFE) fresh.add(row.uuid);
    if (row.level !== null) out[row.uuid] = { level: row.level, bw: row.bw };
  }
  if (env.HYPIXEL_KEY) {
    const misses = ids.filter((id) => !fresh.has(id)).slice(0, STATS_MISSES);
    const writes = [];
    for (const id of misses) {
      const answer = await fetch(`https://api.hypixel.net/v2/player?uuid=${id}`, {
        headers: { "API-Key": env.HYPIXEL_KEY },
      });
      if (answer.status === 429) break;
      if (answer.status !== 200) continue;
      const data = await answer.json();
      const player = data && data.player;
      // Nicked and unknown players have no record: cached as nothing.
      const level = player ? Math.round(networkLevel(player.networkExp || 0) * 10) / 10 : null;
      const bw = player && player.achievements ? player.achievements.bedwars_level || 0 : null;
      if (level !== null) out[id] = { level, bw };
      writes.push(
        env.DB.prepare(
          "INSERT INTO stats (uuid, level, bw, fetched) VALUES (?1, ?2, ?3, ?4) " +
            "ON CONFLICT(uuid) DO UPDATE SET level = ?2, bw = ?3, fetched = ?4",
        ).bind(id, level, bw, now),
      );
    }
    if (writes.length > 0) await env.DB.batch(writes);
  }
  return json(out, "no-store");
}

async function getTiers(url, env) {
  const ids = uuids(url);
  const out = {};
  if (ids.length > 0) {
    const { results } = await env.DB.prepare(
      `SELECT uuid, tier FROM tiers WHERE uuid IN (${marks(ids)})`,
    )
      .bind(...ids)
      .all();
    for (const row of results) out[row.uuid] = row.tier;
  }
  return json(out, "public, max-age=600");
}

// Every player on the tier list with their best tier, 100 a page.
async function refreshTiers(env) {
  const best = new Map();
  let offset = 0;
  for (let page = 0; page < 40; page++) {
    const answer = await fetch(`https://www.mcpvp.com/tiers/data?offset=${offset}`);
    if (answer.status !== 200) return;
    const data = await answer.json();
    for (const player of data.players || []) {
      const uuid = String(player.uuid || "").toLowerCase();
      if (!UUID.test(uuid)) continue;
      const ranks = Object.values(player.kitRanks || {}).filter((r) => TIER_ORDER.includes(r));
      ranks.sort((a, b) => TIER_ORDER.indexOf(a) - TIER_ORDER.indexOf(b));
      if (ranks.length > 0) best.set(uuid, ranks[0]);
    }
    if (!data.hasMore) break;
    offset = data.nextOffset;
  }
  if (best.size === 0) return;
  const now = Date.now();
  const writes = [...best].map(([uuid, tier]) =>
    env.DB.prepare(
      "INSERT INTO tiers (uuid, tier, updated) VALUES (?1, ?2, ?3) " +
        "ON CONFLICT(uuid) DO UPDATE SET tier = ?2, updated = ?3",
    ).bind(uuid, tier, now),
  );
  for (let i = 0; i < writes.length; i += 100) await env.DB.batch(writes.slice(i, i + 100));
  await env.DB.prepare("DELETE FROM tiers WHERE updated < ?1").bind(now).run();
}

function json(value, cache) {
  return new Response(JSON.stringify(value), {
    headers: { "content-type": "application/json", "cache-control": cache },
  });
}

function text(body, status) {
  return new Response(body, { status, headers: { "content-type": "text/plain" } });
}
