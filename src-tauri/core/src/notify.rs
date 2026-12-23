//! Keputusan pengingat lokal (tanpa internet, tanpa server): murni dari data di HP.
//! Banner Beranda menampilkan semua kandidat; notifikasi sistem hanya dikirim antarmuka
//! bila pengguna menyalakan opt-in, dan dideduplikasi per `key` (sekali per kejadian/hari).

use crate::model::{Bill, Notice, Quotas};
use crate::util::days_in_month;

fn rp(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 { out.push('.'); }
        out.push(c);
    }
    format!("Rp\u{00a0}{out}")
}

/// Selisih hari b - a untuk tanggal 'YYYY-MM-DD' (algoritme hari sipil, tanpa zona waktu).
pub fn days_between(a: &str, b: &str) -> i64 {
    fn civil(s: &str) -> i64 {
        let (y, m, d): (i64, i64, i64) = (s[0..4].parse().unwrap_or(0), s[5..7].parse().unwrap_or(1), s[8..10].parse().unwrap_or(1));
        let y = if m <= 2 { y - 1 } else { y };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let mp = (m + 9) % 12;
        era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + (153 * mp + 2) / 5 + d - 1
    }
    civil(b) - civil(a)
}

pub struct NoticeInput<'a> {
    pub today: &'a str,                 // 'YYYY-MM-DD' lokal dari antarmuka
    pub bills: &'a [Bill],
    pub quotas: Option<&'a Quotas>,     // kuota bulan berjalan
    pub quota_threshold_pct: i64,       // mis. 90
    pub last_backup_at: Option<i64>,    // epoch ms
    pub backup_after_days: i64,         // mis. 7 / 14 / 30
    pub now_ms: i64,
}

