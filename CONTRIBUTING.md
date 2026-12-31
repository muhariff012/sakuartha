# Contributing to SakuArtha

Thank you for wanting to help. SakuArtha is a fully offline personal finance tracker: no account, no internet, no analytics. No contribution may violate that principle.

## Ground rules

- **No network**: do not add API calls, analytics, ads, or dependencies that contact a server. The only Android permission allowed is opt-in notifications.
- **User data belongs to the user**: do not change the backup format without a safe migration for older backups.
- **Language**: documentation is in English; the interface supports Bahasa Indonesia (default) and English (Settings → Appearance → Language). New user-facing strings should be added to both languages where the screen is already translated.
- **Tests**: data-logic changes must come with tests in the Rust core; run these before sending a PR:

```bash
npm ci --ignore-scripts
npm run build
npm run test:receipt
cargo test --manifest-path src-tauri/Cargo.toml -p keuangan-core
```

## Workflow

1. Open an issue first for large changes so the direction can be agreed.
2. Fork, create a branch, do the work, make sure the tests are green.
3. Send a pull request explaining the change and how to test it.

Do not report security vulnerabilities as public issues — use the **Security > Report a vulnerability** tab.
