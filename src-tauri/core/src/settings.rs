use crate::db::Store;
use crate::error::{AppError, Result};
use crate::model::*;
use crate::util::{clean_text, SOURCES};
use rusqlite::OptionalExtension;

impl Store {
    pub(crate) fn get_setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self.conn.query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| r.get(0)).optional()?)
    }
    pub(crate) fn put_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings (key, value, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            (key, value, self.now()),
        )?;
        Ok(())
    }
    pub(crate) fn del_setting(&self, key: &str) -> Result<()> {
        self.conn.execute("DELETE FROM settings WHERE key = ?1", [key])?;
        Ok(())
    }
    fn setting_or(&self, key: &str, default: &str) -> Result<String> { Ok(self.get_setting(key)?.unwrap_or_else(|| default.to_string())) }
    fn setting_int(&self, key: &str, default: i64) -> Result<i64> { Ok(self.get_setting(key)?.and_then(|v| v.parse().ok()).unwrap_or(default)) }

    pub fn settings(&self) -> Result<Settings> {
        Ok(Settings {
            currency: self.setting_or("currency", "IDR")?, locale: self.setting_or("locale", "id-ID")?, theme: self.setting_or("theme", "system")?,
            ratio_need: self.setting_int("ratio_need", 50)?, ratio_want: self.setting_int("ratio_want", 30)?, ratio_save: self.setting_int("ratio_save", 20)?,
            user_name: self.setting_or("user_name", "")?, motto: self.setting_or("motto", "")?, notes: self.setting_or("notes", "")?,
            profile_photo: self.setting_or("profile_photo", "")?,
            onboarding_done: self.setting_or("onboarding_done", "0")? == "1", last_source: self.setting_or("last_source", "gaji")?,
            last_account_id: self.get_setting("last_account_id")?.and_then(|v| v.parse().ok()),
            last_backup_at: self.get_setting("last_backup_at")?.and_then(|v| v.parse().ok()),
            notify_enabled: self.setting_or("notify_enabled", "0")? == "1",
            notify_backup_days: self.setting_int("notify_backup_days", 30)?,
            notify_quota_pct: self.setting_int("notify_quota_pct", 90)?,
            notify_state: self.setting_or("notify_state", "{}")?,
            fx_rate: self.get_setting("fx_rate")?.and_then(|v| v.parse().ok()).unwrap_or(0.0),
            fx_updated_at: self.setting_or("fx_updated_at", "")?, fx_source: self.setting_or("fx_source", "")?,
        })
    }

    pub fn bootstrap(&self) -> Result<Bootstrap> {
        Ok(Bootstrap {
            settings: self.settings()?, accounts: self.list_accounts()?,
            archived_accounts: self.list_archived_accounts()?, snapshots: self.list_snapshots(),
            lock: self.lock_info()?,
        })
    }

    /// Hanya kunci pada daftar putih yang boleh diubah dari antarmuka.
    pub fn set_setting(&mut self, i: SetSetting) -> Result<Settings> {
        let v = i.value;
        let value = match i.key.as_str() {
            "theme" => { if !["system", "light", "dark"].contains(&v.as_str()) { return Err(AppError::validation("Tema tidak dikenal.")); } v }
            "locale" => { if !["id-ID", "en-US"].contains(&v.as_str()) { return Err(AppError::validation("Bahasa harus Bahasa Indonesia atau English.")); } v }
            // Mata uang tampilan saja; data tetap Rupiah. USD wajib kurs online dari antarmuka.
            "currency" => { if !["IDR", "USD"].contains(&v.as_str()) { return Err(AppError::validation("Mata uang harus Rupiah (IDR) atau Dollar AS (USD).")); } v }
            "fx_rate" => {
                let r: f64 = v.parse().map_err(|_| AppError::validation("Kurs tidak valid."))?;
                if !(1_000.0..=100_000.0).contains(&r) { return Err(AppError::validation("Kurs USD/IDR di luar rentang wajar.")); }
                r.to_string()
            }
            "fx_updated_at" => clean_text(&v, 40, "Tanggal kurs")?,
            "fx_source" => clean_text(&v, 80, "Sumber kurs")?,
            "user_name" => clean_text(&v, 40, "Nama")?,
            // motto = motivasi / visi misi keuangan pribadi di halaman Profil.
            "motto" => clean_text(&v, 160, "Motivasi")?,
            // Foto profil: kosong = hapus; selain itu data URL jpeg/png terkompres yang sama
            // aturannya dengan foto lampiran transaksi. Ikut cadangan lewat tabel settings.
            "profile_photo" => { if v.is_empty() { v } else { crate::tx::check_photo(&v)?; v } }
            "notes" => clean_text(&v, 2000, "Catatan")?,
            "onboarding_done" => { if v != "0" && v != "1" { return Err(AppError::validation("Nilai tidak valid.")); } v }
            "last_source" => { if !SOURCES.contains(&v.as_str()) { return Err(AppError::validation("Sumber tidak dikenal.")); } v }
            "last_account_id" => {
                let id: i64 = v.parse().map_err(|_| AppError::validation("Dompet tidak valid."))?;
                self.require_account(id)?;
                id.to_string()
            }
            "notify_enabled" => { if v != "0" && v != "1" { return Err(AppError::validation("Nilai tidak valid.")); } v }
            "notify_backup_days" => { if !["7", "14", "30"].contains(&v.as_str()) { return Err(AppError::validation("Jangka pengingat cadangan harus 7, 14, atau 30 hari.")); } v }
            "notify_quota_pct" => { if !["80", "90", "100"].contains(&v.as_str()) { return Err(AppError::validation("Ambang kuota harus 80, 90, atau 100 persen.")); } v }
            // Peta deduplikasi notifikasi {key: tanggal} milik antarmuka; dibatasi ukurannya.
            "notify_state" => {
                if v.len() > 8000 || serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&v).is_err() {
                    return Err(AppError::validation("Keadaan notifikasi tidak valid."));
                }
                v
            }
            _ => return Err(AppError::validation("Pengaturan ini tidak bisa diubah.")),
        };
        self.put_setting(&i.key, &value)?;
        self.settings()
    }

    /// Rasio 50/30/20: tiga angka bulat 0..=100 yang harus berjumlah tepat 100.
    pub fn set_ratio(&mut self, r: RatioInput) -> Result<Settings> {
        for (n, label) in [(r.need, "Kebutuhan"), (r.want, "Keinginan"), (r.save, "Tabungan")] {
            if !(0..=100).contains(&n) { return Err(AppError::validation(format!("{label} harus antara 0 dan 100."))); }
        }
        let total = r.need + r.want + r.save;
        if total != 100 { return Err(AppError::validation(format!("Total rasio harus 100% (sekarang {total}%)."))); }
        self.atomic(|| {
            self.put_setting("ratio_need", &r.need.to_string())?;
            self.put_setting("ratio_want", &r.want.to_string())?;
            self.put_setting("ratio_save", &r.save.to_string())?;
            Ok(())
        })?;
        self.settings()
    }

    /// Reset seluruh data ke keadaan awal (seperti baru dipasang): transaksi, dompet,
    /// tujuan, tagihan, kategori, transfer, berulang, profil, rasio, dan PIN dihapus;
    /// onboarding tampil lagi. Hanya tema Putih/Hitam/sistem yang dipertahankan.
    /// Cadangan darurat di perangkat ikut dihapus agar data lama benar-benar hilang;
    /// berkas cadangan/Excel yang sudah diunduh pengguna tidak tersentuh.
    pub fn reset_data(&mut self, i: ResetInput) -> Result<Bootstrap> {
        if i.confirm != "RESET" {
            return Err(AppError::validation("Konfirmasi reset tidak cocok. Data tidak diubah."));
        }
        let theme = self.setting_or("theme", "system")?;
        let theme = if ["system", "light", "dark"].contains(&theme.as_str()) { theme } else { "system".to_string() };
        let locale = self.setting_or("locale", "id-ID")?;
        let locale = if ["id-ID", "en-US"].contains(&locale.as_str()) { locale } else { "id-ID".to_string() };
        let now = self.now();
        self.atomic(|| {
            for t in ["recurring", "transfers", "goal_contributions", "savings_goals", "bills", "transactions", "categories", "accounts"] {
                self.conn.execute(&format!("DELETE FROM {t}"), [])?;
            }
            self.conn.execute("DELETE FROM settings", [])?;
            for (key, value) in [
                ("currency", "IDR"), ("locale", locale.as_str()), ("theme", theme.as_str()),
                ("ratio_need", "50"), ("ratio_want", "30"), ("ratio_save", "20"),
                ("user_name", ""), ("motto", ""), ("notes", ""), ("profile_photo", ""),
                ("onboarding_done", "0"), ("last_source", "gaji"),
            ] {
                self.conn.execute("INSERT INTO settings (key, value, updated_at) VALUES (?1, ?2, ?3)", (key, value, now))?;
            }
            self.conn.execute(
                "INSERT INTO accounts (name, kind, sort_order, created_at, updated_at) VALUES ('Tunai', 'cash', 0, ?1, ?1)", [now])?;
            Ok(())
        })?;
        // Hapus cadangan darurat lama (pre-restore/pre-migrate) supaya tidak bisa
        // menghidupkan data yang baru direset. Gagal menghapus tidak membatalkan reset.
        if let Some(dir) = self.data_dir() {
            for snap in self.list_snapshots() { let _ = std::fs::remove_file(dir.join(&snap.name)); }
        }
        self.bootstrap()
    }

    pub fn mark_backup_done(&mut self) -> Result<BackupDone> {
        let now = self.now();
        self.put_setting("last_backup_at", &now.to_string())?;
        Ok(BackupDone { last_backup_at: now })
    }
}
