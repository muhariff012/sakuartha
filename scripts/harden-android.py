#!/usr/bin/env python3
"""Mengeraskan proyek Android hasil `tauri android init`. Idempoten. Dijalankan otomatis oleh workflow rilis.
 - izin INTERNET dipertahankan HANYA untuk mengambil kurs USD/IDR saat pengguna memilih tampilan USD/menyegarkan kurs; tanpa itu aplikasi offline
 - hapus dukungan Android TV; allowBackup="false"; rilis: cleartext ditolak + hanya CA sistem; FLAG_SECURE
 - persempit FileProvider (template membuka SELURUH penyimpanan eksternal dan cache)
 - tutup ProfileInstallReceiver bawaan Gradle (exported=false) agar hanya MainActivity yang terbuka"""
import re, shutil, sys
from pathlib import Path
ROOT = Path(__file__).resolve().parent.parent
A = ROOT / "src-tauri/gen/android/app/src"
MAIN = A / "main/AndroidManifest.xml"
if not MAIN.exists(): sys.exit("Manifest tidak ditemukan. Jalankan dulu: npm run tauri android init")
def write(p, t): p.parent.mkdir(parents=True, exist_ok=True); p.write_text(t)
m = MAIN.read_text()
if "android.permission.INTERNET" not in m:
    m = m.replace("<application\n", '    <uses-permission android:name="android.permission.INTERNET" />\n\n    <application\n', 1)
m = re.sub(r'[ \t]*<!-- AndroidTV support -->\n[ \t]*<uses-feature android:name="android\.software\.leanback"[^>]*/>\n\n?', "", m)
m = re.sub(r'[ \t]*<!-- AndroidTV support -->\n[ \t]*<category android:name="android\.intent\.category\.LEANBACK_LAUNCHER" />\n', "", m)
if "android:allowBackup" not in m: m = m.replace("<application\n", '<application\n        android:allowBackup="false"\n', 1)
if "xmlns:tools" not in m: m = m.replace('xmlns:android="http://schemas.android.com/apk/res/android"', 'xmlns:android="http://schemas.android.com/apk/res/android"\n    xmlns:tools="http://schemas.android.com/tools"', 1)
# Pustaka profileinstaller mendeklarasikan receiver ini exported="true"; tanpa
# tools:replace, manifest merger menolak / gerbang APK menghitungnya terbuka.
RECEIVER = '<receiver android:name="androidx.profileinstaller.ProfileInstallReceiver" android:exported="false" tools:replace="android:exported" tools:node="merge" />'
if "ProfileInstallReceiver" not in m:
    m = m.replace("</application>", f"        {RECEIVER}\n    </application>", 1)
elif 'tools:replace="android:exported"' not in m:
    m = re.sub(r'<receiver[^>]*ProfileInstallReceiver[^>]*/>', RECEIVER, m, count=1)
write(MAIN, m)
write(A / "debug/AndroidManifest.xml", '<?xml version="1.0" encoding="utf-8"?>\n<manifest xmlns:android="http://schemas.android.com/apk/res/android">\n    <uses-permission android:name="android.permission.INTERNET" />\n</manifest>\n')
write(A / "release/AndroidManifest.xml", '<?xml version="1.0" encoding="utf-8"?>\n<manifest xmlns:android="http://schemas.android.com/apk/res/android">\n    <application android:networkSecurityConfig="@xml/network_security_config" />\n</manifest>\n')
write(A / "release/res/xml/network_security_config.xml", '<?xml version="1.0" encoding="utf-8"?>\n<network-security-config>\n    <base-config cleartextTrafficPermitted="false"><trust-anchors><certificates src="system" /></trust-anchors></base-config>\n</network-security-config>\n')
write(A / "main/res/xml/file_paths.xml", '<?xml version="1.0" encoding="utf-8"?>\n<paths xmlns:android="http://schemas.android.com/apk/res/android">\n    <cache-path name="shared_cache" path="shared/" />\n</paths>\n')
act = next((A / "main/java").rglob("MainActivity.kt")); s = act.read_text()
if "FLAG_SECURE" not in s:
    s = s.replace("import android.os.Bundle\n", "import android.os.Bundle\nimport android.view.WindowManager\n")
    s = s.replace("    enableEdgeToEdge()\n", "    if (!BuildConfig.DEBUG) {\n      window.setFlags(WindowManager.LayoutParams.FLAG_SECURE, WindowManager.LayoutParams.FLAG_SECURE)\n    }\n    enableEdgeToEdge()\n", 1)
    act.write_text(s)
# Ikon install Android: artwork sama persis dengan logo di aplikasi, semua densitas.
ICON_SRC = ROOT / "src-tauri/icons/android"
for src in ICON_SRC.rglob("*.png"):
    dst = A / "main/res" / src.relative_to(ICON_SRC)
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(src, dst)
for xml in (A / "main/res").glob("mipmap-anydpi-v26/ic_launcher*.xml"):
    xml.unlink()
print("pengerasan Android selesai")
