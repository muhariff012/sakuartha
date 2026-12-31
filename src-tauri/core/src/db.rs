use crate::error::{AppError, Result};
use crate::util::now_ms;
use rusqlite::Connection;
use std::path::{Path, PathBuf};

/// Migrasi hanya maju. Jangan mengedit migrasi yang sudah dirilis; tambahkan berkas baru.
const MIGRATIONS: &[&str] = &[
    include_str!("schema/0001_init.sql"),
    include_str!("schema/0002_heuristik.sql"),
    include_str!("schema/0003_fitur.sql"),
];

/// Penyimpanan lokal: satu koneksi SQLite. Logika data ada di impl Store (modul lain).
pub struct Store {
    pub(crate) conn: Connection,
    pub(crate) path: Option<PathBuf>,
    clock: Box<dyn Fn() -> i64 + Send>,
}

impl Store {
    pub fn open(path: &Path) -> Result<Store> {
        let conn = Connection::open(path).map_err(|e| AppError::io(format!("Tidak bisa membuka data: {e}")))?;
        Self::init(conn, Some(path.to_path_buf()))
    }
    pub fn open_memory() -> Result<Store> { Self::init(Connection::open_in_memory()?, None) }

    fn init(conn: Connection, path: Option<PathBuf>) -> Result<Store> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let _mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "secure_delete", "ON")?;
        let mut store = Store { conn, path, clock: Box::new(now_ms) };
        store.migrate()?;
        Ok(store)
    }

    /// Hanya untuk uji: membaca nilai pengaturan mentah dan versi skema.
    #[doc(hidden)]
    pub fn get_setting_for_test(&self, key: &str) -> String { self.get_setting(key).ok().flatten().unwrap_or_default() }
    #[doc(hidden)]
    pub fn user_version_for_test(&self) -> i64 { self.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap_or(-1) }

    pub fn set_clock(&mut self, f: impl Fn() -> i64 + Send + 'static) { self.clock = Box::new(f); }
    pub(crate) fn now(&self) -> i64 { (self.clock)() }

    fn user_version(&self) -> Result<usize> {
        let v: i64 = self.conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        Ok(v.max(0) as usize)
    }

    fn migrate(&mut self) -> Result<()> {
        let current = self.user_version()?;
        if current > MIGRATIONS.len() {
            return Err(AppError::constraint("Data ini dibuat oleh versi aplikasi yang lebih baru. Perbarui aplikasi dulu."));
        }
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(current) {
            let target = i + 1;
            if current > 0 { self.snapshot(&format!("pre-migrate-v{target}.db"))?; }
            let tx = self.conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.execute_batch(&format!("PRAGMA user_version = {target}"))?;
            tx.commit()?;
        }
        Ok(())
    }

    /// Salinan konsisten basis data (VACUUM INTO) di folder yang sama.
    pub(crate) fn snapshot(&self, file_name: &str) -> Result<Option<PathBuf>> {
        let Some(path) = &self.path else { return Ok(None) };
        let dir = path.parent().ok_or_else(|| AppError::io("Folder data tidak ditemukan."))?;
        let target = dir.join(file_name);
        let _ = std::fs::remove_file(&target);
        let literal = target.to_string_lossy().replace('\'', "''");
        self.conn.execute_batch(&format!("VACUUM INTO '{literal}'"))?;
        Ok(Some(target))
    }

    /// Folder data (tempat snapshot darurat), bila berbasis berkas.
    pub(crate) fn data_dir(&self) -> Option<PathBuf> { self.path.as_ref().and_then(|p| p.parent().map(|d| d.to_path_buf())) }

    /// Snapshot darurat yang benar-benar ada di folder data (pre-restore / pre-migrate).
    pub fn list_snapshots(&self) -> Vec<crate::model::SnapshotInfo> {
        let Some(dir) = self.data_dir() else { return vec![] };
        let mut out = vec![];
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if !crate::backup::is_snapshot_name(&name) { continue; }
                if let Ok(m) = e.metadata() {
                    let modified_ms = m.modified().ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| d.as_millis() as i64).unwrap_or(0);
                    out.push(crate::model::SnapshotInfo { name, modified_ms, size_bytes: m.len() as i64 });
                }
            }
        }
        out.sort_by(|a, b| b.modified_ms.cmp(&a.modified_ms));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrate_v1_keeps_legacy_contribution_balance_untouched() {
        let dir = std::env::temp_dir().join(format!("keuangan-mig-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir); std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("keuangan.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(include_str!("schema/0001_init.sql")).unwrap();
            conn.execute_batch("PRAGMA user_version = 1").unwrap();
            conn.execute("UPDATE accounts SET opening_balance = 1000000 WHERE id = 1", []).unwrap();
            conn.execute("INSERT INTO savings_goals (name, target_amount, created_at, updated_at) VALUES ('Liburan', 5000000, 0, 0)", []).unwrap();
            conn.execute("INSERT INTO goal_contributions (goal_id, amount, contributed_on, created_at) VALUES (1, 400000, '2026-11-20', 0)", []).unwrap();
        }
        let mut s = Store::open(&path).unwrap();
        assert_eq!(s.user_version_for_test(), 3);
        assert!(dir.join("pre-migrate-v2.db").exists(), "snapshot sebelum migrasi v2 dibuat");
        assert!(dir.join("pre-migrate-v3.db").exists(), "snapshot sebelum migrasi v3 dibuat");
        // Setoran lama tanpa dompet: saldo tidak berkurang retroaktif.
        assert_eq!(s.list_accounts().unwrap()[0].balance, 1_000_000);
        let contribs = s.list_contributions(crate::model::GoalIdInput { goal_id: 1, month: None }).unwrap();
        assert_eq!((contribs[0].amount, contribs[0].account_id), (400_000, None));
        // Tabel v3 ada dan kosong pada data lama.
        assert!(s.list_categories().unwrap().is_empty());
        assert!(s.list_transfers().unwrap().is_empty());
        assert!(s.list_recurring().unwrap().is_empty());
        assert_eq!(s.list_snapshots().len(), 2);
        // Snapshot lama (v1 dan v2, belum punya tabel v3) tetap bisa divalidasi/dipulihkan.
        for name in ["pre-migrate-v2.db", "pre-migrate-v3.db"] {
            let input = crate::model::BackupIn { json: String::new(), snapshot: Some(name.into()), password: None };
            let summary = s.validate_backup(input.clone()).unwrap();
            assert_eq!(summary.counts["categories"], 0, "{name}");
            s.import_backup(input).unwrap();
            assert_eq!(s.list_accounts().unwrap()[0].balance, 1_000_000, "{name}");
            assert_eq!(s.user_version_for_test(), 3);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
