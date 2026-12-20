//! Where a request comes from, and what it may do.

use crate::platform::Code;

/// What a request needs from its origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Reads what any window of the app may show.
    Read,
    /// Touches the Twitch account: the login, the token, or what is sent in its name.
    Account,
    /// Minimizes, maximizes or closes the window that sends it.
    Window,
}

/// The window that sent a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Main,
}

impl Origin {
    /// Decides the origin from the label of the calling window, never from data in the request.
    pub fn of_window(label: &str) -> Result<Self, Code> {
        match label {
            "main" => Ok(Self::Main),
            _ => Err("notPermitted"),
        }
    }

    /// Checks the access a request needs.
    pub fn permits(self, access: Access) -> Result<(), Code> {
        match (self, access) {
            (Self::Main, Access::Read | Access::Account | Access::Window) => Ok(()),
        }
    }
}
