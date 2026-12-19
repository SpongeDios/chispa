// No console window behind the app in a release build.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod dispatch;
mod emotes;
mod platform;
mod recovery;
mod service;
mod session;
mod twitch;

use recovery::{Log, Remedy};
use std::sync::Arc;
use tauri::{App, Manager};

fn main() {
    tauri::Builder::default()
        .manage(platform::system())
        .manage(service::Service::new())
        .setup(|app| {
            watch_the_window(app);
            service::check_every_hour(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![dispatch::dispatch])
        .run(tauri::generate_context!())
        .expect("Chispa could not start");
}

/// Keeps the log, and brings the window back when the engine that draws it stops: the page loads again, or the app
/// starts again (a few times at most, `recovery::remedy`).
fn watch_the_window(app: &App) {
    let dir = app.path().app_log_dir().unwrap_or_else(|_| std::env::temp_dir().join("chispa"));
    let log = Arc::new(Log::new(dir));
    log.record(&format!("start {}", env!("CARGO_PKG_VERSION")));
    app.manage(log.clone());
    let Some(window) = app.get_webview_window("main") else { return };
    let (handle, view) = (app.handle().clone(), window.clone());
    let on_stop = Box::new({
        let log = log.clone();
        move |stop: platform::ViewStopped| {
            let now = recovery::now();
            let remedy = recovery::remedy(stop.stopped, &log.restarts(), now);
            log.record(&recovery::describe(&stop, remedy));
            match remedy {
                Remedy::Reload => {
                    if view.reload().is_err() {
                        log.record("the page did not load again");
                    }
                }
                Remedy::Restart => {
                    log.note_restart(now);
                    handle.restart();
                }
                Remedy::Wait => {}
            }
        }
    });
    if let Err(code) = app.state::<platform::System>().view_watch.watch(&window, on_stop) {
        log.record(&format!("the window is not watched: {code}"));
    }
}
