// No console window behind the app in a release build.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod dispatch;
mod platform;
mod session;

fn main() {
    tauri::Builder::default()
        .manage(platform::system())
        .invoke_handler(tauri::generate_handler![dispatch::dispatch])
        .run(tauri::generate_context!())
        .expect("Chispa could not start");
}
