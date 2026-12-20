//! The chat stream: one EventSub WebSocket, its frames, and the loop that keeps it alive.
//! https://dev.twitch.tv/docs/eventsub/handling-websocket-events/
//!
//! - After the welcome, the app has 10 seconds to subscribe, or Twitch closes the socket.
//! - No frame for longer than the keepalive means the connection is lost: connect again and subscribe again.
//! - A reconnect frame gives a new address that keeps the subscriptions.
//! - The server accepts only pongs from the client; tungstenite answers pings by itself.

use super::chat::{ChatEvent, ChatLine, Pictures};
use super::helix;
use super::{CHAT_BANNED, REFUSED, SESSION_EXPIRED};
use crate::platform::Code;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::time::{sleep, timeout};
use tokio_tungstenite::tungstenite::Message as Frame;

/// The keepalive Chispa asks for, in seconds: a lost connection shows within about half a minute.
const KEEPALIVE: u64 = 20;
const URL: &str = "wss://eventsub.wss.twitch.tv/ws?keepalive_timeout_seconds=20";

/// What one text frame of the socket means.
#[derive(Debug)]
pub enum Notice {
    Welcome { session_id: String, keepalive: u64 },
    Keepalive,
    Chat(Box<ChatEvent>),
    Reconnect { url: String },
    /// Twitch revoked the subscription; the status says why.
    Revoked { status: String },
    Other,
}

/// Reads one text frame. A frame that does not parse is `Other`: the stream never stops on a surprise.
pub fn read(text: &str) -> Notice {
    #[derive(Deserialize)]
    struct Raw {
        metadata: Metadata,
        #[serde(default)]
        payload: serde_json::Value,
    }
    #[derive(Deserialize)]
    struct Metadata {
        message_type: String,
        #[serde(default)]
        subscription_type: Option<String>,
    }
    let Ok(raw) = serde_json::from_str::<Raw>(text) else { return Notice::Other };
    let session = |field: &str| raw.payload["session"][field].clone();
    match raw.metadata.message_type.as_str() {
        "session_welcome" => match session("id").as_str() {
            Some(id) => Notice::Welcome { session_id: id.to_owned(), keepalive: session("keepalive_timeout_seconds").as_u64().unwrap_or(KEEPALIVE) },
            None => Notice::Other,
        },
        "session_keepalive" => Notice::Keepalive,
        "session_reconnect" => match session("reconnect_url").as_str() {
            Some(url) if url.starts_with("wss://") => Notice::Reconnect { url: url.to_owned() },
            _ => Notice::Other,
        },
        "notification" if raw.metadata.subscription_type.as_deref() == Some("channel.chat.message") => {
            serde_json::from_value(raw.payload["event"].clone()).map_or(Notice::Other, |event| Notice::Chat(Box::new(event)))
        }
        "revocation" => Notice::Revoked { status: raw.payload["subscription"]["status"].as_str().unwrap_or_default().to_owned() },
        _ => Notice::Other,
    }
}

/// What the stream tells the webview.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Update {
    Status { status: Status, code: Option<Code> },
    Line { line: Box<ChatLine> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Connecting,
    Live,
    Reconnecting,
    Failed,
}

impl Update {
    fn status(status: Status) -> Self {
        Self::Status { status, code: None }
    }
}

/// Who reads, and which chat.
pub struct Reader {
    pub access_token: String,
    pub user_id: String,
}

/// Gives a valid token for each new subscription; it may refresh the session first.
pub trait Readers: Send + Sync {
    fn reader(&self) -> impl Future<Output = Result<Reader, Code>> + Send;
}

/// How a socket ended.
enum Ended {
    /// Go on at the reconnect address, which keeps the subscription.
    Moved(String),
    /// The connection was lost: connect again and subscribe again. `was_live` says whether it had worked, so the
    /// wait before the next try starts short again.
    Lost { was_live: bool },
    /// Stop: the person must act (log in again, choose another chat).
    Stopped(Code),
}

/// Follows one chat until it fails for good. `reader` gives a valid token for each new subscription (it may refresh
/// it), and `send` gets every update. The caller stops it by aborting its task.
pub async fn follow(
    http: &reqwest::Client,
    broadcaster_id: &str,
    pictures: &Pictures,
    readers: &impl Readers,
    send: impl Fn(Update) + Send + Sync,
) {
    let mut url = URL.to_owned();
    let mut fresh = true;
    let mut wait = Duration::from_secs(1);
    send(Update::status(Status::Connecting));
    loop {
        match socket(http, &url, fresh, broadcaster_id, pictures, readers, &send).await {
            Ended::Moved(next) => {
                url = next;
                fresh = false;
            }
            Ended::Lost { was_live } => {
                send(Update::status(Status::Reconnecting));
                if was_live {
                    wait = Duration::from_secs(1);
                }
                sleep(wait).await;
                wait = (wait * 2).min(Duration::from_secs(30));
                url = URL.to_owned();
                fresh = true;
            }
            Ended::Stopped(code) => {
                send(Update::Status { status: Status::Failed, code: Some(code) });
                return;
            }
        }
    }
}

