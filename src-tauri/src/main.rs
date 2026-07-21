#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use jarvis_lib::logging;

fn main() {
    logging::init();
    log::info!("Starting Jarvis AI Assistant");

    jarvis_lib::run()
}
