use crate::db::Store;
use crate::error::{AppError, Result};
use crate::model::*;
use crate::util::{check_amount, clean_text, is_valid_date, is_valid_month};
use rusqlite::OptionalExtension;

impl Store {
    pub fn list_bills(&self) -> Result<Vec<Bill>> {
        let mut st = self.conn.prepare(
            "SELECT b.id, b.name, b.amount, b.due_day, b.last_paid_month, b.is_active, b.paid_tx_id, t.account_id, t.occurred_on
             FROM bills b LEFT JOIN transactions t ON t.id = b.paid_tx_id
             ORDER BY b.is_active DESC, b.due_day, b.id")?;
        let rows = st.query_map([], |r| Ok(Bill {
            id: r.get(0)?, name: r.get(1)?, amount: r.get(2)?, due_day: r.get(3)?,
            last_paid_month: r.get(4)?, is_active: r.get::<_, i64>(5)? == 1,
            paid_tx_id: r.get(6)?, paid_account_id: r.get(7)?, paid_on: r.get(8)?,
        }))?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    fn bill_fields(name: &str, amount: i64, due_day: i64) -> Result<String> {
        let name = clean_text(name, 60, "Nama tagihan")?;
        if name.is_empty() { return Err(AppError::validation("Nama tagihan wajib diisi.")); }
        check_amount(amount, "Nominal")?;
        if !(1..=31).contains(&due_day) { return Err(AppError::validation("Tanggal jatuh tempo harus 1 sampai 31.")); }
        Ok(name)
    }

    fn require_bill(&self, id: i64) -> Result<()> {
        let n: i64 = self.conn.query_row("SELECT COUNT(*) FROM bills WHERE id = ?1", [id], |r| r.get(0))?;
        if n == 0 { Err(AppError::not_found("Tagihan tidak ditemukan.")) } else { Ok(()) }
    }

    pub fn add_bill(&mut self, i: BillInput) -> Result<Vec<Bill>> {
        let name = Self::bill_fields(&i.name, i.amount, i.due_day)?;
        self.conn.execute("INSERT INTO bills (name, amount, due_day, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)", (&name, i.amount, i.due_day, self.now()))?;
        self.list_bills()
    }

    pub fn update_bill(&mut self, i: BillUpdate) -> Result<Vec<Bill>> {
        self.require_bill(i.id)?;
        let name = Self::bill_fields(&i.name, i.amount, i.due_day)?;
        self.conn.execute("UPDATE bills SET name = ?1, amount = ?2, due_day = ?3, is_active = COALESCE(?4, is_active), updated_at = ?5 WHERE id = ?6",
                          (&name, i.amount, i.due_day, i.is_active.map(|b| b as i64), self.now(), i.id))?;
        self.list_bills()
    }

    pub fn remove_bill(&mut self, i: IdInput) -> Result<Vec<Bill>> {
        if self.conn.execute("DELETE FROM bills WHERE id = ?1", [i.id])? == 0 { return Err(AppError::not_found("Tagihan tidak ditemukan.")); }
        self.list_bills()
    }

    /// Tandai lunas / batalkan lunas.
    /// - month Some + record_expense: catat pengeluaran Kebutuhan (nominal tagihan atau amount)
    ///   dari account_id pada paid_on, lalu tautkan. Sudah lunas bulan itu dengan pengeluaran
    ///   tercatat -> ditolak agar tidak dobel. Tanda lama tanpa pengeluaran boleh dilengkapi sekali.
    /// - month Some tanpa record_expense: hanya tanda (paid_tx_id menautkan ulang pengeluaran lama).
    /// - month None: batalkan tanda dan hapus pengeluaran terkait, sehingga saldo/kuota kembali.
    pub fn set_bill_paid(&mut self, i: BillPaid) -> Result<Vec<Bill>> {
        self.require_bill(i.id)?;
        let (name, bill_amount, last_paid, paid_tx): (String, i64, Option<String>, Option<i64>) = self.conn
            .query_row("SELECT name, amount, last_paid_month, paid_tx_id FROM bills WHERE id = ?1", [i.id],
                       |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
        let now = self.now();
        match &i.month {
            None => {
                self.atomic(|| {
                    if let Some(tx_id) = paid_tx { self.conn.execute("DELETE FROM transactions WHERE id = ?1", [tx_id])?; }
                    self.conn.execute("UPDATE bills SET last_paid_month = NULL, paid_tx_id = NULL, updated_at = ?1 WHERE id = ?2", (now, i.id))?;
                    Ok(())
                })?;
            }
            Some(month) => {
                if !is_valid_month(month) { return Err(AppError::validation("Bulan tidak valid.")); }
                if i.record_expense {
                    if last_paid.as_deref() == Some(month.as_str()) && paid_tx.is_some() {
                        return Err(AppError::validation("Tagihan ini sudah lunas bulan itu dan pengeluarannya sudah tercatat. Batalkan lunas dulu bila ingin mencatat ulang."));
                    }
                    let account_id = i.account_id.ok_or_else(|| AppError::validation("Pilih dompet pembayar tagihan."))?;
                    self.require_account(account_id)?;
                    let paid_on = i.paid_on.clone().ok_or_else(|| AppError::validation("Isi tanggal pembayaran."))?;
                    if !is_valid_date(&paid_on) { return Err(AppError::validation("Tanggal pembayaran tidak valid.")); }
                    if &paid_on[0..7] != month.as_str() {
                        return Err(AppError::validation("Tanggal pembayaran harus berada di bulan lunas yang dipilih."));
                    }
                    let amount = i.amount.unwrap_or(bill_amount);
                    check_amount(amount, "Nominal")?;
                    self.atomic(|| {
                        self.conn.execute(
                            "INSERT INTO transactions (account_id, kind, name, amount, source, bucket, occurred_on, created_at, updated_at)
                             VALUES (?1, 'expense', ?2, ?3, 'lainnya', 'need', ?4, ?5, ?5)",
                            (account_id, &name, amount, &paid_on, now))?;
                        let tx_id = self.conn.last_insert_rowid();
                        self.conn.execute("UPDATE bills SET last_paid_month = ?1, paid_tx_id = ?2, updated_at = ?3 WHERE id = ?4",
                                          (month, tx_id, now, i.id))?;
                        self.put_setting("last_account_id", &account_id.to_string())?;
                        Ok(())
                    })?;
                } else {
                    // Tautkan ulang hanya pengeluaran yang benar-benar ada (Urungkan hapus tagihan).
                    let link = match i.paid_tx_id {
                        Some(tx_id) => {
                            let ok: Option<i64> = self.conn
                                .query_row("SELECT id FROM transactions WHERE id = ?1 AND kind = 'expense'", [tx_id], |r| r.get(0))
                                .optional()?;
                            ok.ok_or_else(|| AppError::not_found("Pengeluaran tagihan tidak ditemukan."))?;
                            Some(tx_id)
                        }
                        None => if last_paid.as_deref() == Some(month.as_str()) { paid_tx } else { None },
                    };
                    self.conn.execute("UPDATE bills SET last_paid_month = ?1, paid_tx_id = ?2, updated_at = ?3 WHERE id = ?4",
                                      (month, link, now, i.id))?;
                }
            }
        }
        self.list_bills()
    }
}
