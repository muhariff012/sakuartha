# SakuArtha

<p align="center"><img src="docs/logo.png" alt="SakuArtha logo: a gold coin peeking out of a pocket" width="128" /></p>

**SakuArtha** — from *saku* (pocket/wallet) and *artha* (wealth): wealth kept safely in your own pocket. A sibling of KalaArtha.

A personal finance tracker for **Android, Windows, and Linux** that **works offline**. Record income and expenses, scan shopping receipts, watch your remaining 50/30/20 quotas, and manage wallets, savings goals, and bills — all financial data stays on your device and is never sent anywhere. No account, no ads, no analytics. The only network use is optional: if you switch the display currency to US Dollar (USD) in Settings, the app first asks you to go online and fetches the USD/IDR rate (Frankfurter/ECB, falling back to ExchangeRate-API) — no financial data is sent. Notifications are only requested if you turn reminders on yourself in Settings (off by default).

## Screenshots

**Android/mobile** layout (bottom navigation, one column):

| Home & 50/30/20 quotas | Receipt scan: review & edit first | Savings calendar |
|---|---|---|
| ![Mobile home](docs/screenshot/02-beranda.png) | ![Editable receipt scan result](docs/screenshot/scan-struk-form.png) | ![Savings calendar](docs/screenshot/kalender-tabungan.png) |

| Insights: spending rhythm line chart (green income, red expenses, gradient fill) |
|---|
| ![Insights report with green and red line chart](docs/screenshot/05-laporan.png) |

**Desktop/Linux** layout (sidebar, two columns, wide window):

![Desktop home](docs/screenshot/beranda-desktop.png)

Screenshots are taken from the running app with sample data.

## Download

> **The first release is being prepared.** Downloads will appear on the Releases page once the first release is published through GitHub Actions (see [`docs/PUBLISH.md`](docs/PUBLISH.md)).

- Android (APK): `https://github.com/muhariff012/sakuartha/releases/latest` → download `sakuartha-<version>-arm64.apk`
- Windows (installer): the same Releases page → download `sakuartha-<version>-windows-x64-setup.exe`
- Linux: the same Releases page → download `sakuartha-<version>-linux-x86_64.AppImage` (portable) or `.deb`/`.rpm`
- Verify file authenticity with the `SHA256SUMS` file included in every release.

## Features

