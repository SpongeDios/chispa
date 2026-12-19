//! WebView2's `ProcessFailed` event: it says which process of the engine stopped and why.
//! https://learn.microsoft.com/microsoft-edge/webview2/concepts/process-related-events

use super::super::view_watch::{OnStop, Stopped, ViewStopped, ViewWatch};
use super::super::Code;
use std::sync::Arc;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use webview2_com::ProcessFailedEventHandler;
use windows_core::Interface;

pub struct ProcessFailed;

impl ViewWatch for ProcessFailed {
    fn watch(&self, window: &tauri::WebviewWindow, on_stop: OnStop) -> Result<(), Code> {
        let on_stop = Arc::new(on_stop);
        window
            .with_webview(move |view| {
                // SAFETY: the calls below are WebView2's COM interface, made on the thread of the window, which is the
                // thread `with_webview` runs on. Every pointer they write is a local that outlives the call.
                let added = unsafe {
                    view.controller().CoreWebView2().and_then(|core| {
                        let on_stop = on_stop.clone();
                        let handler = ProcessFailedEventHandler::create(Box::new(move |_, args| {
                            if let Some(args) = args {
                                on_stop(read(&args));
                            }
                            Ok(())
                        }));
                        let mut token = 0i64;
                        core.add_ProcessFailed(&handler, &mut token)
                    })
                };
                // The window still works without the watch; the stop just goes unnoticed, as it did before.
                let _ = added;
            })
            .map_err(|_| "workerUnavailable")
    }
}

/// Reads which process stopped, and its exit code when WebView2 gives one.
fn read(args: &ICoreWebView2ProcessFailedEventArgs) -> ViewStopped {
    let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND_UNKNOWN_PROCESS_EXITED;
    // SAFETY: COM calls on a live interface that WebView2 handed to the event, writing into locals.
    let code = unsafe {
        let _ = args.ProcessFailedKind(&mut kind);
        args.cast::<ICoreWebView2ProcessFailedEventArgs2>().ok().and_then(|more| {
            let mut code = 0i32;
            more.ExitCode(&mut code).ok().map(|()| code)
        })
    };
    let (stopped, what) = match kind {
        COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED => (Stopped::Engine, "browser process exited"),
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED => (Stopped::Page, "render process exited"),
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_UNRESPONSIVE => (Stopped::Page, "render process unresponsive"),
        COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED => (Stopped::Helper, "frame render process exited"),
        COREWEBVIEW2_PROCESS_FAILED_KIND_GPU_PROCESS_EXITED => (Stopped::Graphics, "gpu process exited"),
        COREWEBVIEW2_PROCESS_FAILED_KIND_UTILITY_PROCESS_EXITED => (Stopped::Helper, "utility process exited"),
        COREWEBVIEW2_PROCESS_FAILED_KIND_SANDBOX_HELPER_PROCESS_EXITED => (Stopped::Helper, "sandbox helper exited"),
        _ => (Stopped::Helper, "other process exited"),
    };
    let detail = match code {
        Some(code) => format!("{what} (code {code})"),
        None => what.to_owned(),
    };
    ViewStopped { stopped, detail }
}
