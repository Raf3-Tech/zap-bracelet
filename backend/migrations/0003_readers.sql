CREATE TABLE IF NOT EXISTS readers (
    id          TEXT        NOT NULL PRIMARY KEY DEFAULT gen_random_uuid()::text,
    device_id   TEXT        NOT NULL UNIQUE,
    secret_hash TEXT        NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_readers_device_id ON readers(device_id);
