// Bob Client cosmetics service: which cosmetics each Bob player wears, so
// Bob players see each other's.
//
// GET  /v1/cosmetics?u=<uuid>,<uuid>,...  (up to 100, 32 hex digits each)
//      -> {"<uuid>": {"hat": "crown", "back": "", "cape": "", "pet": "", "frame": 2}, ...}
//      Players with nothing saved are left out.
// POST /v1/cosmetics  {"name": "<username>", "serverId": "<hash>", "wear": {...}}
//      The client first calls Mojang's session `join` with its own access
//      token and `serverId`, exactly as when joining an online-mode server;
//      here `hasJoined` confirms the account and gives its UUID. No token
//      ever reaches this service.

const UUID = /^[0-9a-f]{32}$/;
const NAME = /^[A-Za-z0-9_]{1,16}$/;
const SERVER_ID = /^-?[0-9a-f]{1,40}$/;
const ID = /^[a-z0-9_]{0,32}$/;
const SLOTS = ["hat", "back", "cape", "pet"];

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    if (url.pathname === "/v1/cosmetics") {
      if (request.method === "GET") return get(url, env);
      if (request.method === "POST") return post(request, env);
      return text("Method not allowed", 405);
    }
    if (url.pathname === "/") return text("Bob Client cosmetics", 200);
    return text("Not found", 404);
  },
};

async function get(url, env) {
  const ids = [
    ...new Set(
      (url.searchParams.get("u") || "")
        .toLowerCase()
        .split(",")
        .filter((id) => UUID.test(id)),
    ),
  ].slice(0, 100);
  const out = {};
  if (ids.length > 0) {
    const marks = ids.map((_, i) => `?${i + 1}`).join(",");
    const { results } = await env.DB.prepare(
      `SELECT uuid, wear FROM cosmetics WHERE uuid IN (${marks})`,
    )
      .bind(...ids)
      .all();
    for (const row of results) {
      try {
        out[row.uuid] = JSON.parse(row.wear);
      } catch {
        // A bad row is skipped, never served.
      }
    }
  }
  return json(out, "public, max-age=60");
}

async function post(request, env) {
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
  return json({ ok: true, uuid }, "no-store");
}

function json(value, cache) {
  return new Response(JSON.stringify(value), {
    headers: { "content-type": "application/json", "cache-control": cache },
  });
}

function text(body, status) {
  return new Response(body, { status, headers: { "content-type": "text/plain" } });
}
