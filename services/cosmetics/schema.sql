-- One row per Bob player who wears something; looked up by UUID only.
CREATE TABLE IF NOT EXISTS cosmetics (
  uuid TEXT PRIMARY KEY,
  wear TEXT NOT NULL,
  updated INTEGER NOT NULL
);
