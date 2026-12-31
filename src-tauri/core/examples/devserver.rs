//! Harness uji end-to-end (hanya pengembangan, TIDAK ikut aplikasi): melayani `dist/` dan meneruskan
//! `POST /__invoke/<perintah>` ke dispatch() keuangan-core di atas berkas SQLite sungguhan.
//! Pemakaian: devserver <folder-dist> <berkas.db> <port>
use keuangan_core::{dispatch, Store};
use serde_json::{json, Value};
use std::path::{Component, Path, PathBuf};
use tiny_http::{Header, Method, Response, Server};

// Sama dengan CSP di tauri.conf.json, kecuali connect-src 'self' karena shim uji memakai fetch same-origin sebagai pengganti IPC.
const CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

fn mime(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8", Some("js") => "text/javascript; charset=utf-8", Some("css") => "text/css; charset=utf-8",
        Some("woff2") => "font/woff2", Some("svg") => "image/svg+xml", Some("png") => "image/png", _ => "application/octet-stream",
    }
}
fn header(k: &str, v: &str) -> Header { Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap() }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 4 { eprintln!("pemakaian: devserver <dist> <db> <port>"); std::process::exit(2); }
    let dist = PathBuf::from(&a[1]);
    let mut store = Store::open(Path::new(&a[2])).expect("tidak bisa membuka basis data");
    let server = Server::http(("127.0.0.1", a[3].parse::<u16>().unwrap())).expect("tidak bisa bind port");
    eprintln!("READY");
    for mut req in server.incoming_requests() {
        let host_ok = req.headers().iter().find(|h| h.field.equiv("Host"))
            .map_or(false, |h| { let v = h.value.as_str(); v.starts_with("127.0.0.1") || v.starts_with("localhost") });
        let origin_ok = req.headers().iter().find(|h| h.field.equiv("Origin"))
            .map_or(true, |h| { let v = h.value.as_str(); v.contains("127.0.0.1") || v.contains("localhost") });
        if !host_ok || !origin_ok {
            let _ = req.respond(Response::from_string("ditolak").with_status_code(403));
            continue;
        }
        let url = req.url().split('?').next().unwrap_or("/").to_string();
        if req.method() == &Method::Post && url.starts_with("/__invoke/") {
            let mut body = String::new();
            let _ = std::io::Read::read_to_string(req.as_reader(), &mut body);
            let input: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
            let (status, out) = match dispatch(&mut store, url.trim_start_matches("/__invoke/"), input) {
                Ok(v) => (200, v.to_string()), Err(e) => (400, serde_json::to_string(&e).unwrap()),
            };
            let _ = req.respond(Response::from_string(out).with_status_code(status).with_header(header("Content-Type", "application/json")));
            continue;
        }
        let rel = url.trim_start_matches('/');
        let rel = if rel.is_empty() { "index.html" } else { rel };
        let ok = Path::new(rel).components().all(|c| matches!(c, Component::Normal(_))); // tolak jalur keluar dari dist
        let file = dist.join(rel);
        match (ok, std::fs::read(&file)) {
            (true, Ok(bytes)) => {
                let mut r = Response::from_data(bytes).with_header(header("Content-Type", mime(&file)));
                if rel.ends_with(".html") { r = r.with_header(header("Content-Security-Policy", CSP)); }
                let _ = req.respond(r);
            }
            _ => { let _ = req.respond(Response::from_string(json!("tidak ditemukan").to_string()).with_status_code(404)); }
        }
    }
}
