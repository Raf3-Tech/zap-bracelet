-- devices.amount_tambala was created as INTEGER in 0002, but models::Device
-- decodes it as i64 (and tambala values are stored as BIGINT everywhere else,
-- e.g. transactions.amount_tambala). The i4->i8 mismatch made GET /api/devices/{uid}
-- fail to decode the row. Widen to BIGINT to match the model.
ALTER TABLE devices ALTER COLUMN amount_tambala TYPE BIGINT;
