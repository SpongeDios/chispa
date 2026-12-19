//! The engine that draws the window. It runs in processes of its own, and one of them can stop: the window then stays
//! empty unless the app notices and acts.

use super::Code;

/// Which part of the engine stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopped {
    /// The page: its process ended or stopped answering. Loading the page again brings it back.
    Page,
    /// The engine itself. The window cannot draw again; only a new start of the app brings it back.
    Engine,
    /// The process that talks to the graphics card. The engine starts a new one by itself.
    Graphics,
    /// A helper process (audio, network, a sandbox). The engine starts a new one by itself.
    Helper,
}

/// One stop, with what the system said about it, for the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewStopped {
    pub stopped: Stopped,
    /// The system's own words, such as `render process exited (code -1073741819)`. Only for the log.
    pub detail: String,
}

/// What the app does when a part of the engine stops. Called on the thread of the window.
pub type OnStop = Box<dyn Fn(ViewStopped) + Send + Sync>;

/// Hears when a process of the engine of a window stops.
pub trait ViewWatch: Send + Sync {
    /// Calls `on_stop` each time a process of the engine of `window` stops, for as long as the window lives.
    fn watch(&self, window: &tauri::WebviewWindow, on_stop: OnStop) -> Result<(), Code>;
}
