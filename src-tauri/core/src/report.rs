use crate::db::Store;
use crate::error::{AppError, Result};
use crate::model::*;
use crate::xlsx::{base64, build_xlsx, Cell, Sheet};
use crate::util::{add_days, days_in_month, is_valid_date, is_valid_month, is_valid_year, month_range, source_label, year_range};

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"];

/// Persentase bulat; bila kuota 0, pengeluaran berapa pun dihitung 100%.
fn percent(used: i64, limit: i64) -> i64 { if limit > 0 { used.saturating_mul(100) / limit } else if used > 0 { 100 } else { 0 } }
fn state_for(bucket: &str, pct: i64) -> &'static str { if bucket == "save" { "ok" } else if pct >= 100 { "over" } else if pct >= 80 { "warn" } else { "ok" } }

impl Store {
    fn ratio(&self, key: &str, default: i64) -> Result<i64> { Ok(self.get_setting(key)?.and_then(|v| v.parse().ok()).unwrap_or(default)) }
    fn sum_where(&self, sql: &str, from: &str, to: &str) -> Result<i64> { Ok(self.conn.query_row(sql, [from, to], |r| r.get(0))?) }

    fn quota(&self, bucket: &str, from: &str, to: &str, income: i64) -> Result<Quota> {
        let ratio = match bucket { "need" => self.ratio("ratio_need", 50)?, "want" => self.ratio("ratio_want", 30)?, _ => self.ratio("ratio_save", 20)? };
        let limit = income.saturating_mul(ratio) / 100;
        let used = if bucket == "save" {
            self.sum_where("SELECT COALESCE(SUM(amount),0) FROM goal_contributions WHERE contributed_on >= ?1 AND contributed_on < ?2", from, to)?
        } else {
            self.conn.query_row("SELECT COALESCE(SUM(amount),0) FROM transactions WHERE kind='expense' AND bucket = ?3 AND occurred_on >= ?1 AND occurred_on < ?2", (from, to, bucket), |r| r.get(0))?
        };
        let pct = percent(used, limit);
        Ok(Quota { limit, used, left: limit - used, pct, state: state_for(bucket, pct).to_string(), achieved: limit > 0 && used >= limit })
    }

    /// Status kuota satu bucket pada satu bulan; kosong bila bulan itu belum punya pemasukan.
    pub(crate) fn quota_status(&self, month: &str, bucket: &str) -> Result<Option<QuotaStatus>> {
        let (from, to) = month_range(month)?;
        let income = self.sum_where("SELECT COALESCE(SUM(amount),0) FROM transactions WHERE kind='income' AND occurred_on >= ?1 AND occurred_on < ?2", &from, &to)?;
        if income <= 0 { return Ok(None); }
        let q = self.quota(bucket, &from, &to, income)?;
        Ok(Some(QuotaStatus { bucket: bucket.to_string(), limit: q.limit, used: q.used, pct: q.pct, state: q.state }))
    }

    pub fn get_home(&self, i: MonthInput) -> Result<Home> {
        let (from, to) = month_range(&i.month)?;
        let income = self.sum_where("SELECT COALESCE(SUM(amount),0) FROM transactions WHERE kind='income' AND occurred_on >= ?1 AND occurred_on < ?2", &from, &to)?;
        let expense = self.sum_where("SELECT COALESCE(SUM(amount),0) FROM transactions WHERE kind='expense' AND occurred_on >= ?1 AND occurred_on < ?2", &from, &to)?;
        let tx_count = self.sum_where("SELECT COUNT(*) FROM transactions WHERE occurred_on >= ?1 AND occurred_on < ?2", &from, &to)?;
        let total_balance = self.list_accounts()?.iter().map(|a| a.balance).sum();
        let quotas = if income > 0 {
            Some(Quotas { income_base: income, need: self.quota("need", &from, &to, income)?, want: self.quota("want", &from, &to, income)?, save: self.quota("save", &from, &to, income)? })
        } else { None };
        let saved_this_month = self.sum_where("SELECT COALESCE(SUM(amount),0) FROM goal_contributions WHERE contributed_on >= ?1 AND contributed_on < ?2", &from, &to)?;
        let recent = self.list_transactions(TxFilter { limit: Some(3), ..Default::default() })?.items;
        // Pengingat hanya untuk bulan berjalan (bukan saat melihat bulan lain).
        let today = i.today.clone().filter(|t| crate::util::is_valid_date(t));
        let notices = match &today {
            Some(t) if &t[0..7] == i.month.as_str() => {
                let st = self.settings()?;
                crate::notify::decide(&crate::notify::NoticeInput {
                    today: t, bills: &self.list_bills()?, quotas: quotas.as_ref(),
                    quota_threshold_pct: st.notify_quota_pct, last_backup_at: st.last_backup_at,
                    backup_after_days: st.notify_backup_days, now_ms: self.now(),
                })
            }
            _ => vec![],
        };
        Ok(Home { month: i.month, income, expense, net: income - expense, tx_count, total_balance, saved_this_month, quotas, recent, notices })
    }

