use crate::crypto::{base64_decode, chacha20_xor, hmac_sha256, same_bytes};
use crate::db::Store;
use crate::error::{AppError, Result};
use crate::model::*;
use crate::util::{canonical_json, from_hex, hex};
use crate::xlsx::base64;
use rusqlite::types::Value as Sql;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const FORMAT: &str = "catatan-keuangan-backup";
const FORMAT_ENCRYPTED: &str = "catatan-keuangan-backup-encrypted";
const FORMAT_VERSION: i64 = 1;
const SCHEMA_VERSION: i64 = 3;
const KDF_ITERATIONS: u32 = 210_000;
/// Tabel yang baru ada sejak skema v3: pada cadangan v1/v2 tabel ini boleh absen
/// (diperlakukan kosong), kolom baru pada tabel lama juga boleh absen.
const NEW_TABLES: [&str; 3] = ["categories", "transfers", "recurring"];
/// Urutan sisip menjaga referensi (akun/kategori sebelum transaksi, tujuan sebelum setoran).
const TABLES: [&str; 9] = ["settings", "accounts", "categories", "transactions", "transfers",
                           "savings_goals", "goal_contributions", "bills", "recurring"];
/// PIN tidak ikut backup dan tidak ditimpa saat restore; tanda backup dihitung ulang.
const SETTINGS_FILTER: &str = "key NOT LIKE 'pin\\_%' ESCAPE '\\' AND key != 'last_backup_at'";

fn checksum(data: &Value) -> String { format!("sha256:{}", hex(&Sha256::digest(canonical_json(data).as_bytes()))) }
fn bad(m: &str) -> AppError { AppError::backup(m) }

/// Kepala dokumen terenkripsi yang ikut diautentikasi MAC, agar salt/nonce/iterasi
/// tidak bisa diubah tanpa ketahuan.
fn mac_header(iterations: u32, salt_hex: &str, nonce_hex: &str) -> String {
    format!("{FORMAT_ENCRYPTED}|{FORMAT_VERSION}|pbkdf2-sha256|{iterations}|{salt_hex}|{nonce_hex}|")
}

fn derive_keys(password: &str, salt: &[u8], iterations: u32) -> ([u8; 32], [u8; 32]) {
    let mut out = [0u8; 64];
    pbkdf2::pbkdf2_hmac::<Sha256>(password.as_bytes(), salt, iterations, &mut out);
    let (mut enc, mut mac) = ([0u8; 32], [0u8; 32]);
    enc.copy_from_slice(&out[..32]);
    mac.copy_from_slice(&out[32..]);
    (enc, mac)
}

/// Enkripsi dokumen cadangan biasa menjadi dokumen terenkripsi:
/// PBKDF2-HMAC-SHA256 (210.000 iterasi, salt acak 16 byte) -> ChaCha20
/// (nonce acak 12 byte) + HMAC-SHA256 encrypt-then-MAC.
fn encrypt_backup(plain: &str, password: &str) -> Result<String> {
    let (mut salt, mut nonce) = ([0u8; 16], [0u8; 12]);
    getrandom::getrandom(&mut salt).map_err(|e| AppError::internal(format!("Tidak bisa membuat salt: {e}")))?;
    getrandom::getrandom(&mut nonce).map_err(|e| AppError::internal(format!("Tidak bisa membuat nonce: {e}")))?;
    let (enc_key, mac_key) = derive_keys(password, &salt, KDF_ITERATIONS);
    let mut ciphertext = plain.as_bytes().to_vec();
    chacha20_xor(&enc_key, &nonce, &mut ciphertext);
    let (salt_hex, nonce_hex) = (hex(&salt), hex(&nonce));
    let header = mac_header(KDF_ITERATIONS, &salt_hex, &nonce_hex);
    let mac = hmac_sha256(&mac_key, &[header.as_bytes(), &ciphertext]);
    let doc = json!({ "format": FORMAT_ENCRYPTED, "format_version": FORMAT_VERSION, "kdf": "pbkdf2-sha256",
                      "iterations": KDF_ITERATIONS, "salt": salt_hex, "nonce": nonce_hex,
                      "ciphertext": base64(&ciphertext), "mac": hex(&mac) });
    serde_json::to_string(&doc).map_err(|e| AppError::internal(e.to_string()))
}

