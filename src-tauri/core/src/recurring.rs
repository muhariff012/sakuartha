use crate::db::Store;
use crate::error::{AppError, Result};
use crate::model::*;
use crate::util::{add_days, add_month_keep_eom, check_amount, clean_text, date_from_ms, is_valid_date, SOURCES};
use rusqlite::OptionalExtension;

struct Row {
    name: String, kind: String, amount: i64, source: String, bucket: Option<String>,
    category_id: Option<i64>, account_id: i64, freq: String, next_on: String,
}

fn advance(freq: &str, date: &str) -> String {
    match freq {
        "daily" => add_days(date, 1),
        "weekly" => add_days(date, 7),
        _ => add_month_keep_eom(date), // monthly: jaga akhir bulan
    }
}

impl Store {
    pub fn list_recurring(&self) -> Result<Vec<Recurring>> {
        let today = date_from_ms(self.now());
        let mut st = self.conn.prepare(
            "SELECT r.id, r.name, r.kind, r.amount, r.source, r.bucket, r.category_id,
                    r.account_id, a.name, r.freq, r.next_on, r.is_active
             FROM recurring r JOIN accounts a ON a.id = r.account_id
             ORDER BY r.is_active DESC, r.next_on, r.id")?;
        let rows = st.query_map([], |r| {
            let next_on: String = r.get(10)?;
            let is_active = r.get::<_, i64>(11)? == 1;
            Ok(Recurring {
                id: r.get(0)?, name: r.get(1)?, kind: r.get(2)?, amount: r.get(3)?, source: r.get(4)?,
                bucket: r.get(5)?, category_id: r.get(6)?, account_id: r.get(7)?, account_name: r.get(8)?,
                freq: r.get(9)?, due: is_active && next_on.as_str() <= today.as_str(), next_on, is_active,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    fn recurring_row(&self, id: i64) -> Result<Row> {
        self.conn.query_row(
            "SELECT name, kind, amount, source, bucket, category_id, account_id, freq, next_on
             FROM recurring WHERE id = ?1", [id],
            |r| Ok(Row { name: r.get(0)?, kind: r.get(1)?, amount: r.get(2)?, source: r.get(3)?,
                         bucket: r.get(4)?, category_id: r.get(5)?, account_id: r.get(6)?,
                         freq: r.get(7)?, next_on: r.get(8)? }))
            .optional()?
            .ok_or_else(|| AppError::not_found("Transaksi berulang tidak ditemukan."))
    }

    pub fn add_recurring(&mut self, i: RecurringInput) -> Result<Vec<Recurring>> {
        let name = clean_text(&i.name, 60, "Nama")?;
        if name.is_empty() { return Err(AppError::validation("Nama wajib diisi.")); }
        if i.kind != "income" && i.kind != "expense" { return Err(AppError::validation("Jenis transaksi tidak dikenal.")); }
        check_amount(i.amount, "Jumlah")?;
        if !SOURCES.contains(&i.source.as_str()) { return Err(AppError::validation("Sumber tidak dikenal.")); }
        let bucket = match (i.kind.as_str(), i.bucket.as_deref()) {
            ("expense", Some(b @ ("need" | "want"))) => Some(b.to_string()),
            ("expense", _) => return Err(AppError::validation("Pilih Kebutuhan atau Keinginan.")),
            ("income", None) => None,
            _ => return Err(AppError::validation("Pemasukan tidak memakai Kebutuhan atau Keinginan.")),
        };
        if !["daily", "weekly", "monthly"].contains(&i.freq.as_str()) {
            return Err(AppError::validation("Frekuensi tidak dikenal."));
        }
        if !is_valid_date(&i.next_on) { return Err(AppError::validation("Tanggal tidak valid.")); }
        self.require_account(i.account_id)?;
        if let Some(category_id) = i.category_id { self.require_category(category_id)?; }
        self.conn.execute(
            "INSERT INTO recurring (name, kind, amount, source, bucket, category_id, account_id, freq, next_on, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10)",
            (&name, &i.kind, i.amount, &i.source, &bucket, i.category_id, i.account_id, &i.freq, &i.next_on, self.now()))?;
        self.list_recurring()
    }

    pub fn remove_recurring(&mut self, i: IdInput) -> Result<Vec<Recurring>> {
        if self.conn.execute("DELETE FROM recurring WHERE id = ?1", [i.id])? == 0 {
            return Err(AppError::not_found("Transaksi berulang tidak ditemukan."));
        }
        self.list_recurring()
    }

    /// Catat transaksi bertanggal next_on, lalu majukan next_on sesuai frekuensi.
    /// Satu transaksi basis data: bila gagal (mis. dompet disembunyikan), jadwal tidak bergerak.
    pub fn run_recurring(&mut self, i: IdInput) -> Result<Vec<Recurring>> {
        let r = self.recurring_row(i.id)?;
        self.require_account(r.account_id)?;
        let now = self.now();
        let next = advance(&r.freq, &r.next_on);
        self.atomic(|| {
            self.conn.execute(
                "INSERT INTO transactions (account_id, kind, name, amount, source, bucket, occurred_on, created_at, updated_at, category_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8, ?9)",
                (r.account_id, &r.kind, &r.name, r.amount, &r.source, &r.bucket, &r.next_on, now, r.category_id))?;
            self.conn.execute("UPDATE recurring SET next_on = ?1, updated_at = ?2 WHERE id = ?3", (&next, now, i.id))?;
            Ok(())
        })?;
        self.list_recurring()
    }

    /// Lewati jadwal ini: majukan next_on tanpa mencatat transaksi.
    pub fn skip_recurring(&mut self, i: IdInput) -> Result<Vec<Recurring>> {
        let r = self.recurring_row(i.id)?;
        let next = advance(&r.freq, &r.next_on);
        self.conn.execute("UPDATE recurring SET next_on = ?1, updated_at = ?2 WHERE id = ?3", (&next, self.now(), i.id))?;
        self.list_recurring()
    }
}
