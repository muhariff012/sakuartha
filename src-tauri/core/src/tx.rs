use crate::db::Store;
use crate::error::{AppError, Result};
use crate::model::*;
use crate::util::{check_amount, clean_text, is_valid_date, is_valid_month, month_range, source_label, SOURCES};
use rusqlite::types::Value as Sql;
use rusqlite::{params_from_iter, OptionalExtension, Row};

const SELECT_TX: &str = "SELECT t.id, t.account_id, a.name, t.kind, t.name, t.amount, t.source, t.bucket, t.occurred_on, t.created_at,
                                t.category_id, c.name, t.photo IS NOT NULL
                         FROM transactions t JOIN accounts a ON a.id = t.account_id
                         LEFT JOIN categories c ON c.id = t.category_id";

fn row_to_tx(r: &Row) -> rusqlite::Result<Tx> {
    Ok(Tx { id: r.get(0)?, account_id: r.get(1)?, account_name: r.get(2)?, kind: r.get(3)?, name: r.get(4)?, amount: r.get(5)?,
            source: r.get(6)?, bucket: r.get(7)?, occurred_on: r.get(8)?, created_at: r.get(9)?,
            category_id: r.get(10)?, category_name: r.get(11)?, has_photo: r.get::<_, i64>(12)? == 1 })
}

/// Foto struk hanya data URI jpeg/png hasil perkecil antarmuka, maksimal 600 ribu karakter.
pub(crate) fn check_photo(photo: &str) -> Result<()> {
    let payload = photo.strip_prefix("data:image/jpeg;base64,")
        .or_else(|| photo.strip_prefix("data:image/png;base64,"))
        .ok_or_else(|| AppError::validation("Foto harus berupa gambar JPEG atau PNG."))?;
    if photo.len() > 600_000 {
        return Err(AppError::validation("Foto terlalu besar. Perkecil foto struk lalu coba lagi."));
    }
    let body = payload.trim_end_matches('=');
    if body.is_empty() || payload.len() - body.len() > 2
        || !body.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/') {
        return Err(AppError::validation("Foto tidak valid. Ambil ulang foto struknya."));
    }
    Ok(())
}

struct Norm {
    account_id: i64, kind: String, name: String, amount: i64, source: String, bucket: Option<String>,
    occurred_on: String, category_id: Option<i64>, photo: Option<String>, clear_photo: bool,
}

impl Store {
    /// Beberapa perubahan sebagai satu transaksi basis data (semua berhasil atau tidak sama sekali).
    pub(crate) fn atomic<T>(&self, f: impl FnOnce() -> Result<T>) -> Result<T> {
        self.conn.execute_batch("BEGIN IMMEDIATE")?;
        match f() {
            Ok(v) => { self.conn.execute_batch("COMMIT")?; Ok(v) }
            Err(e) => { let _ = self.conn.execute_batch("ROLLBACK"); Err(e) }
        }
    }

    fn normalize_tx(&self, i: &TxInput) -> Result<Norm> {
        if i.kind != "income" && i.kind != "expense" { return Err(AppError::validation("Jenis transaksi tidak dikenal.")); }
        check_amount(i.amount, "Jumlah")?;
        if !SOURCES.contains(&i.source.as_str()) { return Err(AppError::validation("Sumber tidak dikenal.")); }
        let bucket = match (i.kind.as_str(), i.bucket.as_deref()) {
            ("expense", Some(b @ ("need" | "want"))) => Some(b.to_string()),
            ("expense", _) => return Err(AppError::validation("Pilih Kebutuhan atau Keinginan.")),
            ("income", None) => None,
            _ => return Err(AppError::validation("Pemasukan tidak memakai Kebutuhan atau Keinginan.")),
        };
        if !is_valid_date(&i.occurred_on) { return Err(AppError::validation("Tanggal tidak valid.")); }
        self.require_account(i.account_id)?;
        if let Some(category_id) = i.category_id { self.require_category(category_id)?; }
        if let Some(photo) = &i.photo { check_photo(photo)?; }
        let mut name = clean_text(i.name.as_deref().unwrap_or(""), 80, "Nama")?;
        if name.is_empty() {
            name = match bucket.as_deref() {
                Some("need") => "Pengeluaran Kebutuhan".to_string(),
                Some(_) => "Pengeluaran Keinginan".to_string(),
                None => format!("Pemasukan {}", source_label(&i.source)),
            };
        }
        Ok(Norm { account_id: i.account_id, kind: i.kind.clone(), name, amount: i.amount, source: i.source.clone(), bucket,
                  occurred_on: i.occurred_on.clone(), category_id: i.category_id, photo: i.photo.clone(), clear_photo: i.clear_photo })
    }