- **Record** income and expenses (Needs or Wants) from one button; the remaining quota shows while you choose, with a warning if a wallet balance would go negative.
- **Offline receipt scanning**: photograph or pick a receipt image, the app reads it on-device (local OCR, the image is never sent anywhere), then shows the store, date, total, and items in a form you **can review and edit first** before saving it as a transaction. The receipt photo is kept as **proof** on the transaction (downscaled, can be unchecked, viewed/deleted from the transaction detail, and included in backups). If reading fails, the manual form still appears.
- **50/30/20 quotas**: Needs, Wants, and Savings limits are calculated from that month's income; the ratio can be changed (must total 100%). The Savings quota fills from goal deposits, and deposits reduce the source wallet balance.
- **Home** with net cash flow, all wallet balances, and reminders (bills/quota/backup); **History** (search, filter, edit, delete with Undo); **Insights/Reports** weekly/monthly/yearly (week/month/year navigation; summary, charts, and Excel .xlsx download follow the selected period) and **History** with this week/month/year filters.
- **Wallets** (Cash, Bank, E-Wallet; hidden ones can be shown again), savings **Goals** with deposits and a **savings calendar** (deposit dates & deadlines marked, tap a date to view/add a deposit), monthly **Bills** — marking one paid also records the expense — and a regular plus emergency-fund **Calculator**.
- **Optional local notifications** (off by default): bill due dates, nearly-full quotas, and periodic backup reminders, without internet. Notification permission is only requested when you turn it on in Settings; reminders also always show on Home.
- **Concept help** inside the app explains quotas, Needs vs Wants, savings/goals, and backup/PIN.
- **Transfers between wallets** (not income/expense, quotas unchanged), **recurring transactions** daily/weekly/monthly with confirmation before recording, **custom categories + per-category budgets**, and locally compressed transaction **photo attachments**.
- **Spending rhythm line chart** in Insights/Reports: income as a green line and expenses as a red line, each with a soft gradient fill underneath, plus an animated **savings chicken** and a tidy **Excel download** (.xlsx) with Summary, Transactions, and Per Month sheets.
- **Back up and restore** to your own JSON file, optionally **password-encrypted** (older unencrypted backups can still be restored), including an on-device emergency backup, with checks before any data changes.
- **Different layout per device**: Android/mobile uses one-column bottom navigation; desktop/Linux uses a sidebar and two columns (Ctrl+K shortcut to Record). Screen transitions animate smoothly and respect the reduce-motion setting.
- **Profile**: change your profile photo (camera/gallery, compressed locally, included in backups), name (the Home greeting follows), and **financial motivation / vision & mission** shown on Profile and briefly on Home.
- **Reset data** in Settings with a two-stage warning: offered a backup and Excel report download first, then an understanding confirmation (checkbox + type RESET) before all data is deleted and the app returns to the start screen (theme and language are kept).
- Optional **PIN lock** (4–6 digits, retry backoff), Light/Dark/follow-system themes.
- **Display currency**: **Rupiah (IDR)** or **US Dollar (USD)** in Settings → General → Currency. Data and amount entry stay in Rupiah; USD is a converted display. Choosing USD or refreshing the rate shows an alert and requires going online once to fetch an accurate USD/IDR rate (Frankfurter/ECB, falling back to ExchangeRate-API; no financial data is sent). After converting you can go offline using the last rate (shown with its source and date), and switching back to Rupiah also works offline.
- **Language**: **Bahasa Indonesia** (default) or **English**, switchable in Settings → Appearance → Language. Settings, the main menu, and date/number formats follow your choice; amounts are stored in Rupiah (IDR); the display currency can be Rupiah or US Dollar (USD, converted with an online-fetched rate). The choice is stored on-device and included in backups.

## Quick start

1. Open the app, follow the 50/30/20 concept introduction, enter your name, wallets and starting balances, then set the quota ratio (default 50/30/20).
2. Record your first income with the **Record** button so this month's quotas are calculated.
3. For every expense, tap **Record**, enter the amount, choose **Needs** or **Wants**, then **Save**.
4. Create savings goals and bills in **Plan**; goal deposits reduce the source wallet and fill the Savings quota. Expenses can also be recorded via **Scan receipt** on Home.
5. Periodically make a backup in **More > Back up and restore** and keep the file somewhere safe. There is no cloud sync: the backup file is the only copy of your data.

## Install on your phone (once a release is available)

For **64-bit ARM** Android phones only (almost all phones since 2017), Android 7.0 and up.

1. Download the APK from the Releases page above to your phone.
2. When asked, allow **Install unknown apps** for the app you used to download it (Chrome/Files).
3. Tap the APK file, then **Install**. If Play Protect warns, choose **Install anyway** (this app is not on the Play Store yet).
4. Check: App info > Permissions — notifications must show as not allowed as long as you have not turned reminders on in Settings.

Verify the APK's authenticity (recommended):

```bash
sha256sum -c SHA256SUMS                                  # match the checksum
gh attestation verify sakuartha-*-arm64.apk --repo muhariff012/sakuartha   # build provenance
```

### Windows (.exe)

Download the installer from the Releases page and run it. The installer is **unsigned**, so Windows SmartScreen will warn: choose **More info > Run anyway**. Verify the checksum with `SHA256SUMS-windows` (PowerShell: `Get-FileHash <file>`). On desktop the layout uses a sidebar and two columns.

### Linux (AppImage / .deb / .rpm)

