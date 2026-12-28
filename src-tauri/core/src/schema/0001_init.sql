-- 0001_init.sql: dijalankan sekali dalam satu transaksi, lalu PRAGMA user_version = 1.
-- Koneksi: foreign_keys = ON, journal_mode = WAL, synchronous = NORMAL.
-- Konvensi: uang = INTEGER (IDR tanpa desimal); tanggal = TEXT 'YYYY-MM-DD' (tanggal kalender lokal);
-- created_at/updated_at = epoch ms UTC; saldo tidak disimpan, selalu dihitung.
-- Disusun dari recon terverifikasi: tidak ada kategori bebas; pemasukan punya SUMBER, pengeluaran punya BUCKET.

CREATE TABLE settings (
  key        TEXT PRIMARY KEY,
  value      TEXT NOT NULL,
  updated_at INTEGER NOT NULL
) WITHOUT ROWID;

CREATE TABLE accounts (
  id              INTEGER PRIMARY KEY,
  name            TEXT    NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 60),
  kind            TEXT    NOT NULL DEFAULT 'cash' CHECK (kind IN ('cash','bank','ewallet')),
  currency        TEXT    NOT NULL DEFAULT 'IDR'  CHECK (currency IN ('IDR')),
  opening_balance INTEGER NOT NULL DEFAULT 0 CHECK (opening_balance >= 0 AND opening_balance <= 9007199254740991),
  is_archived     INTEGER NOT NULL DEFAULT 0 CHECK (is_archived IN (0,1)),
  sort_order      INTEGER NOT NULL DEFAULT 0,
  created_at      INTEGER NOT NULL,
  updated_at      INTEGER NOT NULL
);
CREATE UNIQUE INDEX accounts_name_uq ON accounts (name COLLATE NOCASE) WHERE is_archived = 0;

CREATE TABLE transactions (
  id          INTEGER PRIMARY KEY,
  account_id  INTEGER NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT,
  kind        TEXT    NOT NULL CHECK (kind IN ('income','expense')),
  name        TEXT    NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 80),
  amount      INTEGER NOT NULL CHECK (amount > 0 AND amount <= 9007199254740991),
  source      TEXT    NOT NULL CHECK (source IN ('gaji','bonus','freelance','investasi','hadiah','lainnya')),
  bucket      TEXT    CHECK (bucket IN ('need','want')),
  occurred_on TEXT    NOT NULL CHECK (
                occurred_on GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
                AND COALESCE(date(occurred_on) = occurred_on, 0)),
  created_at  INTEGER NOT NULL,
  updated_at  INTEGER NOT NULL,
  CHECK ((kind = 'income' AND bucket IS NULL) OR (kind = 'expense' AND bucket IS NOT NULL))
);
CREATE INDEX tx_date_ix      ON transactions (occurred_on DESC, id DESC);
CREATE INDEX tx_acct_date_ix ON transactions (account_id, occurred_on);
CREATE INDEX tx_bucket_ix    ON transactions (bucket, occurred_on) WHERE bucket IS NOT NULL;

CREATE TABLE savings_goals (
  id            INTEGER PRIMARY KEY,
  name          TEXT    NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 60),
  target_amount INTEGER NOT NULL CHECK (target_amount > 0 AND target_amount <= 9007199254740991),
  target_date   TEXT    CHECK (target_date IS NULL OR (
                  target_date GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
                  AND COALESCE(date(target_date) = target_date, 0))),
  is_archived   INTEGER NOT NULL DEFAULT 0 CHECK (is_archived IN (0,1)),
  created_at    INTEGER NOT NULL,
  updated_at    INTEGER NOT NULL
);

CREATE TABLE goal_contributions (
  id             INTEGER PRIMARY KEY,
  goal_id        INTEGER NOT NULL REFERENCES savings_goals(id) ON DELETE CASCADE,
  amount         INTEGER NOT NULL CHECK (amount > 0 AND amount <= 9007199254740991),
  contributed_on TEXT    NOT NULL CHECK (
                   contributed_on GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
                   AND COALESCE(date(contributed_on) = contributed_on, 0)),
  note           TEXT    CHECK (note IS NULL OR length(note) <= 200),
  created_at     INTEGER NOT NULL
);
CREATE INDEX contrib_goal_ix ON goal_contributions (goal_id, contributed_on);
CREATE INDEX contrib_date_ix ON goal_contributions (contributed_on);

CREATE TABLE bills (
  id              INTEGER PRIMARY KEY,
  name            TEXT    NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 60),
  amount          INTEGER NOT NULL CHECK (amount > 0 AND amount <= 9007199254740991),
  due_day         INTEGER NOT NULL CHECK (due_day BETWEEN 1 AND 31),
  last_paid_month TEXT    CHECK (last_paid_month IS NULL OR (
                    last_paid_month GLOB '[0-9][0-9][0-9][0-9]-[0-1][0-9]'
                    AND CAST(substr(last_paid_month, 6, 2) AS INTEGER) BETWEEN 1 AND 12)),
  is_active       INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0,1)),
  created_at      INTEGER NOT NULL,
  updated_at      INTEGER NOT NULL
);

INSERT INTO settings (key, value, updated_at) VALUES
  ('currency',        'IDR',    CAST(strftime('%s','now') AS INTEGER) * 1000),
  ('locale',          'id-ID',  CAST(strftime('%s','now') AS INTEGER) * 1000),
  ('theme',           'system', CAST(strftime('%s','now') AS INTEGER) * 1000),
  ('ratio_need',      '50',     CAST(strftime('%s','now') AS INTEGER) * 1000),
  ('ratio_want',      '30',     CAST(strftime('%s','now') AS INTEGER) * 1000),
  ('ratio_save',      '20',     CAST(strftime('%s','now') AS INTEGER) * 1000),
  ('user_name',       '',       CAST(strftime('%s','now') AS INTEGER) * 1000),
  ('motto',           '',       CAST(strftime('%s','now') AS INTEGER) * 1000),
  ('notes',           '',       CAST(strftime('%s','now') AS INTEGER) * 1000),
  ('onboarding_done', '0',      CAST(strftime('%s','now') AS INTEGER) * 1000),
  ('last_source',     'gaji',   CAST(strftime('%s','now') AS INTEGER) * 1000);

INSERT INTO accounts (name, kind, sort_order, created_at, updated_at)
VALUES ('Tunai', 'cash', 0, CAST(strftime('%s','now') AS INTEGER) * 1000, CAST(strftime('%s','now') AS INTEGER) * 1000);
