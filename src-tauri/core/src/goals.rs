use crate::db::Store;
use crate::error::{AppError, Result};
use crate::model::*;
use crate::util::{check_amount, clean_text, is_valid_date};
use rusqlite::OptionalExtension;

impl Store {
    pub fn list_goals(&self) -> Result<Vec<Goal>> {
        let mut st = self.conn.prepare(
            "SELECT g.id, g.name, g.target_amount, g.target_date, COALESCE((SELECT SUM(c.amount) FROM goal_contributions c WHERE c.goal_id = g.id), 0)
             FROM savings_goals g WHERE g.is_archived = 0 ORDER BY g.id")?;
        let rows = st.query_map([], |r| {
            let (target, saved): (i64, i64) = (r.get(2)?, r.get(4)?);
            Ok(Goal { id: r.get(0)?, name: r.get(1)?, target_amount: target, target_date: r.get(3)?, saved, pct: if target > 0 { saved.saturating_mul(100) / target } else { 0 } })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    fn goal_fields(name: &str, target: i64, date: &Option<String>) -> Result<(String, Option<String>)> {
        let name = clean_text(name, 60, "Nama tujuan")?;
        if name.is_empty() { return Err(AppError::validation("Nama tujuan wajib diisi.")); }
        check_amount(target, "Target")?;
        let date = date.as_deref().map(str::trim).filter(|d| !d.is_empty()).map(String::from);
        if let Some(d) = &date { if !is_valid_date(d) { return Err(AppError::validation("Tenggat tidak valid.")); } }
        Ok((name, date))
    }

    fn require_goal(&self, id: i64) -> Result<()> {
        let f: Option<i64> = self.conn.query_row("SELECT id FROM savings_goals WHERE id = ?1 AND is_archived = 0", [id], |r| r.get(0)).optional()?;
        f.map(|_| ()).ok_or_else(|| AppError::not_found("Tujuan tidak ditemukan."))
    }

    pub fn add_goal(&mut self, i: GoalInput) -> Result<Vec<Goal>> {
        let (name, date) = Self::goal_fields(&i.name, i.target_amount, &i.target_date)?;
        self.conn.execute("INSERT INTO savings_goals (name, target_amount, target_date, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)", (&name, i.target_amount, &date, self.now()))?;
        self.list_goals()
    }

    pub fn update_goal(&mut self, i: GoalUpdate) -> Result<Vec<Goal>> {
        self.require_goal(i.id)?;
        let (name, date) = Self::goal_fields(&i.name, i.target_amount, &i.target_date)?;
        self.conn.execute("UPDATE savings_goals SET name = ?1, target_amount = ?2, target_date = ?3, updated_at = ?4 WHERE id = ?5", (&name, i.target_amount, &date, self.now(), i.id))?;
        self.list_goals()
    }

    /// delete = hapus beserta setoran; archive = sembunyikan.
    pub fn remove_goal(&mut self, i: GoalRemove) -> Result<Vec<Goal>> {
        self.require_goal(i.id)?;
        match i.mode.as_str() {
            "delete" => { self.conn.execute("DELETE FROM savings_goals WHERE id = ?1", [i.id])?; }
            "archive" => { self.conn.execute("UPDATE savings_goals SET is_archived = 1, updated_at = ?1 WHERE id = ?2", (self.now(), i.id))?; }
            _ => return Err(AppError::validation("Mode hapus tidak dikenal.")),
        }
        self.list_goals()
    }

    /// goal_id 0 = setoran semua tujuan (kalender tabungan); month membatasi ke satu bulan.
    pub fn list_contributions(&self, i: GoalIdInput) -> Result<Vec<Contribution>> {
        if let Some(m) = &i.month {
            if !crate::util::is_valid_month(m) { return Err(AppError::validation("Bulan tidak valid.")); }
        }
        let mut st = self.conn.prepare(
            "SELECT c.id, c.goal_id, g.name, c.amount, c.contributed_on, c.note, c.created_at, c.account_id, a.name
             FROM goal_contributions c
             JOIN savings_goals g ON g.id = c.goal_id
             LEFT JOIN accounts a ON a.id = c.account_id
             WHERE (?1 = 0 OR c.goal_id = ?1) AND (?2 IS NULL OR substr(c.contributed_on, 1, 7) = ?2)
             ORDER BY c.contributed_on DESC, c.id DESC")?;
        let rows = st.query_map((i.goal_id, &i.month), |r| Ok(Contribution {
            id: r.get(0)?, goal_id: r.get(1)?, goal_name: r.get(2)?, amount: r.get(3)?,
            contributed_on: r.get(4)?, note: r.get(5)?, created_at: r.get(6)?,
            account_id: r.get(7)?, account_name: r.get(8)?,
        }))?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn add_contribution(&mut self, i: ContribInput) -> Result<Vec<Goal>> {
        self.require_goal(i.goal_id)?;
        check_amount(i.amount, "Setoran")?;
        if !is_valid_date(&i.contributed_on) { return Err(AppError::validation("Tanggal tidak valid.")); }
        let note = clean_text(i.note.as_deref().unwrap_or(""), 200, "Catatan")?;
        let note = if note.is_empty() { None } else { Some(note) };
        // Dompet sumber wajib ada dan aktif bila dipilih; saldo dompet itu berkurang sebesar setoran
        // (dihitung di list_accounts). Tanpa dompet = setoran lama, saldo tidak berubah.
        if let Some(account_id) = i.account_id { self.require_account(account_id)?; }
        self.conn.execute("INSERT INTO goal_contributions (goal_id, amount, contributed_on, note, created_at, account_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6)", (i.goal_id, i.amount, &i.contributed_on, &note, self.now(), i.account_id))?;
        if let Some(account_id) = i.account_id { self.put_setting("last_account_id", &account_id.to_string())?; }
        self.list_goals()
    }

    pub fn delete_contribution(&mut self, i: IdInput) -> Result<Vec<Goal>> {
        if self.conn.execute("DELETE FROM goal_contributions WHERE id = ?1", [i.id])? == 0 { return Err(AppError::not_found("Setoran tidak ditemukan.")); }
        self.list_goals()
    }
}
