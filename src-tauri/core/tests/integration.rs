use keuangan_core::model::*;
use keuangan_core::util::{canonical_json, hex, MAX_AMOUNT};
use keuangan_core::{dispatch, Store, COMMANDS};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

fn store() -> Store { let mut s = Store::open_memory().unwrap(); s.set_clock(|| 1_700_000_000_000); s }
fn tx(kind: &str, amount: i64, source: &str, bucket: Option<&str>, date: &str, name: Option<&str>) -> TxInput {
    TxInput { account_id: 1, kind: kind.into(), name: name.map(Into::into), amount, source: source.into(), bucket: bucket.map(Into::into), occurred_on: date.into(), category_id: None, photo: None, clear_photo: false }
}
fn income(a: i64, d: &str) -> TxInput { tx("income", a, "gaji", None, d, None) }
fn expense(a: i64, b: &str, d: &str) -> TxInput { tx("expense", a, "gaji", Some(b), d, None) }
fn code<T: std::fmt::Debug>(r: Result<T, keuangan_core::AppError>) -> &'static str { r.unwrap_err().code }

#[test]
fn fresh_database_has_defaults() {
    let b = store().bootstrap().unwrap();
    assert_eq!((b.settings.ratio_need, b.settings.ratio_want, b.settings.ratio_save), (50, 30, 20));
    assert_eq!(b.settings.currency, "IDR");
    assert!(!b.settings.onboarding_done);
    assert_eq!((b.accounts.len(), b.accounts[0].name.as_str()), (1, "Tunai"));
    assert!(!b.lock.enabled);
}

#[test]
fn transaction_crud_roundtrip() {
    let mut s = store();
    let added = s.add_transaction(tx("expense", 85_000, "gaji", Some("want"), "2026-11-30", Some("  Makan siang tim  "))).unwrap();
    assert_eq!((added.transaction.name.as_str(), added.transaction.account_name.as_str()), ("Makan siang tim", "Tunai"));
    let id = added.transaction.id;
    let u = s.update_transaction(TxUpdate { id, fields: tx("expense", 90_000, "bonus", Some("need"), "2026-11-29", Some("Makan malam")) }).unwrap();
    assert_eq!((u.transaction.amount, u.transaction.bucket.as_deref(), u.transaction.source.as_str()), (90_000, Some("need"), "bonus"));
    s.delete_transaction(IdInput { id, restore: false }).unwrap();
    assert_eq!(code(s.get_transaction(id)), "NOT_FOUND");
    assert_eq!(code(s.delete_transaction(IdInput { id, restore: false })), "NOT_FOUND");
    assert_eq!(code(s.update_transaction(TxUpdate { id, fields: income(1, "2026-11-01") })), "NOT_FOUND");
}

#[test]
fn default_names_when_blank() {
    let mut s = store();
    assert_eq!(s.add_transaction(income(1000, "2026-11-01")).unwrap().transaction.name, "Pemasukan Gaji");
    assert_eq!(s.add_transaction(expense(1000, "want", "2026-11-01")).unwrap().transaction.name, "Pengeluaran Keinginan");
    assert_eq!(s.add_transaction(tx("expense", 5, "gaji", Some("need"), "2026-11-01", Some("   "))).unwrap().transaction.name, "Pengeluaran Kebutuhan");
}

#[test]
fn transaction_validation_rules() {
    let mut s = store();
    for bad in [income(0, "2026-11-01"), income(-5, "2026-11-01"), income(MAX_AMOUNT + 1, "2026-11-01"), income(1, "2026-02-30"), income(1, "30/11/2026"),
                tx("income", 1, "dompet", None, "2026-11-01", None), tx("transfer", 1, "gaji", None, "2026-11-01", None),
                tx("expense", 1, "gaji", None, "2026-11-01", None), tx("expense", 1, "gaji", Some("save"), "2026-11-01", None),
                tx("income", 1, "gaji", Some("need"), "2026-11-01", None), tx("income", 1, "gaji", None, "2026-11-01", Some(&"x".repeat(81)))] {
        assert_eq!(code(s.add_transaction(bad)), "VALIDATION");
    }
    assert!(s.add_transaction(income(MAX_AMOUNT, "2026-11-01")).is_ok());
    let mut no_acct = income(1, "2026-11-01"); no_acct.account_id = 99;
    assert_eq!(code(s.add_transaction(no_acct)), "NOT_FOUND");
    assert_eq!(s.list_transactions(Default::default()).unwrap().totals.unwrap().count, 1);
}

#[test]
fn add_remembers_last_source_and_account() {
    let mut s = store();
    s.add_transaction(tx("income", 100, "freelance", None, "2026-11-01", None)).unwrap();
    let st = s.settings().unwrap();
    assert_eq!((st.last_source.as_str(), st.last_account_id), ("freelance", Some(1)));
}

#[test]
fn list_filters_search_and_totals() {
    let mut s = store();
    s.add_transaction(tx("expense", 1000, "gaji", Some("need"), "2026-11-02", Some("diskon 50%"))).unwrap();
    s.add_transaction(tx("expense", 2000, "gaji", Some("want"), "2026-11-03", Some("diskon 500"))).unwrap();
    s.add_transaction(tx("income", 9000, "bonus", None, "2026-12-01", Some("a_b"))).unwrap();
    let all = s.list_transactions(Default::default()).unwrap();
    assert_eq!((all.items.len(), all.items[0].occurred_on.as_str()), (3, "2026-12-01"));
    let t = all.totals.unwrap(); assert_eq!((t.income, t.expense, t.count), (9000, 3000, 3));
    assert_eq!(s.list_transactions(TxFilter { kind: Some("expense".into()), ..Default::default() }).unwrap().items.len(), 2);
    assert_eq!(s.list_transactions(TxFilter { bucket: Some("want".into()), ..Default::default() }).unwrap().items.len(), 1);
    assert_eq!(s.list_transactions(TxFilter { q: Some("50%".into()), ..Default::default() }).unwrap().items.len(), 1, "% dicari sebagai teks biasa");
    assert_eq!(s.list_transactions(TxFilter { q: Some("a_b".into()), ..Default::default() }).unwrap().items.len(), 1);
    assert_eq!(s.list_transactions(TxFilter { from: Some("2026-11-01".into()), to: Some("2026-12-01".into()), ..Default::default() }).unwrap().items.len(), 2);
    assert_eq!(code(s.list_transactions(TxFilter { kind: Some("x".into()), ..Default::default() })), "VALIDATION");
}

#[test]
fn keyset_pagination_is_stable_and_complete() {
    let mut s = store();
    for i in 0..7 { s.add_transaction(income(100 + i, "2026-11-10")).unwrap(); }
    s.add_transaction(income(1, "2026-11-11")).unwrap();
    let (mut seen, mut cursor, mut pages) = (vec![], None, 0);
    loop {
        let p = s.list_transactions(TxFilter { limit: Some(3), cursor: cursor.clone(), ..Default::default() }).unwrap();
        assert_eq!(p.totals.is_some(), cursor.is_none());
        pages += 1; seen.extend(p.items.iter().map(|t| t.id));
        match p.next_cursor { Some(c) => cursor = Some(c), None => break }
    }
    seen.sort(); seen.dedup();
    assert_eq!((pages, seen.len()), (3, 8));
}

fn seed_november(s: &mut Store) {
    s.add_transaction(income(6_000_000, "2026-11-01")).unwrap();
    s.add_transaction(tx("income", 500_000, "freelance", None, "2026-11-28", None)).unwrap();
    s.add_transaction(expense(1_450_000, "need", "2026-11-15")).unwrap();
    s.add_transaction(expense(200_000, "need", "2026-11-30")).unwrap();
    s.add_transaction(expense(1_475_000, "want", "2026-11-10")).unwrap();
    s.add_transaction(expense(85_000, "want", "2026-11-30")).unwrap();
    let goals = s.add_goal(GoalInput { name: "Liburan Bali".into(), target_amount: 10_000_000, target_date: Some("2027-06-30".into()) }).unwrap();
    s.add_contribution(ContribInput { goal_id: goals[0].id, amount: 1_500_000, contributed_on: "2026-11-20".into(), note: None, account_id: None }).unwrap();
}

#[test]
fn home_quotas_match_the_rule() {
    let mut s = store(); seed_november(&mut s);
    let h = s.get_home(MonthInput { month: "2026-11".into(), today: None }).unwrap();
    assert_eq!((h.income, h.expense, h.net, h.tx_count, h.total_balance), (6_500_000, 3_210_000, 3_290_000, 6, 3_290_000));
    let q = h.quotas.unwrap();
    assert_eq!((q.need.limit, q.need.used, q.need.left, q.need.pct, q.need.state.as_str()), (3_250_000, 1_650_000, 1_600_000, 50, "ok"));
    assert_eq!((q.want.limit, q.want.used, q.want.pct, q.want.state.as_str()), (1_950_000, 1_560_000, 80, "warn"));
    assert_eq!((q.save.limit, q.save.used, q.save.pct, q.save.achieved), (1_300_000, 1_500_000, 115, true));
    assert_eq!(h.recent.len(), 3);
    assert!(s.get_home(MonthInput { month: "2026-10".into(), today: None }).unwrap().quotas.is_none());
    assert_eq!(code(s.get_home(MonthInput { month: "2026-13".into(), today: None })), "VALIDATION");
}

#[test]
fn quota_state_over_and_status_on_add() {
    let mut s = store();
    s.add_transaction(income(1_000_000, "2026-11-01")).unwrap();
    let q = s.add_transaction(expense(400_000, "need", "2026-11-02")).unwrap().quota.unwrap();
    assert_eq!((q.used, q.limit, q.pct, q.state.as_str()), (400_000, 500_000, 80, "warn"));
    assert_eq!(s.add_transaction(expense(100_000, "need", "2026-11-03")).unwrap().quota.unwrap().state, "over");
    assert!(s.add_transaction(income(5, "2026-11-04")).unwrap().quota.is_none());
    assert!(s.add_transaction(expense(5, "want", "2026-09-04")).unwrap().quota.is_none());
}

