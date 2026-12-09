# Bob cosmetics service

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
