//! The Twitch session of the person: whether they logged in, and as whom.
//!
//! Chispa works only with a login. The token and the login name live together in one secret of the system's store,
//! never in a file and never in the webview.

use crate::platform::{Code, SecretName, SecretStore};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

/// Where the session lives in the secret store.
pub const SECRET: SecretName<'static> = SecretName { service: "chispa", account: "twitch-session" };

/// What the secret holds. The token never leaves Rust.
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stored {
    pub login: String,
    pub access_token: String,
}

/// What the webview may know about the session.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum Session {
    LoggedOut,
    LoggedIn { login: String },
}

/// Reads the session. A secret that no longer reads as a session counts as logged out, so the person logs in again.
pub fn current(secrets: &dyn SecretStore) -> Result<Session, Code> {
    let Some(secret) = secrets.get(SECRET)? else {
        return Ok(Session::LoggedOut);
    };
    Ok(match serde_json::from_slice::<Stored>(&secret) {
        Ok(stored) => {
            let _token = Zeroizing::new(stored.access_token);
            Session::LoggedIn { login: stored.login }
        }
        Err(_) => Session::LoggedOut,
    })
}

/// Saves a session that Twitch just granted.
// The login flow of stage 1 calls it; the tests do today.
#[allow(dead_code)]
pub fn save(secrets: &dyn SecretStore, stored: &Stored) -> Result<(), Code> {
    let bytes = Zeroizing::new(serde_json::to_vec(stored).map_err(|_| "saveFailed")?);
    secrets.set(SECRET, &bytes)
}

/// Forgets the session on this device.
pub fn log_out(secrets: &dyn SecretStore) -> Result<(), Code> {
    secrets.delete(SECRET)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::fake;

    #[test]
    fn a_new_device_is_logged_out() {
        let secrets = fake::Secrets::default();
        assert_eq!(current(&secrets), Ok(Session::LoggedOut));
    }

    #[test]
    fn a_saved_session_reads_back_without_its_token() {
        let secrets = fake::Secrets::default();
        save(&secrets, &Stored { login: "chispa_fan".into(), access_token: "secret-token".into() }).unwrap();
        let session = current(&secrets).unwrap();
        assert_eq!(session, Session::LoggedIn { login: "chispa_fan".into() });
        let json = serde_json::to_string(&session).unwrap();
        assert!(!json.contains("secret-token"), "the webview must never see the token: {json}");
    }

    #[test]
    fn logging_out_forgets_the_session() {
        let secrets = fake::Secrets::default();
        save(&secrets, &Stored { login: "a".into(), access_token: "b".into() }).unwrap();
        log_out(&secrets).unwrap();
        assert_eq!(current(&secrets), Ok(Session::LoggedOut));
    }

    #[test]
    fn a_damaged_secret_asks_for_a_new_login() {
        let secrets = fake::Secrets::default();
        secrets.set(SECRET, b"not json").unwrap();
        assert_eq!(current(&secrets), Ok(Session::LoggedOut));
    }
}
