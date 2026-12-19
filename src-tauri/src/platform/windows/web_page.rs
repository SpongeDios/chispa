//! Web pages open in the default browser through the Windows shell.

use crate::platform::web_page::{is_web_page, NOT_A_WEB_PAGE};
use crate::platform::{Code, WebPage};

pub struct Browser;

impl WebPage for Browser {
    fn open(&self, url: &str) -> Result<(), Code> {
        if !is_web_page(url) {
            return Err(NOT_A_WEB_PAGE);
        }
        open::that_detached(url).map_err(|_| "browserUnavailable")
    }
}
