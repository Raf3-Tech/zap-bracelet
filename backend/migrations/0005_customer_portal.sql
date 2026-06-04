-- Customer self-service portal: phone+PIN auth, spending controls, lost-device
-- freeze, and DB-backed sessions.

-- ── Account auth + spending controls ───────────────────────────────────────
-- pin_hash: SHA-256 hex of the customer's PIN (same scheme as readers.secret_hash).
-- daily_limit_tambala:   NULL = no cap; otherwise max successful+pending spend per day.
-- pin_threshold_tambala: NULL = never; otherwise taps above this require the PIN.
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS pin_hash              TEXT;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS daily_limit_tambala   BIGINT;
ALTER TABLE accounts ADD COLUMN IF NOT EXISTS pin_threshold_tambala BIGINT;

-- ── Lost / stolen bracelet freeze ──────────────────────────────────────────
-- A frozen device rejects taps (HTTP 403) without contacting the provider.
ALTER TABLE devices ADD COLUMN IF NOT EXISTS frozen BOOLEAN NOT NULL DEFAULT FALSE;

-- ── Customer sessions (bearer tokens) ──────────────────────────────────────
CREATE TABLE IF NOT EXISTS sessions (
  token      TEXT NOT NULL PRIMARY KEY,
  account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  expires_at TIMESTAMPTZ NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_sessions_account ON sessions(account_id);
CREATE INDEX IF NOT EXISTS idx_sessions_expiry  ON sessions(expires_at);
