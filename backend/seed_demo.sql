-- seed_demo.sql
-- ZAP Demo Seed — investor presentation data
-- Run: psql "$DATABASE_URL" -f backend/seed_demo.sql

BEGIN;

-- ── READERS ──────────────────────────────────────────────────────────────
INSERT INTO readers (id, device_id, secret_hash, created_at) VALUES
  ('r-001', 'reader-blantyre-01', 'demo_hash_blantyre_01', NOW() - INTERVAL '14 days'),
  ('r-002', 'reader-lilongwe-01', 'demo_hash_lilongwe_01', NOW() - INTERVAL '10 days')
ON CONFLICT (device_id) DO NOTHING;

-- ── ACCOUNTS ─────────────────────────────────────────────────────────────
INSERT INTO accounts (id, phone, provider, created_at) VALUES
  ('acc-001', '+265991234567', 'airtel', NOW() - INTERVAL '13 days'),
  ('acc-002', '+265888765432', 'mpamba', NOW() - INTERVAL '12 days'),
  ('acc-003', '+265991345678', 'airtel', NOW() - INTERVAL '11 days'),
  ('acc-004', '+265888901234', 'mpamba', NOW() - INTERVAL '10 days'),
  ('acc-005', '+265991567890', 'airtel', NOW() - INTERVAL  '9 days'),
  ('acc-006', '+265888234567', 'mpamba', NOW() - INTERVAL  '9 days'),
  ('acc-007', '+265991678901', 'airtel', NOW() - INTERVAL  '8 days'),
  ('acc-008', '+265888345678', 'mpamba', NOW() - INTERVAL  '7 days'),
  ('acc-009', '+265991789012', 'airtel', NOW() - INTERVAL  '7 days'),
  ('acc-010', '+265888456789', 'airtel', NOW() - INTERVAL  '6 days'),
  ('acc-011', '+265991890123', 'mpamba', NOW() - INTERVAL  '6 days'),
  ('acc-012', '+265888567890', 'airtel', NOW() - INTERVAL  '5 days'),
  ('acc-013', '+265991901234', 'airtel', NOW() - INTERVAL  '5 days'),
  ('acc-014', '+265888678901', 'mpamba', NOW() - INTERVAL  '4 days'),
  ('acc-015', '+265991012345', 'airtel', NOW() - INTERVAL  '4 days')
ON CONFLICT (id) DO NOTHING;

-- ── DEVICES (bracelets) ───────────────────────────────────────────────────
-- amount_tambala = MWK × 100.
INSERT INTO devices (uid, account_id, amount_tambala, registered_at) VALUES
  ('a3ff1209', 'acc-001', 100000, NOW() - INTERVAL '13 days'),
  ('b72c8841', 'acc-002', 200000, NOW() - INTERVAL '12 days'),
  ('e95acc30', 'acc-003', 300000, NOW() - INTERVAL '11 days'),
  ('f2bb441e', 'acc-004', 150000, NOW() - INTERVAL '10 days'),
  ('4837c290', 'acc-005', 500000, NOW() - INTERVAL  '9 days'),
  ('c1943dfa', 'acc-006',  50000, NOW() - INTERVAL  '9 days'),
  ('d401be77', 'acc-007',  75000, NOW() - INTERVAL  '8 days'),
  ('5a2dd318', 'acc-008', 100000, NOW() - INTERVAL  '7 days'),
  ('6cf30042', 'acc-009', 250000, NOW() - INTERVAL  '7 days'),
  ('7be85e6a', 'acc-010', 100000, NOW() - INTERVAL  '6 days'),
  ('8dc7a891', 'acc-011', 200000, NOW() - INTERVAL  '6 days'),
  ('9ed4f023', 'acc-012',  75000, NOW() - INTERVAL  '5 days'),
  ('0fe1b345', 'acc-013', 150000, NOW() - INTERVAL  '5 days'),
  ('1aa96780', 'acc-014', 100000, NOW() - INTERVAL  '4 days'),
  ('2bf6d901', 'acc-015', 300000, NOW() - INTERVAL  '4 days')
ON CONFLICT (uid) DO NOTHING;

-- ── TRANSACTIONS ─────────────────────────────────────────────────────────

