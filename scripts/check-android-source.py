#!/usr/bin/env python3
"""Kebijakan izin sebagai kode: gagal bila manifest sumber meminta izin, atau membuka komponen/berkas berlebih."""
import hashlib, sys, xml.etree.ElementTree as ET
from pathlib import Path
SRC = Path(__file__).resolve().parent.parent / "src-tauri/gen/android/app/src"
NS = "{http://schemas.android.com/apk/res/android}"
bad = []
def need(c, m): (None if c else bad.append(m)); print(("ok    " if c else "GAGAL ") + m)
main = ET.parse(SRC / "main/AndroidManifest.xml").getroot(); app = main.find("application")
need([p.get(NS + "name") for p in main.findall("uses-permission")] == ["android.permission.INTERNET"], "manifest utama hanya INTERNET (kurs USD atas permintaan pengguna)")
need(main.find("uses-feature") is None, "tanpa uses-feature (Android TV dihapus)")
need(app.get(NS + "allowBackup") == "false", 'allowBackup="false"')
exp = [c.get(NS + "name") for c in app if c.get(NS + "exported") == "true"]
need(exp == [".MainActivity"], f"hanya MainActivity exported (ditemukan {exp})")
TOOLS = "{http://schemas.android.com/tools}"
pir = [c for c in app if "ProfileInstallReceiver" in (c.get(NS + "name") or "")]
need(len(pir) == 1 and pir[0].get(NS + "exported") == "false" and pir[0].get(TOOLS + "replace") == "android:exported",
     'ProfileInstallReceiver tertutup dengan tools:replace="android:exported"')
paths = ET.parse(SRC / "main/res/xml/file_paths.xml").getroot()
need(all(p.tag == "cache-path" for p in paths), "FileProvider tidak membuka penyimpanan eksternal/root")
dbg = ET.parse(SRC / "debug/AndroidManifest.xml").getroot()
need([p.get(NS + "name") for p in dbg.findall("uses-permission")] == ["android.permission.INTERNET"], "overlay debug INTERNET (sama dengan utama)")
need("FLAG_SECURE" in next((SRC / "main/java").rglob("MainActivity.kt")).read_text(), "rilis: FLAG_SECURE aktif")
ROOT = Path(__file__).resolve().parent.parent
for src in sorted((ROOT / "src-tauri/icons/android").rglob("*.png")):
    dst = SRC / "main/res" / src.relative_to(ROOT / "src-tauri/icons/android")
    need(dst.exists() and hashlib.sha256(dst.read_bytes()).digest() == hashlib.sha256(src.read_bytes()).digest(),
         f"ikon Android sama persis: {src.parent.name}/{src.name}")
need(not list((SRC / "main/res").glob("mipmap-anydpi-v26/ic_launcher*.xml")), "tanpa adaptive-icon XML yang mengubah logo")
sys.exit(1 if bad else 0)
