mod commands;

use keuangan_core::Store;
use std::sync::Mutex;
use tauri::Manager;

/// Satu koneksi SQLite untuk seluruh aplikasi: perintah singkat, tidak ada kerja latar belakang.
pub struct Db(pub Mutex<Store>);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            // Penyimpanan privat aplikasi: tanpa izin storage, terisolasi per aplikasi oleh Android.
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            app.manage(Db(Mutex::new(Store::open(&dir.join("keuangan.db"))?)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            commands::set_setting,
            commands::set_ratio,
            commands::add_transaction,
            commands::update_transaction,
            commands::delete_transaction,
            commands::list_transactions,
            commands::get_tx_photo,
            commands::get_home,
            commands::get_report,
            commands::export_excel,
            commands::list_accounts,
            commands::add_account,
            commands::update_account,
            commands::archive_account,
            commands::list_categories,
            commands::add_category,
            commands::remove_category,
            commands::list_transfers,
            commands::add_transfer,
            commands::delete_transfer,
            commands::list_recurring,
            commands::add_recurring,
            commands::remove_recurring,
            commands::run_recurring,
            commands::skip_recurring,
            commands::list_goals,
            commands::add_goal,
            commands::update_goal,
            commands::remove_goal,
            commands::list_contributions,
            commands::add_contribution,
            commands::delete_contribution,
            commands::list_bills,
            commands::add_bill,
            commands::update_bill,
            commands::remove_bill,
            commands::set_bill_paid,
            commands::set_pin,
            commands::verify_pin,
            commands::clear_pin,
            commands::export_backup,
            commands::mark_backup_done,
            commands::validate_backup,
            commands::import_backup,
            commands::reset_data
        ])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan aplikasi");
}
