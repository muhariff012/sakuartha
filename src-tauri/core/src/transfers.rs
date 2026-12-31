use crate::db::Store;
use crate::error::{AppError, Result};
use crate::model::*;
use crate::util::{check_amount, clean_text, is_valid_date};

impl Store {
    pub fn list_transfers(&self) -> Result<Vec<Transfer>> {
        let mut st = self.conn.prepare(
            "SELECT tr.id, tr.from_account_id, fa.name, tr.to_account_id, ta.name, tr.amount, tr.occurred_on, tr.note
             FROM transfers tr
             JOIN accounts fa ON fa.id = tr.from_account_id
             JOIN accounts ta ON ta.id = tr.to_account_id
             ORDER BY tr.occurred_on DESC, tr.id DESC")?;
        let rows = st.query_map([], |r| Ok(Transfer {
            id: r.get(0)?, from_account_id: r.get(1)?, from_name: r.get(2)?,
            to_account_id: r.get(3)?, to_name: r.get(4)?, amount: r.get(5)?,
            occurred_on: r.get(6)?, note: r.get(7)?,
        }))?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    /// Pindah saldo antar-dompet. Bukan pemasukan/pengeluaran: tidak masuk
    /// kuota, laporan, maupun total riwayat; hanya saldo kedua dompet berubah.
    pub fn add_transfer(&mut self, i: TransferInput) -> Result<Vec<Transfer>> {
        check_amount(i.amount, "Jumlah")?;
        if i.from_account_id == i.to_account_id {
            return Err(AppError::validation("Dompet asal dan tujuan harus berbeda."));
        }
        if !is_valid_date(&i.occurred_on) { return Err(AppError::validation("Tanggal tidak valid.")); }
        self.require_account(i.from_account_id)?;
        self.require_account(i.to_account_id)?;
        let note = clean_text(i.note.as_deref().unwrap_or(""), 200, "Catatan")?;
        let note = if note.is_empty() { None } else { Some(note) };
        self.conn.execute(
            "INSERT INTO transfers (from_account_id, to_account_id, amount, occurred_on, note, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            (i.from_account_id, i.to_account_id, i.amount, &i.occurred_on, &note, self.now()))?;
        self.list_transfers()
    }

    pub fn delete_transfer(&mut self, i: IdInput) -> Result<Vec<Transfer>> {
        if self.conn.execute("DELETE FROM transfers WHERE id = ?1", [i.id])? == 0 {
            return Err(AppError::not_found("Transfer tidak ditemukan."));
        }
        self.list_transfers()
    }
}
