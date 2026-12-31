//! Lapisan perintah Tauri: pembungkus tipis. Semua aturan dan SQL ada di `keuangan-core`.
//! Tidak ada unwrap/expect: dengan `panic = "abort"` itu akan menutup aplikasi.

use crate::Db;
use keuangan_core::model::*;
use keuangan_core::{AppError, Store};
use std::sync::MutexGuard;
use tauri::State;

fn lock<'a>(state: &'a State<'_, Db>) -> Result<MutexGuard<'a, Store>, AppError> {
    state.0.lock().map_err(|_| AppError::internal("Penyimpanan sedang sibuk. Coba lagi."))
}

#[tauri::command]
pub async fn bootstrap(state: State<'_, Db>) -> Result<Bootstrap, AppError> {
    lock(&state)?.bootstrap()
}

#[tauri::command]
pub async fn set_setting(state: State<'_, Db>, input: SetSetting) -> Result<Settings, AppError> {
    lock(&state)?.set_setting(input)
}

#[tauri::command]
pub async fn set_ratio(state: State<'_, Db>, input: RatioInput) -> Result<Settings, AppError> {
    lock(&state)?.set_ratio(input)
}

#[tauri::command]
pub async fn add_transaction(state: State<'_, Db>, input: TxInput) -> Result<TxResult, AppError> {
    lock(&state)?.add_transaction(input)
}

#[tauri::command]
pub async fn update_transaction(state: State<'_, Db>, input: TxUpdate) -> Result<TxResult, AppError> {
    lock(&state)?.update_transaction(input)
}

#[tauri::command]
pub async fn delete_transaction(state: State<'_, Db>, input: IdInput) -> Result<OkOut, AppError> {
    lock(&state)?.delete_transaction(input)
}

#[tauri::command]
pub async fn list_transactions(state: State<'_, Db>, input: TxFilter) -> Result<TxPage, AppError> {
    lock(&state)?.list_transactions(input)
}

#[tauri::command]
pub async fn get_tx_photo(state: State<'_, Db>, input: IdInput) -> Result<TxPhoto, AppError> {
    lock(&state)?.get_tx_photo(input)
}

#[tauri::command]
pub async fn get_home(state: State<'_, Db>, input: MonthInput) -> Result<Home, AppError> {
    lock(&state)?.get_home(input)
}

#[tauri::command]
pub async fn get_report(state: State<'_, Db>, input: ReportInput) -> Result<Report, AppError> {
    lock(&state)?.get_report(input)
}

#[tauri::command]
pub async fn export_excel(state: State<'_, Db>, input: ExcelRange) -> Result<ExcelOut, AppError> {
    lock(&state)?.export_excel(input)
}

#[tauri::command]
pub async fn list_accounts(state: State<'_, Db>) -> Result<Vec<Account>, AppError> {
    lock(&state)?.list_accounts()
}

#[tauri::command]
pub async fn add_account(state: State<'_, Db>, input: AccountInput) -> Result<Vec<Account>, AppError> {
    lock(&state)?.add_account(input)
}

#[tauri::command]
pub async fn update_account(state: State<'_, Db>, input: AccountUpdate) -> Result<Vec<Account>, AppError> {
    lock(&state)?.update_account(input)
}

#[tauri::command]
pub async fn archive_account(state: State<'_, Db>, input: IdInput) -> Result<Vec<Account>, AppError> {
    lock(&state)?.archive_account(input)
}

#[tauri::command]
pub async fn list_categories(state: State<'_, Db>) -> Result<Vec<Category>, AppError> {
    lock(&state)?.list_categories()
}

#[tauri::command]
pub async fn add_category(state: State<'_, Db>, input: CategoryInput) -> Result<Vec<Category>, AppError> {
    lock(&state)?.add_category(input)
}

#[tauri::command]
pub async fn remove_category(state: State<'_, Db>, input: IdInput) -> Result<Vec<Category>, AppError> {
    lock(&state)?.remove_category(input)
}

#[tauri::command]
pub async fn list_transfers(state: State<'_, Db>) -> Result<Vec<Transfer>, AppError> {
    lock(&state)?.list_transfers()
}

#[tauri::command]
pub async fn add_transfer(state: State<'_, Db>, input: TransferInput) -> Result<Vec<Transfer>, AppError> {
    lock(&state)?.add_transfer(input)
}

#[tauri::command]
pub async fn delete_transfer(state: State<'_, Db>, input: IdInput) -> Result<Vec<Transfer>, AppError> {
    lock(&state)?.delete_transfer(input)
}

#[tauri::command]
pub async fn list_recurring(state: State<'_, Db>) -> Result<Vec<Recurring>, AppError> {
    lock(&state)?.list_recurring()
}

