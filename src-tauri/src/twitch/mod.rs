//! Twitch: the login, the API and the chat stream. Nothing here knows the operating system or Tauri.

pub mod auth;
pub mod chat;
pub mod eventsub;
pub mod helix;

use crate::platform::Code;
use std::time::Duration;

/// The Client ID of Chispa at dev.twitch.tv, a Public client. It is not a secret: every request shows it, and
/// Chatterino keeps its own in its public source the same way.
pub const CLIENT_ID: &str = "6no0wtov0i7royomekuo8ehl2hmmmt";

/// Read the chat now, and write in it from stage 2, so the person logs in once.
pub const SCOPES: &str = "user:read:chat user:write:chat";

// The answers of this module. Each one is a message key of `src/i18n/messages.ts`.
/// The network or Twitch did not answer.
pub const UNAVAILABLE: Code = "twitchUnavailable";
/// Twitch answered with something this app does not expect.
pub const REFUSED: Code = "twitchRefused";
/// The login code expired before the person used it.
pub const LOGIN_EXPIRED: Code = "loginExpired";
/// The person declined the permissions on Twitch.
pub const LOGIN_DENIED: Code = "loginDenied";
/// The session can no longer be renewed: the person logs in again.
pub const SESSION_EXPIRED: Code = "sessionExpired";
/// There is no session on this device.
pub const NOT_LOGGED_IN: Code = "notLoggedIn";
/// No channel has that name.
pub const CHANNEL_NOT_FOUND: Code = "channelNotFound";
/// Twitch does not let this account read that chat.
pub const CHAT_NOT_ALLOWED: Code = "chatNotAllowed";
/// The account was banned from that chat while reading it.
pub const CHAT_BANNED: Code = "chatBanned";
/// Twitch rate-limited the request.
pub const LIMITED: Code = "twitchLimit";

// The answers of sending a message.
/// There is no chat open to write in.
pub const NOT_IN_CHANNEL: Code = "notInChannel";
/// More than 500 characters, or nothing to send.
pub const MESSAGE_TOO_LONG: Code = "messageTooLong";
/// Twitch does not let this account write in that chat.
pub const SEND_NOT_ALLOWED: Code = "sendNotAllowed";
/// The same message as one sent less than 30 seconds ago.
pub const DUPLICATE: Code = "messageDuplicate";
pub const SLOW_MODE: Code = "slowMode";
pub const FOLLOWERS_ONLY: Code = "followersOnly";
pub const SUBS_ONLY: Code = "subsOnly";
pub const EMOTE_ONLY: Code = "emoteOnly";
/// A timeout, or a warning to acknowledge on Twitch first.
pub const TIMED_OUT: Code = "timedOut";
/// AutoMod holds the message until a moderator looks at it.
pub const HELD: Code = "messageHeld";
/// Any other reason Twitch gives for dropping a message.
pub const NOT_SENT: Code = "messageNotSent";

/// The most characters Twitch takes in one message.
pub const MESSAGE_LIMIT: usize = 500;

/// The one HTTP client of the app. Every request to Twitch times out, so nothing waits forever.
pub fn http() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent(concat!("Chispa/", env!("CARGO_PKG_VERSION")))
        .build()
        .unwrap_or_default()
}

/// True for a name Twitch could give a channel: 1 to 25 letters, digits or underscores.
pub fn is_channel_name(name: &str) -> bool {
    (1..=25).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

#[cfg(test)]
mod tests {
    use super::is_channel_name;

    #[test]
    fn only_a_twitch_name_is_a_channel() {
        assert!(is_channel_name("chispa_fan"));
        assert!(!is_channel_name(""));
        assert!(!is_channel_name("a b"));
        assert!(!is_channel_name("x&login=other"));
        assert!(!is_channel_name(&"a".repeat(26)));
    }
}