#[test]
fn ratio_must_total_100() {
    let mut s = store();
    assert_eq!(code(s.set_ratio(RatioInput { need: 50, want: 30, save: 30 })), "VALIDATION");
    assert_eq!(code(s.set_ratio(RatioInput { need: 101, want: 0, save: -1 })), "VALIDATION");
    s.set_ratio(RatioInput { need: 60, want: 20, save: 20 }).unwrap();
    assert_eq!(s.settings().unwrap().ratio_need, 60);
    s.add_transaction(income(1_000_000, "2026-11-01")).unwrap();
    assert_eq!(s.get_home(MonthInput { month: "2026-11".into(), today: None }).unwrap().quotas.unwrap().need.limit, 600_000);
}

#[test]
fn reports_by_week_day_year_and_source() {
    let mut s = store(); seed_november(&mut s);
    let m = s.get_report(ReportInput { period: "bulanan".into(), reference: "2026-11".into() }).unwrap();
    let v: Vec<(i64, i64)> = m.series.iter().map(|p| (p.income, p.expense)).collect();
    assert_eq!(v, vec![(6_000_000, 0), (0, 1_475_000), (0, 1_450_000), (500_000, 0), (0, 285_000)]);
    assert_eq!(m.series[0].label, "Mgg 1");
    assert_eq!((m.by_source[0].source.as_str(), m.by_source[0].income, m.by_source[0].count), ("gaji", 6_000_000, 5));
    let d = s.get_report(ReportInput { period: "harian".into(), reference: "2026-11".into() }).unwrap();
    assert_eq!((d.series.first().unwrap().key.as_str(), d.series.len()), ("2026-11-30", 5));
    let y = s.get_report(ReportInput { period: "tahunan".into(), reference: "2026".into() }).unwrap();
    assert_eq!((y.series.len(), y.series[10].label.as_str(), y.series[10].income), (12, "Nov", 6_500_000));
    assert_eq!(code(s.get_report(ReportInput { period: "mingguan".into(), reference: "2026-11".into() })), "VALIDATION");
}

#[test]
fn excel_export_is_valid_xlsx_with_sheets() {
    let mut s = store();
    s.add_transaction(tx("expense", 15_000, "gaji", Some("need"), "2026-11-02", Some("Belanja <dapur> & sayur"))).unwrap();
    s.add_transaction(tx("income", 20_000, "bonus", None, "2026-11-03", Some("Bonus"))).unwrap();
    let c = s.export_excel(ExcelRange::default()).unwrap();
    assert_eq!(c.rows, 2);
    let raw = c.base64.as_bytes();
    let val = |b: u8| match b { b'A'..=b'Z' => b - b'A', b'a'..=b'z' => b - b'a' + 26, b'0'..=b'9' => b - b'0' + 52, b'+' => 62, b'/' => 63, _ => 0 };
    let mut bytes = Vec::new();
    for ch in raw.chunks(4) {
        let n = ((val(ch[0]) as u32) << 18) | ((val(ch[1]) as u32) << 12) | ((val(ch[2]) as u32) << 6) | val(ch[3]) as u32;
        bytes.push((n >> 16) as u8);
        if ch[2] != b'=' { bytes.push((n >> 8) as u8); }
        if ch[3] != b'=' { bytes.push(n as u8); }
    }
    assert_eq!(&bytes[0..2], b"PK");
    let text = String::from_utf8_lossy(&bytes);
    for needle in ["Ringkasan", "Transaksi", "Per Bulan", "Belanja &lt;dapur&gt; &amp; sayur", "Kebutuhan", "Tunai", "autoFilter", "FF0B7256"] {
        assert!(text.contains(needle), "hilang: {needle}");
    }
}

#[test]
fn accounts_balance_rules() {
    let mut s = store();
    let list = s.add_account(AccountInput { name: "BCA".into(), kind: "bank".into(), opening_balance: 1_000_000 }).unwrap();
    let bca = list[1].id;
    for (n, k, o) in [("bca", "bank", 0), ("X", "kripto", 0), ("X", "cash", -1), ("  ", "cash", 0)] {
        assert_eq!(code(s.add_account(AccountInput { name: n.into(), kind: k.into(), opening_balance: o })), "VALIDATION");
    }
    let mut t = income(500_000, "2026-11-01"); t.account_id = bca; s.add_transaction(t).unwrap();
    let mut t = expense(200_000, "need", "2026-11-02"); t.account_id = bca; s.add_transaction(t).unwrap();
    assert_eq!(s.list_accounts().unwrap().iter().find(|a| a.id == bca).unwrap().balance, 1_300_000);
    let up = s.update_account(AccountUpdate { id: bca, name: "BCA Utama".into(), kind: "bank".into(), opening_balance: 0 }).unwrap();
    assert_eq!(up.iter().find(|a| a.id == bca).unwrap().balance, 300_000);
    assert_eq!(s.archive_account(IdInput { id: bca, restore: false }).unwrap().len(), 1);
    assert_eq!(s.list_transactions(Default::default()).unwrap().totals.unwrap().count, 2);
    assert_eq!(code(s.archive_account(IdInput { id: 1, restore: false })), "CONSTRAINT");
    let mut t = income(1, "2026-11-01"); t.account_id = bca;
    assert_eq!(code(s.add_transaction(t)), "NOT_FOUND");
}

#[test]
fn goals_and_contributions_crud() {
    let mut s = store();
    assert_eq!(code(s.add_goal(GoalInput { name: "".into(), target_amount: 5, target_date: None })), "VALIDATION");
    assert_eq!(code(s.add_goal(GoalInput { name: "A".into(), target_amount: 0, target_date: None })), "VALIDATION");
    assert_eq!(code(s.add_goal(GoalInput { name: "A".into(), target_amount: 5, target_date: Some("2026-02-30".into()) })), "VALIDATION");
    let id = s.add_goal(GoalInput { name: "Dana darurat".into(), target_amount: 1_000, target_date: None }).unwrap()[0].id;
    let g = s.add_contribution(ContribInput { goal_id: id, amount: 250, contributed_on: "2026-11-01".into(), note: Some("awal".into()), account_id: None }).unwrap();
    assert_eq!((g[0].saved, g[0].pct), (250, 25));
    assert_eq!(s.add_contribution(ContribInput { goal_id: id, amount: 1_000, contributed_on: "2026-11-02".into(), note: None, account_id: None }).unwrap()[0].pct, 125);
    let list = s.list_contributions(GoalIdInput { goal_id: id, month: None }).unwrap();
    assert_eq!((list.len(), list[0].amount), (2, 1_000));
    assert_eq!(s.delete_contribution(IdInput { id: list[0].id, restore: false }).unwrap()[0].saved, 250);
    assert_eq!(code(s.delete_contribution(IdInput { id: 999, restore: false })), "NOT_FOUND");
    let g = s.update_goal(GoalUpdate { id, name: "Dana darurat 2027".into(), target_amount: 500, target_date: Some("2027-01-31".into()) }).unwrap();
    assert_eq!((g[0].pct, g[0].name.as_str()), (50, "Dana darurat 2027"));
    assert_eq!(code(s.remove_goal(GoalRemove { id, mode: "buang".into() })), "VALIDATION");
    assert!(s.remove_goal(GoalRemove { id, mode: "delete".into() }).unwrap().is_empty());
    assert!(s.list_contributions(GoalIdInput { goal_id: id, month: None }).unwrap().is_empty(), "setoran ikut terhapus (cascade)");
}

#[test]
fn bills_crud_and_paid_flag() {
    let mut s = store();
    assert_eq!(code(s.add_bill(BillInput { name: "Listrik".into(), amount: 100, due_day: 32 })), "VALIDATION");
    assert_eq!(code(s.add_bill(BillInput { name: "".into(), amount: 100, due_day: 5 })), "VALIDATION");
    let id = s.add_bill(BillInput { name: "Listrik".into(), amount: 350_000, due_day: 20 }).unwrap()[0].id;
    assert_eq!(s.set_bill_paid(BillPaid { id, month: Some("2026-11".into()), record_expense: false, account_id: None, paid_on: None, amount: None, paid_tx_id: None }).unwrap()[0].last_paid_month.as_deref(), Some("2026-11"));
    assert_eq!(code(s.set_bill_paid(BillPaid { id, month: Some("2026-13".into()), record_expense: false, account_id: None, paid_on: None, amount: None, paid_tx_id: None })), "VALIDATION");
    assert!(s.set_bill_paid(BillPaid { id, month: None, record_expense: false, account_id: None, paid_on: None, amount: None, paid_tx_id: None }).unwrap()[0].last_paid_month.is_none());
    let b = s.update_bill(BillUpdate { id, name: "Listrik rumah".into(), amount: 400_000, due_day: 21, is_active: Some(false) }).unwrap();
    assert_eq!((b[0].amount, b[0].due_day, b[0].is_active), (400_000, 21, false));
    assert!(s.remove_bill(IdInput { id, restore: false }).unwrap().is_empty());
    assert_eq!(code(s.remove_bill(IdInput { id, restore: false })), "NOT_FOUND");
}

