-- One row per Bob player who wears something; looked up by UUID only.
CREATE TABLE IF NOT EXISTS cosmetics (
  uuid TEXT PRIMARY KEY,
  wear TEXT NOT NULL,
  updated INTEGER NOT NULL
);

-- The latest ping per player, kept 15 seconds.
CREATE TABLE IF NOT EXISTS markers (
  uuid TEXT PRIMARY KEY,
  server TEXT NOT NULL,
  x INTEGER NOT NULL,
  y INTEGER NOT NULL,
  z INTEGER NOT NULL,
  placed INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS markers_server ON markers (server, placed);

-- The dance each player is doing, for Crowd Sync; kept 2 minutes past the
-- last word from them.
CREATE TABLE IF NOT EXISTS emotes (
  uuid TEXT PRIMARY KEY,
  server TEXT NOT NULL,
  emote TEXT NOT NULL,
  started INTEGER NOT NULL,
  seen INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS emotes_server ON emotes (server, seen);

-- Hypixel network level and Bed Wars stars; level NULL for no record.
CREATE TABLE IF NOT EXISTS stats (
  uuid TEXT PRIMARY KEY,
  level REAL,
  bw INTEGER,
  fetched INTEGER NOT NULL
);

-- The best tier per player on the public tier list.
CREATE TABLE IF NOT EXISTS tiers (
  uuid TEXT PRIMARY KEY,
  tier TEXT NOT NULL,
  updated INTEGER NOT NULL
);

-- Numbers are permanent and never recycled. Transaction tombstones stop an
-- out-of-order completion or retry from restoring a refunded purchase.
CREATE TABLE IF NOT EXISTS founders (
  uuid TEXT PRIMARY KEY,
  number INTEGER NOT NULL UNIQUE CHECK (number BETWEEN 1 AND 500)
);

CREATE TABLE IF NOT EXISTS founder_payments (
  transaction_id TEXT PRIMARY KEY,
  uuid TEXT,
  revoked INTEGER NOT NULL CHECK (revoked IN (0, 1))
);
CREATE INDEX IF NOT EXISTS founder_payments_owner ON founder_payments (uuid, revoked);
