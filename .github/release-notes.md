SakuArtha v0.1.3

A simple, clear personal finance tracker for Android, Windows, and Linux. Your data stays on your device: no account, no ads, no analytics, and no dummy data — the app starts clean.

What's new
- Version bumped to 0.1.3 because the v0.1.2 GitHub Release already exists, so the automatic Release workflow can publish this build without overwriting it.
- Rust dependency security updates: `zvariant` 5.15.2, `tiny_http` 0.12.2, and `zbus` 5.19.2 / 6.11.1, so the cargo-deny dependency audit passes.
- Display currency: Rupiah (IDR) or US Dollar (USD). Choosing USD shows an alert and requires going online once to fetch an accurate USD/IDR rate; after converting you can go offline with the last rate, and switching back to Rupiah also works offline. Data and amount entry stay in Rupiah.
- English language completed for Settings, the main menu, and the More menu, with English README, SECURITY, CONTRIBUTING, CODE_OF_CONDUCT, and MIT LICENSE.
- Spending rhythm line chart: green income line and red expense line, each with a gradient fill.
- Simpler, more attractive layout, and the installed app icon is now exactly the same logo as inside the app on every Android density.
- Smaller Rust release build (opt-level z, LTO, stripped, no debug info).

Downloads
- Android: `sakuartha-0.1.3-arm64.apk` (signed)
- Windows: `sakuartha-0.1.3-windows-x64-setup.exe` (unsigned; SmartScreen may warn, choose More info then Run anyway)
- Linux: `sakuartha-0.1.3-linux-x86_64.AppImage`, `sakuartha-0.1.3-linux-x86_64.deb`, and `sakuartha-0.1.3-linux-x86_64.rpm`
- `SHA256SUMS` to verify your download.

Privacy: financial data never leaves your device. Internet is used only when you choose the USD display or refresh the exchange rate, and only to fetch the public USD/IDR rate.
