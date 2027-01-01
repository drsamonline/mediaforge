#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod core;
mod ui;

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let initial = std::env::args().nth(1).map(PathBuf::from);
    if let Err(e) = ui::run_gui(initial) {
        eprintln!("GUI error: {e}");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}