pub fn decide(i: &NoticeInput) -> Vec<Notice> {
    let mut out = vec![];
    let month = &i.today[0..7];
    let (y, m): (i32, u32) = (i.today[0..4].parse().unwrap_or(0), i.today[5..7].parse().unwrap_or(1));

    // Tagihan: belum lunas bulan ini dan jatuh tempo <= 3 hari lagi, hari ini, atau terlambat.
    for b in i.bills.iter().filter(|b| b.is_active && b.last_paid_month.as_deref() != Some(month)) {
        let due_day = b.due_day.min(days_in_month(y, m) as i64);
        let due = format!("{month}-{due_day:02}");
        let diff = days_between(i.today, &due);
        if diff > 3 { continue; }
        let (key, title) = if diff < 0 {
            (format!("bill:{}:{}:late:{}", b.id, month, i.today), format!("Tagihan {} terlambat {} hari", b.name, -diff))
        } else if diff == 0 {
            (format!("bill:{}:{}:due0", b.id, month), format!("Tagihan {} jatuh tempo hari ini", b.name))
        } else {
            (format!("bill:{}:{}:due{}", b.id, month, diff), format!("Tagihan {} jatuh tempo {} hari lagi", b.name, diff))
        };
        out.push(Notice { key, kind: "bill".into(), title,
                          body: format!("{} sebesar {}. Tandai lunas di Rencana setelah dibayar.", b.name, rp(b.amount)),
                          path: "/rencana".into() });
    }

    // Kuota Kebutuhan/Keinginan mencapai ambang (sekali per bulan per ambang).
    if let Some(q) = i.quotas {
        for (bucket, label, quota) in [("need", "Kebutuhan", &q.need), ("want", "Keinginan", &q.want)] {
            if quota.limit > 0 && quota.pct >= i.quota_threshold_pct {
                out.push(Notice {
                    key: format!("quota:{bucket}:{month}:{}", i.quota_threshold_pct),
                    kind: "quota".into(),
                    title: format!("Kuota {label} sudah {}%", quota.pct),
                    body: format!("Terpakai {} dari {} bulan ini. Sisa {}.", rp(quota.used), rp(quota.limit), rp(quota.left.max(0))),
                    path: "/beranda".into(),
                });
            }
        }
    }

    // Cadangan berkala: belum pernah, atau sudah lewat jangka yang dipilih (sekali per hari).
    let backup_due = match i.last_backup_at {
        None => Some("Belum pernah mencadangkan data".to_string()),
        Some(at) => {
            let days = (i.now_ms - at).max(0) / 86_400_000;
            if days >= i.backup_after_days { Some(format!("Sudah {days} hari tanpa cadangan")) } else { None }
        }
    };
    if let Some(title) = backup_due {
        out.push(Notice {
            key: format!("backup:{}:{}", i.last_backup_at.map(|v| v.to_string()).unwrap_or_else(|| "never".into()), i.today),
            kind: "backup".into(), title,
            body: "Data hanya ada di HP ini. Buat cadangan agar aman bila aplikasi terhapus atau HP rusak.".into(),
            path: "/lainnya/cadangan".into(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Quota, Quotas};

    fn bill(id: i64, due_day: i64, paid: Option<&str>) -> Bill {
        Bill { id, name: "Listrik".into(), amount: 350_000, due_day, last_paid_month: paid.map(Into::into),
               is_active: true, paid_tx_id: None, paid_account_id: None, paid_on: None }
    }
    fn quota(pct: i64) -> Quota { Quota { limit: 1_000_000, used: pct * 10_000, left: 1_000_000 - pct * 10_000, pct, state: "warn".into(), achieved: false } }
    fn input<'a>(today: &'a str, bills: &'a [Bill], quotas: Option<&'a Quotas>) -> NoticeInput<'a> {
        NoticeInput { today, bills, quotas, quota_threshold_pct: 90, last_backup_at: Some(1_700_000_000_000),
                      backup_after_days: 30, now_ms: 1_700_000_000_000 }
    }

    #[test]
    fn bill_due_soon_today_late_and_paid() {
        let bills = [bill(1, 20, None)];
        assert_eq!(decide(&input("2026-12-17", &bills, None))[0].key, "bill:1:2026-12:due3");
        assert!(decide(&input("2026-12-16", &bills, None)).is_empty(), "4 hari lagi belum diingatkan");
        assert_eq!(decide(&input("2026-12-20", &bills, None))[0].key, "bill:1:2026-12:due0");
        assert_eq!(decide(&input("2026-12-22", &bills, None))[0].key, "bill:1:2026-12:late:2026-12-22");
        let paid = [bill(1, 20, Some("2026-12"))];
        assert!(decide(&input("2026-12-22", &paid, None)).is_empty(), "sudah lunas tidak diingatkan");
        // Jatuh tempo tanggal 31 di bulan 30 hari -> tanggal 30.
        let b31 = [bill(2, 31, None)];
        assert_eq!(decide(&input("2026-11-30", &b31, None))[0].key, "bill:2:2026-11:due0");
    }

    #[test]
    fn quota_threshold_and_backup_interval() {
        let q = Quotas { income_base: 2_000_000, need: quota(92), want: quota(50), save: quota(10) };
        let n = decide(&input("2026-12-10", &[], Some(&q)));
        assert_eq!(n.len(), 1);
        assert_eq!(n[0].key, "quota:need:2026-12:90");
        let q2 = Quotas { income_base: 2_000_000, need: quota(89), want: quota(89), save: quota(0) };
        assert!(decide(&input("2026-12-10", &[], Some(&q2))).is_empty(), "di bawah ambang 90% diam");

        let mut i = input("2026-12-10", &[], None);
        i.last_backup_at = None;
        assert_eq!(decide(&i)[0].kind, "backup");
        i.last_backup_at = Some(i.now_ms - 7 * 86_400_000);
        i.backup_after_days = 7;
        assert_eq!(decide(&i).len(), 1, "tepat 7 hari dengan jangka 7 -> ingatkan");
        i.backup_after_days = 30;
        assert!(decide(&i).is_empty(), "jangka 30 belum tercapai");
    }

    #[test]
    fn days_between_across_months_and_years() {
        assert_eq!(days_between("2026-12-30", "2027-01-02"), 3);
        assert_eq!(days_between("2026-02-28", "2026-03-01"), 1);
        assert_eq!(days_between("2024-02-28", "2024-03-01"), 2, "tahun kabisat");
    }
}
