use crate::error::{AppError, Result};
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

/// Batas bilangan bulat aman JavaScript (2^53 - 1).
pub const MAX_AMOUNT: i64 = 9_007_199_254_740_991;
pub const SOURCES: [&str; 6] = ["gaji", "bonus", "freelance", "investasi", "hadiah", "lainnya"];

pub fn source_label(s: &str) -> &'static str {
    match s { "gaji" => "Gaji", "bonus" => "Bonus", "freelance" => "Freelance", "investasi" => "Investasi", "hadiah" => "Hadiah", _ => "Lainnya" }
}

pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

pub fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 { 29 } else { 28 },
        _ => 0,
    }
}

fn digits(s: &str) -> bool { !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) }

/// 'YYYY-MM-DD' berupa tanggal kalender nyata (2026-02-30 ditolak).
pub fn is_valid_date(s: &str) -> bool {
    let p: Vec<&str> = s.split('-').collect();
    if p.len() != 3 || p[0].len() != 4 || p[1].len() != 2 || p[2].len() != 2 { return false; }
    if !(digits(p[0]) && digits(p[1]) && digits(p[2])) { return false; }
    let (y, m, d): (i32, u32, u32) = (p[0].parse().unwrap_or(0), p[1].parse().unwrap_or(0), p[2].parse().unwrap_or(0));
    (1900..=2200).contains(&y) && (1..=12).contains(&m) && d >= 1 && d <= days_in_month(y, m)
}

pub fn is_valid_month(s: &str) -> bool {
    let p: Vec<&str> = s.split('-').collect();
    if p.len() != 2 || p[0].len() != 4 || p[1].len() != 2 || !(digits(p[0]) && digits(p[1])) { return false; }
    let (y, m): (i32, u32) = (p[0].parse().unwrap_or(0), p[1].parse().unwrap_or(0));
    (1900..=2200).contains(&y) && (1..=12).contains(&m)
}

pub fn is_valid_year(s: &str) -> bool { s.len() == 4 && digits(s) && (1900..=2200).contains(&s.parse::<i32>().unwrap_or(0)) }

/// Rentang bulan [dari, sampai) sebagai teks tanggal (perbandingan string cukup karena format ISO).
pub fn month_range(ym: &str) -> Result<(String, String)> {
    if !is_valid_month(ym) { return Err(AppError::validation("Bulan tidak valid.")); }
    let (y, m): (i32, u32) = (ym[0..4].parse().unwrap(), ym[5..7].parse().unwrap());
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    Ok((format!("{y:04}-{m:02}-01"), format!("{ny:04}-{nm:02}-01")))
}

pub fn year_range(y: &str) -> Result<(String, String)> {
    if !is_valid_year(y) { return Err(AppError::validation("Tahun tidak valid.")); }
    let n: i32 = y.parse().unwrap();
    Ok((format!("{n:04}-01-01"), format!("{:04}-01-01", n + 1)))
}

pub fn clean_text(s: &str, max: usize, label: &str) -> Result<String> {
    let t = s.trim().to_string();
    if t.chars().count() > max { return Err(AppError::validation(format!("{label} terlalu panjang (maksimal {max} karakter)."))); }
    Ok(t)
}

pub fn check_amount(n: i64, label: &str) -> Result<()> {
    if n <= 0 { return Err(AppError::validation(format!("{label} harus lebih dari 0."))); }
    if n > MAX_AMOUNT { return Err(AppError::validation(format!("{label} terlalu besar."))); }
    Ok(())
}

/// JSON dengan kunci objek terurut: checksum tidak bergantung pada urutan penyisipan atau fitur serde_json.
pub fn canonical_json(v: &Value) -> String {
    match v {
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            let parts: Vec<String> = keys.iter().map(|k| format!("{}:{}", serde_json::to_string(k).unwrap(), canonical_json(&m[*k]))).collect();
            format!("{{{}}}", parts.join(","))
        }
        Value::Array(a) => format!("[{}]", a.iter().map(canonical_json).collect::<Vec<_>>().join(",")),
        other => serde_json::to_string(other).unwrap(),
    }
}

pub fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }

pub fn from_hex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

// ---------- aritmetika tanggal kalender (tanpa dependensi) ----------

/// Hari sejak 1970-01-01 untuk tanggal kalender (algoritma civil Howard Hinnant).
pub fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as i64;                       // [0, 399]
    let mp = if m > 2 { m - 3 } else { m + 9 } as i64;      // Mar=0 .. Feb=11
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era as i64 * 146_097 + doe - 719_468
}

/// Kebalikan days_from_civil.
pub fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;                            // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;                           // Mar=0 .. Feb=11
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y as i32 + 1 } else { y as i32 }, m, d)
}

fn parse_date(s: &str) -> (i32, u32, u32) {
    (s[0..4].parse().unwrap_or(1970), s[5..7].parse().unwrap_or(1), s[8..10].parse().unwrap_or(1))
}

/// Tanggal 'YYYY-MM-DD' dari epoch ms, zona UTC. Sederhana dan cukup untuk
/// penanda jatuh tempo/anggaran bulan berjalan (bisa beda sehari dari lokal
/// pada dini hari; tidak memengaruhi data transaksi yang dicatat pengguna).
pub fn date_from_ms(ms: i64) -> String {
    let (y, m, d) = civil_from_days(ms.div_euclid(86_400_000));
    format!("{y:04}-{m:02}-{d:02}")
}

/// 'YYYY-MM-DD' ditambah n hari (n boleh negatif). Masukan harus tanggal valid.
pub fn add_days(date: &str, n: i64) -> String {
    let (y, m, d) = parse_date(date);
    let (y, m, d) = civil_from_days(days_from_civil(y, m, d) + n);
    format!("{y:04}-{m:02}-{d:02}")
}

/// 'YYYY-MM-DD' ditambah satu bulan, menjaga akhir bulan:
/// 31 Jan -> 28/29 Feb -> 31 Mar; tanggal biasa yang melebihi panjang bulan
/// berikutnya dipotong ke hari terakhir bulan itu (30 Jan -> 28 Feb).
pub fn add_month_keep_eom(date: &str) -> String {
    let (y, m, d) = parse_date(date);
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    let nd = if d == days_in_month(y, m) { days_in_month(ny, nm) } else { d.min(days_in_month(ny, nm)) };
    format!("{ny:04}-{nm:02}-{nd:02}")
}
