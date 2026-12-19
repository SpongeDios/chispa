//! The login of a Public client with the Device Code Grant Flow, and keeping its token alive.
//! https://dev.twitch.tv/docs/authentication/getting-tokens-oauth/#device-code-grant-flow
//!
//! - The access token lasts about 4 hours. The refresh token is for one use only, and expires after 30 days unused.
//! - Twitch asks an app that keeps a session to validate its token at start and every hour.

use super::{CLIENT_ID, LOGIN_DENIED, LOGIN_EXPIRED, REFUSED, SCOPES, SESSION_EXPIRED, UNAVAILABLE};
use crate::platform::Code;
use serde::Deserialize;
use zeroize::{Zeroize, ZeroizeOnDrop};

const DEVICE: &str = "https://id.twitch.tv/oauth2/device";
const TOKEN: &str = "https://id.twitch.tv/oauth2/token";
const VALIDATE: &str = "https://id.twitch.tv/oauth2/validate";
const DEVICE_GRANT: &str = "urn:ietf:params:oauth:grant-type:device_code";

/// What Twitch answers when a login starts. `device_code` stays in Rust; the person sees `user_code`.
#[derive(Debug, Deserialize, PartialEq, Eq, Zeroize, ZeroizeOnDrop)]
pub struct DeviceStart {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    /// Seconds until the code expires.
    pub expires_in: u64,
    /// Seconds to wait between two polls.
    pub interval: u64,
}

/// A token pair. Wiped from memory when dropped.
#[derive(Debug, Deserialize, PartialEq, Eq, Zeroize, ZeroizeOnDrop)]
pub struct Tokens {
    pub access_token: String,
    pub refresh_token: String,
}

/// One answer while the app waits for the person to enter the code.
#[derive(Debug, PartialEq, Eq)]
pub enum Poll {
    /// The person has not finished yet.
    Pending,
    /// Twitch asks the app to poll less often.
    SlowDown,
    Granted(Tokens),
    /// Ends the login with this code.
    Ended(Code),
}

/// Reads the answer of the token endpoint to a device code.
pub fn read_poll(status: u16, body: &str) -> Poll {
    if (200..300).contains(&status) {
        return serde_json::from_str(body).map_or(Poll::Ended(REFUSED), Poll::Granted);
    }
    #[derive(Deserialize)]
    struct Refusal {
        message: String,
    }
    let message = serde_json::from_str::<Refusal>(body).map(|refusal| refusal.message).unwrap_or_default();
    match message.as_str() {
        "authorization_pending" => Poll::Pending,
        "slow_down" => Poll::SlowDown,
        "access_denied" => Poll::Ended(LOGIN_DENIED),
        "expired_token" | "invalid device code" => Poll::Ended(LOGIN_EXPIRED),
        _ => Poll::Ended(REFUSED),
    }
}

/// Who the token belongs to, as `/validate` says.
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct Validated {
    pub login: String,
    pub user_id: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Validity {
    Valid(Validated),
    /// Twitch no longer accepts the token. A refresh may bring a new one.
    Invalid,
}

/// Starts a login. The person then enters `user_code` at `verification_uri`.
pub async fn start(http: &reqwest::Client) -> Result<DeviceStart, Code> {
    let response = http
        .post(DEVICE)
        .form(&[("client_id", CLIENT_ID), ("scopes", SCOPES)])
        .send()
        .await
        .map_err(|_| UNAVAILABLE)?;
    if !response.status().is_success() {
        return Err(REFUSED);
    }
    response.json().await.map_err(|_| REFUSED)
}

/// Asks once whether the person finished the login.
pub async fn poll(http: &reqwest::Client, device_code: &str) -> Result<Poll, Code> {
    let response = http
        .post(TOKEN)
        .form(&[("client_id", CLIENT_ID), ("scopes", SCOPES), ("device_code", device_code), ("grant_type", DEVICE_GRANT)])
        .send()
        .await
        .map_err(|_| UNAVAILABLE)?;
    let status = response.status().as_u16();
    let body = response.text().await.map_err(|_| UNAVAILABLE)?;
    Ok(read_poll(status, &body))
}

/// Exchanges the one-use refresh token for a new pair. A refused refresh means the person logs in again.
pub async fn refresh(http: &reqwest::Client, refresh_token: &str) -> Result<Tokens, Code> {
    let response = http
        .post(TOKEN)
        .form(&[("client_id", CLIENT_ID), ("grant_type", "refresh_token"), ("refresh_token", refresh_token)])
        .send()
        .await
        .map_err(|_| UNAVAILABLE)?;
    match response.status().as_u16() {
        200..=299 => response.json().await.map_err(|_| REFUSED),
        400 | 401 => Err(SESSION_EXPIRED),
        _ => Err(UNAVAILABLE),
    }
}

/// Asks Twitch whether the token still works, and for whom.
pub async fn validate(http: &reqwest::Client, access_token: &str) -> Result<Validity, Code> {
    let response = http
        .get(VALIDATE)
        .header("Authorization", format!("OAuth {access_token}"))
        .send()
        .await
        .map_err(|_| UNAVAILABLE)?;
    match response.status().as_u16() {
        200..=299 => response.json().await.map(Validity::Valid).map_err(|_| REFUSED),
        401 => Ok(Validity::Invalid),
        _ => Err(UNAVAILABLE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_login_start_reads_as_twitch_documents_it() {
        // The example of the Device Code Grant Flow documentation.
        let body = r#"{"device_code":"ike3GM8QIdYZs43KdrWPIO36LofILoCyFEzjlQ91","expires_in":1800,"interval":5,
            "user_code":"ABCDEFGH","verification_uri":"https://www.twitch.tv/activate?public=true&device-code=ABCDEFGH"}"#;
        let start: DeviceStart = serde_json::from_str(body).unwrap();
        assert_eq!(start.user_code, "ABCDEFGH");
        assert_eq!(start.interval, 5);
        assert!(start.verification_uri.starts_with("https://www.twitch.tv/activate"));
    }

    #[test]
    fn waiting_and_refusals_read_as_their_meaning() {
        assert_eq!(read_poll(400, r#"{"status":400,"message":"authorization_pending"}"#), Poll::Pending);
        assert_eq!(read_poll(400, r#"{"status":400,"message":"slow_down"}"#), Poll::SlowDown);
        assert_eq!(read_poll(400, r#"{"status":400,"message":"invalid device code"}"#), Poll::Ended(LOGIN_EXPIRED));
        assert_eq!(read_poll(400, r#"{"status":400,"message":"access_denied"}"#), Poll::Ended(LOGIN_DENIED));
        assert_eq!(read_poll(500, "<html>"), Poll::Ended(REFUSED));
    }

    #[test]
    fn a_granted_login_carries_both_tokens() {
        let body = r#"{"access_token":"a","expires_in":14820,"refresh_token":"r","scope":["user:read:chat"],"token_type":"bearer"}"#;
        assert_eq!(read_poll(200, body), Poll::Granted(Tokens { access_token: "a".into(), refresh_token: "r".into() }));
    }

    #[test]
    fn validate_reads_who_the_token_belongs_to() {
        let body = r#"{"client_id":"x","login":"chispa_fan","scopes":["user:read:chat"],"user_id":"141981764","expires_in":5520838}"#;
        let validated: Validated = serde_json::from_str(body).unwrap();
        assert_eq!(validated, Validated { login: "chispa_fan".into(), user_id: "141981764".into() });
    }
}