#[test]
fn settings_allow_list() {
    let mut s = store();
    assert_eq!(s.set_setting(SetSetting { key: "user_name".into(), value: "  Rani ".into() }).unwrap().user_name, "Rani");
    assert!(s.set_setting(SetSetting { key: "onboarding_done".into(), value: "1".into() }).unwrap().onboarding_done);
    assert_eq!(s.set_setting(SetSetting { key: "theme".into(), value: "dark".into() }).unwrap().theme, "dark");
    assert_eq!(s.set_setting(SetSetting { key: "locale".into(), value: "en-US".into() }).unwrap().locale, "en-US");
    assert_eq!(s.set_setting(SetSetting { key: "locale".into(), value: "id-ID".into() }).unwrap().locale, "id-ID");
    for (k, v, c) in [("theme", "neon", "VALIDATION"), ("locale", "fr-FR", "VALIDATION"), ("pin_hash", "x", "VALIDATION"), ("ratio_need", "99", "VALIDATION"), ("last_account_id", "77", "NOT_FOUND")] {
        assert_eq!(code(s.set_setting(SetSetting { key: k.into(), value: v.into() })), c, "{k}");
    }
    assert_eq!(code(s.set_setting(SetSetting { key: "user_name".into(), value: "x".repeat(41) })), "VALIDATION");
}

#[test]
fn pin_lock_with_backoff() {
    let clock = Arc::new(AtomicI64::new(1_700_000_000_000));
    let mut s = Store::open_memory().unwrap();
    { let c = clock.clone(); s.set_clock(move || c.load(Ordering::SeqCst)); }
    assert_eq!(code(s.set_pin(PinSet { pin: "12".into(), old_pin: None, backup_ack: true })), "VALIDATION");
    assert_eq!(code(s.set_pin(PinSet { pin: "12ab".into(), old_pin: None, backup_ack: true })), "VALIDATION");
    s.set_pin(PinSet { pin: "1234".into(), old_pin: None, backup_ack: true }).unwrap();
    assert!(s.lock_info().unwrap().enabled && s.verify_pin(PinCheck { pin: "1234".into() }).unwrap().ok);
    let wrong = |s: &mut Store| s.verify_pin(PinCheck { pin: "0000".into() }).unwrap();
    assert!(!wrong(&mut s).ok); assert!(!wrong(&mut s).ok);
    let third = wrong(&mut s);
    assert_eq!((third.ok, third.retry_after_ms), (false, 30_000));
    let locked = s.verify_pin(PinCheck { pin: "1234".into() }).unwrap();
    assert!(!locked.ok && locked.retry_after_ms > 0, "saat terkunci, PIN benar pun ditolak");
    clock.fetch_add(30_001, Ordering::SeqCst);
    assert!(s.verify_pin(PinCheck { pin: "1234".into() }).unwrap().ok);
    assert!(!wrong(&mut s).ok); wrong(&mut s);
    assert_eq!(wrong(&mut s).retry_after_ms, 30_000);
    clock.fetch_add(30_001, Ordering::SeqCst);
    assert_eq!(wrong(&mut s).retry_after_ms, 60_000, "jeda berlipat");
    clock.fetch_add(60_001, Ordering::SeqCst);
    assert_eq!(code(s.set_pin(PinSet { pin: "5678".into(), old_pin: None, backup_ack: true })), "LOCKED");
    clock.fetch_add(300_001, Ordering::SeqCst);
    s.set_pin(PinSet { pin: "5678".into(), old_pin: Some("1234".into()), backup_ack: true }).unwrap();
    assert!(s.verify_pin(PinCheck { pin: "5678".into() }).unwrap().ok);
    let hash = s.get_setting_for_test("pin_hash");
    assert!(!hash.contains("5678") && hash.len() == 64, "PIN tidak tersimpan sebagai teks");
    assert_eq!(code(s.clear_pin(PinCheck { pin: "0000".into() })), "LOCKED");
    s.clear_pin(PinCheck { pin: "5678".into() }).unwrap();
    assert!(!s.lock_info().unwrap().enabled);
}

fn export(s: &mut Store) -> Value { serde_json::from_str(&s.export_backup(ExportInput::default()).unwrap().json).unwrap() }
fn reseal(mut doc: Value) -> String {
    doc["checksum"] = json!(format!("sha256:{}", hex(&Sha256::digest(canonical_json(&doc["data"]).as_bytes()))));
    serde_json::to_string(&doc).unwrap()
}

#[test]
fn backup_roundtrip_restores_everything() {
    let mut a = store(); seed_november(&mut a);
    a.add_account(AccountInput { name: "BCA".into(), kind: "bank".into(), opening_balance: 5 }).unwrap();
    a.add_bill(BillInput { name: "Listrik".into(), amount: 1, due_day: 2 }).unwrap();
    a.set_setting(SetSetting { key: "user_name".into(), value: "Rani".into() }).unwrap();
    a.set_ratio(RatioInput { need: 40, want: 40, save: 20 }).unwrap();
    let out = a.export_backup(ExportInput::default()).unwrap();
    assert_eq!(out.counts["transactions"], 6);
    assert!(!out.json.contains("pin_hash") && !out.json.contains("last_backup_at"));
    let mut b = store();
    b.add_transaction(income(1, "2020-01-01")).unwrap();
    b.set_pin(PinSet { pin: "4321".into(), old_pin: None, backup_ack: true }).unwrap();
    assert_eq!(b.validate_backup(BackupIn { json: out.json.clone(), snapshot: None, password: None }).unwrap().counts["transactions"], 6);
    assert_eq!(b.list_transactions(Default::default()).unwrap().totals.unwrap().count, 1, "validate tidak mengubah data");
    b.import_backup(BackupIn { json: out.json.clone(), snapshot: None, password: None }).unwrap();
    let (da, db) = (export(&mut a), export(&mut b));
    assert_eq!((&da["data"], &da["checksum"]), (&db["data"], &db["checksum"]));
    let st = b.settings().unwrap();
    assert_eq!((st.user_name.as_str(), st.ratio_need), ("Rani", 40));
    assert!(st.last_backup_at.is_some());
    assert!(b.verify_pin(PinCheck { pin: "4321".into() }).unwrap().ok, "PIN perangkat tidak ditimpa restore");
}

#[test]
fn backup_rejects_bad_files_without_touching_data() {
    let mut a = store(); seed_november(&mut a);
    let good = a.export_backup(ExportInput::default()).unwrap().json;
    let before = export(&mut a)["data"].clone();
    assert_eq!(code(a.validate_backup(BackupIn { json: "bukan json".into(), snapshot: None, password: None })), "BACKUP_INVALID");
    assert_eq!(code(a.validate_backup(BackupIn { json: "{}".into(), snapshot: None, password: None })), "BACKUP_INVALID");
    let edit = |f: &dyn Fn(&mut Value)| { let mut d: Value = serde_json::from_str(&good).unwrap(); f(&mut d); d };
    let e = a.import_backup(BackupIn { json: serde_json::to_string(&edit(&|d| d["data"]["transactions"][0]["amount"] = json!(1))).unwrap(), snapshot: None, password: None }).unwrap_err();
    assert!(e.code == "BACKUP_INVALID" && e.message.contains("keutuhan"));
    assert!(a.import_backup(BackupIn { json: serde_json::to_string(&edit(&|d| d["schema_version"] = json!(4))).unwrap(), snapshot: None, password: None }).unwrap_err().message.contains("lebih baru"));
    for f in [&(|d: &mut Value| d["data"]["transactions"][0]["amount"] = json!(-5)) as &dyn Fn(&mut Value),
              &|d| d["data"]["transactions"][0]["account_id"] = json!(999), &|d| d["data"]["transactions"][0]["kolom_asing"] = json!("x")] {
        assert_eq!(a.import_backup(BackupIn { json: reseal(edit(f)), snapshot: None, password: None }).unwrap_err().code, "BACKUP_INVALID");
    }
    // Backup rekayasa ber-checksum valid tidak boleh menyuntikkan PIN.
    let pin_inject = edit(&|d| {
        d["data"]["settings"].as_array_mut().unwrap().push(json!({"key": "pin_hash", "value": "00", "updated_at": 0}));
        let n = d["data"]["settings"].as_array().unwrap().len();
        d["counts"]["settings"] = json!(n);
    });
    assert_eq!(a.import_backup(BackupIn { json: reseal(pin_inject), snapshot: None, password: None }).unwrap_err().code, "BACKUP_INVALID");
    assert!(!a.bootstrap().unwrap().lock.enabled, "PIN suntikan tidak boleh aktif");
    assert_eq!(export(&mut a)["data"], before, "semua percobaan gagal meninggalkan data utuh");
}

