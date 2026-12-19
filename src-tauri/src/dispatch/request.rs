//! Every request the webview can send. Each one declares what it needs, with no default arm, so a new request
//! does not compile until someone decides its access.

use super::origin::Access;
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    /// The version of the app and what this system can do.
    AppInfo,
    /// Whether the person is logged in, and as whom.
    Session,
    /// Forgets the session on this device.
    LogOut,
}

impl Request {
    /// What the window that sends it must be allowed to do.
    pub fn access(&self) -> Access {
        match self {
            Self::AppInfo => Access::Read,
            Self::Session => Access::Read,
            Self::LogOut => Access::Account,
        }
    }

    /// True when it changes nothing.
    // The test of every request reads it; a later window that only reads (a pop-out of mentions) will too.
    #[allow(dead_code)]
    pub fn is_read(&self) -> bool {
        match self {
            Self::AppInfo => true,
            Self::Session => true,
            Self::LogOut => false,
        }
    }
}