    pub fn get_report(&self, i: ReportInput) -> Result<Report> {
        // mingguan: reference = tanggal Senin awal minggu ('YYYY-MM-DD'), rentang 7 hari.
        // harian tetap diterima (dipakai grafik harian Beranda): reference = bulan.
        let (from, to) = match i.period.as_str() {
            "mingguan" => {
                if !is_valid_date(&i.reference) { return Err(AppError::validation("Awal minggu tidak valid.")); }
                (i.reference.clone(), add_days(&i.reference, 7))
            }
            "bulanan" | "harian" => { if !is_valid_month(&i.reference) { return Err(AppError::validation("Bulan tidak valid.")); } month_range(&i.reference)? }
            "tahunan" => { if !is_valid_year(&i.reference) { return Err(AppError::validation("Tahun tidak valid.")); } year_range(&i.reference)? }
            _ => return Err(AppError::validation("Periode tidak dikenal.")),
        };
        let group_expr = match i.period.as_str() {
            "bulanan" => "(CAST(substr(occurred_on, 9, 2) AS INTEGER) - 1) / 7 + 1",
            "harian" | "mingguan" => "occurred_on",
            _ => "CAST(substr(occurred_on, 6, 2) AS INTEGER)",
        };
        let sql = format!("SELECT {group_expr} AS g, COALESCE(SUM(CASE kind WHEN 'income' THEN amount END), 0), COALESCE(SUM(CASE kind WHEN 'expense' THEN amount END), 0)
                           FROM transactions WHERE occurred_on >= ?1 AND occurred_on < ?2 GROUP BY g ORDER BY g");
        let mut st = self.conn.prepare(&sql)?;
        let mut rows = st.query([&from, &to])?;
        let mut found: Vec<(String, i64, i64)> = vec![];
        while let Some(r) = rows.next()? {
            let key = match r.get_ref(0)? {
                rusqlite::types::ValueRef::Integer(n) => n.to_string(),
                rusqlite::types::ValueRef::Text(t) => String::from_utf8_lossy(t).into_owned(),
                _ => String::new(),
            };
            found.push((key, r.get(1)?, r.get(2)?));
        }
        let mut series: Vec<Point> = vec![];
        match i.period.as_str() {
            "bulanan" => {
                let (y, m): (i32, u32) = (i.reference[0..4].parse().unwrap(), i.reference[5..7].parse().unwrap());
                for w in 1..=((days_in_month(y, m) + 6) / 7) {
                    let hit = found.iter().find(|f| f.0 == w.to_string());
                    series.push(Point { key: w.to_string(), label: format!("Mgg {w}"), income: hit.map_or(0, |h| h.1), expense: hit.map_or(0, |h| h.2) });
                }
            }
            "harian" => for (k, inc, exp) in found.iter().rev() { series.push(Point { key: k.clone(), label: k[8..10].to_string(), income: *inc, expense: *exp }); },
            "mingguan" => {
                // Selalu 7 titik Senin..Minggu (hari kosong = 0) agar diagram stabil.
                const DAYS: [&str; 7] = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];
                for d in 0..7 {
                    let date = add_days(&i.reference, d);
                    let hit = found.iter().find(|f| f.0 == date);
                    series.push(Point { key: date, label: DAYS[d as usize].to_string(), income: hit.map_or(0, |h| h.1), expense: hit.map_or(0, |h| h.2) });
                }
            }
            _ => for m in 1..=12usize {
                let hit = found.iter().find(|f| f.0 == m.to_string());
                series.push(Point { key: m.to_string(), label: MONTHS[m - 1].to_string(), income: hit.map_or(0, |h| h.1), expense: hit.map_or(0, |h| h.2) });
            },
        }
        let income: i64 = found.iter().map(|f| f.1).sum();
        let expense: i64 = found.iter().map(|f| f.2).sum();
        let mut st = self.conn.prepare(
            "SELECT source, COALESCE(SUM(CASE kind WHEN 'income' THEN amount END), 0) AS inc, COALESCE(SUM(CASE kind WHEN 'expense' THEN amount END), 0) AS exp, COUNT(*)
             FROM transactions WHERE occurred_on >= ?1 AND occurred_on < ?2 GROUP BY source ORDER BY inc DESC, exp DESC, source")?;
        let by_source = st.query_map([&from, &to], |r| Ok(SourceRow { source: r.get(0)?, income: r.get(1)?, expense: r.get(2)?, count: r.get(3)? }))?.collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(Report { period: i.period, reference: i.reference, income, expense, net: income - expense, series, by_source })
    }

    /// Ekspor Excel (.xlsx) rapi: Ringkasan, Transaksi, Per Bulan. Dibuat lokal tanpa dependensi.
    pub fn export_excel(&self, r: ExcelRange) -> Result<ExcelOut> {
        let (mut conds, mut params) = (vec![], Vec::<String>::new());
        if let Some(f) = r.from { conds.push("t.occurred_on >= ?"); params.push(f); }
        if let Some(t) = r.to { conds.push("t.occurred_on < ?"); params.push(t); }
        let wh = if conds.is_empty() { String::new() } else { format!(" WHERE {}", conds.join(" AND ")) };
        let sql = format!("SELECT t.occurred_on, t.kind, t.name, t.source, t.bucket, a.name, t.amount FROM transactions t JOIN accounts a ON a.id = t.account_id{wh} ORDER BY t.occurred_on, t.id");
        let mut st = self.conn.prepare(&sql)?;
        let mut rows_q = st.query(rusqlite::params_from_iter(params.iter()))?;
        let (mut tx_rows, mut months) = (vec![vec!["Tanggal","Jenis","Nama","Sumber","Kelompok","Dompet","Jumlah"].into_iter().map(|h| Cell::Text(h.into())).collect::<Vec<_>>()], std::collections::BTreeMap::<String,(i64,i64,i64)>::new());
        let (mut income, mut expense, mut n) = (0i64, 0i64, 0i64);
        while let Some(row) = rows_q.next()? {
            let (date, kind, amount): (String, String, i64) = (row.get(0)?, row.get(1)?, row.get(6)?);
            let bucket: Option<String> = row.get(4)?;
            let m = months.entry(date[0..7].to_string()).or_default();
            if kind == "income" { income += amount; m.0 += amount; } else { expense += amount; m.1 += amount; }
            m.2 += 1; n += 1;
            tx_rows.push(vec![
                Cell::Date(date),
                Cell::Text(if kind == "income" { "Pemasukan".into() } else { "Pengeluaran".into() }),
                Cell::Text(row.get(2)?),
                Cell::Text(source_label(&row.get::<_, String>(3)?).to_string()),
                Cell::Text(match bucket.as_deref() { Some("need") => "Kebutuhan".into(), Some(_) => "Keinginan".into(), None => String::new() }),
                Cell::Text(row.get(5)?),
                Cell::Money(amount),
            ]);
        }
        let head = |hs: &[&str]| hs.iter().map(|h| Cell::Text(h.to_string())).collect::<Vec<_>>();
        let summary = Sheet { name: "Ringkasan".into(), widths: vec![26.0, 20.0], rows: vec![
            head(&["Ringkasan SakuArtha", "Jumlah"]),
            vec![Cell::Text("Total pemasukan".into()), Cell::Money(income)],
            vec![Cell::Text("Total pengeluaran".into()), Cell::Money(expense)],
            vec![Cell::Text("Selisih".into()), Cell::Money(income - expense)],
            vec![Cell::Text("Jumlah transaksi".into()), Cell::Num(n)],
        ]};
        let tx = Sheet { name: "Transaksi".into(), widths: vec![15.0, 15.0, 30.0, 20.0, 14.0, 16.0, 17.0], rows: tx_rows };
        let mut month_rows = vec![head(&["Bulan", "Pemasukan", "Pengeluaran", "Selisih", "Transaksi"])];
        for (month, (inc, exp, count)) in months {
            month_rows.push(vec![Cell::Text(month), Cell::Money(inc), Cell::Money(exp), Cell::Money(inc - exp), Cell::Num(count)]);
        }
        let per_month = Sheet { name: "Per Bulan".into(), widths: vec![14.0, 18.0, 18.0, 18.0, 13.0], rows: month_rows };
        Ok(ExcelOut { base64: base64(&build_xlsx(&[summary, tx, per_month])), rows: n })
    }
}
