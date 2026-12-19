//! The Twitch session of the person: whether they logged in, and as whom.
//!
//! Chispa works only with a login. Both tokens, the login name and the user id live together in one secret of the
//! system's store, never in a file and never in the webview.

use crate::platform::{Code, SecretName, SecretStore};
use crate::twitch::{self, auth, eventsub::Reader};
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

/// Where the session lives in the secret store.
pub const SECRET: SecretName<'static> = SecretName { service: "chispa", account: "twitch-session" };

/// One check at a time: the refresh token is for one use only, so two refreshes at once would log the person out.
static GATE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// What the secret holds. The tokens never leave Rust.
#[derive(Clone, Deserialize, Serialize, Zeroize, ZeroizeOnDrop)]
#[serde(rename_all = "camelCase")]
pub struct Stored {
    pub login: String,
    pub user_id: String,
    pub access_token: String,
    pub refresh_token: String,
}

/// What the webview may know about the session.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum Session {
    LoggedOut,
    LoggedIn { login: String },
}

/// Reads the stored session. A secret that no longer reads as a session counts as none, so the person logs in again.
pub fn stored(secrets: &dyn SecretStore) -> Result<Option<Stored>, Code> {
    Ok(secrets.get(SECRET)?.and_then(|secret| serde_json::from_slice(&secret).ok()))
}

/// The session as stored, without asking Twitch. The app always asks Twitch (`checked`); the tests read it offline.
#[cfg(test)]
pub fn current(secrets: &dyn SecretStore) -> Result<Session, Code> {
    Ok(match stored(secrets)? {
        Some(stored) => Session::LoggedIn { login: stored.login.clone() },
        None => Session::LoggedOut,
    })
}

/// Saves a session that Twitch just granted or renewed.
pub fn save(secrets: &dyn SecretStore, stored: &Stored) -> Result<(), Code> {
    let bytes = Zeroizing::new(serde_json::to_vec(stored).map_err(|_| "saveFailed")?);
    secrets.set(SECRET, &bytes)
}

/// Forgets the session on this device.
pub fn log_out(secrets: &dyn SecretStore) -> Result<(), Code> {
    secrets.delete(SECRET)
}

/// Asks Twitch whether the session still works, renews it when the access token expired, and forgets it when it can
/// no longer be renewed. Without network the stored session stands, so the app still opens offline.
pub async fn check(secrets: &dyn SecretStore, http: &reqwest::Client) -> Result<Option<Stored>, Code> {
    let _one_at_a_time = GATE.lock().await;
    let Some(mut session) = stored(secrets)? else { return Ok(None) };
    match auth::validate(http, &session.access_token).await {
        Ok(auth::Validity::Valid(_)) => return Ok(Some(session)),
        Ok(auth::Validity::Invalid) => {}
        Err(_) => return Ok(Some(session)),
    }
    let tokens = match auth::refresh(http, &session.refresh_token).await {
        Ok(tokens) => tokens,
        Err(twitch::SESSION_EXPIRED) => {
            log_out(secrets)?;
            return Ok(None);
        }
        Err(_) => return Ok(Some(session)),
    };
    session.access_token = tokens.access_token.clone();
    session.refresh_token = tokens.refresh_token.clone();
    // The refresh token was spent: save the new pair before anything else can fail.
    save(secrets, &session)?;
    if let Ok(auth::Validity::Valid(who)) = auth::validate(http, &session.access_token).await {
        session.login = who.login;
        session.user_id = who.user_id;
        save(secrets, &session)?;
    }
    Ok(Some(session))
}

/// The session for the webview, checked with Twitch.
pub async fn checked(secrets: &dyn SecretStore, http: &reqwest::Client) -> Result<Session, Code> {
    Ok(match check(secrets, http).await? {
        Some(stored) => Session::LoggedIn { login: stored.login.clone() },
        None => Session::LoggedOut,
    })
}

/// A valid token to read the chat with.
pub async fn reader(secrets: &dyn SecretStore, http: &reqwest::Client) -> Result<Reader, Code> {
    let stored = check(secrets, http).await?.ok_or(twitch::NOT_LOGGED_IN)?;
    Ok(Reader { access_token: stored.access_token.clone(), user_id: stored.user_id.clone() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::fake;

    fn sample() -> Stored {
        Stored { login: "chispa_fan".into(), user_id: "1".into(), access_token: "secret-access".into(), refresh_token: "secret-refresh".into() }
    }

    #[test]
    fn a_new_device_is_logged_out() {
        let secrets = fake::Secrets::default();
        assert_eq!(current(&secrets), Ok(Session::LoggedOut));
    }

    #[test]
    fn a_saved_session_reads_back_without_its_tokens() {
        let secrets = fake::Secrets::default();
        save(&secrets, &sample()).unwrap();
        let session = current(&secrets).unwrap();
        assert_eq!(session, Session::LoggedIn { login: "chispa_fan".into() });
        let json = serde_json::to_string(&session).unwrap();
        assert!(!json.contains("secret"), "the webview must never see a token: {json}");
    }

    #[test]
    fn logging_out_forgets_the_session() {
        let secrets = fake::Secrets::default();
        save(&secrets, &sample()).unwrap();
        log_out(&secrets).unwrap();
        assert_eq!(current(&secrets), Ok(Session::LoggedOut));
    }

    #[test]
    fn a_damaged_secret_asks_for_a_new_login() {
        let secrets = fake::Secrets::default();
        secrets.set(SECRET, b"not json").unwrap();
        assert_eq!(current(&secrets), Ok(Session::LoggedOut));
    }

    #[tokio::test]
    async fn checking_without_a_session_asks_nothing_of_twitch() {
        // No network: `check` must answer before any request when nothing is stored.
        let secrets = fake::Secrets::default();
        let http = reqwest::Client::builder().build().unwrap();
        assert!(check(&secrets, &http).await.unwrap().is_none());
        assert!(matches!(reader(&secrets, &http).await, Err(twitch::NOT_LOGGED_IN)));
    }
}