-- today (last 3 hours)
INSERT INTO transactions (id, device_uid, account_id, amount_tambala, provider, status, txn_id_ext, created_at, updated_at) VALUES
  ('txn-t01','a3ff1209','acc-001',100000,'airtel','success','airtel-ext-001', NOW() - INTERVAL  '2 minutes',  NOW() - INTERVAL  '2 minutes'),
  ('txn-t02','b72c8841','acc-002',200000,'mpamba','success','mpamba-ext-001', NOW() - INTERVAL  '8 minutes',  NOW() - INTERVAL  '8 minutes'),
  ('txn-t03','c1943dfa','acc-006', 50000,'airtel','failed', NULL,             NOW() - INTERVAL '14 minutes', NOW() - INTERVAL '14 minutes'),
  ('txn-t04','e95acc30','acc-003',300000,'mpamba','success','mpamba-ext-002', NOW() - INTERVAL '31 minutes', NOW() - INTERVAL '31 minutes'),
  ('txn-t05','d401be77','acc-007', 75000,'airtel','pending',NULL,             NOW() - INTERVAL '45 minutes', NOW() - INTERVAL '45 minutes'),
  ('txn-t06','f2bb441e','acc-004',150000,'airtel','success','airtel-ext-002', NOW() - INTERVAL  '1 hour',     NOW() - INTERVAL  '1 hour'),
  ('txn-t07','a3ff1209','acc-001',100000,'airtel','success','airtel-ext-003', NOW() - INTERVAL  '2 hours',    NOW() - INTERVAL  '2 hours'),
  ('txn-t08','4837c290','acc-005',500000,'mpamba','success','mpamba-ext-003', NOW() - INTERVAL  '3 hours',    NOW() - INTERVAL  '3 hours')
ON CONFLICT (id) DO NOTHING;

-- yesterday
INSERT INTO transactions (id, device_uid, account_id, amount_tambala, provider, status, txn_id_ext, created_at, updated_at) VALUES
  ('txn-y01','a3ff1209','acc-001',100000,'airtel','success','airtel-ext-y01', NOW() - INTERVAL '1 day 2 hours',  NOW() - INTERVAL '1 day 2 hours'),
  ('txn-y02','b72c8841','acc-002',200000,'mpamba','success','mpamba-ext-y01', NOW() - INTERVAL '1 day 3 hours',  NOW() - INTERVAL '1 day 3 hours'),
  ('txn-y03','e95acc30','acc-003',300000,'airtel','success','airtel-ext-y02', NOW() - INTERVAL '1 day 4 hours',  NOW() - INTERVAL '1 day 4 hours'),
  ('txn-y04','f2bb441e','acc-004',150000,'mpamba','success','mpamba-ext-y02', NOW() - INTERVAL '1 day 5 hours',  NOW() - INTERVAL '1 day 5 hours'),
  ('txn-y05','5a2dd318','acc-008',100000,'airtel','success','airtel-ext-y03', NOW() - INTERVAL '1 day 6 hours',  NOW() - INTERVAL '1 day 6 hours'),
  ('txn-y06','6cf30042','acc-009',250000,'airtel','failed', NULL,             NOW() - INTERVAL '1 day 7 hours',  NOW() - INTERVAL '1 day 7 hours'),
  ('txn-y07','4837c290','acc-005',500000,'mpamba','success','mpamba-ext-y03', NOW() - INTERVAL '1 day 8 hours',  NOW() - INTERVAL '1 day 8 hours'),
  ('txn-y08','7be85e6a','acc-010',100000,'airtel','success','airtel-ext-y04', NOW() - INTERVAL '1 day 9 hours',  NOW() - INTERVAL '1 day 9 hours'),
  ('txn-y09','8dc7a891','acc-011',200000,'mpamba','success','mpamba-ext-y04', NOW() - INTERVAL '1 day 10 hours', NOW() - INTERVAL '1 day 10 hours'),
  ('txn-y10','a3ff1209','acc-001',100000,'airtel','success','airtel-ext-y05', NOW() - INTERVAL '1 day 11 hours', NOW() - INTERVAL '1 day 11 hours')
ON CONFLICT (id) DO NOTHING;