/// Dekripsi dokumen terenkripsi. Kata sandi salah, MAC tidak cocok, dan berkas
/// rusak sengaja tidak dibedakan, dan tidak ada data yang diubah pada kegagalan.
fn decrypt_backup(doc: &Value, password: Option<&str>) -> Result<String> {
    let wrong = || bad("Kata sandi salah atau berkas rusak. Periksa kata sandinya, atau coba salinan cadangan lain; data tidak diubah.");
    let password = password.filter(|p| !p.is_empty())
        .ok_or_else(|| bad("Cadangan ini terenkripsi. Masukkan kata sandi cadangannya dulu; data kamu tidak diubah."))?;
    if doc["format_version"].as_i64() != Some(FORMAT_VERSION) || doc["kdf"] != "pbkdf2-sha256" {
        return Err(wrong());
    }
    // Batas iterasi diperiksa sebelum PBKDF2 agar berkas rekayasa tidak membuat aplikasi menggantung.
    let iterations = doc["iterations"].as_u64().filter(|n| (1..=2_000_000).contains(n)).ok_or_else(wrong)? as u32;
    let salt = doc["salt"].as_str().and_then(from_hex).filter(|s| (8..=64).contains(&s.len())).ok_or_else(wrong)?;
    let nonce_bytes = doc["nonce"].as_str().and_then(from_hex).filter(|n| n.len() == 12).ok_or_else(wrong)?;
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&nonce_bytes);
    let mac = doc["mac"].as_str().and_then(from_hex).filter(|m| m.len() == 32).ok_or_else(wrong)?;
    let mut ciphertext = doc["ciphertext"].as_str().and_then(base64_decode).ok_or_else(wrong)?;
    let (enc_key, mac_key) = derive_keys(password, &salt, iterations);
    let header = mac_header(iterations, doc["salt"].as_str().unwrap_or(""), doc["nonce"].as_str().unwrap_or(""));
    if !same_bytes(&hmac_sha256(&mac_key, &[header.as_bytes(), &ciphertext]), &mac) {
        return Err(wrong());
    }
    chacha20_xor(&enc_key, &nonce, &mut ciphertext);
    String::from_utf8(ciphertext).map_err(|_| wrong())
}

impl Store {
    fn dump_table(&self, table: &str) -> Result<Vec<Value>> { Self::dump_table_conn(&self.conn, table) }

    fn dump_table_conn(conn: &rusqlite::Connection, table: &str) -> Result<Vec<Value>> {
        // Snapshot darurat skema lama belum punya tabel v3: perlakukan kosong.
        let exists: i64 = conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1", [table], |r| r.get(0))
            .map_err(|_| bad("Cadangan darurat tidak bisa dibaca. Data kamu tidak diubah."))?;
        if exists == 0 { return Ok(vec![]); }
        let sql = if table == "settings" { format!("SELECT * FROM settings WHERE {SETTINGS_FILTER} ORDER BY key") } else { format!("SELECT * FROM {table} ORDER BY id") };
        let mut st = conn.prepare(&sql).map_err(|_| bad("Cadangan darurat tidak bisa dibaca. Data kamu tidak diubah."))?;
        let cols: Vec<String> = st.column_names().map(|s| s.to_string()).collect();
        let mut rows = st.query([])?;
        let mut out = vec![];
        while let Some(r) = rows.next()? {
            let mut m = Map::new();
            for (i, c) in cols.iter().enumerate() {
                let v = match r.get::<_, Sql>(i)? {
                    Sql::Null => Value::Null, Sql::Integer(n) => json!(n), Sql::Text(t) => json!(t), Sql::Real(f) => json!(f),
                    Sql::Blob(_) => return Err(AppError::internal("Kolom biner tidak didukung.")),
                };
                m.insert(c.clone(), v);
            }
            out.push(Value::Object(m));
        }
        Ok(out)
    }

    pub fn export_backup(&mut self, i: ExportInput) -> Result<ExportOut> {
        let password = i.password.as_deref().filter(|p| !p.is_empty());
        if let Some(p) = password {
            if p.chars().count() < 8 {
                return Err(AppError::validation("Kata sandi cadangan minimal 8 karakter."));
            }
        }
        let (mut data, mut counts) = (Map::new(), BTreeMap::new());
        for t in TABLES {
            let rows = self.dump_table(t)?;
            counts.insert(t.to_string(), rows.len() as i64);
            data.insert(t.to_string(), Value::Array(rows));
        }
        let data = Value::Object(data);
        let doc = json!({ "format": FORMAT, "format_version": FORMAT_VERSION, "schema_version": SCHEMA_VERSION,
                          "exported_at": self.now(), "counts": counts, "data": data, "checksum": checksum(&data) });
        let plain = serde_json::to_string(&doc).map_err(|e| AppError::internal(e.to_string()))?;
        let json = match password {
            Some(p) => encrypt_backup(&plain, p)?,
            None => plain,
        };
        Ok(ExportOut { json, counts })
    }

