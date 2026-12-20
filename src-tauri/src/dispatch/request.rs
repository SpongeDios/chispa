//! Every request the webview can send. Each one declares what it needs, with no default arm, so a new request
//! does not compile until someone decides its access.

use super::origin::Access;
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    /// The version of the app and what this system can do.
    AppInfo,
    /// Whether the person is logged in, and as whom. Checks the session with Twitch.
    Session,
    /// Starts a login with a code that the person enters at twitch.tv/activate.
    LogIn,
    /// Opens the page of the waiting login again.
    ReopenLoginPage,
    /// Stops waiting for the login.
    CancelLogIn,
    /// Forgets the session on this device.
    LogOut,
    /// Follows the chat of a channel.
    Join { channel: String },
    /// Stops following the chat.
    Leave,
    /// Writes a message in the chat being read, as an answer to `reply_to` when it is given.
    Send { text: String, reply_to: Option<String> },
    /// One of the buttons of the app's own title bar.
    Window { action: WindowAction },
}

/// What the title bar asks of its window.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum WindowAction {
    Minimize,
    ToggleMaximize,
    Close,
}

impl Request {
    /// What the window that sends it must be allowed to do.
    pub fn access(&self) -> Access {
        match self {
            Self::AppInfo => Access::Read,
            Self::Session => Access::Read,
            Self::LogIn => Access::Account,
            Self::ReopenLoginPage => Access::Account,
            Self::CancelLogIn => Access::Account,
            Self::LogOut => Access::Account,
            Self::Join { .. } => Access::Account,
            Self::Leave => Access::Account,
            Self::Send { .. } => Access::Account,
            Self::Window { .. } => Access::Window,
        }
    }

    /// True when it changes nothing.
    // The test of every request reads it; a later window that only reads (a pop-out of mentions) will too.
    #[allow(dead_code)]
    pub fn is_read(&self) -> bool {
        match self {
            Self::AppInfo => true,
            Self::Session => true,
            Self::LogIn => false,
            Self::ReopenLoginPage => false,
            Self::CancelLogIn => false,
            Self::LogOut => false,
            Self::Join { .. } => false,
            Self::Leave => false,
            Self::Send { .. } => false,
            Self::Window { .. } => false,
        }
    }
}