-- bulk historical (days 2–13)
INSERT INTO transactions (id, device_uid, account_id, amount_tambala, provider, status, txn_id_ext, created_at, updated_at) VALUES
  ('txn-h001','a3ff1209','acc-001',100000,'airtel','success','ae-h001', NOW() - INTERVAL  '2 days',           NOW() - INTERVAL  '2 days'),
  ('txn-h002','b72c8841','acc-002',200000,'mpamba','success','me-h001', NOW() - INTERVAL  '2 days 1 hour',    NOW() - INTERVAL  '2 days 1 hour'),
  ('txn-h003','e95acc30','acc-003',300000,'airtel','success','ae-h002', NOW() - INTERVAL  '2 days 2 hours',   NOW() - INTERVAL  '2 days 2 hours'),
  ('txn-h004','4837c290','acc-005',500000,'mpamba','success','me-h002', NOW() - INTERVAL  '2 days 3 hours',   NOW() - INTERVAL  '2 days 3 hours'),
  ('txn-h005','f2bb441e','acc-004',150000,'airtel','success','ae-h003', NOW() - INTERVAL  '2 days 4 hours',   NOW() - INTERVAL  '2 days 4 hours'),
  ('txn-h006','a3ff1209','acc-001',100000,'airtel','success','ae-h004', NOW() - INTERVAL  '3 days',           NOW() - INTERVAL  '3 days'),
  ('txn-h007','6cf30042','acc-009',250000,'airtel','success','ae-h005', NOW() - INTERVAL  '3 days 1 hour',    NOW() - INTERVAL  '3 days 1 hour'),
  ('txn-h008','8dc7a891','acc-011',200000,'mpamba','success','me-h003', NOW() - INTERVAL  '3 days 2 hours',   NOW() - INTERVAL  '3 days 2 hours'),
  ('txn-h009','0fe1b345','acc-013',150000,'airtel','success','ae-h006', NOW() - INTERVAL  '3 days 3 hours',   NOW() - INTERVAL  '3 days 3 hours'),
  ('txn-h010','4837c290','acc-005',500000,'mpamba','success','me-h004', NOW() - INTERVAL  '3 days 4 hours',   NOW() - INTERVAL  '3 days 4 hours'),
  ('txn-h011','a3ff1209','acc-001',100000,'airtel','success','ae-h007', NOW() - INTERVAL  '4 days',           NOW() - INTERVAL  '4 days'),
  ('txn-h012','b72c8841','acc-002',200000,'mpamba','success','me-h005', NOW() - INTERVAL  '4 days 1 hour',    NOW() - INTERVAL  '4 days 1 hour'),
  ('txn-h013','e95acc30','acc-003',300000,'airtel','success','ae-h008', NOW() - INTERVAL  '4 days 2 hours',   NOW() - INTERVAL  '4 days 2 hours'),
  ('txn-h014','1aa96780','acc-014',100000,'mpamba','success','me-h006', NOW() - INTERVAL  '4 days 3 hours',   NOW() - INTERVAL  '4 days 3 hours'),
  ('txn-h015','2bf6d901','acc-015',300000,'airtel','success','ae-h009', NOW() - INTERVAL  '4 days 4 hours',   NOW() - INTERVAL  '4 days 4 hours'),
  ('txn-h016','a3ff1209','acc-001',100000,'airtel','success','ae-h010', NOW() - INTERVAL  '5 days',           NOW() - INTERVAL  '5 days'),
  ('txn-h017','4837c290','acc-005',500000,'mpamba','success','me-h007', NOW() - INTERVAL  '5 days 1 hour',    NOW() - INTERVAL  '5 days 1 hour'),
  ('txn-h018','f2bb441e','acc-004',150000,'airtel','success','ae-h011', NOW() - INTERVAL  '5 days 2 hours',   NOW() - INTERVAL  '5 days 2 hours'),
  ('txn-h019','5a2dd318','acc-008',100000,'airtel','success','ae-h012', NOW() - INTERVAL  '5 days 3 hours',   NOW() - INTERVAL  '5 days 3 hours'),
  ('txn-h020','b72c8841','acc-002',200000,'mpamba','success','me-h008', NOW() - INTERVAL  '5 days 4 hours',   NOW() - INTERVAL  '5 days 4 hours'),
  ('txn-h021','a3ff1209','acc-001',100000,'airtel','success','ae-h013', NOW() - INTERVAL  '6 days',           NOW() - INTERVAL  '6 days'),
  ('txn-h022','e95acc30','acc-003',300000,'airtel','success','ae-h014', NOW() - INTERVAL  '6 days 1 hour',    NOW() - INTERVAL  '6 days 1 hour'),
  ('txn-h023','8dc7a891','acc-011',200000,'mpamba','success','me-h009', NOW() - INTERVAL  '6 days 2 hours',   NOW() - INTERVAL  '6 days 2 hours'),
  ('txn-h024','4837c290','acc-005',500000,'mpamba','success','me-h010', NOW() - INTERVAL  '6 days 3 hours',   NOW() - INTERVAL  '6 days 3 hours'),
  ('txn-h025','9ed4f023','acc-012', 75000,'airtel','success','ae-h015', NOW() - INTERVAL  '6 days 4 hours',   NOW() - INTERVAL  '6 days 4 hours'),
  ('txn-h026','a3ff1209','acc-001',100000,'airtel','success','ae-h016', NOW() - INTERVAL  '7 days',           NOW() - INTERVAL  '7 days'),
  ('txn-h027','b72c8841','acc-002',200000,'mpamba','success','me-h011', NOW() - INTERVAL  '7 days 1 hour',    NOW() - INTERVAL  '7 days 1 hour'),
  ('txn-h028','6cf30042','acc-009',250000,'airtel','success','ae-h017', NOW() - INTERVAL  '7 days 2 hours',   NOW() - INTERVAL  '7 days 2 hours'),
  ('txn-h029','f2bb441e','acc-004',150000,'mpamba','failed', NULL,       NOW() - INTERVAL  '7 days 3 hours',   NOW() - INTERVAL  '7 days 3 hours'),
  ('txn-h030','4837c290','acc-005',500000,'mpamba','success','me-h012', NOW() - INTERVAL  '7 days 4 hours',   NOW() - INTERVAL  '7 days 4 hours'),
  ('txn-h031','a3ff1209','acc-001',100000,'airtel','success','ae-h018', NOW() - INTERVAL  '8 days',           NOW() - INTERVAL  '8 days'),
  ('txn-h032','e95acc30','acc-003',300000,'airtel','success','ae-h019', NOW() - INTERVAL  '8 days 1 hour',    NOW() - INTERVAL  '8 days 1 hour'),
  ('txn-h033','0fe1b345','acc-013',150000,'airtel','success','ae-h020', NOW() - INTERVAL  '8 days 2 hours',   NOW() - INTERVAL  '8 days 2 hours'),
  ('txn-h034','8dc7a891','acc-011',200000,'mpamba','success','me-h013', NOW() - INTERVAL  '8 days 3 hours',   NOW() - INTERVAL  '8 days 3 hours'),
  ('txn-h035','4837c290','acc-005',500000,'mpamba','success','me-h014', NOW() - INTERVAL  '9 days',           NOW() - INTERVAL  '9 days'),
  ('txn-h036','a3ff1209','acc-001',100000,'airtel','success','ae-h021', NOW() - INTERVAL  '9 days 1 hour',    NOW() - INTERVAL  '9 days 1 hour'),
  ('txn-h037','b72c8841','acc-002',200000,'mpamba','success','me-h015', NOW() - INTERVAL  '9 days 2 hours',   NOW() - INTERVAL  '9 days 2 hours'),
  ('txn-h038','2bf6d901','acc-015',300000,'airtel','success','ae-h022', NOW() - INTERVAL  '9 days 3 hours',   NOW() - INTERVAL  '9 days 3 hours'),
  ('txn-h039','5a2dd318','acc-008',100000,'airtel','success','ae-h023', NOW() - INTERVAL '10 days',           NOW() - INTERVAL '10 days'),
  ('txn-h040','4837c290','acc-005',500000,'mpamba','success','me-h016', NOW() - INTERVAL '10 days 1 hour',    NOW() - INTERVAL '10 days 1 hour'),
  ('txn-h041','a3ff1209','acc-001',100000,'airtel','success','ae-h024', NOW() - INTERVAL '11 days',           NOW() - INTERVAL '11 days'),
  ('txn-h042','e95acc30','acc-003',300000,'airtel','success','ae-h025', NOW() - INTERVAL '11 days 1 hour',    NOW() - INTERVAL '11 days 1 hour'),
  ('txn-h043','f2bb441e','acc-004',150000,'mpamba','success','me-h017', NOW() - INTERVAL '11 days 2 hours',   NOW() - INTERVAL '11 days 2 hours'),
  ('txn-h044','b72c8841','acc-002',200000,'mpamba','success','me-h018', NOW() - INTERVAL '12 days',           NOW() - INTERVAL '12 days'),
  ('txn-h045','a3ff1209','acc-001',100000,'airtel','success','ae-h026', NOW() - INTERVAL '13 days',           NOW() - INTERVAL '13 days')
ON CONFLICT (id) DO NOTHING;

COMMIT;

-- ── VALIDATION ───────────────────────────────────────────────────────────
SELECT 'accounts'         AS label, COUNT(*)           AS value FROM accounts;
SELECT 'devices'          AS label, COUNT(*)           AS value FROM devices;
SELECT 'transactions'     AS label, COUNT(*)           AS value FROM transactions;
SELECT 'total_revenue_mwk',         SUM(amount_tambala)/100     FROM transactions WHERE status = 'success';
SELECT 'success_count',             COUNT(*)                    FROM transactions WHERE status = 'success';
SELECT 'total_count',               COUNT(*)                    FROM transactions;