    /// Memeriksa bentuk, versi, hitungan, dan checksum; mengembalikan dokumen terurai.
    /// Cadangan terenkripsi didekripsi dulu dengan kata sandi, lalu diperiksa sama persis.
    fn parse_backup(&self, text: &str, password: Option<&str>) -> Result<Value> {
        if text.len() > 50 * 1024 * 1024 { return Err(bad("Berkas cadangan terlalu besar. Pilih berkas .json hasil tombol Cadangkan dari aplikasi ini.")); }
        let head: Value = serde_json::from_str(text).map_err(|_| bad("Berkas ini tidak bisa dibaca sebagai cadangan. Pilih berkas .json hasil tombol Cadangkan dari aplikasi ini; data kamu tidak diubah."))?;
        if head["format"] == FORMAT_ENCRYPTED {
            let plain = decrypt_backup(&head, password)?;
            return self.parse_plain_backup(&plain);
        }
        self.parse_plain_backup(text)
    }

    fn parse_plain_backup(&self, text: &str) -> Result<Value> {
        let doc: Value = serde_json::from_str(text).map_err(|_| bad("Berkas ini tidak bisa dibaca sebagai cadangan. Pilih berkas .json hasil tombol Cadangkan dari aplikasi ini; data kamu tidak diubah."))?;
        if doc["format"] != FORMAT { return Err(bad("Berkas ini bukan cadangan SakuArtha. Pilih berkas .json hasil tombol Cadangkan dari aplikasi ini.")); }
        if doc["format_version"].as_i64() != Some(FORMAT_VERSION) { return Err(bad("Versi format cadangan tidak didukung. Perbarui aplikasi, lalu coba lagi.")); }
        let schema_version = match doc["schema_version"].as_i64() {
            // Cadangan lama (v1/v2) tetap bisa dipulihkan: tabel/kolom baru
            // kosong, setoran lama tidak mengubah saldo dompet.
            Some(v) if (1..=SCHEMA_VERSION).contains(&v) => v,
            Some(v) if v > SCHEMA_VERSION => return Err(bad("Cadangan dibuat oleh versi aplikasi yang lebih baru. Perbarui aplikasi dulu, lalu coba pulihkan lagi.")),
            _ => return Err(bad("Versi skema cadangan tidak dikenal. Pilih berkas .json hasil tombol Cadangkan dari aplikasi ini.")),
        };
        let data = doc.get("data").filter(|d| d.is_object()).ok_or_else(|| bad("Isi cadangan tidak lengkap, mungkin berkas terpotong. Coba salinan cadangan lain; data kamu tidak diubah."))?;
        for t in TABLES {
            match data.get(t).and_then(Value::as_array) {
                Some(arr) => {
                    if doc["counts"][t].as_i64() != Some(arr.len() as i64) { return Err(bad("Isi cadangan tidak cocok dengan ringkasannya, mungkin berkas rusak. Coba salinan cadangan lain; data kamu tidak diubah.")); }
                }
                // Tabel v3 boleh absen pada cadangan lama; hitungannya, bila ada, harus nol.
                None if schema_version < SCHEMA_VERSION && NEW_TABLES.contains(&t)
                    && matches!(doc["counts"][t].as_i64(), None | Some(0)) => {}
                None => return Err(bad("Isi cadangan tidak lengkap, mungkin berkas terpotong. Coba salinan cadangan lain; data kamu tidak diubah.")),
            }
        }
        if doc["checksum"].as_str() != Some(&checksum(data)) { return Err(bad("Cadangan rusak atau tidak lengkap (pemeriksaan keutuhan gagal). Coba salinan cadangan lain; data kamu tidak diubah.")); }
        Ok(doc)
    }

    fn table_columns(&self, table: &str) -> Result<Vec<String>> {
        let mut st = self.conn.prepare(&format!("PRAGMA table_info({table})"))?;
        let cols = st.query_map([], |r| r.get::<_, String>(1))?.collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(cols)
    }

