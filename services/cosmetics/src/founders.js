// Tebex game-store webhooks. Verify the raw bytes before trusting any field.
const MAX_BODY = 64 * 1024;
export const FOUNDER_FRAME = 6;
const ITEMS = ["founder_badge", "founder_frame"];
const UUID = /^[0-9a-f]{32}$/;
const TERMINAL_REVOCATIONS = new Set([
  "payment.refunded",
  "payment.dispute.lost",
  "payment.chargeback",
]);

function uuid(value) {
  if (typeof value !== "string") return null;
  const compact = value.toLowerCase().replaceAll("-", "");
  return UUID.test(compact) ? compact : null;
}

async function bodyBytes(request) {
  if (!request.body) return null;
  const reader = request.body.getReader();
  const bytes = new Uint8Array(MAX_BODY);
  let length = 0;
  for (;;) {
    const { value, done } = await reader.read();
    if (done) return bytes.subarray(0, length);
    if (length + value.length > MAX_BODY) {
      await reader.cancel();
      return null;
    }
    bytes.set(value, length);
    length += value.length;
  }
}

async function validSignature(body, signature, secret) {
  if (!/^[0-9a-f]{64}$/i.test(signature || "")) return false;
  const encoder = new TextEncoder();
  const digest = await crypto.subtle.digest("SHA-256", body);
  const hex = Array.from(new Uint8Array(digest), (b) => b.toString(16).padStart(2, "0")).join("");
  const key = await crypto.subtle.importKey(
    "raw", encoder.encode(secret), { name: "HMAC", hash: "SHA-256" }, false, ["verify"],
  );
  const expected = Uint8Array.from(signature.match(/../g), (pair) => Number.parseInt(pair, 16));
  return crypto.subtle.verify("HMAC", key, expected, encoder.encode(hex));
}

const options = { headers: { "cache-control": "no-store" } };

export const activePayment = `EXISTS (
  SELECT 1 FROM founder_payments AS payment
  WHERE payment.uuid = founder.uuid AND payment.revoked = 0
)`;

export function founderNumber(db, id) {
  return db.prepare(
    `SELECT number FROM founders AS founder WHERE uuid = ?1 AND ${activePayment}`,
  ).bind(id).first("number");
}

export async function getFounders(url, env) {
  const id = uuid(url.searchParams.get("u"));
  if (!id) return new Response("Invalid UUID", { status: 400 });
  const number = await founderNumber(env.DB, id);
  return Response.json({ number, items: number ? ITEMS : [] }, options);
}

export async function postTebex(request, env) {
  if (!env.TEBEX_SECRET) return new Response("Tebex is unconfigured", { status: 503 });
  const body = await bodyBytes(request);
  if (!body) return new Response("Missing or oversized body", { status: 413 });
  if (!await validSignature(body, request.headers.get("X-Signature"), env.TEBEX_SECRET)) {
    return new Response("Invalid signature", { status: 401 });
  }
  let event;
  try {
    event = JSON.parse(new TextDecoder().decode(body));
  } catch {
    return new Response("Invalid JSON", { status: 400 });
  }
  if (typeof event?.id !== "string" || event.id.length === 0 || event.id.length > 128) {
    return new Response("Invalid event ID", { status: 400 });
  }
  if (event.type === "validation.webhook") return Response.json({ id: event.id }, options);

  const payment = event.subject?.payment ?? event.subject;
  const revoked = TERMINAL_REVOCATIONS.has(event.type) ||
    (event.type === "payment.dispute.closed" && [2, 3].includes(Number(payment?.status?.id)));
  if (!revoked && event.type !== "payment.completed") return new Response(null, { status: 204 });
  const transaction = payment?.transaction_id;
  if (typeof transaction !== "string" || !/^[a-z0-9_-]{1,128}$/i.test(transaction)) {
    return new Response("Missing transaction ID", { status: 400 });
  }
  if (revoked) {
    await env.DB.prepare(
      `INSERT INTO founder_payments (transaction_id, revoked) VALUES (?1, 1)
       ON CONFLICT(transaction_id) DO UPDATE SET revoked = 1`,
    ).bind(transaction).run();
    return new Response(null, { status: 204 });
  }

  const packageId = Number(env.TEBEX_FOUNDER_PACKAGE_ID);
  if (!Number.isSafeInteger(packageId) || packageId < 1) {
    return new Response("Founder package is unconfigured", { status: 503 });
  }
  if (!Array.isArray(payment.products)) return new Response("Missing products", { status: 400 });
  const product = payment.products.find((item) => Number(item?.id) === packageId);
  if (!product) return new Response(null, { status: 204 });
  if (Number(product.quantity) !== 1) return new Response("Expected one Founder Pack", { status: 422 });
  const buyer = uuid(payment.customer?.username?.id) ?? uuid(product.username?.id);
  if (!buyer) return new Response("Missing Minecraft UUID", { status: 422 });

  // One D1 transaction. Concurrent requests serialize through SQLite, and
  // replaying a completion can neither take another number nor clear a tombstone.
  const results = await env.DB.batch([
    env.DB.prepare(
      `INSERT INTO founder_payments (transaction_id, uuid, revoked)
       VALUES (?1, ?2, 0) ON CONFLICT(transaction_id) DO NOTHING`,
    ).bind(transaction, buyer),
    env.DB.prepare(
      `INSERT INTO founders (uuid, number)
       SELECT ?2, (SELECT COALESCE(MAX(number), 0) + 1 FROM founders)
       WHERE EXISTS (SELECT 1 FROM founder_payments
                     WHERE transaction_id = ?1 AND uuid = ?2 AND revoked = 0)
         AND (SELECT COALESCE(MAX(number), 0) FROM founders) < 500
       ON CONFLICT(uuid) DO NOTHING`,
    ).bind(transaction, buyer),
    env.DB.prepare(
      `SELECT payment.revoked, payment.uuid, founder.number FROM founder_payments AS payment
       LEFT JOIN founders AS founder ON founder.uuid = payment.uuid
       WHERE payment.transaction_id = ?1`,
    ).bind(transaction),
  ]);
  const result = results[2].results[0];
  if (result.revoked) return new Response(null, { status: 204 });
  if (result.uuid !== buyer) return new Response("Transaction already bound", { status: 409 });
  if (!result.number) return new Response("Founder Pack sold out", { status: 409 });
  return Response.json({ number: result.number }, options);
}
