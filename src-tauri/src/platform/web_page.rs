//! The browser of the person.

use super::Code;

/// The answer to an address that is not a web page.
pub const NOT_A_WEB_PAGE: Code = "notAWebPage";

/// Opens a web page in the default browser of the person.
pub trait WebPage: Send + Sync {
    /// Opens `url`, which must start with `https://`. Any other address answers `NOT_A_WEB_PAGE` and opens nothing.
    fn open(&self, url: &str) -> Result<(), Code>;
}

/// True for an address that `WebPage::open` accepts. Every adapter checks it before it opens anything.
pub fn is_web_page(url: &str) -> bool {
    url.starts_with("https://") && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

#[cfg(test)]
mod tests {
    use super::is_web_page;

    #[test]
    fn only_a_secure_web_address_opens() {
        assert!(is_web_page("https://www.twitch.tv/activate"));
        assert!(!is_web_page("http://www.twitch.tv/"));
        assert!(!is_web_page("file:///C:/Windows/System32/cmd.exe"));
        assert!(!is_web_page("https://evil.example/ & calc"));
    }
}
