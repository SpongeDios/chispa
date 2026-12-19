//! Every system concern, behind one trait per intent.
//!
//! - `<intent>.rs` states the intent in domain terms. No signature names a Windows API, and no file here uses a type
//!   from the rest of the crate.
//! - `windows/` holds the Windows adapters, and `unsupported/` answers for a system without one.
//! - `fake/` holds one test fake per trait. Domain tests take `fake::system()`.
//! - This file is the only place that picks an adapter with `cfg`.
//!
//! `System` carries one adapter per intent. `main.rs` builds it once and keeps it in the app state. A domain type
//! takes the field it needs, never the whole `System`.

mod secrets;
// The login of stage 1 opens twitch.tv/activate with it. Until then only the tests call it.
#[allow(dead_code)]
mod web_page;

#[cfg(test)]
pub mod fake;
#[cfg_attr(windows, allow(dead_code))]
mod unsupported;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as imp;
#[cfg(not(windows))]
use unsupported as imp;

pub use secrets::{Secret, SecretName, SecretStore};
pub use web_page::WebPage;

use serde::Serialize;
use std::sync::Arc;

/// A message key of the webview (`src/i18n/messages.ts`). Adapters map system errors to these codes and never pass
/// on an error number or the text a program printed.
pub type Code = &'static str;

/// The answer of every intent that this system has no adapter for.
pub const UNSUPPORTED: Code = "unsupported";

/// What this system can do, one flag per intent. The webview reads it to mark what this system cannot do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    pub secrets: bool,
    pub web_page: bool,
}

impl Capabilities {
    /// A system that can do none of it.
    pub fn none() -> Self {
        Self::default()
    }
}

/// One adapter per intent, built once by `system()`. Tests replace one field:
/// `System { secrets: Arc::new(fake::Secrets::default()), ..fake::system() }`.
#[derive(Clone)]
pub struct System {
    pub secrets: Arc<dyn SecretStore>,
    // Opens twitch.tv/activate when the login arrives (stage 1).
    #[allow(dead_code)]
    pub web_page: Arc<dyn WebPage>,
    pub capabilities: Capabilities,
}

/// The adapters of the system this build runs on.
pub fn system() -> System {
    imp::system()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unsupported_system_can_do_nothing() {
        let system = unsupported::system();
        assert_eq!(system.capabilities, Capabilities::none());
        let name = SecretName { service: "s", account: "a" };
        assert_eq!(system.secrets.get(name).ok(), Some(None));
        assert_eq!(system.secrets.set(name, b"x"), Err(UNSUPPORTED));
        assert_eq!(system.web_page.open("https://www.twitch.tv/"), Err(UNSUPPORTED));
    }

    #[test]
    fn the_system_of_this_build_is_built_once_and_cloned() {
        let system = system();
        let copy = system.clone();
        assert!(Arc::ptr_eq(&system.secrets, &copy.secrets));
    }
}