#[tauri::command]
pub async fn add_recurring(state: State<'_, Db>, input: RecurringInput) -> Result<Vec<Recurring>, AppError> {
    lock(&state)?.add_recurring(input)
}

#[tauri::command]
pub async fn remove_recurring(state: State<'_, Db>, input: IdInput) -> Result<Vec<Recurring>, AppError> {
    lock(&state)?.remove_recurring(input)
}

#[tauri::command]
pub async fn run_recurring(state: State<'_, Db>, input: IdInput) -> Result<Vec<Recurring>, AppError> {
    lock(&state)?.run_recurring(input)
}

#[tauri::command]
pub async fn skip_recurring(state: State<'_, Db>, input: IdInput) -> Result<Vec<Recurring>, AppError> {
    lock(&state)?.skip_recurring(input)
}

#[tauri::command]
pub async fn list_goals(state: State<'_, Db>) -> Result<Vec<Goal>, AppError> {
    lock(&state)?.list_goals()
}

#[tauri::command]
pub async fn add_goal(state: State<'_, Db>, input: GoalInput) -> Result<Vec<Goal>, AppError> {
    lock(&state)?.add_goal(input)
}

#[tauri::command]
pub async fn update_goal(state: State<'_, Db>, input: GoalUpdate) -> Result<Vec<Goal>, AppError> {
    lock(&state)?.update_goal(input)
}

#[tauri::command]
pub async fn remove_goal(state: State<'_, Db>, input: GoalRemove) -> Result<Vec<Goal>, AppError> {
    lock(&state)?.remove_goal(input)
}

#[tauri::command]
pub async fn list_contributions(state: State<'_, Db>, input: GoalIdInput) -> Result<Vec<Contribution>, AppError> {
    lock(&state)?.list_contributions(input)
}

#[tauri::command]
pub async fn add_contribution(state: State<'_, Db>, input: ContribInput) -> Result<Vec<Goal>, AppError> {
    lock(&state)?.add_contribution(input)
}

#[tauri::command]
pub async fn delete_contribution(state: State<'_, Db>, input: IdInput) -> Result<Vec<Goal>, AppError> {
    lock(&state)?.delete_contribution(input)
}

#[tauri::command]
pub async fn list_bills(state: State<'_, Db>) -> Result<Vec<Bill>, AppError> {
    lock(&state)?.list_bills()
}

#[tauri::command]
pub async fn add_bill(state: State<'_, Db>, input: BillInput) -> Result<Vec<Bill>, AppError> {
    lock(&state)?.add_bill(input)
}

#[tauri::command]
pub async fn update_bill(state: State<'_, Db>, input: BillUpdate) -> Result<Vec<Bill>, AppError> {
    lock(&state)?.update_bill(input)
}

#[tauri::command]
pub async fn remove_bill(state: State<'_, Db>, input: IdInput) -> Result<Vec<Bill>, AppError> {
    lock(&state)?.remove_bill(input)
}

#[tauri::command]
pub async fn set_bill_paid(state: State<'_, Db>, input: BillPaid) -> Result<Vec<Bill>, AppError> {
    lock(&state)?.set_bill_paid(input)
}

#[tauri::command]
pub async fn set_pin(state: State<'_, Db>, input: PinSet) -> Result<OkOut, AppError> {
    lock(&state)?.set_pin(input)
}

#[tauri::command]
pub async fn verify_pin(state: State<'_, Db>, input: PinCheck) -> Result<PinResult, AppError> {
    lock(&state)?.verify_pin(input)
}

#[tauri::command]
pub async fn clear_pin(state: State<'_, Db>, input: PinCheck) -> Result<OkOut, AppError> {
    lock(&state)?.clear_pin(input)
}

#[tauri::command]
pub async fn export_backup(state: State<'_, Db>, input: ExportInput) -> Result<ExportOut, AppError> {
    lock(&state)?.export_backup(input)
}

#[tauri::command]
pub async fn mark_backup_done(state: State<'_, Db>) -> Result<BackupDone, AppError> {
    lock(&state)?.mark_backup_done()
}

#[tauri::command]
pub async fn validate_backup(state: State<'_, Db>, input: BackupIn) -> Result<BackupSummary, AppError> {
    lock(&state)?.validate_backup(input)
}

#[tauri::command]
pub async fn import_backup(state: State<'_, Db>, input: BackupIn) -> Result<BackupSummary, AppError> {
    lock(&state)?.import_backup(input)
}

#[tauri::command]
pub async fn reset_data(state: State<'_, Db>, input: ResetInput) -> Result<Bootstrap, AppError> {
    lock(&state)?.reset_data(input)
}
