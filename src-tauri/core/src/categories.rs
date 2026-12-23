use crate::db::Store;
use crate::error::{AppError, Result};
use crate::model::*;
use crate::util::{clean_text, date_from_ms, MAX_AMOUNT};
use rusqlite::OptionalExtension;

impl Store {
    /// Kategori beserta anggaran dan realisasi pengeluaran bulan berjalan.
    pub fn list_categories(&self) -> Result<Vec<Category>> {
        let month = date_from_ms(self.now())[0..7].to_string();
        let mut st = self.conn.prepare(
            "SELECT c.id, c.name, c.budget_monthly,
                    COALESCE((SELECT SUM(t.amount) FROM transactions t
                              WHERE t.category_id = c.id AND t.kind = 'expense'
                                AND substr(t.occurred_on, 1, 7) = ?1), 0)
             FROM categories c ORDER BY c.name COLLATE NOCASE, c.id")?;
        let rows = st.query_map([&month], |r| {
            let (budget, spent): (i64, i64) = (r.get(2)?, r.get(3)?);
            let pct = if budget > 0 { spent.saturating_mul(100) / budget } else if spent > 0 { 100 } else { 0 };
            Ok(Category { id: r.get(0)?, name: r.get(1)?, budget_monthly: budget, spent_month: spent, pct })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub(crate) fn require_category(&self, id: i64) -> Result<()> {
        let found: Option<i64> = self.conn.query_row("SELECT id FROM categories WHERE id = ?1", [id], |r| r.get(0)).optional()?;
        found.map(|_| ()).ok_or_else(|| AppError::not_found("Kategori tidak ditemukan."))
    }

    pub fn add_category(&mut self, i: CategoryInput) -> Result<Vec<Category>> {
        let name = clean_text(&i.name, 60, "Nama kategori")?;
        if name.is_empty() { return Err(AppError::validation("Nama kategori wajib diisi.")); }
        if !(0..=MAX_AMOUNT).contains(&i.budget_monthly) {
            return Err(AppError::validation("Anggaran bulanan harus 0 atau lebih."));
        }
        let dup: Option<i64> = self.conn
            .query_row("SELECT id FROM categories WHERE name = ?1 COLLATE NOCASE", [&name], |r| r.get(0))
            .optional()?;
        if dup.is_some() { return Err(AppError::validation("Nama kategori sudah dipakai.")); }
        self.conn.execute(
            "INSERT INTO categories (name, budget_monthly, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)",
            (&name, i.budget_monthly, self.now()))?;
        self.list_categories()
    }

    /// Hapus kategori: transaksi dan transaksi berulang yang memakainya tetap ada,
    /// kategorinya menjadi kosong (ON DELETE SET NULL).
    pub fn remove_category(&mut self, i: IdInput) -> Result<Vec<Category>> {
        if self.conn.execute("DELETE FROM categories WHERE id = ?1", [i.id])? == 0 {
            return Err(AppError::not_found("Kategori tidak ditemukan."));
        }
        self.list_categories()
    }
}
