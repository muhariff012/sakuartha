-- 0002_heuristik.sql: setoran tujuan berdompet sumber, tagihan lunas terhubung ke pengeluaran.
-- Setoran lama account_id = NULL secara eksplisit: saldo dompet TIDAK berubah retroaktif.
-- Hanya setoran baru yang memilih dompet yang mengurangi saldo dompet itu.
ALTER TABLE goal_contributions ADD COLUMN account_id INTEGER REFERENCES accounts(id) ON DELETE SET NULL;
CREATE INDEX contrib_account_ix ON goal_contributions (account_id);

-- paid_tx_id: pengeluaran Kebutuhan yang dicatat saat "Tandai lunas" (NULL = tanda lama / tanpa catatan).
-- Transaksi dihapus manual -> tautan lepas (SET NULL), tanda lunas tetap ada sampai dibatalkan pengguna.
ALTER TABLE bills ADD COLUMN paid_tx_id INTEGER REFERENCES transactions(id) ON DELETE SET NULL;