    fn insert_rows(&self, table: &str, rows: &[Value]) -> Result<()> {
        let allowed = self.table_columns(table)?;
        for row in rows {
            let obj = row.as_object().ok_or_else(|| bad("Isi cadangan tidak valid. Coba salinan cadangan lain; data kamu tidak diubah."))?;
            let mut keys: Vec<&String> = obj.keys().collect();
            keys.sort();
            if keys.is_empty() || keys.iter().any(|k| !allowed.contains(k)) { return Err(bad("Cadangan berisi kolom yang tidak dikenal. Perbarui aplikasi, atau coba salinan cadangan lain.")); }
            // Checksum bukan tanda tangan: berkas backup buatan orang lain tidak boleh
            // menyuntikkan PIN (mengunci pemilik) atau tanda backup palsu lewat tabel settings.
            if table == "settings" {
                // Hanya pengaturan yang dikenal dan aman yang boleh dipulihkan.
                let key = obj.get("key").and_then(Value::as_str).unwrap_or("");
                let val = obj.get("value").and_then(Value::as_str).unwrap_or("");
                let ok = match key {
                    "currency" => val == "IDR",
                    "locale" => ["id-ID", "en-US"].contains(&val),
                    "theme" => ["system", "light", "dark"].contains(&val),
                    "ratio_need" | "ratio_want" | "ratio_save" => val.parse::<i64>().map_or(false, |n| (0..=100).contains(&n)),
                    "user_name" => val.chars().count() <= 40,
                    "motto" => val.chars().count() <= 160,
                    // Foto profil ikut cadangan; tetap dibatasi bentuk & ukurannya.
                    "profile_photo" => val.is_empty() || crate::tx::check_photo(val).is_ok(),
                    "notes" => val.chars().count() <= 2000,
                    "onboarding_done" => val == "0" || val == "1",
                    "last_source" => crate::util::SOURCES.contains(&val),
                    "last_account_id" => val.parse::<i64>().is_ok(),
                    "notify_enabled" => val == "0" || val == "1",
                    "notify_backup_days" => ["7", "14", "30"].contains(&val),
                    "notify_quota_pct" => ["80", "90", "100"].contains(&val),
                    "notify_state" => val.len() <= 8000,
                    _ => false,
                };
                if !ok { return Err(bad("Cadangan berisi pengaturan yang tidak dikenal atau tidak valid, jadi ditolak demi keamanan. Data kamu tidak diubah.")); }
            }
            let mut params: Vec<Sql> = vec![];
            for k in &keys {
                params.push(match &obj[*k] {
                    Value::Null => Sql::Null,
                    Value::String(s) => Sql::Text(s.clone()),
                    Value::Number(n) => Sql::Integer(n.as_i64().ok_or_else(|| bad("Isi cadangan tidak valid. Coba salinan cadangan lain; data kamu tidak diubah."))?),
                    _ => return Err(bad("Isi cadangan tidak valid. Coba salinan cadangan lain; data kamu tidak diubah.")),
                });
            }
            let cols = keys.iter().map(|k| k.as_str()).collect::<Vec<_>>().join(", ");
            let marks = vec!["?"; keys.len()].join(", ");
            self.conn.execute(&format!("INSERT INTO {table} ({cols}) VALUES ({marks})"), rusqlite::params_from_iter(params.iter()))
                .map_err(|_| bad("Isi cadangan melanggar aturan data. Data kamu tidak diubah; coba salinan cadangan lain."))?;
        }
        Ok(())
    }

