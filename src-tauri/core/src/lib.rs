//! keuangan-core: seluruh logika data aplikasi (SQLite lokal). Tidak bergantung pada Tauri dan tidak memakai jaringan.
//! Lapisan `#[tauri::command]` di crate aplikasi hanya membungkus fungsi di sini.

mod accounts;
mod backup;
mod bills;
mod categories;
mod crypto;
mod db;
pub mod error;
mod goals;
mod lock;
mod notify;
pub mod model;
mod recurring;
mod report;
mod settings;
mod transfers;
mod tx;
mod xlsx;
pub mod util;

pub use db::Store;
pub use error::{AppError, Result};

use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;

fn arg<T: DeserializeOwned>(v: Value) -> Result<T> {
    serde_json::from_value(v).map_err(|e| AppError::validation(format!("Permintaan tidak valid: {e}")))
}
fn out<T: Serialize>(r: Result<T>) -> Result<Value> {
    r.and_then(|v| serde_json::to_value(v).map_err(|e| AppError::internal(e.to_string())))
}

/// Seluruh perintah bagi antarmuka. Harus sama persis dengan `generate_handler!` di crate aplikasi dan api.js
/// (diperiksa scripts/check-commands.py).
pub const COMMANDS: [&str; 46] = ["bootstrap", "set_setting", "set_ratio", "add_transaction", "update_transaction", "delete_transaction", "list_transactions", "get_tx_photo", "get_home", "get_report", "export_excel", "list_accounts", "add_account", "update_account", "archive_account", "list_categories", "add_category", "remove_category", "list_transfers", "add_transfer", "delete_transfer", "list_recurring", "add_recurring", "remove_recurring", "run_recurring", "skip_recurring", "list_goals", "add_goal", "update_goal", "remove_goal", "list_contributions", "add_contribution", "delete_contribution", "list_bills", "add_bill", "update_bill", "remove_bill", "set_bill_paid", "set_pin", "verify_pin", "clear_pin", "export_backup", "mark_backup_done", "validate_backup", "import_backup", "reset_data"];

/// Pintu tunggal berbasis JSON. Dipakai uji dan harness E2E; aplikasi memakai perintah bertipe.
pub fn dispatch(s: &mut Store, cmd: &str, input: Value) -> Result<Value> {
    match cmd {
        "bootstrap" => out(s.bootstrap()),
        "set_setting" => out(s.set_setting(arg(input)?)),
        "set_ratio" => out(s.set_ratio(arg(input)?)),
        "add_transaction" => out(s.add_transaction(arg(input)?)),
        "update_transaction" => out(s.update_transaction(arg(input)?)),
        "delete_transaction" => out(s.delete_transaction(arg(input)?)),
        "list_transactions" => out(s.list_transactions(arg(input)?)),
        "get_tx_photo" => out(s.get_tx_photo(arg(input)?)),
        "get_home" => out(s.get_home(arg(input)?)),
        "get_report" => out(s.get_report(arg(input)?)),
        "export_excel" => out(s.export_excel(arg(input)?)),
        "list_accounts" => out(s.list_accounts()),
        "add_account" => out(s.add_account(arg(input)?)),
        "update_account" => out(s.update_account(arg(input)?)),
        "archive_account" => out(s.archive_account(arg(input)?)),
        "list_categories" => out(s.list_categories()),
        "add_category" => out(s.add_category(arg(input)?)),
        "remove_category" => out(s.remove_category(arg(input)?)),
        "list_transfers" => out(s.list_transfers()),
        "add_transfer" => out(s.add_transfer(arg(input)?)),
        "delete_transfer" => out(s.delete_transfer(arg(input)?)),
        "list_recurring" => out(s.list_recurring()),
        "add_recurring" => out(s.add_recurring(arg(input)?)),
        "remove_recurring" => out(s.remove_recurring(arg(input)?)),
        "run_recurring" => out(s.run_recurring(arg(input)?)),
        "skip_recurring" => out(s.skip_recurring(arg(input)?)),
        "list_goals" => out(s.list_goals()),
        "add_goal" => out(s.add_goal(arg(input)?)),
        "update_goal" => out(s.update_goal(arg(input)?)),
        "remove_goal" => out(s.remove_goal(arg(input)?)),
        "list_contributions" => out(s.list_contributions(arg(input)?)),
        "add_contribution" => out(s.add_contribution(arg(input)?)),
        "delete_contribution" => out(s.delete_contribution(arg(input)?)),
        "list_bills" => out(s.list_bills()),
        "add_bill" => out(s.add_bill(arg(input)?)),
        "update_bill" => out(s.update_bill(arg(input)?)),
        "remove_bill" => out(s.remove_bill(arg(input)?)),
        "set_bill_paid" => out(s.set_bill_paid(arg(input)?)),
        "set_pin" => out(s.set_pin(arg(input)?)),
        "verify_pin" => out(s.verify_pin(arg(input)?)),
        "clear_pin" => out(s.clear_pin(arg(input)?)),
        // Input null/kosong = cadangan biasa tanpa kata sandi (kompatibel pemanggil lama).
        "export_backup" => out(s.export_backup(if input.is_null() { Default::default() } else { arg(input)? })),
        "mark_backup_done" => out(s.mark_backup_done()),
        "validate_backup" => out(s.validate_backup(arg(input)?)),
        "import_backup" => out(s.import_backup(arg(input)?)),
        "reset_data" => out(s.reset_data(arg(input)?)),
        _ => Err(AppError::not_found("Perintah tidak dikenal.")),
    }
}
