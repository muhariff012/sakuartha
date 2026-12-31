use crate::db::Store;
use crate::error::{AppError, Result};
use crate::model::*;
use crate::util::{clean_text, MAX_AMOUNT};
use rusqlite::OptionalExtension;

const KINDS: [&str; 3] = ["cash", "bank", "ewallet"];

impl Store {
    /// Saldo dompet (dihitung, tidak disimpan):
    /// saldo awal + pemasukan - pengeluaran - setoran tujuan dari dompet ini
    /// + transfer masuk - transfer keluar.
    /// Setoran lama tanpa dompet (account_id NULL) tidak mengurangi saldo mana pun.
    fn accounts_where(&self, archived: i64) -> Result<Vec<Account>> {
        let mut st = self.conn.prepare(
            "SELECT a.id, a.name, a.kind, a.currency, a.opening_balance,
                    a.opening_balance
                    + COALESCE((SELECT SUM(CASE t.kind WHEN 'income' THEN t.amount ELSE -t.amount END)
                                FROM transactions t WHERE t.account_id = a.id), 0)
                    - COALESCE((SELECT SUM(c.amount) FROM goal_contributions c WHERE c.account_id = a.id), 0)
                    + COALESCE((SELECT SUM(tr.amount) FROM transfers tr WHERE tr.to_account_id = a.id), 0)
                    - COALESCE((SELECT SUM(tr.amount) FROM transfers tr WHERE tr.from_account_id = a.id), 0),
                    a.is_archived
             FROM accounts a WHERE a.is_archived = ?1 ORDER BY a.sort_order, a.id")?;
        let rows = st.query_map([archived], |r| Ok(Account {
            id: r.get(0)?, name: r.get(1)?, kind: r.get(2)?, currency: r.get(3)?,
            opening_balance: r.get(4)?, balance: r.get(5)?, is_archived: r.get::<_, i64>(6)? == 1,
        }))?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }
    pub fn list_accounts(&self) -> Result<Vec<Account>> { self.accounts_where(0) }
    /// Dompet tersembunyi, agar bisa ditampilkan lagi dari menu Dompet.
    pub fn list_archived_accounts(&self) -> Result<Vec<Account>> { self.accounts_where(1) }

    pub(crate) fn require_account(&self, id: i64) -> Result<()> {
        let found: Option<i64> = self.conn.query_row("SELECT id FROM accounts WHERE id = ?1 AND is_archived = 0", [id], |r| r.get(0)).optional()?;
        found.map(|_| ()).ok_or_else(|| AppError::not_found("Dompet tidak ditemukan."))
    }

    fn check_account_fields(&self, name: &str, kind: &str, opening: i64, except_id: Option<i64>) -> Result<String> {
        let name = clean_text(name, 60, "Nama dompet")?;
        if name.is_empty() { return Err(AppError::validation("Nama dompet wajib diisi.")); }
        if !KINDS.contains(&kind) { return Err(AppError::validation("Jenis dompet tidak dikenal.")); }
        if !(0..=MAX_AMOUNT).contains(&opening) { return Err(AppError::validation("Saldo awal harus 0 atau lebih.")); }
        let dup: Option<i64> = self.conn
            .query_row("SELECT id FROM accounts WHERE name = ?1 COLLATE NOCASE AND is_archived = 0 AND id != ?2", (&name, except_id.unwrap_or(-1)), |r| r.get(0))
            .optional()?;
        if dup.is_some() { return Err(AppError::validation("Nama dompet sudah dipakai dompet lain.")); }
        Ok(name)
    }

    pub fn add_account(&mut self, i: AccountInput) -> Result<Vec<Account>> {
        let name = self.check_account_fields(&i.name, &i.kind, i.opening_balance, None)?;
        self.conn.execute(
            "INSERT INTO accounts (name, kind, opening_balance, sort_order, created_at, updated_at)
             VALUES (?1, ?2, ?3, COALESCE((SELECT MAX(sort_order) + 1 FROM accounts), 0), ?4, ?4)",
            (&name, &i.kind, i.opening_balance, self.now()))?;
        self.list_accounts()
    }

    pub fn update_account(&mut self, i: AccountUpdate) -> Result<Vec<Account>> {
        self.require_account(i.id)?;
        let name = self.check_account_fields(&i.name, &i.kind, i.opening_balance, Some(i.id))?;
        self.conn.execute("UPDATE accounts SET name = ?1, kind = ?2, opening_balance = ?3, updated_at = ?4 WHERE id = ?5",
                          (&name, &i.kind, i.opening_balance, self.now(), i.id))?;
        self.list_accounts()
    }

    /// "Hapus" dompet = sembunyikan: transaksi dan setoran lamanya tetap utuh.
    /// restore=true menampilkan lagi dompet tersembunyi. Dompet aktif terakhir tidak boleh disembunyikan.
    pub fn archive_account(&mut self, i: IdInput) -> Result<Vec<Account>> {
        if i.restore {
            let row: Option<(String, i64)> = self.conn
                .query_row("SELECT name, is_archived FROM accounts WHERE id = ?1", [i.id], |r| Ok((r.get(0)?, r.get(1)?)))
                .optional()?;
            let (name, archived) = row.ok_or_else(|| AppError::not_found("Dompet tidak ditemukan."))?;
            if archived == 0 { return self.list_accounts(); }
            let dup: Option<i64> = self.conn
                .query_row("SELECT id FROM accounts WHERE name = ?1 COLLATE NOCASE AND is_archived = 0", [&name], |r| r.get(0))
                .optional()?;
            if dup.is_some() {
                return Err(AppError::validation(format!("Nama \"{name}\" sudah dipakai dompet aktif lain. Ganti nama dompet itu dulu, lalu tampilkan lagi.")));
            }
            self.conn.execute("UPDATE accounts SET is_archived = 0, updated_at = ?1 WHERE id = ?2", (self.now(), i.id))?;
            return self.list_accounts();
        }
        self.require_account(i.id)?;
        let active: i64 = self.conn.query_row("SELECT COUNT(*) FROM accounts WHERE is_archived = 0", [], |r| r.get(0))?;
        if active <= 1 { return Err(AppError::constraint("Minimal satu dompet harus tersisa.")); }
        self.conn.execute("UPDATE accounts SET is_archived = 1, updated_at = ?1 WHERE id = ?2", (self.now(), i.id))?;
        if self.get_setting("last_account_id")?.as_deref() == Some(&i.id.to_string()) { self.del_setting("last_account_id")?; }
        self.list_accounts()
    }
}
