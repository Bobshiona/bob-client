import { test } from "node:test";
import assert from "node:assert/strict";
import { createHash, createHmac } from "node:crypto";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import worker from "./index.js";

function fixture() {
  const sqlite = new DatabaseSync(":memory:");
  sqlite.exec(readFileSync(new URL("../schema.sql", import.meta.url), "utf8"));
  const DB = {
    prepare(sql) {
      return {
        bind(...values) {
          const args = Object.fromEntries(values.map((value, index) => [`?${index + 1}`, value]));
          const statement = sqlite.prepare(sql);
          return {
            run: () => statement.run(args),
            all: () => ({ results: statement.all(args) }),
            first: (key) => statement.get(args)?.[key] ?? null,
          };
        },
      };
    },
    batch(statements) {
      sqlite.exec("BEGIN IMMEDIATE");
      try {
        const result = statements.map((statement) => statement.all());
        sqlite.exec("COMMIT");
        return result;
      } catch (error) {
        sqlite.exec("ROLLBACK");
        throw error;
      }
    },
  };
  const env = { DB, TEBEX_SECRET: "fixture-only", TEBEX_FOUNDER_PACKAGE_ID: "77" };
  const request = (path, options) => worker.fetch(new Request(`https://fixture.test/v1/${path}`, options), env);
  function send(type, payment, sign = true) {
    const body = JSON.stringify({ id: "fixture-event", type, subject: payment });
    const sha256 = createHash("sha256").update(body).digest("hex");
    const signature = createHmac("sha256", env.TEBEX_SECRET).update(sign ? sha256 : body).digest("hex");
    return request("tebex", { method: "POST", body, headers: { "X-Signature": signature } });
  }
  return { sqlite, send, request };
}

const account = (number) => number.toString(16).padStart(32, "0");
function payment(transaction_id, id, packageId = 77) {
  return { transaction_id, customer: { username: { id } }, products: [{ id: packageId, quantity: 1 }] };
}

test("validation verifies the exact Tebex signature before echoing its ID", async () => {
  const { sqlite, send } = fixture();
  assert.equal((await send("validation.webhook", {}, false)).status, 401);
  assert.deepEqual(await (await send("validation.webhook", {})).json(), { id: "fixture-event" });
  sqlite.close();
});

test("Founder numbers are unique, purchase retries are idempotent, and refunds revoke", async () => {
  const { sqlite, send, request } = fixture();
  const own = account(1);
  const other = account(2);
  assert.equal((await send("payment.completed", payment("noise", own, 99))).status, 204);
  const first = payment("first", own);
  const response = await Promise.all([
    send("payment.completed", first),
    send("payment.completed", first),
    send("payment.completed", payment("other", other)),
  ]);
  const [a, retry, b] = await Promise.all(response.map((r) => r.json()));
  assert.equal(a.number, retry.number);
  assert.deepEqual([a.number, b.number].sort(), [1, 2]);
  const entitlement = async () => (await request(`founders?u=${own}`)).json();
  assert.deepEqual(await entitlement(), { number: a.number, items: ["founder_badge", "founder_frame"] });
  sqlite.prepare("INSERT INTO cosmetics VALUES (?, ?, ?)").run(own, '{"frame":6}', 0);
  assert.equal((await (await request(`cosmetics?u=${own}`)).json())[own].frame, 6);
  assert.equal((await send("payment.refunded", { transaction_id: "first" })).status, 204);
  assert.equal((await send("payment.completed", first)).status, 204);
  assert.deepEqual(await entitlement(), { number: null, items: [] });
  assert.equal((await (await request(`cosmetics?u=${own}`)).json())[own].frame, 0);
  assert.equal((await send("payment.dispute.lost", { payment: { transaction_id: "later" } })).status, 204);
  assert.equal((await send("payment.completed", payment("later", own))).status, 204);
  assert.deepEqual(await entitlement(), { number: null, items: [] });
  sqlite.close();
});

test("the final two seats fill under concurrent completions and never recycle", async () => {
  const { sqlite, send } = fixture();
  const seed = sqlite.prepare("INSERT INTO founders VALUES (?, ?)");
  for (let i = 1; i < 499; i++) seed.run(account(i), i);
  const answers = await Promise.all([499, 500, 501].map((i) => send("payment.completed", payment(`tx-${i}`, account(i)))));
  assert.deepEqual(answers.map((r) => r.status).sort(), [200, 200, 409]);
  assert.equal(sqlite.prepare("SELECT MAX(number) AS n FROM founders").get().n, 500);
  const assigned = sqlite.prepare("SELECT uuid FROM founders WHERE number = 500").get().uuid;
  const original = Number.parseInt(assigned, 16);
  await send("payment.refunded", { transaction_id: `tx-${original}` });
  assert.equal((await send("payment.completed", payment("overflow", account(502)))).status, 409);
  sqlite.close();
});
