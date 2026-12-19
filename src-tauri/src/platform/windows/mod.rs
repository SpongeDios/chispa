//! The Windows adapters.

mod secrets;
mod view_watch;
mod web_page;

use super::{Capabilities, System};
use std::sync::Arc;

pub fn system() -> System {
    System {
        secrets: Arc::new(secrets::CredentialManager),
        web_page: Arc::new(web_page::Browser),
        view_watch: Arc::new(view_watch::ProcessFailed),
        capabilities: Capabilities { secrets: true, web_page: true, view_watch: true },
    }
}