    pub fn get_transaction(&self, id: i64) -> Result<Tx> {
        self.conn.query_row(&format!("{SELECT_TX} WHERE t.id = ?1"), [id], row_to_tx).optional()?
            .ok_or_else(|| AppError::not_found("Transaksi tidak ditemukan."))
    }

    /// Foto struk diambil terpisah agar daftar transaksi tetap ringan (Tx hanya membawa has_photo).
    pub fn get_tx_photo(&self, i: IdInput) -> Result<TxPhoto> {
        let photo: Option<Option<String>> = self.conn
            .query_row("SELECT photo FROM transactions WHERE id = ?1", [i.id], |r| r.get(0))
            .optional()?;
        match photo {
            Some(photo) => Ok(TxPhoto { photo }),
            None => Err(AppError::not_found("Transaksi tidak ditemukan.")),
        }
    }

    fn finish_tx(&self, id: i64) -> Result<TxResult> {
        let transaction = self.get_transaction(id)?;
        let quota = match transaction.bucket.as_deref() { Some(b) => self.quota_status(&transaction.occurred_on[0..7], b)?, None => None };
        Ok(TxResult { transaction, quota })
    }

    pub fn add_transaction(&mut self, i: TxInput) -> Result<TxResult> {
        let n = self.normalize_tx(&i)?;
        let now = self.now();
        let id = self.atomic(|| {
            let photo = if n.clear_photo { &None } else { &n.photo };
            self.conn.execute(
                "INSERT INTO transactions (account_id, kind, name, amount, source, bucket, occurred_on, created_at, updated_at, category_id, photo)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8, ?9, ?10)",
                (n.account_id, &n.kind, &n.name, n.amount, &n.source, &n.bucket, &n.occurred_on, now, n.category_id, photo))?;
            let id = self.conn.last_insert_rowid();
            self.put_setting("last_source", &n.source)?;
            self.put_setting("last_account_id", &n.account_id.to_string())?;
            Ok(id)
        })?;
        self.finish_tx(id)
    }

    pub fn update_transaction(&mut self, u: TxUpdate) -> Result<TxResult> {
        self.get_transaction(u.id)?;
        let n = self.normalize_tx(&u.fields)?;
        let now = self.now();
        self.atomic(|| {
            // Foto: clear_photo menghapus, photo Some mengganti, selain itu foto lama dipertahankan.
            self.conn.execute(
                "UPDATE transactions SET account_id = ?1, kind = ?2, name = ?3, amount = ?4, source = ?5, bucket = ?6,
                        occurred_on = ?7, updated_at = ?8, category_id = ?9,
                        photo = CASE WHEN ?10 THEN NULL WHEN ?11 IS NOT NULL THEN ?11 ELSE photo END
                 WHERE id = ?12",
                (n.account_id, &n.kind, &n.name, n.amount, &n.source, &n.bucket, &n.occurred_on, now,
                 n.category_id, n.clear_photo as i64, &n.photo, u.id))?;
            self.put_setting("last_source", &n.source)?;
            self.put_setting("last_account_id", &n.account_id.to_string())?;
            Ok(())
        })?;
        self.finish_tx(u.id)
    }

    pub fn delete_transaction(&mut self, i: IdInput) -> Result<OkOut> {
        if self.conn.execute("DELETE FROM transactions WHERE id = ?1", [i.id])? == 0 { return Err(AppError::not_found("Transaksi tidak ditemukan.")); }
        Ok(OkOut { ok: true })
    }

