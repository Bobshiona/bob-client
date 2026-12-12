# Bob Client service

A Cloudflare Worker with a D1 table that stores which cosmetics each Bob player
wears, so Bob players see each other's. It runs within Cloudflare's free plan.

- `GET /v1/cosmetics?u=<uuid>,...` returns what up to 100 players wear (model ids
  by slot and the nametag frame). Players with nothing saved are left out.
- `POST /v1/cosmetics` saves the caller's choices. The client first calls
  Mojang's session `join` with a random server id, exactly as when joining an
  online-mode server, and the service confirms the account with Mojang's
  `hasJoined`. Access tokens never reach this service.

The client side is `crates/horizon-189-client/src/cosmetics_sync.rs`. It
publishes when your choices have been still for 3 seconds, and asks about
players around you at most every 5 seconds, each player at most every 10
minutes. Offline sessions do neither. `BOB_COSMETICS_URL` points a build at
another deployment.

## Deploying

```sh
npm install
npx wrangler login
npx wrangler d1 create bob-cosmetics   # once; put its id in wrangler.toml
npx wrangler d1 execute bob-cosmetics --remote --file schema.sql
npx wrangler deploy
```

## More routes (HANDOFF 184)

- `POST /v1/cosmetics` also returns a ticket, proof of the account for 12
  hours, signed with the `TICKET_SECRET` secret.
- `POST /v1/markers` (ticket, server, block) and `GET /v1/markers?s=&u=`:
  pings kept 15 seconds, asked for by teammates only.
- `GET /v1/stats?u=`: Hypixel network level and Bed Wars stars, cached 6
  hours. Set a key with `npx wrangler secret put HYPIXEL_KEY`; without one
  the answer is empty.
- `GET /v1/tiers?u=`: the best tier on mcpvp.com's public tier list, which
  the scheduled handler (`[triggers]` in `wrangler.toml`) refreshes every 6
  hours.

After changing `schema.sql`, run it again with `d1 execute ... --remote`.

## Crowd Sync (HANDOFF 212)

- `POST /v1/emotes` (ticket, server, emote id or "" to stop) and
  `GET /v1/emotes?s=&u=`: the dance each Bob player is doing and how long ago
  it started, kept 2 minutes past the last word. Clients ask only while a Bob
  player is in view, every 3 seconds, so another Bob player's dance shows and
  a dance started beside it lands on its beat.

## Founder Pack

The client is free. In Tebex, configure the optional Founder Pack as a
one-time **USD $14.99** package with global inventory of **500** and at most
one per Minecraft account. Set the no-voluntary-refunds policy in Tebex,
subject to its required refund and dispute handling. Server-side allocation
also caps the edition at 500. An issued number stays reserved after revocation.

Before deployment, set `TEBEX_FOUNDER_PACKAGE_ID` to the numeric package ID
in your Worker environment and put the endpoint secret in `TEBEX_SECRET`
with Wrangler. Apply `schema.sql` and subscribe `POST /v1/tebex` to payment
completion, refund and dispute loss. The endpoint responds to validation
after verifying Tebex's signature over the hex SHA-256 digest of the raw
body. [Tebex webhook documentation](https://docs.tebex.io/developers/webhooks/overview)

`GET /v1/founders?u=<minecraft-uuid>` returns a number (or null) and owned
item IDs. It does not expose transaction or billing data. Transactions only
bind to the Minecraft UUID in the signed payment. If the store sends a paid
order after all seats are allocated, the endpoint returns 409 for reconciliation.
Configure the stock limit in the store before opening checkout.

Run `npm test` with Node 24+ for the local signed webhook and SQLite tests.
