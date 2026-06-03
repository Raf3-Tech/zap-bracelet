CREATE TABLE IF NOT EXISTS accounts (
    id          TEXT        NOT NULL PRIMARY KEY,
    phone       TEXT        NOT NULL UNIQUE,
    provider    TEXT        NOT NULL CHECK (provider IN ('airtel', 'mpamba')),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS devices (
    uid           TEXT        NOT NULL PRIMARY KEY,
    account_id    TEXT        NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
    label         TEXT,
    registered_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS transactions (
    id              TEXT        NOT NULL PRIMARY KEY,
    device_uid      TEXT        NOT NULL REFERENCES devices(uid),
    account_id      TEXT        NOT NULL REFERENCES accounts(id),
    provider        TEXT        NOT NULL CHECK (provider IN ('airtel', 'mpamba')),
    amount_tambala  BIGINT      NOT NULL CHECK (amount_tambala > 0),
    status          TEXT        NOT NULL DEFAULT 'pending'
                                CHECK (status IN ('pending', 'success', 'failed', 'cancelled')),
    txn_id_ext      TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_devices_account      ON devices(account_id);
CREATE INDEX IF NOT EXISTS idx_transactions_device  ON transactions(device_uid);
CREATE INDEX IF NOT EXISTS idx_transactions_account ON transactions(account_id);
CREATE INDEX IF NOT EXISTS idx_transactions_created ON transactions(created_at DESC);
