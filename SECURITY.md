# Security Policy

SakuArtha stores personal finance data entirely on the user's device, with no server. The security of that data is this project's top priority.

## Supported versions

| Version | Supported |
| --- | --- |
| Latest release | Yes |
| Older releases | No — please update to the latest release first |

## Reporting a vulnerability

Use the **Security > Report a vulnerability** tab in this repository (private report). Do not open a public issue containing vulnerability details. Include reproduction steps and the impact; we will respond and fix it before announcing anything.

## Security model in brief

- Internet permission is used only to fetch the USD/IDR exchange rate when the user chooses the USD display currency or refreshes the rate (after an in-app alert); no financial data is sent. Notifications are only requested if the user turns reminders on (off by default).
- SQLite database in the app's private storage; Google auto-backup is disabled (`allowBackup=false`).
- The PIN is stored as a salted PBKDF2 hash with attempt backoff; the PIN is not included in backup files.
- Backup files are checked (format, size limits, checksum) before data changes; only known settings may be restored, so a crafted backup cannot inject a PIN or unknown settings.
- Receipt scanning (OCR) runs locally on the device; images are never sent anywhere.
- Release APKs are signed with the owner's key and pass an automated permission gate in CI (only notification permissions allowed, no excess exported components, not debuggable, size limit); a SHA-256 checksum and build provenance attestation are included with every release.
- The Android manifest is hardened at build time: the `INTERNET` permission is removed, Android TV support is removed, cleartext traffic is refused in release builds, the FileProvider is narrowed to a shared cache folder, `ProfileInstallReceiver` is closed (`exported=false`), and release builds set `FLAG_SECURE` so screenshots and the recent-apps preview are blocked.

## Known limitations

The PIN is an interface gate, not database encryption; a rooted or forensically accessed device can read the database. A JSON backup file is not encrypted unless password encryption is enabled when creating it — keep backup files somewhere safe, and note that a forgotten backup password cannot be recovered. Because there is no cloud account there is no sync: deleting the app or losing the device loses the data unless a backup file was saved elsewhere.
