use crate::db::Store;
use crate::error::{AppError, Result};
use crate::model::*;
use crate::util::{from_hex, hex};
use sha2::Sha256;

const ITERATIONS: u32 = 100_000;
const FREE_TRIES: i64 = 3;

fn derive(pin: &str, salt: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    pbkdf2::pbkdf2_hmac::<Sha256>(pin.as_bytes(), salt, ITERATIONS, &mut out);
    out
}
fn same(a: &[u8], b: &[u8]) -> bool { a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0 }
fn valid_pin(pin: &str) -> bool { (4..=6).contains(&pin.len()) && pin.bytes().all(|b| b.is_ascii_digit()) }

impl Store {
    fn locked_for(&self) -> Result<i64> {
        let until: i64 = self.get_setting("pin_locked_until")?.and_then(|v| v.parse().ok()).unwrap_or(0);
        Ok((until - self.now()).max(0))
    }
    pub fn lock_info(&self) -> Result<LockInfo> { Ok(LockInfo { enabled: self.get_setting("pin_hash")?.is_some(), retry_after_ms: self.locked_for()? }) }

    fn pin_matches(&self, pin: &str) -> Result<bool> {
        let Some(h) = self.get_setting("pin_hash")? else { return Ok(true) };
        let Some(s) = self.get_setting("pin_salt")? else { return Err(AppError::internal("Data PIN rusak.")) };
        let (Some(h), Some(s)) = (from_hex(&h), from_hex(&s)) else { return Err(AppError::internal("Data PIN rusak.")) };
        Ok(same(&derive(pin, &s), &h))
    }

    /// PIN bukan enkripsi: hanya gerbang privasi. Jeda eksponensial membatasi coba-coba lewat antarmuka.
    pub fn verify_pin(&mut self, c: PinCheck) -> Result<PinResult> {
        if self.get_setting("pin_hash")?.is_none() { return Ok(PinResult { ok: true, retry_after_ms: 0 }); }
        let wait = self.locked_for()?;
        if wait > 0 { return Ok(PinResult { ok: false, retry_after_ms: wait }); }
        if self.pin_matches(&c.pin)? {
            self.put_setting("pin_fail", "0")?;
            self.del_setting("pin_locked_until")?;
            return Ok(PinResult { ok: true, retry_after_ms: 0 });
        }
        let fails: i64 = self.get_setting("pin_fail")?.and_then(|v| v.parse().ok()).unwrap_or(0) + 1;
        self.put_setting("pin_fail", &fails.to_string())?;
        let mut retry = 0;
        if fails >= FREE_TRIES {
            retry = (30_000i64 * 2i64.pow((fails - FREE_TRIES).min(4) as u32)).min(300_000);
            self.put_setting("pin_locked_until", &(self.now() + retry).to_string())?;
        }
        Ok(PinResult { ok: false, retry_after_ms: retry })
    }

    pub fn set_pin(&mut self, i: PinSet) -> Result<OkOut> {
        if !valid_pin(&i.pin) { return Err(AppError::validation("PIN harus 4 sampai 6 angka.")); }
        if self.get_setting("pin_hash")?.is_some() {
            let old = i.old_pin.clone().unwrap_or_default();
            if !self.verify_pin(PinCheck { pin: old })?.ok { return Err(AppError::locked("PIN lama salah.")); }
        } else if self.get_setting("last_backup_at")?.is_none() && !i.backup_ack {
            // Mengaktifkan PIN pertama kali tanpa cadangan: wajib konfirmasi eksplisit risikonya.
            return Err(AppError::validation("Kamu belum pernah mencadangkan data. Buat cadangan dulu, atau nyatakan paham risikonya: lupa PIN tanpa cadangan berarti data tidak bisa dibuka lagi."));
        }
        let mut salt = [0u8; 16];
        getrandom::getrandom(&mut salt).map_err(|e| AppError::internal(format!("Tidak bisa membuat salt: {e}")))?;
        let h = derive(&i.pin, &salt);
        self.atomic(|| {
            self.put_setting("pin_salt", &hex(&salt))?;
            self.put_setting("pin_hash", &hex(&h))?;
            self.put_setting("pin_fail", "0")?;
            self.del_setting("pin_locked_until")?;
            Ok(())
        })?;
        Ok(OkOut { ok: true })
    }

    pub fn clear_pin(&mut self, c: PinCheck) -> Result<OkOut> {
        if !self.verify_pin(c)?.ok { return Err(AppError::locked("PIN salah.")); }
        self.atomic(|| { for k in ["pin_hash", "pin_salt", "pin_fail", "pin_locked_until"] { self.del_setting(k)?; } Ok(()) })?;
        Ok(OkOut { ok: true })
    }
}
