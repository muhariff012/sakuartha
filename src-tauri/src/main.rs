// Titik masuk desktop (hanya pengembangan). Android memakai `run()` lewat mobile_entry_point.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    keuangan_lib::run()
}