    /// Mengganti seluruh data dengan isi backup. commit=false = uji kering: semua aturan diperiksa lalu dibatalkan.
    fn apply_backup(&self, doc: &Value, commit: bool) -> Result<()> {
        self.conn.execute_batch("BEGIN IMMEDIATE")?;
        let result = (|| -> Result<()> {
            self.conn.execute_batch("PRAGMA defer_foreign_keys = ON")?;
            for t in ["recurring", "transfers", "goal_contributions", "savings_goals", "bills", "transactions", "categories", "accounts"] { self.conn.execute(&format!("DELETE FROM {t}"), [])?; }
            self.conn.execute(&format!("DELETE FROM settings WHERE {SETTINGS_FILTER}"), [])?;
            let empty: Vec<Value> = vec![];
            for t in TABLES {
                // Tabel v3 absen pada cadangan lama = kosong.
                let rows = doc["data"].get(t).and_then(Value::as_array).unwrap_or(&empty);
                self.insert_rows(t, rows)?;
            }
            let bad_fk: i64 = self.conn.query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| r.get(0))?;
            if bad_fk > 0 { return Err(bad("Isi cadangan tidak konsisten. Data kamu tidak diubah; coba salinan cadangan lain.")); }
            Ok(())
        })();
        match (result, commit) {
            (Ok(()), true) => { self.conn.execute_batch("COMMIT")?; Ok(()) }
            (Ok(()), false) => { self.conn.execute_batch("ROLLBACK")?; Ok(()) }
            (Err(e), _) => { let _ = self.conn.execute_batch("ROLLBACK"); Err(e) }
        }
    }

    fn summary(doc: &Value) -> BackupSummary {
        let counts = TABLES.iter().map(|t| (t.to_string(), doc["counts"][*t].as_i64().unwrap_or(0))).collect();
        BackupSummary { counts, schema_version: doc["schema_version"].as_i64().unwrap_or(0), exported_at: doc["exported_at"].as_i64().unwrap_or(0) }
    }

    fn doc_for(&self, i: &BackupIn) -> Result<Value> {
        match &i.snapshot {
            Some(name) => self.snapshot_doc(name),
            None => self.parse_backup(&i.json, i.password.as_deref()),
        }
    }

    /// Validasi tanpa mengubah apa pun (uji kering dalam transaksi yang dibatalkan).
    pub fn validate_backup(&mut self, i: BackupIn) -> Result<BackupSummary> {
        let doc = self.doc_for(&i)?;
        self.apply_backup(&doc, false)?;
        Ok(Self::summary(&doc))
    }

    pub fn import_backup(&mut self, i: BackupIn) -> Result<BackupSummary> {
        let doc = self.doc_for(&i)?;
        self.apply_backup(&doc, false)?; // uji kering dulu: bila gagal, data lama tidak tersentuh
        self.snapshot("pre-restore.db")?;
        self.apply_backup(&doc, true)?;
        let now = self.now();
        self.put_setting("last_backup_at", &now.to_string())?;
        Ok(Self::summary(&doc))
    }

    /// Baca cadangan darurat (snapshot .db di folder data) sebagai dokumen cadangan.
    /// Dibuka hanya-baca agar snapshot tidak termigrasi/berubah; skema lama (v1) diterima,
    /// kolom baru yang belum ada dibiarkan kosong saat dipulihkan.
    fn snapshot_doc(&self, name: &str) -> Result<Value> {
        if !is_snapshot_name(name) { return Err(bad("Nama cadangan darurat tidak dikenal.")); }
        let dir = self.data_dir().ok_or_else(|| bad("Cadangan darurat hanya ada pada data tersimpan di HP ini."))?;
        let path = dir.join(name);
        if !path.exists() { return Err(bad("Cadangan darurat itu sudah tidak ada. Data kamu tidak diubah.")); }
        let conn = rusqlite::Connection::open_with_flags(
            &path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX)
            .map_err(|_| bad("Cadangan darurat tidak bisa dibuka. Data kamu tidak diubah."))?;
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap_or(0);
        if version > SCHEMA_VERSION {
            return Err(bad("Cadangan darurat dibuat oleh versi aplikasi yang lebih baru. Perbarui aplikasi dulu."));
        }
        let (mut data, mut counts) = (Map::new(), BTreeMap::new());
        for t in TABLES {
            let rows = Self::dump_table_conn(&conn, t)?;
            counts.insert(t.to_string(), rows.len() as i64);
            data.insert(t.to_string(), Value::Array(rows));
        }
        let modified_ms = std::fs::metadata(&path).and_then(|m| m.modified()).ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as i64).unwrap_or(0);
        Ok(json!({ "format": FORMAT, "format_version": FORMAT_VERSION, "schema_version": version.max(1),
                   "exported_at": modified_ms, "counts": counts, "data": Value::Object(data), "checksum": "" }))
    }
}

/// Hanya snapshot yang dibuat aplikasi sendiri yang boleh dipulihkan (tanpa path traversal).
pub(crate) fn is_snapshot_name(name: &str) -> bool {
    if name == "pre-restore.db" { return true; }
    if let Some(rest) = name.strip_prefix("pre-migrate-v").and_then(|r| r.strip_suffix(".db")) {
        return !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit());
    }
    false
}