    /// Daftar dengan filter dan paging kunci (keyset): stabil walau ada data baru, tanpa OFFSET.
    pub fn list_transactions(&self, f: TxFilter) -> Result<TxPage> {
        let mut conds: Vec<String> = vec![];
        let mut params: Vec<Sql> = vec![];
        if let Some(v) = &f.from {
            if !is_valid_date(v) { return Err(AppError::validation("Tanggal awal saring tidak valid.")); }
            conds.push("t.occurred_on >= ?".into()); params.push(Sql::Text(v.clone()));
        }
        if let Some(v) = &f.to {
            if !is_valid_date(v) { return Err(AppError::validation("Tanggal akhir saring tidak valid.")); }
            conds.push("t.occurred_on < ?".into()); params.push(Sql::Text(v.clone()));
        }
        if let Some(v) = &f.kind {
            if v != "income" && v != "expense" { return Err(AppError::validation("Jenis saring tidak dikenal.")); }
            conds.push("t.kind = ?".into()); params.push(Sql::Text(v.clone()));
        }
        if let Some(v) = &f.bucket {
            if v != "need" && v != "want" { return Err(AppError::validation("Kelompok saring tidak dikenal.")); }
            conds.push("t.bucket = ?".into()); params.push(Sql::Text(v.clone()));
        }
        if let Some(v) = f.account_id { conds.push("t.account_id = ?".into()); params.push(Sql::Integer(v)); }
        if let Some(v) = f.category_id { conds.push("t.category_id = ?".into()); params.push(Sql::Integer(v)); }
        if let Some(v) = &f.month {
            if !is_valid_month(v) { return Err(AppError::validation("Bulan saring tidak valid.")); }
            let (from, to) = month_range(v)?;
            conds.push("t.occurred_on >= ?".into()); params.push(Sql::Text(from));
            conds.push("t.occurred_on < ?".into()); params.push(Sql::Text(to));
        }
        if let Some(q) = f.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
            let esc = q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");
            conds.push("t.name LIKE ? ESCAPE '\\'".into());
            params.push(Sql::Text(format!("%{esc}%")));
        }
        let where_base = if conds.is_empty() { String::new() } else { format!(" WHERE {}", conds.join(" AND ")) };

        let totals = if f.cursor.is_none() {
            let sql = format!("SELECT COALESCE(SUM(CASE t.kind WHEN 'income' THEN t.amount END), 0),
                                      COALESCE(SUM(CASE t.kind WHEN 'expense' THEN t.amount END), 0), COUNT(*) FROM transactions t{where_base}");
            Some(self.conn.query_row(&sql, params_from_iter(params.iter()), |r| Ok(Totals { income: r.get(0)?, expense: r.get(1)?, count: r.get(2)? }))?)
        } else { None };

        let limit = f.limit.unwrap_or(50).clamp(1, 100);
        let (mut conds2, mut params2) = (conds.clone(), params.clone());
        if let Some(c) = &f.cursor {
            conds2.push("(t.occurred_on, t.id) < (?, ?)".into());
            params2.push(Sql::Text(c.occurred_on.clone()));
            params2.push(Sql::Integer(c.id));
        }
        let where_page = if conds2.is_empty() { String::new() } else { format!(" WHERE {}", conds2.join(" AND ")) };
        let sql = format!("{SELECT_TX}{where_page} ORDER BY t.occurred_on DESC, t.id DESC LIMIT {}", limit + 1);
        let mut st = self.conn.prepare(&sql)?;
        let mut items: Vec<Tx> = st.query_map(params_from_iter(params2.iter()), row_to_tx)?.collect::<std::result::Result<_, _>>()?;
        let next_cursor = if items.len() as i64 > limit {
            items.truncate(limit as usize);
            items.last().map(|t| Cursor { occurred_on: t.occurred_on.clone(), id: t.id })
        } else { None };
        Ok(TxPage { items, next_cursor, totals })
    }
}
