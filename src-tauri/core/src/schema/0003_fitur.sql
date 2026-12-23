-- 0003_fitur.sql: kategori + anggaran bulanan, transfer antar-dompet, transaksi berulang,
-- serta kategori dan foto struk pada transaksi.
-- Transfer BUKAN pemasukan/pengeluaran: hanya memindahkan saldo antar-dompet,
-- jadi tidak masuk kuota 50/30/20 maupun laporan pemasukan/pengeluaran.

CREATE TABLE categories (
  id             INTEGER PRIMARY KEY,
  name           TEXT    NOT NULL COLLATE NOCASE UNIQUE CHECK (length(trim(name)) BETWEEN 1 AND 60),
  budget_monthly INTEGER NOT NULL DEFAULT 0 CHECK (budget_monthly >= 0 AND budget_monthly <= 9007199254740991),
  created_at     INTEGER NOT NULL,
  updated_at     INTEGER NOT NULL
);

CREATE TABLE transfers (
  id              INTEGER PRIMARY KEY,
  from_account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT,
  to_account_id   INTEGER NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT,
  amount          INTEGER NOT NULL CHECK (amount > 0 AND amount <= 9007199254740991),
  occurred_on     TEXT    NOT NULL CHECK (
                    occurred_on GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
                    AND COALESCE(date(occurred_on) = occurred_on, 0)),
  note            TEXT    CHECK (note IS NULL OR length(note) <= 200),
  created_at      INTEGER NOT NULL,
  CHECK (from_account_id <> to_account_id)
);
CREATE INDEX transfers_date_ix ON transfers (occurred_on DESC, id DESC);
CREATE INDEX transfers_from_ix ON transfers (from_account_id);
CREATE INDEX transfers_to_ix   ON transfers (to_account_id);

CREATE TABLE recurring (
  id          INTEGER PRIMARY KEY,
  name        TEXT    NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 60),
  kind        TEXT    NOT NULL CHECK (kind IN ('income','expense')),
  amount      INTEGER NOT NULL CHECK (amount > 0 AND amount <= 9007199254740991),
  source      TEXT    NOT NULL CHECK (source IN ('gaji','bonus','freelance','investasi','hadiah','lainnya')),
  bucket      TEXT    CHECK (bucket IN ('need','want')),
  category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL,
  account_id  INTEGER NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT,
  freq        TEXT    NOT NULL CHECK (freq IN ('daily','weekly','monthly')),
  next_on     TEXT    NOT NULL CHECK (
                next_on GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'
                AND COALESCE(date(next_on) = next_on, 0)),
  is_active   INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0,1)),
  created_at  INTEGER NOT NULL,
  updated_at  INTEGER NOT NULL,
  CHECK ((kind = 'income' AND bucket IS NULL) OR (kind = 'expense' AND bucket IS NOT NULL))
);
CREATE INDEX recurring_next_ix ON recurring (is_active, next_on);

-- Kategori dihapus -> transaksi lama tetap ada, kategorinya kosong (SET NULL).
ALTER TABLE transactions ADD COLUMN category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL;
CREATE INDEX tx_category_ix ON transactions (category_id, occurred_on);

-- Foto struk sebagai data URI (jpeg/png) hasil perkecil di antarmuka; dibatasi 600 ribu karakter
-- agar basis data dan berkas cadangan tidak membengkak.
ALTER TABLE transactions ADD COLUMN photo TEXT CHECK (
  photo IS NULL OR (
    length(photo) <= 600000
    AND (photo LIKE 'data:image/jpeg;base64,%' OR photo LIKE 'data:image/png;base64,%')));