#[test]
fn data_persists_across_reopen_and_snapshots_are_written() {
    let dir = std::env::temp_dir().join(format!("keuangan-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir); std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("keuangan.db");
    {
        let mut s = Store::open(&path).unwrap();
        s.add_transaction(expense(85_000, "want", "2026-11-30")).unwrap();
        s.add_account(AccountInput { name: "BCA".into(), kind: "bank".into(), opening_balance: 10 }).unwrap();
        s.set_setting(SetSetting { key: "user_name".into(), value: "Rani".into() }).unwrap();
        s.set_pin(PinSet { pin: "1234".into(), old_pin: None, backup_ack: true }).unwrap();
        s.add_bill(BillInput { name: "Air".into(), amount: 5, due_day: 3 }).unwrap();
    }
    let mut s = Store::open(&path).unwrap();
    assert_eq!(s.list_transactions(Default::default()).unwrap().items.len(), 1);
    assert_eq!(s.list_accounts().unwrap().len(), 2, "tidak diisi ulang saat dibuka kembali");
    assert_eq!(s.settings().unwrap().user_name, "Rani");
    assert!(s.verify_pin(PinCheck { pin: "1234".into() }).unwrap().ok);
    assert_eq!((s.list_bills().unwrap().len(), s.user_version_for_test()), (1, 3));
    let out = s.export_backup(ExportInput::default()).unwrap().json;
    s.import_backup(BackupIn { json: out, snapshot: None, password: None }).unwrap();
    assert!(dir.join("pre-restore.db").exists(), "snapshot sebelum restore dibuat");
    assert_eq!(Store::open(&dir.join("pre-restore.db")).unwrap().list_transactions(Default::default()).unwrap().items.len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn dispatch_knows_every_command_and_roundtrips_json() {
    let mut s = store();
    for c in COMMANDS { if let Err(e) = dispatch(&mut s, c, Value::Null) { assert_ne!(e.message, "Perintah tidak dikenal.", "{c}"); } }
    assert_eq!(dispatch(&mut s, "tidak_ada", Value::Null).unwrap_err().code, "NOT_FOUND");
    let added = dispatch(&mut s, "add_transaction", json!({ "account_id": 1, "kind": "expense", "name": "Kopi", "amount": 25000, "source": "gaji", "bucket": "want", "occurred_on": "2026-11-30" })).unwrap();
    let id = added["transaction"]["id"].as_i64().unwrap();
    let page = dispatch(&mut s, "list_transactions", json!({ "q": "kop" })).unwrap();
    assert_eq!((page["items"][0]["id"].as_i64().unwrap(), page["totals"]["expense"].as_i64().unwrap()), (id, 25000));
    assert_eq!(dispatch(&mut s, "add_transaction", json!({ "amount": "banyak" })).unwrap_err().code, "VALIDATION");
    assert_eq!(COMMANDS.len(), 46);
}

#[test]
fn max_amount_sums_do_not_overflow_quota_math() {
    let mut s = store();
    s.add_transaction(income(MAX_AMOUNT, "2026-11-01")).unwrap();
    assert!(s.get_home(MonthInput { month: "2026-11".into(), today: None }).unwrap().quotas.is_some());
}

// ---------- jalur A: heuristik inti ----------
fn contrib(goal_id: i64, amount: i64, date: &str, account_id: Option<i64>) -> ContribInput {
    ContribInput { goal_id, amount, contributed_on: date.into(), note: None, account_id }
}
fn bill_paid(id: i64, month: Option<&str>) -> BillPaid {
    BillPaid { id, month: month.map(Into::into), record_expense: false, account_id: None, paid_on: None, amount: None, paid_tx_id: None }
}
fn balance(s: &Store, id: i64) -> i64 { s.list_accounts().unwrap().iter().find(|a| a.id == id).unwrap().balance }

#[test]
fn contribution_from_wallet_reduces_balance_and_fills_save_quota() {
    let mut s = store();
    s.add_transaction(income(5_000_000, "2026-11-01")).unwrap();
    let goal = s.add_goal(GoalInput { name: "Liburan".into(), target_amount: 10_000_000, target_date: None }).unwrap()[0].id;
    // Setoran baru memilih dompet: saldo dompet turun, kuota Tabungan terisi, bukan pengeluaran.
    s.add_contribution(contrib(goal, 1_000_000, "2026-11-20", Some(1))).unwrap();
    assert_eq!(balance(&s, 1), 4_000_000);
    let h = s.get_home(MonthInput { month: "2026-11".into(), today: None }).unwrap();
    assert_eq!((h.expense, h.saved_this_month, h.total_balance), (0, 1_000_000, 4_000_000));
    assert_eq!(h.quotas.unwrap().save.used, 1_000_000);
    // Setoran lama tanpa dompet: saldo tidak berubah (tidak retroaktif).
    s.add_contribution(contrib(goal, 500_000, "2026-11-21", None)).unwrap();
    assert_eq!(balance(&s, 1), 4_000_000);
    assert_eq!(s.list_goals().unwrap()[0].saved, 1_500_000);
    // Dompet tidak dikenal ditolak; hapus setoran berdompet mengembalikan saldo.
    assert_eq!(code(s.add_contribution(contrib(goal, 1, "2026-11-22", Some(99)))), "NOT_FOUND");
    let list = s.list_contributions(GoalIdInput { goal_id: goal, month: None }).unwrap();
    assert_eq!((list[0].account_id, list[1].account_name.as_deref()), (None, Some("Tunai")));
    s.delete_contribution(IdInput { id: list[1].id, restore: false }).unwrap();
    assert_eq!(balance(&s, 1), 5_000_000, "hapus setoran = uang kembali ke dompet");
}

#[test]
fn contributions_calendar_query_all_goals_by_month() {
    let mut s = store();
    let g1 = s.add_goal(GoalInput { name: "Liburan".into(), target_amount: 1_000, target_date: Some("2026-12-25".into()) }).unwrap()[0].id;
    let g2 = s.add_goal(GoalInput { name: "Laptop".into(), target_amount: 1_000, target_date: None }).unwrap()[1].id;
    s.add_contribution(contrib(g1, 100, "2026-11-05", Some(1))).unwrap();
    s.add_contribution(contrib(g2, 200, "2026-11-05", Some(1))).unwrap();
    s.add_contribution(contrib(g1, 300, "2026-12-01", Some(1))).unwrap();
    let nov = s.list_contributions(GoalIdInput { goal_id: 0, month: Some("2026-11".into()) }).unwrap();
    assert_eq!(nov.len(), 2);
    assert!(nov.iter().all(|c| c.contributed_on == "2026-11-05" && !c.goal_name.is_empty()));
    assert_eq!(s.list_contributions(GoalIdInput { goal_id: 0, month: Some("2026-12".into()) }).unwrap().len(), 1);
    assert_eq!(code(s.list_contributions(GoalIdInput { goal_id: 0, month: Some("2026-13".into()) })), "VALIDATION");
}

#[test]
fn bill_paid_records_expense_once_and_unpay_undoes_it() {
    let mut s = store();
    s.add_transaction(income(5_000_000, "2026-11-01")).unwrap();
    let id = s.add_bill(BillInput { name: "Listrik".into(), amount: 350_000, due_day: 20 }).unwrap()[0].id;
    let mut pay = bill_paid(id, Some("2026-11"));
    pay.record_expense = true; pay.account_id = Some(1); pay.paid_on = Some("2026-11-20".into());
    let bills = s.set_bill_paid(pay.clone()).unwrap();
    assert!(bills[0].paid_tx_id.is_some() && bills[0].paid_on.as_deref() == Some("2026-11-20"));
    assert_eq!(balance(&s, 1), 5_000_000 - 350_000);
    let h = s.get_home(MonthInput { month: "2026-11".into(), today: None }).unwrap();
    assert_eq!((h.expense, h.quotas.unwrap().need.used), (350_000, 350_000), "masuk pengeluaran Kebutuhan");
    // Tidak dobel: lunas lagi bulan sama dengan catat pengeluaran ditolak, transaksi tetap satu.
    assert_eq!(code(s.set_bill_paid(pay.clone())), "VALIDATION");
    assert_eq!(s.list_transactions(Default::default()).unwrap().totals.unwrap().count, 2);
    // Batalkan lunas = pengeluaran ikut terhapus, saldo kembali; lalu bisa lunas lagi.
    let bills = s.set_bill_paid(bill_paid(id, None)).unwrap();
    assert!(bills[0].last_paid_month.is_none() && bills[0].paid_tx_id.is_none());
    assert_eq!(balance(&s, 1), 5_000_000);
    s.set_bill_paid(pay).unwrap();
    assert_eq!(balance(&s, 1), 5_000_000 - 350_000);
    // Tanggal di luar bulan lunas ditolak.
    let mut bad = bill_paid(id, Some("2026-12"));
    bad.record_expense = true; bad.account_id = Some(1); bad.paid_on = Some("2026-11-20".into());
    assert_eq!(code(s.set_bill_paid(bad)), "VALIDATION");
}

#[test]
fn legacy_bill_mark_can_be_completed_with_expense() {
    let mut s = store();
    let id = s.add_bill(BillInput { name: "Air".into(), amount: 100_000, due_day: 5 }).unwrap()[0].id;
    s.set_bill_paid(bill_paid(id, Some("2026-11"))).unwrap(); // tanda lama tanpa pengeluaran
    assert_eq!(balance(&s, 1), 0);
    let mut pay = bill_paid(id, Some("2026-11"));
    pay.record_expense = true; pay.account_id = Some(1); pay.paid_on = Some("2026-11-05".into()); pay.amount = Some(95_000);
    s.set_bill_paid(pay).unwrap();
    assert_eq!(balance(&s, 1), -95_000, "nominal aktual boleh beda dari nominal tagihan");
}

#[test]
fn hidden_wallet_can_be_shown_again() {
    let mut s = store();
    let bca = s.add_account(AccountInput { name: "BCA".into(), kind: "bank".into(), opening_balance: 10 }).unwrap()[1].id;
    s.archive_account(IdInput { id: bca, restore: false }).unwrap();
    let boot = s.bootstrap().unwrap();
    assert_eq!((boot.accounts.len(), boot.archived_accounts.len(), boot.archived_accounts[0].balance), (1, 1, 10));
    let back = s.archive_account(IdInput { id: bca, restore: true }).unwrap();
    assert_eq!(back.len(), 2);
    assert!(s.bootstrap().unwrap().archived_accounts.is_empty());
    // Nama bentrok dengan dompet aktif -> tampilkan lagi ditolak dengan penjelasan.
    s.archive_account(IdInput { id: bca, restore: false }).unwrap();
    s.add_account(AccountInput { name: "bca".into(), kind: "bank".into(), opening_balance: 0 }).unwrap();
    assert_eq!(code(s.archive_account(IdInput { id: bca, restore: true })), "VALIDATION");
    assert_eq!(code(s.archive_account(IdInput { id: 999, restore: true })), "NOT_FOUND");
}

#[test]
fn pin_first_enable_requires_backup_or_explicit_ack() {
    let mut s = store();
    let e = s.set_pin(PinSet { pin: "1234".into(), old_pin: None, backup_ack: false }).unwrap_err();
    assert_eq!(e.code, "VALIDATION");
    assert!(e.message.contains("cadangan"));
    assert!(!s.lock_info().unwrap().enabled, "PIN tidak aktif tanpa konfirmasi");
    s.set_pin(PinSet { pin: "1234".into(), old_pin: None, backup_ack: true }).unwrap();
    assert!(s.lock_info().unwrap().enabled);
    // Sudah pernah mencadangkan: tanpa ack pun boleh.
    let mut t = store();
    t.mark_backup_done().unwrap();
    t.set_pin(PinSet { pin: "1234".into(), old_pin: None, backup_ack: false }).unwrap();
}

#[test]
fn old_v1_backup_restores_without_retroactive_balance_change() {
    let mut a = store();
    a.add_transaction(income(2_000_000, "2026-11-01")).unwrap();
    let goal = a.add_goal(GoalInput { name: "Liburan".into(), target_amount: 5_000_000, target_date: None }).unwrap()[0].id;
    a.add_contribution(contrib(goal, 400_000, "2026-11-20", Some(1))).unwrap();
    // Turunkan jadi cadangan v1: buang tabel/kolom v2+v3 + schema_version 1, segel ulang checksum.
    let mut doc = export(&mut a);
    doc["schema_version"] = json!(1);
    for row in doc["data"]["goal_contributions"].as_array_mut().unwrap() { row.as_object_mut().unwrap().remove("account_id"); }
    for row in doc["data"]["bills"].as_array_mut().unwrap() { row.as_object_mut().unwrap().remove("paid_tx_id"); }
    for row in doc["data"]["transactions"].as_array_mut().unwrap() {
        let o = row.as_object_mut().unwrap(); o.remove("category_id"); o.remove("photo");
    }
    for t in ["categories", "transfers", "recurring"] {
        doc["data"].as_object_mut().unwrap().remove(t);
        doc["counts"].as_object_mut().unwrap().remove(t);
    }
    let mut b = store();
    // Tabel v3 yang sudah ada isinya ikut diganti kosong oleh cadangan lama.
    b.add_category(CategoryInput { name: "Makan".into(), budget_monthly: 500_000 }).unwrap();
    let summary = b.import_backup(BackupIn { json: reseal(doc), snapshot: None, password: None }).unwrap();
    assert_eq!((summary.schema_version, summary.counts["categories"], summary.counts["transfers"]), (1, 0, 0));
    assert!(b.list_categories().unwrap().is_empty() && b.list_transfers().unwrap().is_empty() && b.list_recurring().unwrap().is_empty());
    assert_eq!(balance(&b, 1), 2_000_000, "setoran dari cadangan lama tidak mengurangi saldo");
    assert_eq!(b.list_goals().unwrap()[0].saved, 400_000);
    assert_eq!(export(&mut b)["schema_version"], json!(3), "ekspor baru memakai skema v3");
}

#[test]
fn emergency_snapshot_is_listed_and_restorable() {
    let dir = std::env::temp_dir().join(format!("keuangan-snap-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir); std::fs::create_dir_all(&dir).unwrap();
    let mut s = Store::open(&dir.join("keuangan.db")).unwrap();
    s.add_transaction(expense(85_000, "want", "2026-11-30")).unwrap();
    assert!(s.bootstrap().unwrap().snapshots.is_empty());
    // Pulihkan cadangan lain -> data lama tersimpan sebagai pre-restore dan muncul di menu.
    let mut other = store();
    other.add_transaction(income(1_000, "2026-11-01")).unwrap();
    let json = other.export_backup(ExportInput::default()).unwrap().json;
    s.import_backup(BackupIn { json, snapshot: None, password: None }).unwrap();
    assert_eq!(s.list_transactions(Default::default()).unwrap().items[0].amount, 1_000);
    let snaps = s.bootstrap().unwrap().snapshots;
    assert_eq!(snaps.len(), 1);
    assert_eq!(snaps[0].name, "pre-restore.db");
    // Validasi + pulihkan snapshot darurat: data sebelum restore kembali.
    let summary = s.validate_backup(BackupIn { json: String::new(), snapshot: Some("pre-restore.db".into()), password: None }).unwrap();
    assert_eq!(summary.counts["transactions"], 1);
    s.import_backup(BackupIn { json: String::new(), snapshot: Some("pre-restore.db".into()), password: None }).unwrap();
    assert_eq!(s.list_transactions(Default::default()).unwrap().items[0].amount, 85_000);
    // Nama di luar daftar putih (path traversal) ditolak.
    assert_eq!(code(s.import_backup(BackupIn { json: String::new(), snapshot: Some("../keuangan.db".into()), password: None })), "BACKUP_INVALID");
    assert_eq!(code(s.import_backup(BackupIn { json: String::new(), snapshot: Some("pre-migrate-v9.db".into()), password: None })), "BACKUP_INVALID");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn notify_settings_default_off_and_home_notices() {
    let mut s = store();
    let st = s.settings().unwrap();
    assert_eq!((st.notify_enabled, st.notify_backup_days, st.notify_quota_pct), (false, 30, 90), "opt-in, default mati");
    assert_eq!(code(s.set_setting(SetSetting { key: "notify_backup_days".into(), value: "3".into() })), "VALIDATION");
    s.set_setting(SetSetting { key: "notify_enabled".into(), value: "1".into() }).unwrap();
    s.set_setting(SetSetting { key: "notify_state".into(), value: "{\"bill:1\": \"2026-12-20\"}".into() }).unwrap();
    assert_eq!(code(s.set_setting(SetSetting { key: "notify_state".into(), value: "bukan json".into() })), "VALIDATION");

    s.add_transaction(income(1_000_000, "2026-12-01")).unwrap();
    s.add_transaction(expense(460_000, "need", "2026-12-02")).unwrap(); // 92% kuota Kebutuhan
    s.add_bill(BillInput { name: "Listrik".into(), amount: 350_000, due_day: 20 }).unwrap();
    let h = s.get_home(MonthInput { month: "2026-12".into(), today: Some("2026-12-18".into()) }).unwrap();
    let keys: Vec<&str> = h.notices.iter().map(|n| n.key.as_str()).collect();
    assert!(keys.contains(&"quota:need:2026-12:90"), "{keys:?}");
    assert!(keys.iter().any(|k| k.starts_with("bill:")), "{keys:?}");
    assert!(keys.iter().any(|k| k.starts_with("backup:never:")), "belum pernah cadangan: {keys:?}");
    // Melihat bulan lain tidak memicu pengingat.
    let past = s.get_home(MonthInput { month: "2026-11".into(), today: Some("2026-12-18".into()) }).unwrap();
    assert!(past.notices.is_empty());
}

#[test]
fn dispatch_accepts_extended_payloads_without_new_commands() {
    let mut s = store();
    // Payload lama (tanpa field baru) tetap diterima.
    dispatch(&mut s, "add_transaction", json!({ "account_id": 1, "kind": "income", "amount": 1000000, "source": "gaji", "bucket": null, "occurred_on": "2026-12-01" })).unwrap();
    let goal = dispatch(&mut s, "add_goal", json!({ "name": "Liburan", "target_amount": 5000000 })).unwrap()[0]["id"].as_i64().unwrap();
    dispatch(&mut s, "add_contribution", json!({ "goal_id": goal, "amount": 200000, "contributed_on": "2026-12-05", "account_id": 1 })).unwrap();
    let cal = dispatch(&mut s, "list_contributions", json!({ "goal_id": 0, "month": "2026-12" })).unwrap();
    assert_eq!(cal[0]["account_name"], json!("Tunai"));
    let bill = dispatch(&mut s, "add_bill", json!({ "name": "Listrik", "amount": 100000, "due_day": 20 })).unwrap()[0]["id"].as_i64().unwrap();
    let paid = dispatch(&mut s, "set_bill_paid", json!({ "id": bill, "month": "2026-12", "record_expense": true, "account_id": 1, "paid_on": "2026-12-20", "amount": 100000 })).unwrap();
    assert!(paid[0]["paid_tx_id"].as_i64().is_some());
    let boot = dispatch(&mut s, "bootstrap", Value::Null).unwrap();
    assert_eq!(boot["settings"]["notify_enabled"], json!(false));
    assert!(boot["archived_accounts"].is_array() && boot["snapshots"].is_array());
    let home = dispatch(&mut s, "get_home", json!({ "month": "2026-12", "today": "2026-12-21" })).unwrap();
    assert_eq!(home["saved_this_month"], json!(200000));
    assert_eq!(COMMANDS.len(), 46);
}

// ---------- skema v3: kategori, transfer, berulang, foto, backup terenkripsi ----------

#[test]
fn transfer_moves_balance_without_touching_quota_or_report() {
    let mut s = store();
    s.add_transaction(income(5_000_000, "2026-11-01")).unwrap();
    s.add_transaction(expense(500_000, "need", "2026-11-02")).unwrap();
    let bca = s.add_account(AccountInput { name: "BCA".into(), kind: "bank".into(), opening_balance: 1_000_000 }).unwrap()[1].id;
    let home_before = s.get_home(MonthInput { month: "2026-11".into(), today: None }).unwrap();

    let list = s.add_transfer(TransferInput {
        from_account_id: 1, to_account_id: bca, amount: 750_000,
        occurred_on: "2026-11-10".into(), note: Some("  isi BCA  ".into()),
    }).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!((list[0].from_name.as_str(), list[0].to_name.as_str(), list[0].note.as_deref()), ("Tunai", "BCA", Some("isi BCA")));
    assert_eq!((balance(&s, 1), balance(&s, bca)), (3_750_000, 1_750_000));

    // Bukan pemasukan/pengeluaran: kuota, laporan, dan total riwayat tidak berubah.
    let home = s.get_home(MonthInput { month: "2026-11".into(), today: None }).unwrap();
    assert_eq!((home.income, home.expense, home.tx_count, home.total_balance),
               (home_before.income, home_before.expense, home_before.tx_count, home_before.total_balance));
    assert_eq!(home.quotas.unwrap().need.used, home_before.quotas.unwrap().need.used);
    let report = s.get_report(ReportInput { period: "bulanan".into(), reference: "2026-11".into() }).unwrap();
    assert_eq!((report.income, report.expense), (5_000_000, 500_000));
    assert_eq!(s.list_transactions(Default::default()).unwrap().totals.unwrap().count, 2);

    // Validasi: dompet sama, jumlah, tanggal, dompet tidak dikenal.
    let bad = |from: i64, to: i64, amount: i64, date: &str| TransferInput {
        from_account_id: from, to_account_id: to, amount, occurred_on: date.into(), note: None,
    };
    assert_eq!(code(s.add_transfer(bad(1, 1, 100, "2026-11-10"))), "VALIDATION");
    assert_eq!(code(s.add_transfer(bad(1, bca, 0, "2026-11-10"))), "VALIDATION");
    assert_eq!(code(s.add_transfer(bad(1, bca, 100, "2026-02-30"))), "VALIDATION");
    assert_eq!(code(s.add_transfer(bad(1, 99, 100, "2026-11-10"))), "NOT_FOUND");
    assert_eq!(s.list_transfers().unwrap().len(), 1, "transfer gagal tidak tersimpan");

    // Hapus transfer: saldo kembali seperti semula.
    assert!(s.delete_transfer(IdInput { id: list[0].id, restore: false }).unwrap().is_empty());
    assert_eq!((balance(&s, 1), balance(&s, bca)), (4_500_000, 1_000_000));
    assert_eq!(code(s.delete_transfer(IdInput { id: list[0].id, restore: false })), "NOT_FOUND");
}

#[test]
fn category_budget_spent_pct_and_remove() {
    let mut s = store();
    s.set_clock(|| 1_794_744_000_000); // 2026-11-15 12:00 UTC
    let makan = s.add_category(CategoryInput { name: "Makan".into(), budget_monthly: 1_000_000 }).unwrap()[0].id;
    assert_eq!(code(s.add_category(CategoryInput { name: "makan".into(), budget_monthly: 1 })), "VALIDATION", "nama unik tanpa peduli huruf besar/kecil");
    assert_eq!(code(s.add_category(CategoryInput { name: "X".into(), budget_monthly: -1 })), "VALIDATION");
    assert_eq!(code(s.add_category(CategoryInput { name: "  ".into(), budget_monthly: 0 })), "VALIDATION");

    let mut t = expense(250_000, "need", "2026-11-10"); t.category_id = Some(makan);
    let added = s.add_transaction(t).unwrap();
    assert_eq!((added.transaction.category_id, added.transaction.category_name.as_deref()), (Some(makan), Some("Makan")));
    let mut t = expense(100_000, "want", "2026-10-31"); t.category_id = Some(makan);
    s.add_transaction(t).unwrap(); // bulan lalu: tidak masuk spent_month
    let mut t = income(999_000, "2026-11-11"); t.category_id = Some(makan);
    s.add_transaction(t).unwrap(); // pemasukan berkategori tidak masuk spent_month

    let cats = s.list_categories().unwrap();
    assert_eq!((cats[0].spent_month, cats[0].pct, cats[0].budget_monthly), (250_000, 25, 1_000_000));

    // Anggaran 0 tetapi ada pengeluaran bulan ini: pct 100.
    let transport = s.add_category(CategoryInput { name: "Transport".into(), budget_monthly: 0 }).unwrap()
        .iter().find(|c| c.name == "Transport").unwrap().id;
    let mut t = expense(50_000, "need", "2026-11-12"); t.category_id = Some(transport);
    s.add_transaction(t).unwrap();
    let cats = s.list_categories().unwrap();
    let tr = cats.iter().find(|c| c.id == transport).unwrap();
    assert_eq!((tr.spent_month, tr.pct), (50_000, 100));

    let mut t = expense(1, "need", "2026-11-12"); t.category_id = Some(999);
    assert_eq!(code(s.add_transaction(t)), "NOT_FOUND");

    // Hapus kategori: transaksi tetap ada, kategorinya kosong.
    let left = s.remove_category(IdInput { id: makan, restore: false }).unwrap();
    assert_eq!(left.len(), 1);
    let page = s.list_transactions(Default::default()).unwrap();
    assert!(page.items.iter().all(|t| t.category_id != Some(makan) && t.category_name.as_deref() != Some("Makan")));
    assert_eq!(code(s.remove_category(IdInput { id: makan, restore: false })), "NOT_FOUND");
}

#[test]
fn recurring_run_skip_and_month_end() {
    let mut s = store();
    s.set_clock(|| 1_769_860_800_000); // 2026-01-31 12:00 UTC
    let cat = s.add_category(CategoryInput { name: "Langganan".into(), budget_monthly: 0 }).unwrap()[0].id;
    let rec = |name: &str, kind: &str, amount: i64, bucket: Option<&str>, freq: &str, next: &str| RecurringInput {
        name: name.into(), kind: kind.into(), amount, source: "gaji".into(), bucket: bucket.map(Into::into),
        category_id: None, account_id: 1, freq: freq.into(), next_on: next.into(),
    };
    let mut monthly = rec("Streaming", "expense", 100_000, Some("want"), "monthly", "2026-01-31");
    monthly.category_id = Some(cat);
    let list = s.add_recurring(monthly).unwrap();
    let id = list[0].id;
    assert!(list[0].due && list[0].is_active && list[0].account_name == "Tunai", "jatuh tempo hari ini");

    // Run: transaksi bertanggal next_on, jadwal maju menjaga akhir bulan.
    let list = s.run_recurring(IdInput { id, restore: false }).unwrap();
    assert_eq!(list[0].next_on, "2026-02-28");
    assert!(!list[0].due);
    let page = s.list_transactions(Default::default()).unwrap();
    assert_eq!(page.items.len(), 1);
    assert_eq!((page.items[0].occurred_on.as_str(), page.items[0].amount, page.items[0].category_id),
               ("2026-01-31", 100_000, Some(cat)));
    // 28 Feb adalah akhir bulan: berikutnya 31 Mar, bukan 28 Mar.
    assert_eq!(s.run_recurring(IdInput { id, restore: false }).unwrap()[0].next_on, "2026-03-31");
    // Skip: maju tanpa transaksi.
    assert_eq!(s.skip_recurring(IdInput { id, restore: false }).unwrap()[0].next_on, "2026-04-30");
    assert_eq!(s.list_transactions(Default::default()).unwrap().totals.unwrap().count, 2);

    // Mingguan + harian, dan due untuk jadwal lewat.
    let weekly = s.add_recurring(rec("Gaji mingguan", "income", 500_000, None, "weekly", "2026-01-01")).unwrap()
        .iter().find(|r| r.name == "Gaji mingguan").unwrap().id;
    assert!(s.list_recurring().unwrap().iter().find(|r| r.id == weekly).unwrap().due, "jadwal lewat = due");
    assert_eq!(s.skip_recurring(IdInput { id: weekly, restore: false }).unwrap()
        .iter().find(|r| r.id == weekly).unwrap().next_on, "2026-01-08");
    s.run_recurring(IdInput { id: weekly, restore: false }).unwrap();
    let page = s.list_transactions(TxFilter { kind: Some("income".into()), ..Default::default() }).unwrap();
    assert_eq!((page.items.len(), page.items[0].occurred_on.as_str()), (1, "2026-01-08"));
    let daily = s.add_recurring(rec("Kopi", "expense", 20_000, Some("want"), "daily", "2026-01-31")).unwrap()
        .iter().find(|r| r.name == "Kopi").unwrap().id;
    assert_eq!(s.skip_recurring(IdInput { id: daily, restore: false }).unwrap()
        .iter().find(|r| r.id == daily).unwrap().next_on, "2026-02-01");

    // Validasi.
    assert_eq!(code(s.add_recurring(rec("X", "expense", 1, Some("need"), "yearly", "2026-02-01"))), "VALIDATION");
    assert_eq!(code(s.add_recurring(rec("X", "expense", 1, None, "daily", "2026-02-01"))), "VALIDATION");
    assert_eq!(code(s.add_recurring(rec("X", "income", 1, Some("need"), "daily", "2026-02-01"))), "VALIDATION");
    assert_eq!(code(s.add_recurring(rec("X", "income", 0, None, "daily", "2026-02-01"))), "VALIDATION");
    assert_eq!(code(s.add_recurring(rec("X", "income", 1, None, "daily", "2026-02-30"))), "VALIDATION");
    let mut bad = rec("X", "income", 1, None, "daily", "2026-02-01"); bad.account_id = 99;
    assert_eq!(code(s.add_recurring(bad)), "NOT_FOUND");
    let mut bad = rec("X", "income", 1, None, "daily", "2026-02-01"); bad.category_id = Some(99);
    assert_eq!(code(s.add_recurring(bad)), "NOT_FOUND");

    assert_eq!(s.remove_recurring(IdInput { id: daily, restore: false }).unwrap().len(), 2);
    assert_eq!(code(s.run_recurring(IdInput { id: daily, restore: false })), "NOT_FOUND");
    assert_eq!(code(s.skip_recurring(IdInput { id: daily, restore: false })), "NOT_FOUND");
}

#[test]
fn tx_filters_account_category_month() {
    let mut s = store();
    let bca = s.add_account(AccountInput { name: "BCA".into(), kind: "bank".into(), opening_balance: 0 }).unwrap()[1].id;
    let makan = s.add_category(CategoryInput { name: "Makan".into(), budget_monthly: 0 }).unwrap()[0].id;
    let transport = s.add_category(CategoryInput { name: "Transport".into(), budget_monthly: 0 }).unwrap()
        .iter().find(|c| c.name == "Transport").unwrap().id;
    let add = |s: &mut Store, account: i64, cat: Option<i64>, amount: i64, date: &str| {
        let mut t = expense(amount, "need", date);
        t.account_id = account; t.category_id = cat;
        s.add_transaction(t).unwrap();
    };
    add(&mut s, 1, Some(makan), 10_000, "2026-11-05");
    add(&mut s, bca, Some(makan), 20_000, "2026-11-06");
    add(&mut s, 1, Some(transport), 30_000, "2026-12-01");
    add(&mut s, 1, None, 40_000, "2026-11-07");

    let by_account = s.list_transactions(TxFilter { account_id: Some(bca), ..Default::default() }).unwrap();
    assert_eq!((by_account.items.len(), by_account.totals.unwrap().expense), (1, 20_000));
    let by_cat = s.list_transactions(TxFilter { category_id: Some(makan), ..Default::default() }).unwrap();
    assert_eq!((by_cat.items.len(), by_cat.totals.unwrap().expense), (2, 30_000));
    let by_month = s.list_transactions(TxFilter { month: Some("2026-11".into()), ..Default::default() }).unwrap();
    assert_eq!((by_month.items.len(), by_month.totals.unwrap().expense), (3, 70_000));
    let combined = s.list_transactions(TxFilter {
        account_id: Some(1), category_id: Some(makan), month: Some("2026-11".into()), ..Default::default()
    }).unwrap();
    assert_eq!(combined.items.len(), 1);
    assert_eq!(code(s.list_transactions(TxFilter { month: Some("2026-13".into()), ..Default::default() })), "VALIDATION");
    assert_eq!(code(s.list_transactions(TxFilter { month: Some("Nov 2026".into()), ..Default::default() })), "VALIDATION");
}

#[test]
fn tx_photo_save_get_replace_clear_and_validation() {
    let mut s = store();
    let jpeg = "data:image/jpeg;base64,/9j/4AAQSkZJRg==";
    let png = "data:image/png;base64,iVBORw0KGgo=";
    let mut t = expense(85_000, "want", "2026-11-30");
    t.photo = Some(jpeg.into());
    let added = s.add_transaction(t).unwrap();
    assert!(added.transaction.has_photo);
    let id = added.transaction.id;
    assert_eq!(s.get_tx_photo(IdInput { id, restore: false }).unwrap().photo.as_deref(), Some(jpeg));
    assert!(s.list_transactions(Default::default()).unwrap().items[0].has_photo);

    // Ubah tanpa foto: foto lama dipertahankan. photo Some: diganti.
    let mut f = expense(90_000, "want", "2026-11-30");
    let u = s.update_transaction(TxUpdate { id, fields: f.clone() }).unwrap();
    assert!(u.transaction.has_photo);
    f.photo = Some(png.into());
    assert!(s.update_transaction(TxUpdate { id, fields: f.clone() }).unwrap().transaction.has_photo);
    assert_eq!(s.get_tx_photo(IdInput { id, restore: false }).unwrap().photo.as_deref(), Some(png));
    // clear_photo: dihapus (menang atas photo bila keduanya terkirim).
    f.clear_photo = true;
    assert!(!s.update_transaction(TxUpdate { id, fields: f }).unwrap().transaction.has_photo);
    assert_eq!(s.get_tx_photo(IdInput { id, restore: false }).unwrap().photo, None);
    assert_eq!(code(s.get_tx_photo(IdInput { id: 999, restore: false })), "NOT_FOUND");

    // Validasi bentuk dan ukuran.
    for bad in ["data:image/gif;base64,R0lGODlh", "/9j/4AAQ", "data:image/png;base64,!!!",
                "data:image/png;base64,", "data:image/jpeg;base64,abc=def"] {
        let mut t = expense(1, "need", "2026-11-30");
        t.photo = Some(bad.into());
        assert_eq!(code(s.add_transaction(t)), "VALIDATION", "{bad}");
    }
    let mut t = expense(1, "need", "2026-11-30");
    t.photo = Some(format!("data:image/jpeg;base64,{}", "A".repeat(600_000)));
    assert_eq!(code(s.add_transaction(t.clone())), "VALIDATION", "lebih dari 600 ribu karakter");
    // Tepat 600.000 karakter diterima.
    t.photo = Some(format!("data:image/jpeg;base64,{}", "A".repeat(600_000 - 23)));
    assert_eq!(t.photo.as_ref().unwrap().len(), 600_000);
    assert!(s.add_transaction(t).unwrap().transaction.has_photo);
}

#[test]
fn backup_v3_plain_and_encrypted_roundtrip() {
    let mut a = store();
    a.set_clock(|| 1_794_744_000_000); // 2026-11-15
    a.add_transaction(income(5_000_000, "2026-11-01")).unwrap();
    let bca = a.add_account(AccountInput { name: "BCA".into(), kind: "bank".into(), opening_balance: 0 }).unwrap()[1].id;
    let cat = a.add_category(CategoryInput { name: "Kategori Rahasia".into(), budget_monthly: 1_000_000 }).unwrap()[0].id;
    let mut t = expense(85_000, "want", "2026-11-10");
    t.category_id = Some(cat);
    t.photo = Some("data:image/jpeg;base64,/9j/4AAQ".into());
    let tx_id = a.add_transaction(t).unwrap().transaction.id;
    a.add_transfer(TransferInput { from_account_id: 1, to_account_id: bca, amount: 500_000, occurred_on: "2026-11-11".into(), note: None }).unwrap();
    a.add_recurring(RecurringInput {
        name: "Streaming".into(), kind: "expense".into(), amount: 100_000, source: "gaji".into(),
        bucket: Some("want".into()), category_id: Some(cat), account_id: 1,
        freq: "monthly".into(), next_on: "2026-12-01".into(),
    }).unwrap();

    // Cadangan biasa v3 memuat tabel baru dan foto, dan bisa dipulihkan utuh.
    let plain = a.export_backup(ExportInput::default()).unwrap();
    let doc: Value = serde_json::from_str(&plain.json).unwrap();
    assert_eq!(doc["schema_version"], json!(3));
    assert_eq!((plain.counts["categories"], plain.counts["transfers"], plain.counts["recurring"]), (1, 1, 1));
    assert!(doc["data"]["transactions"].as_array().unwrap().iter()
        .any(|r| r["photo"].as_str() == Some("data:image/jpeg;base64,/9j/4AAQ")));
    let mut b = store();
    b.import_backup(BackupIn { json: plain.json.clone(), snapshot: None, password: None }).unwrap();
    assert_eq!(export(&mut b)["data"], doc["data"]);

    // Kata sandi pendek ditolak; kata sandi kosong = cadangan biasa.
    assert_eq!(code(a.export_backup(ExportInput { password: Some("pendek".into()) })), "VALIDATION");
    let empty_pw = a.export_backup(ExportInput { password: Some(String::new()) }).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&empty_pw.json).unwrap()["format"], json!("catatan-keuangan-backup"));

    // Cadangan terenkripsi: bentuk dokumen, isi tidak terbaca, counts tetap ada.
    let enc = a.export_backup(ExportInput { password: Some("kata-sandi-kuat".into()) }).unwrap();
    let edoc: Value = serde_json::from_str(&enc.json).unwrap();
    assert_eq!(edoc["format"], json!("catatan-keuangan-backup-encrypted"));
    assert_eq!(edoc["format_version"], json!(1));
    assert_eq!(edoc["kdf"], json!("pbkdf2-sha256"));
    assert_eq!(edoc["iterations"], json!(210_000));
    for field in ["salt", "nonce", "ciphertext", "mac"] {
        assert!(edoc[field].as_str().is_some_and(|v| !v.is_empty()), "{field}");
    }
    assert!(!enc.json.contains("Kategori Rahasia") && !enc.json.contains("Streaming"));
    assert_eq!(enc.counts["transactions"], 2);

    // Tanpa kata sandi / kata sandi salah / ciphertext diubah: gagal aman, data utuh.
    let mut c = store();
    c.add_transaction(income(1, "2020-01-01")).unwrap();
    let e = c.validate_backup(BackupIn { json: enc.json.clone(), snapshot: None, password: None }).unwrap_err();
    assert!(e.code == "BACKUP_INVALID" && e.message.contains("terenkripsi"), "{}", e.message);
    let e = c.import_backup(BackupIn { json: enc.json.clone(), snapshot: None, password: Some("salah-total".into()) }).unwrap_err();
    assert!(e.code == "BACKUP_INVALID"
        && e.message.contains("Kata sandi salah atau berkas rusak")
        && e.message.contains("data tidak diubah"), "{}", e.message);
    let mut tampered = edoc.clone();
    let ct = tampered["ciphertext"].as_str().unwrap().to_string();
    tampered["ciphertext"] = json!(format!("{}{}", if ct.starts_with('A') { "B" } else { "A" }, &ct[1..]));
    let e = c.import_backup(BackupIn {
        json: serde_json::to_string(&tampered).unwrap(), snapshot: None,
        password: Some("kata-sandi-kuat".into()),
    }).unwrap_err();
    assert!(e.message.contains("Kata sandi salah atau berkas rusak"), "{}", e.message);
    assert_eq!(c.list_transactions(Default::default()).unwrap().totals.unwrap().count, 1, "data tidak berubah");

    // Kata sandi benar: validate lalu import memulihkan semuanya termasuk foto.
    let summary = c.validate_backup(BackupIn {
        json: enc.json.clone(), snapshot: None, password: Some("kata-sandi-kuat".into()),
    }).unwrap();
    assert_eq!((summary.schema_version, summary.counts["categories"]), (3, 1));
    assert_eq!(c.list_transactions(Default::default()).unwrap().totals.unwrap().count, 1, "validate tidak mengubah data");
    c.import_backup(BackupIn { json: enc.json.clone(), snapshot: None, password: Some("kata-sandi-kuat".into()) }).unwrap();
    assert_eq!(c.list_categories().unwrap()[0].name, "Kategori Rahasia");
    assert_eq!(c.list_transfers().unwrap().len(), 1);
    assert_eq!(c.list_recurring().unwrap().len(), 1);
    assert_eq!(c.get_tx_photo(IdInput { id: tx_id, restore: false }).unwrap().photo.as_deref(),
               Some("data:image/jpeg;base64,/9j/4AAQ"));
    assert_eq!((balance(&c, 1), balance(&c, bca)), (5_000_000 - 85_000 - 500_000, 500_000));
}

#[test]
fn old_v2_backup_without_new_tables_restores() {
    let mut a = store();
    a.add_transaction(income(2_000_000, "2026-11-01")).unwrap();
    a.add_category(CategoryInput { name: "Makan".into(), budget_monthly: 1 }).unwrap();
    // Turunkan jadi cadangan v2: buang tabel v3 dan kolom v3, segel ulang checksum.
    let mut doc = export(&mut a);
    doc["schema_version"] = json!(2);
    for row in doc["data"]["transactions"].as_array_mut().unwrap() {
        let o = row.as_object_mut().unwrap(); o.remove("category_id"); o.remove("photo");
    }
    for t in ["categories", "transfers", "recurring"] {
        doc["data"].as_object_mut().unwrap().remove(t);
        doc["counts"].as_object_mut().unwrap().remove(t);
    }
    let mut b = store();
    let summary = b.import_backup(BackupIn { json: reseal(doc), snapshot: None, password: None }).unwrap();
    assert_eq!((summary.schema_version, summary.counts["categories"], summary.counts["recurring"]), (2, 0, 0));
    assert_eq!(balance(&b, 1), 2_000_000);
    assert!(b.list_categories().unwrap().is_empty());
}

#[test]
fn dispatch_new_v3_commands_json() {
    let mut s = store();
    let cat = dispatch(&mut s, "add_category", json!({ "name": "Makan", "budget_monthly": 1000000 })).unwrap();
    let cat_id = cat[0]["id"].as_i64().unwrap();
    assert_eq!(cat[0]["spent_month"], json!(0));
    dispatch(&mut s, "add_account", json!({ "name": "BCA", "kind": "bank", "opening_balance": 0 })).unwrap();
    let added = dispatch(&mut s, "add_transaction", json!({
        "account_id": 1, "kind": "expense", "amount": 50000, "source": "gaji", "bucket": "need",
        "occurred_on": "2026-11-10", "category_id": cat_id, "photo": "data:image/png;base64,iVBORw0KGgo="
    })).unwrap();
    assert_eq!(added["transaction"]["category_name"], json!("Makan"));
    assert_eq!(added["transaction"]["has_photo"], json!(true));
    let tx_id = added["transaction"]["id"].as_i64().unwrap();
    let photo = dispatch(&mut s, "get_tx_photo", json!({ "id": tx_id })).unwrap();
    assert_eq!(photo["photo"], json!("data:image/png;base64,iVBORw0KGgo="));

    let transfers = dispatch(&mut s, "add_transfer", json!({
        "from_account_id": 1, "to_account_id": 2, "amount": 100000, "occurred_on": "2026-11-11"
    })).unwrap();
    assert_eq!(transfers[0]["to_name"], json!("BCA"));
    assert_eq!(dispatch(&mut s, "list_transfers", Value::Null).unwrap().as_array().unwrap().len(), 1);
    let transfer_id = transfers[0]["id"].as_i64().unwrap();
    assert!(dispatch(&mut s, "delete_transfer", json!({ "id": transfer_id })).unwrap().as_array().unwrap().is_empty());

    let rec = dispatch(&mut s, "add_recurring", json!({
        "name": "Streaming", "kind": "expense", "amount": 100000, "source": "gaji", "bucket": "want",
        "category_id": cat_id, "account_id": 1, "freq": "monthly", "next_on": "2026-01-31"
    })).unwrap();
    let rec_id = rec[0]["id"].as_i64().unwrap();
    assert_eq!(rec[0]["account_name"], json!("Tunai"));
    let ran = dispatch(&mut s, "run_recurring", json!({ "id": rec_id })).unwrap();
    assert_eq!(ran[0]["next_on"], json!("2026-02-28"));
    let skipped = dispatch(&mut s, "skip_recurring", json!({ "id": rec_id })).unwrap();
    assert_eq!(skipped[0]["next_on"], json!("2026-03-31"));
    assert_eq!(dispatch(&mut s, "list_recurring", Value::Null).unwrap().as_array().unwrap().len(), 1);
    assert!(dispatch(&mut s, "remove_recurring", json!({ "id": rec_id })).unwrap().as_array().unwrap().is_empty());
    assert!(dispatch(&mut s, "remove_category", json!({ "id": cat_id })).unwrap().as_array().unwrap().is_empty());
    assert!(dispatch(&mut s, "list_categories", Value::Null).unwrap().as_array().unwrap().is_empty());

    // export_backup lewat dispatch: input kosong = biasa, password = terenkripsi.
    let plain = dispatch(&mut s, "export_backup", json!({})).unwrap();
    assert!(plain["json"].as_str().unwrap().contains("catatan-keuangan-backup\""));
    let enc = dispatch(&mut s, "export_backup", json!({ "password": "kata-sandi-kuat" })).unwrap();
    let summary = dispatch(&mut s, "validate_backup", json!({
        "json": enc["json"], "password": "kata-sandi-kuat"
    })).unwrap();
    assert_eq!(summary["schema_version"], json!(3));
}

#[test]
fn weekly_report_seven_days_monday_to_sunday() {
    let mut s = store();
    // 2026-12-21 = Senin, 2026-12-27 = Minggu, 2026-12-28 = Senin minggu berikutnya.
    s.add_transaction(income(1_000_000, "2026-12-21")).unwrap();
    s.add_transaction(expense(200_000, "need", "2026-12-23")).unwrap();
    s.add_transaction(expense(50_000, "want", "2026-12-27")).unwrap();
    s.add_transaction(expense(999_000, "need", "2026-12-28")).unwrap();
    let r = s.get_report(ReportInput { period: "mingguan".into(), reference: "2026-12-21".into() }).unwrap();
    assert_eq!((r.income, r.expense, r.net), (1_000_000, 250_000, 750_000));
    assert_eq!(r.series.len(), 7);
    assert_eq!(r.series.iter().map(|p| p.label.as_str()).collect::<Vec<_>>(),
               ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"]);
    assert_eq!((r.series[0].key.as_str(), r.series[0].income), ("2026-12-21", 1_000_000));
    assert_eq!((r.series[2].key.as_str(), r.series[2].expense), ("2026-12-23", 200_000));
    assert_eq!((r.series[6].key.as_str(), r.series[6].expense), ("2026-12-27", 50_000));
    assert_eq!(code(s.get_report(ReportInput { period: "mingguan".into(), reference: "2026-13-01".into() })), "VALIDATION");
    // Saringan rentang Riwayat (minggu ini) memakai from/to yang sama.
    let page = s.list_transactions(TxFilter {
        from: Some("2026-12-21".into()), to: Some("2026-12-28".into()), ..Default::default()
    }).unwrap();
    assert_eq!(page.items.len(), 3);
    assert_eq!(page.totals.unwrap().expense, 250_000);
    assert_eq!(code(s.list_transactions(TxFilter { from: Some("bukan-tanggal".into()), ..Default::default() })), "VALIDATION");
}

#[test]
fn profile_photo_name_motto_backup_and_reset() {
    let mut s = store();
    s.set_setting(SetSetting { key: "theme".into(), value: "dark".into() }).unwrap();
    s.set_setting(SetSetting { key: "user_name".into(), value: "Raka".into() }).unwrap();
    s.set_setting(SetSetting { key: "motto".into(), value: "Menabung untuk masa depan yang tenang".into() }).unwrap();
    let jpeg = "data:image/jpeg;base64,/9j/4AAQ";
    s.set_setting(SetSetting { key: "profile_photo".into(), value: jpeg.into() }).unwrap();
    assert_eq!(code(s.set_setting(SetSetting { key: "profile_photo".into(), value: "bukan-foto".into() })), "VALIDATION");
    let mut t = expense(85_000, "need", "2026-12-23");
    t.photo = Some(jpeg.into()); // bukti struk hasil scan
    let added = s.add_transaction(t).unwrap();
    assert!(added.transaction.has_photo);
    s.set_pin(PinSet { pin: "1234".into(), old_pin: None, backup_ack: true }).unwrap();

    // Foto profil + motivasi + bukti struk ikut cadangan dan bisa dipulihkan.
    let out = s.export_backup(ExportInput { password: None }).unwrap();
    assert!(out.json.contains("profile_photo") && out.json.contains("Menabung untuk masa depan yang tenang"));
    let mut c = store();
    c.import_backup(BackupIn { json: out.json, snapshot: None, password: None }).unwrap();
    let b = c.bootstrap().unwrap();
    assert_eq!((b.settings.user_name.as_str(), b.settings.profile_photo.as_str()), ("Raka", jpeg));

    // Konfirmasi salah: tidak ada yang berubah.
    assert_eq!(code(s.reset_data(ResetInput { confirm: "reset".into() })), "VALIDATION");
    assert_eq!(s.list_transactions(Default::default()).unwrap().items.len(), 1);

    // Reset benar: kembali awal + onboarding, tema Hitam dipertahankan, PIN hilang.
    let b = s.reset_data(ResetInput { confirm: "RESET".into() }).unwrap();
    assert_eq!(b.settings.theme, "dark");
    assert!(!b.settings.onboarding_done);
    assert_eq!((b.settings.user_name.as_str(), b.settings.motto.as_str(), b.settings.profile_photo.as_str()), ("", "", ""));
    assert_eq!((b.accounts.len(), b.accounts[0].name.as_str(), b.accounts[0].balance), (1, "Tunai", 0));
    assert!(!b.lock.enabled);
    assert!(s.list_transactions(Default::default()).unwrap().items.is_empty());
    assert!(s.list_goals().unwrap().is_empty() && s.list_bills().unwrap().is_empty());
    // Perintah terdaftar untuk antarmuka.
    assert!(COMMANDS.contains(&"reset_data"));
}