Download from the Releases page. AppImage: `chmod +x sakuartha-<version>-linux-x86_64.AppImage` then run it (needs FUSE2; if unavailable, run with `--appimage-extract-and-run`). Debian/Ubuntu: `sudo apt install ./sakuartha-<version>-linux-x86_64.deb`. Fedora: `sudo dnf install ./sakuartha-<version>-linux-x86_64.rpm`.

## Privacy and security

| Topic | Reality |
| --- | --- |
| Android permissions | Internet only to fetch the USD/IDR rate when you choose the USD display or refresh the rate; no location, contacts, or storage. Camera only through the system photo picker when you scan a receipt (no camera permission). **Notifications**: permission is only requested if you turn reminders on in Settings; off by default. The manifest also contains `RECEIVE_BOOT_COMPLETED` and `WAKE_LOCK` (normal permissions, no prompt) so scheduled reminders recover after a phone restart |
| Network | None; no analytics, ads, or account |
| Data | SQLite database in the app's private storage |
| Google auto-backup | Disabled (`allowBackup=false`); backups only through files you save yourself |
| Screen | Screenshots and the recent-apps preview are blocked in release builds |
| Backup files | Checked (format, row counts, SHA-256 checksum) before anything changes; the PIN is not included in backups |
| PIN | Stored as a salted PBKDF2 hash, wrong attempts get increasing delays |

**Limitations you should know:** the PIN only holds back people around you, it is **not encryption**; a rooted or forensically accessed phone can read the database. A JSON backup file is **not encrypted** unless you enable password encryption — anyone holding the file can read it, so keep it somewhere safe. No cloud account means **no sync**: data is lost if the app is deleted or the phone breaks, so back up regularly.

## Build it yourself

Prerequisites: Node 22, Rust stable, JDK 21, Android SDK + NDK. Easiest: let GitHub Actions build it (see [`docs/PUBLISH.md`](docs/PUBLISH.md)).

```bash
npm ci --ignore-scripts
npm run build                                   # frontend
cargo test --manifest-path src-tauri/Cargo.toml -p keuangan-core   # data core tests (real SQLite)
npm run tauri android init && python3 scripts/harden-android.py
npm run tauri android build -- --apk --target aarch64
```

## Structure

```
src/            Svelte frontend (pure CSS, locally embedded font and icons)
src-tauri/      Tauri v2 app
  core/         all data logic (SQLite), no Tauri and no network
scripts/        Android hardening, permission/APK checker, keystore maker
docs/           publishing guide and README screenshots
```

## Known gaps

Honestly, this is what is not there / not finished yet:

- **The first release is being prepared**: the Releases page will fill in once the first build is published.
- **The `e2e/` folder is not included in this source package**, even though `npm run e2e` and the publishing guide mention it. The Rust core tests and the frontend build pass, but UI end-to-end tests cannot be run from this package.
- **Unencrypted backups** remain available as an option; enable password encryption if the file is stored where others can reach it. A forgotten password means an encrypted backup cannot be restored.
- **Receipt scanning** reads clear printed receipts best; faded/creased receipts can be misread — which is why the result can always be reviewed and edited before saving. The local OCR engine adds about 12 MB to the app size.
- **Notifications** are delivered when the app is opened/focused and through the system if permission is granted; exact scheduling while the app stays closed for a long time is not guaranteed on every phone.
- No cross-device sync yet. Display currency is Rupiah or US Dollar (USD conversion only; data and amount entry stay in Rupiah, and choosing USD requires going online once to fetch an accurate rate). The interface language can be Bahasa Indonesia or English (Settings → Appearance → Language); some deeper screens are still being translated.

## Reporting security issues

Use the **Security > Report a vulnerability** tab in this repository (private report). Do not open a public issue containing vulnerability details.

## License

This project is licensed under **MIT** (see the `LICENSE` file). Third-party components: the **Inter** font (SIL OFL 1.1) and **Lucide** icons (ISC); their license files are included in the repository.
