use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------- transaksi ----------
#[derive(Debug, Clone, Deserialize)]
pub struct TxInput {
    pub account_id: i64,
    pub kind: String,
    #[serde(default)] pub name: Option<String>,
    pub amount: i64,
    pub source: String,
    #[serde(default)] pub bucket: Option<String>,
    pub occurred_on: String,
    #[serde(default)] pub category_id: Option<i64>,
    /// Foto struk data URI (jpeg/png). Pada ubah: Some = ganti, None = pertahankan,
    /// kecuali clear_photo = true (hapus; menang atas photo bila keduanya terkirim).
    #[serde(default)] pub photo: Option<String>,
    #[serde(default)] pub clear_photo: bool,
}
#[derive(Debug, Clone, Deserialize)]
pub struct TxUpdate { pub id: i64, #[serde(flatten)] pub fields: TxInput }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Tx {
    pub id: i64, pub account_id: i64, pub account_name: String, pub kind: String, pub name: String, pub amount: i64,
    pub source: String, pub bucket: Option<String>, pub occurred_on: String, pub created_at: i64,
    pub category_id: Option<i64>, pub category_name: Option<String>, pub has_photo: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct TxPhoto { pub photo: Option<String> }
#[derive(Debug, Clone, Serialize)]
pub struct TxResult { pub transaction: Tx, pub quota: Option<QuotaStatus> }
#[derive(Debug, Clone, Serialize)]
pub struct QuotaStatus { pub bucket: String, pub limit: i64, pub used: i64, pub pct: i64, pub state: String }
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Cursor { pub occurred_on: String, pub id: i64 }

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TxFilter {
    #[serde(default)] pub from: Option<String>,   // inklusif
    #[serde(default)] pub to: Option<String>,     // eksklusif
    #[serde(default)] pub kind: Option<String>,
    #[serde(default)] pub bucket: Option<String>,
    #[serde(default)] pub q: Option<String>,
    #[serde(default)] pub cursor: Option<Cursor>,
    #[serde(default)] pub limit: Option<i64>,
    #[serde(default)] pub account_id: Option<i64>,
    #[serde(default)] pub category_id: Option<i64>,
    #[serde(default)] pub month: Option<String>,  // 'YYYY-MM'
}
#[derive(Debug, Clone, Serialize)]
pub struct Totals { pub income: i64, pub expense: i64, pub count: i64 }
#[derive(Debug, Clone, Serialize)]
pub struct TxPage { pub items: Vec<Tx>, pub next_cursor: Option<Cursor>, pub totals: Option<Totals> }
#[derive(Debug, Clone, Deserialize)]
pub struct IdInput { pub id: i64, #[serde(default)] pub restore: bool }

// ---------- ringkasan & laporan ----------
#[derive(Debug, Clone, Deserialize)]
pub struct MonthInput { pub month: String, #[serde(default)] pub today: Option<String> }
#[derive(Debug, Clone, Serialize)]
pub struct Quota { pub limit: i64, pub used: i64, pub left: i64, pub pct: i64, pub state: String, pub achieved: bool }
#[derive(Debug, Clone, Serialize)]
pub struct Quotas { pub income_base: i64, pub need: Quota, pub want: Quota, pub save: Quota }
#[derive(Debug, Clone, Serialize)]
pub struct Home {
    pub month: String, pub income: i64, pub expense: i64, pub net: i64, pub tx_count: i64, pub total_balance: i64,
    pub saved_this_month: i64, pub quotas: Option<Quotas>, pub recent: Vec<Tx>, pub notices: Vec<Notice>,
}
/// Pengingat yang layak tampil (banner Beranda selalu; notifikasi sistem hanya bila opt-in).
/// key = identitas kejadian untuk deduplikasi (sekali per kejadian/hari).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Notice { pub key: String, pub kind: String, pub title: String, pub body: String, pub path: String }
#[derive(Debug, Clone, Deserialize)]
pub struct ReportInput { pub period: String, pub reference: String }
#[derive(Debug, Clone, Serialize)]
pub struct Point { pub key: String, pub label: String, pub income: i64, pub expense: i64 }
#[derive(Debug, Clone, Serialize)]
pub struct SourceRow { pub source: String, pub income: i64, pub expense: i64, pub count: i64 }
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub period: String, pub reference: String, pub income: i64, pub expense: i64, pub net: i64,
    pub series: Vec<Point>, pub by_source: Vec<SourceRow>,
}
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ExcelRange { #[serde(default)] pub from: Option<String>, #[serde(default)] pub to: Option<String> }
#[derive(Debug, Clone, Serialize)]
pub struct ExcelOut { pub base64: String, pub rows: i64 }

// ---------- akun ----------
#[derive(Debug, Clone, Serialize)]
pub struct Account { pub id: i64, pub name: String, pub kind: String, pub currency: String, pub opening_balance: i64, pub balance: i64, pub is_archived: bool }
#[derive(Debug, Clone, Deserialize)]
pub struct AccountInput { pub name: String, pub kind: String, #[serde(default)] pub opening_balance: i64 }
#[derive(Debug, Clone, Deserialize)]
pub struct AccountUpdate { pub id: i64, pub name: String, pub kind: String, #[serde(default)] pub opening_balance: i64 }

// ---------- kategori, transfer, berulang (v3) ----------
/// spent_month = total pengeluaran berkategori ini pada bulan berjalan (menurut jam penyimpanan);
/// pct = spent_month terhadap budget_monthly (anggaran 0 + ada pengeluaran = 100).
#[derive(Debug, Clone, Serialize)]
pub struct Category { pub id: i64, pub name: String, pub budget_monthly: i64, pub spent_month: i64, pub pct: i64 }
#[derive(Debug, Clone, Deserialize)]
pub struct CategoryInput { pub name: String, #[serde(default)] pub budget_monthly: i64 }

/// Transfer antar-dompet: mengubah saldo kedua dompet, bukan pemasukan/pengeluaran.
#[derive(Debug, Clone, Serialize)]
pub struct Transfer {
    pub id: i64, pub from_account_id: i64, pub from_name: String, pub to_account_id: i64, pub to_name: String,
    pub amount: i64, pub occurred_on: String, pub note: Option<String>,
}
#[derive(Debug, Clone, Deserialize)]
pub struct TransferInput {
    pub from_account_id: i64, pub to_account_id: i64, pub amount: i64, pub occurred_on: String,
    #[serde(default)] pub note: Option<String>,
}

/// due = aktif dan next_on sudah tiba/lewat (menurut jam penyimpanan).
#[derive(Debug, Clone, Serialize)]
pub struct Recurring {
    pub id: i64, pub name: String, pub kind: String, pub amount: i64, pub source: String,
    pub bucket: Option<String>, pub category_id: Option<i64>, pub account_id: i64, pub account_name: String,
    pub freq: String, pub next_on: String, pub is_active: bool, pub due: bool,
}
#[derive(Debug, Clone, Deserialize)]
pub struct RecurringInput {
    pub name: String, pub kind: String, pub amount: i64, pub source: String,
    #[serde(default)] pub bucket: Option<String>, #[serde(default)] pub category_id: Option<i64>,
    pub account_id: i64, pub freq: String, pub next_on: String,
}

// ---------- tujuan ----------
#[derive(Debug, Clone, Serialize)]
pub struct Goal { pub id: i64, pub name: String, pub target_amount: i64, pub target_date: Option<String>, pub saved: i64, pub pct: i64 }
#[derive(Debug, Clone, Deserialize)]
pub struct GoalInput { pub name: String, pub target_amount: i64, #[serde(default)] pub target_date: Option<String> }
#[derive(Debug, Clone, Deserialize)]
pub struct GoalUpdate { pub id: i64, pub name: String, pub target_amount: i64, #[serde(default)] pub target_date: Option<String> }
#[derive(Debug, Clone, Deserialize)]
pub struct GoalRemove { pub id: i64, pub mode: String }   // delete | archive
#[derive(Debug, Clone, Deserialize)]
/// goal_id 0 = semua tujuan (untuk kalender tabungan); month 'YYYY-MM' membatasi tanggal setoran.
pub struct GoalIdInput { pub goal_id: i64, #[serde(default)] pub month: Option<String> }
#[derive(Debug, Clone, Deserialize)]
/// account_id = dompet sumber setoran baru (saldo dompet berkurang). None hanya untuk setoran lama
/// yang dikembalikan lewat Urungkan: tanpa dompet, saldo tidak berubah.
pub struct ContribInput { pub goal_id: i64, pub amount: i64, pub contributed_on: String, #[serde(default)] pub note: Option<String>, #[serde(default)] pub account_id: Option<i64> }
#[derive(Debug, Clone, Serialize)]
pub struct Contribution { pub id: i64, pub goal_id: i64, pub goal_name: String, pub amount: i64, pub contributed_on: String, pub note: Option<String>, pub created_at: i64, pub account_id: Option<i64>, pub account_name: Option<String> }

// ---------- tagihan ----------
#[derive(Debug, Clone, Serialize)]
pub struct Bill { pub id: i64, pub name: String, pub amount: i64, pub due_day: i64, pub last_paid_month: Option<String>, pub is_active: bool, pub paid_tx_id: Option<i64>, pub paid_account_id: Option<i64>, pub paid_on: Option<String> }
#[derive(Debug, Clone, Deserialize)]
pub struct BillInput { pub name: String, pub amount: i64, pub due_day: i64 }
#[derive(Debug, Clone, Deserialize)]
pub struct BillUpdate { pub id: i64, pub name: String, pub amount: i64, pub due_day: i64, #[serde(default)] pub is_active: Option<bool> }
#[derive(Debug, Clone, Deserialize)]
/// month Some = tandai lunas bulan itu; None = batalkan (pengeluaran terkait ikut dihapus).
/// record_expense = catat pengeluaran Kebutuhan dari account_id pada paid_on sebesar amount (atau nominal tagihan).
/// paid_tx_id = tautkan ulang pengeluaran yang sudah ada (Urungkan hapus tagihan), tanpa mencatat baru.
pub struct BillPaid {
    pub id: i64, #[serde(default)] pub month: Option<String>,
    #[serde(default)] pub record_expense: bool, #[serde(default)] pub account_id: Option<i64>,
    #[serde(default)] pub paid_on: Option<String>, #[serde(default)] pub amount: Option<i64>,
    #[serde(default)] pub paid_tx_id: Option<i64>,
}

// ---------- pengaturan, kunci, backup ----------
#[derive(Debug, Clone, Serialize)]
pub struct Settings {
    pub currency: String, pub locale: String, pub theme: String, pub ratio_need: i64, pub ratio_want: i64, pub ratio_save: i64,
    pub user_name: String, pub motto: String, pub notes: String, pub onboarding_done: bool, pub last_source: String,
    /// Foto profil data URL JPEG terkompres; kosong = belum ada (tampil inisial nama).
    pub profile_photo: String,
    pub last_account_id: Option<i64>, pub last_backup_at: Option<i64>,
    pub notify_enabled: bool, pub notify_backup_days: i64, pub notify_quota_pct: i64, pub notify_state: String,
    /// Kurs tampilan USD: Rupiah per 1 USD (0 = belum pernah diambil online), tanggal & sumbernya.
    pub fx_rate: f64, pub fx_updated_at: String, pub fx_source: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct LockInfo { pub enabled: bool, pub retry_after_ms: i64 }
#[derive(Debug, Clone, Serialize)]
pub struct Bootstrap { pub settings: Settings, pub accounts: Vec<Account>, pub archived_accounts: Vec<Account>, pub snapshots: Vec<SnapshotInfo>, pub lock: LockInfo }
#[derive(Debug, Clone, Serialize)]
pub struct SnapshotInfo { pub name: String, pub modified_ms: i64, pub size_bytes: i64 }
#[derive(Debug, Clone, Deserialize)]
pub struct SetSetting { pub key: String, pub value: String }
#[derive(Debug, Clone, Deserialize)]
pub struct RatioInput { pub need: i64, pub want: i64, pub save: i64 }
#[derive(Debug, Clone, Deserialize)]
/// backup_ack = pengguna menyatakan paham risiko lupa PIN tanpa cadangan (wajib bila belum pernah mencadangkan).
pub struct PinSet { pub pin: String, #[serde(default)] pub old_pin: Option<String>, #[serde(default)] pub backup_ack: bool }
#[derive(Debug, Clone, Deserialize)]
pub struct PinCheck { pub pin: String }
#[derive(Debug, Clone, Serialize)]
pub struct PinResult { pub ok: bool, pub retry_after_ms: i64 }
#[derive(Debug, Clone, Serialize)]
pub struct OkOut { pub ok: bool }
#[derive(Debug, Clone, Deserialize, Default)]
/// password non-kosong = cadangan terenkripsi (minimal 8 karakter); kosong/None = cadangan biasa.
pub struct ExportInput { #[serde(default)] pub password: Option<String> }
#[derive(Debug, Clone, Deserialize)]
/// snapshot Some = pulihkan cadangan darurat di HP ini (pre-restore/pre-migrate), json diabaikan.
/// password wajib untuk cadangan terenkripsi.
pub struct BackupIn {
    #[serde(default)] pub json: String, #[serde(default)] pub snapshot: Option<String>,
    #[serde(default)] pub password: Option<String>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ExportOut { pub json: String, pub counts: BTreeMap<String, i64> }
#[derive(Debug, Clone, Serialize)]
pub struct BackupSummary { pub counts: BTreeMap<String, i64>, pub schema_version: i64, pub exported_at: i64 }
#[derive(Debug, Clone, Serialize)]
pub struct BackupDone { pub last_backup_at: i64 }
#[derive(Debug, Clone, Deserialize)]
/// Reset data hanya jalan bila confirm persis "RESET" (konfirmasi kedua di antarmuka).
pub struct ResetInput { pub confirm: String }