async fn socket(
    http: &reqwest::Client,
    url: &str,
    fresh: bool,
    broadcaster_id: &str,
    pictures: &Pictures,
    readers: &impl Readers,
    send: &(impl Fn(Update) + Send + Sync),
) -> Ended {
    let Ok(Ok((mut ws, _))) = timeout(Duration::from_secs(15), tokio_tungstenite::connect_async(url)).await else {
        return Ended::Lost { was_live: false };
    };
    let mut keepalive = KEEPALIVE;
    let mut live = false;
    loop {
        let frame = match timeout(Duration::from_secs(keepalive + 5), ws.next()).await {
            Ok(Some(Ok(frame))) => frame,
            _ => return Ended::Lost { was_live: live },
        };
        let text = match frame {
            Frame::Text(text) => text,
            Frame::Close(_) => return Ended::Lost { was_live: live },
            _ => continue,
        };
        match read(&text) {
            Notice::Welcome { session_id, keepalive: seconds } => {
                keepalive = seconds;
                if fresh {
                    let subscribed = match readers.reader().await {
                        Ok(reader) => helix::subscribe_chat(http, &reader.access_token, &session_id, broadcaster_id, &reader.user_id).await,
                        Err(code) => Err(code),
                    };
                    match subscribed {
                        Ok(()) => {}
                        Err(code @ (SESSION_EXPIRED | super::CHAT_NOT_ALLOWED | super::NOT_LOGGED_IN)) => return Ended::Stopped(code),
                        Err(_) => return Ended::Lost { was_live: false },
                    }
                }
                live = true;
                send(Update::status(Status::Live));
            }
            Notice::Chat(event) => send(Update::Line { line: Box::new(ChatLine::from_event(*event, &pictures.badges, &pictures.emotes)) }),
            Notice::Reconnect { url } => return Ended::Moved(url),
            Notice::Revoked { status } => {
                return Ended::Stopped(match status.as_str() {
                    "authorization_revoked" => SESSION_EXPIRED,
                    "chat_user_banned" => CHAT_BANNED,
                    _ => REFUSED,
                });
            }
            Notice::Keepalive | Notice::Other => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_welcome_gives_the_session_and_its_keepalive() {
        // The example of Twitch's documentation.
        let text = r#"{"metadata":{"message_id":"96a3f3b5-5dec-4eed-908e-e11ee657416c","message_type":"session_welcome",
            "message_timestamp":"2023-07-19T14:56:51.634234626Z"},"payload":{"session":{"id":"AQoQILE98gtqShGmLD7AM6yJThAB",
            "status":"connected","connected_at":"2023-07-19T14:56:51.616329898Z","keepalive_timeout_seconds":10,"reconnect_url":null}}}"#;
        match read(text) {
            Notice::Welcome { session_id, keepalive } => {
                assert_eq!(session_id, "AQoQILE98gtqShGmLD7AM6yJThAB");
                assert_eq!(keepalive, 10);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn keepalive_and_reconnect_read_as_documented() {
        let keepalive = r#"{"metadata":{"message_id":"84c1e79a","message_type":"session_keepalive","message_timestamp":"2023-07-19T10:11:12.634234626Z"},"payload":{}}"#;
        assert!(matches!(read(keepalive), Notice::Keepalive));
        let reconnect = r#"{"metadata":{"message_id":"84c1e79a","message_type":"session_reconnect","message_timestamp":"2022-11-18T09:10:11.634234626Z"},
            "payload":{"session":{"id":"AQoQexAWVYKSTIu4ec_2VAxyuhAB","status":"reconnecting","keepalive_timeout_seconds":null,
            "reconnect_url":"wss://eventsub.wss.twitch.tv?abc","connected_at":"2022-11-16T10:11:12.634234626Z"}}}"#;
        assert!(matches!(read(reconnect), Notice::Reconnect { url } if url == "wss://eventsub.wss.twitch.tv?abc"));
    }

    #[test]
    fn a_reconnect_to_another_scheme_is_ignored() {
        let text = r#"{"metadata":{"message_type":"session_reconnect"},"payload":{"session":{"reconnect_url":"http://evil.example"}}}"#;
        assert!(matches!(read(text), Notice::Other));
    }

    #[test]
    fn a_chat_notification_carries_its_event() {
        let text = format!(
            r#"{{"metadata":{{"message_id":"x","message_type":"notification","subscription_type":"channel.chat.message","subscription_version":"1"}},
            "payload":{{"subscription":{{"type":"channel.chat.message"}},"event":{}}}}}"#,
            crate::twitch::chat::tests::EVENT
        );
        match read(&text) {
            Notice::Chat(event) => assert_eq!(event.chatter_user_login, "viewer32"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_revocation_says_why() {
        let text = r#"{"metadata":{"message_type":"revocation","subscription_type":"channel.chat.message"},
            "payload":{"subscription":{"status":"chat_user_banned","type":"channel.chat.message"}}}"#;
        assert!(matches!(read(text), Notice::Revoked { status } if status == "chat_user_banned"));
    }

    #[test]
    fn garbage_never_stops_the_stream() {
        assert!(matches!(read("not json"), Notice::Other));
        assert!(matches!(read(r#"{"metadata":{"message_type":"notification","subscription_type":"channel.follow"},"payload":{}}"#), Notice::Other));
    }
}
