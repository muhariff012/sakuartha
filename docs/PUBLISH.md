# From code to an APK anyone can use (via GitHub)

Every step can be done **from the browser**, with no git or terminal (except one command to create the signing key).

## Using the ZIP packages
GitHub does **not** extract a ZIP uploaded through the web. Extract it on your computer first, then drag in **its contents** (see step 1). Two packages are provided, each under the 100-file limit: `sakuartha-semua-rapi-1-dari-2-siap-unduh.zip` and `sakuartha-semua-rapi-2-dari-2-siap-unduh.zip`. Extract both (into the same folder or separate ones), then upload the contents of each one in turn.

## 0. Check the project folder first
Before uploading, make sure these exist: `src/`, `src-tauri/` (with `core/`), `scripts/`, `.github/workflows/`, `package.json`, `package-lock.json`, `index.html`, `vite.config.js`, `README.md`. **If `src/` or `.github/` is missing, do not upload yet.** Never include `node_modules`, `dist`, or `target`.

## 1. Create the repository and upload (drag and drop)
1. github.com > **New repository**. Name it `sakuartha`, choose **Private** first. Do **not** tick README/.gitignore/license. **Create**.
2. On the repo page: **uploading an existing file**. Drag in the **contents** of the project folder (not the wrapping folder).
3. GitHub web limits: **100 files per upload**, 25 MB per file, empty folders are skipped. That is why the upload goes in **2 waves**: (a) `.github`, `scripts`, `docs`, and the root files; (b) `src`, `src-tauri`, `public`, and `test`. Write a commit message and click **Commit changes** for each wave.
4. **The `.github` folder often gets left out** (it is treated as hidden). Mac: press `Cmd+Shift+.` in Finder. Windows: show hidden items. If it still does not go through: **Add file > Create new file**, type the name `.github/workflows/ci.yml`, paste its contents, commit; repeat for each workflow.

## 2. Create the signing key (once, on your computer)
Android only installs signed APKs. This key is the app's identity.
```bash
keytool -genkeypair -v -keystore keuangan-release.jks -alias keuangan -keyalg RSA -keysize 4096 -validity 10000
```
**Back up the `.jks` file and its passwords somewhere safe, outside GitHub.** If they are lost, updates cannot be installed over the old version.

## 3. Install the secrets
Repo > **Settings > Environments > New environment**, name it **`release`**. Enable **Required reviewers** (yourself). Under **Environment secrets** add:

| Name | Value |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | the `.jks` file base64-encoded (macOS/Linux: `base64 -w0 keuangan-release.jks`; Windows PowerShell: `[Convert]::ToBase64String([IO.File]::ReadAllBytes("keuangan-release.jks"))`) |
| `ANDROID_KEYSTORE_PASSWORD` | keystore password |
| `ANDROID_KEY_ALIAS` | `keuangan` |
| `ANDROID_KEY_PASSWORD` | key password |

## 4. Build the APK
Tab **Actions > Android release > Run workflow**, enter the **version** (e.g. `0.1.0`). Approve when asked (reviewer). The first build takes about 20 to 40 minutes. The workflow builds, signs, **rejects any APK that requests permissions other than notifications** (only `POST_NOTIFICATIONS`, `RECEIVE_BOOT_COMPLETED`, and `WAKE_LOCK` are allowed; internet and everything else are rejected), creates `SHA256SUMS`, and then creates a **draft release**.

## 5. Publish for everyone
1. Repo > **Releases** > open the `v0.1.0` draft. Check the APK file and `SHA256SUMS`.
2. **Publish release**. The permanent address to share: `https://github.com/muhariff012/sakuartha/releases/latest`.
3. While the repo is Private, only people you invite can download. To let **everyone** download: see step 6.

## 6. Make the repo public (checklist)
- [x] **MIT** license (`LICENSE` is already in the repo).
- [x] App name, icon, and ID: SakuArtha (`app.sakuartha.offline`).
- [ ] Check there are no secrets in the repo (the keystore must never be there; `.gitignore` already rejects `*.jks`).
- [ ] **Settings > Code security**: enable *Private vulnerability reporting*, *Dependabot alerts*, *Secret scanning*.
- [ ] **Settings > Branches**: protect `main` (require pull requests and green CI).
- [ ] **Settings > General > Danger Zone > Change visibility > Public**.

Note: APK provenance attestation (`gh attestation verify`) is only available on public repos.

## 7. Updating the version
Change `version` in `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml` (pencil icon on the GitHub web), then repeat steps 4 and 5 with the **same key**. Users just install the new APK over the old one; their data stays.

## Building the Windows installer (.exe)
Actions > **Windows build** > Run workflow > enter the same version. The result is attached automatically to the same draft release as the APK. The installer is unsigned, so SmartScreen will warn (that is normal).

## Building the Linux packages (AppImage, .deb, .rpm)
Actions > **Linux build** > Run workflow > enter the same version. The result is attached automatically to the same draft release, as three x86_64 files plus `SHA256SUMS-linux`:

| File | Who it is for |
| --- | --- |
| `sakuartha-<version>-linux-x86_64.AppImage` | every x86_64 Linux distro, no installation (easiest to share) |
| `sakuartha-<version>-linux-x86_64.deb` | Ubuntu 22.04+/Debian 12+ and derivatives (Mint, Pop!_OS, etc.) |
| `sakuartha-<version>-linux-x86_64.rpm` | Fedora and other RPM families |

The packages are built on Ubuntu 22.04 so they run on older distros; do not raise the runner version in `linux-build.yml` without a compatibility reason. Like the other workflows, this one **refuses to overwrite an already published release** — it only adds assets to a draft. On a public repo, all three files also get build provenance attestation (`gh attestation verify <file> --repo muhariff012/sakuartha`).

### How users run it on Linux
**AppImage** (no installation): download, make it executable, run it.
```bash
chmod +x sakuartha-<version>-linux-x86_64.AppImage
./sakuartha-<version>-linux-x86_64.AppImage
```
If an FUSE error appears (`dlopen(): error loading libfuse.so.2`), install FUSE 2 once — Ubuntu 22.04/Debian 12: `sudo apt install libfuse2`; Ubuntu 24.04+: `sudo apt install libfuse2t64` — or run without FUSE: `./sakuartha-<version>-linux-x86_64.AppImage --appimage-extract-and-run`.

**.deb** (installed like a regular app, appears in the app menu):
```bash
sudo apt install ./sakuartha-<version>-linux-x86_64.deb
```
Use `apt install ./...` (not `dpkg -i`) so the system dependencies (WebKitGTK 4.1, GTK 3) are installed automatically.

**.rpm**:
```bash
sudo dnf install ./sakuartha-<version>-linux-x86_64.rpm
```

Updating on Linux is just installing the new file over the old one (AppImage: replace the file); data stays because it lives in the user's data folder, not inside the package.

## Common problems
| Symptom | Cause and fix |
| --- | --- |
| Red build | Open the run > the red step > copy the log; usually an SDK/NDK version or one missing file |
| "App not installed" | different signature from the installed version, or a lower version; remove the old version first (its data goes too, back up first) |
| Play Protect warns | normal for APKs outside the Play Store; choose Install anyway |
| Fails on an old phone | 32-bit phones are not supported (arm64 only) |
| AppImage will not run | not `chmod +x` yet, or FUSE 2 is not installed (see the Linux section above); the architecture must be x86_64 |
| .deb dependency failure | install with `sudo apt install ./file.deb`, not `dpkg -i`; needs Ubuntu 22.04+/Debian 12+ (WebKitGTK 4.1) |
