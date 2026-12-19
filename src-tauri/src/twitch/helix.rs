//! The Twitch API (Helix) that the chat needs: who a channel is, its badges, the chat subscription, and sending.
//! https://dev.twitch.tv/docs/api/reference/

use super::{
    CHANNEL_NOT_FOUND, CHAT_BANNED, CHAT_NOT_ALLOWED, CLIENT_ID, DUPLICATE, EMOTE_ONLY, FOLLOWERS_ONLY, HELD, LIMITED, MESSAGE_TOO_LONG,
    NOT_SENT, REFUSED, SEND_NOT_ALLOWED, SESSION_EXPIRED, SLOW_MODE, SUBS_ONLY, TIMED_OUT, UNAVAILABLE,
};
use crate::platform::Code;
use serde::Deserialize;
use serde_json::json;
use std::collections::HashMap;

const API: &str = "https://api.twitch.tv/helix";

fn get(http: &reqwest::Client, token: &str, path: &str) -> reqwest::RequestBuilder {
    http.get(format!("{API}{path}")).bearer_auth(token).header("Client-Id", CLIENT_ID)
}

/// What every Helix error status means for the person.
fn refusal(status: u16) -> Code {
    match status {
        401 => SESSION_EXPIRED,
        403 => CHAT_NOT_ALLOWED,
        429 => LIMITED,
        500..=599 => UNAVAILABLE,
        _ => REFUSED,
    }
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct User {
    pub id: String,
    pub login: String,
    pub display_name: String,
}

#[derive(Deserialize)]
struct Data<T> {
    data: Vec<T>,
}

/// The channel with this login. The caller checks the name first (`is_channel_name`).
pub async fn user_by_login(http: &reqwest::Client, token: &str, login: &str) -> Result<User, Code> {
    let response = get(http, token, "/users").query(&[("login", login)]).send().await.map_err(|_| UNAVAILABLE)?;
    if !response.status().is_success() {
        return Err(refusal(response.status().as_u16()));
    }
    let users: Data<User> = response.json().await.map_err(|_| REFUSED)?;
    users.data.into_iter().next().ok_or(CHANNEL_NOT_FOUND)
}

/// The pictures of the badges: (set, version) → address. The channel's own badges replace the global ones.
#[derive(Debug, Default)]
pub struct Badges(HashMap<(String, String), Badge>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Badge {
    pub title: String,
    pub url: String,
}

impl Badges {
    pub fn get(&self, set_id: &str, id: &str) -> Option<&Badge> {
        self.0.get(&(set_id.to_owned(), id.to_owned()))
    }

    /// Adds the sets of one Helix answer, replacing what was there.
    pub fn add(&mut self, body: &str) -> Result<(), Code> {
        #[derive(Deserialize)]
        struct Set {
            set_id: String,
            versions: Vec<Version>,
        }
        #[derive(Deserialize)]
        struct Version {
            id: String,
            title: String,
            image_url_2x: String,
        }
        let sets: Data<Set> = serde_json::from_str(body).map_err(|_| REFUSED)?;
        for set in sets.data {
            for version in set.versions {
                // Only pictures of Twitch's own CDN reach the page (its content policy allows no other).
                if version.image_url_2x.starts_with("https://static-cdn.jtvnw.net/") {
                    self.0.insert((set.set_id.clone(), version.id), Badge { title: version.title, url: version.image_url_2x });
                }
            }
        }
        Ok(())
    }
}

/// The global badges and those of the channel.
pub async fn badges(http: &reqwest::Client, token: &str, broadcaster_id: &str) -> Result<Badges, Code> {
    let mut badges = Badges::default();
    for request in [get(http, token, "/chat/badges/global"), get(http, token, "/chat/badges").query(&[("broadcaster_id", broadcaster_id)])] {
        let response = request.send().await.map_err(|_| UNAVAILABLE)?;
        if !response.status().is_success() {
            return Err(refusal(response.status().as_u16()));
        }
        badges.add(&response.text().await.map_err(|_| UNAVAILABLE)?)?;
    }
    Ok(badges)
}

/// Subscribes a WebSocket session to the messages of one chat, read as `user_id`.
pub async fn subscribe_chat(http: &reqwest::Client, token: &str, session_id: &str, broadcaster_id: &str, user_id: &str) -> Result<(), Code> {
    let body = json!({
        "type": "channel.chat.message",
        "version": "1",
        "condition": { "broadcaster_user_id": broadcaster_id, "user_id": user_id },
        "transport": { "method": "websocket", "session_id": session_id },
    });
    let response = http
        .post(format!("{API}/eventsub/subscriptions"))
        .bearer_auth(token)
        .header("Client-Id", CLIENT_ID)
        .json(&body)
        .send()
        .await
        .map_err(|_| UNAVAILABLE)?;
    match response.status().as_u16() {
        200..=299 => Ok(()),
        status => Err(refusal(status)),
    }
}

/// One message to send: who writes, where, and the message it answers, if any.
pub struct Outgoing<'a> {
    pub broadcaster_id: &'a str,
    pub sender_id: &'a str,
    pub text: &'a str,
    pub reply_to: Option<&'a str>,
}

/// Sends a message to a chat. Twitch can answer 200 and still drop it; the reason becomes a code.
/// https://dev.twitch.tv/docs/api/reference/chat/#send-chat-message
pub async fn send_chat(http: &reqwest::Client, token: &str, message: &Outgoing<'_>) -> Result<(), Code> {
    let mut body = json!({ "broadcaster_id": message.broadcaster_id, "sender_id": message.sender_id, "message": message.text });
    if let Some(parent) = message.reply_to {
        body["reply_parent_message_id"] = json!(parent);
    }
    let response = http
        .post(format!("{API}/chat/messages"))
        .bearer_auth(token)
        .header("Client-Id", CLIENT_ID)
        .json(&body)
        .send()
        .await
        .map_err(|_| UNAVAILABLE)?;
    match response.status().as_u16() {
        200..=299 => sent(&response.text().await.map_err(|_| UNAVAILABLE)?),
        403 => Err(SEND_NOT_ALLOWED),
        422 => Err(MESSAGE_TOO_LONG),
        status => Err(refusal(status)),
    }
}

/// Reads whether Twitch sent the message, and why not.
fn sent(body: &str) -> Result<(), Code> {
    #[derive(Deserialize)]
    struct Sent {
        is_sent: bool,
        drop_reason: Option<Dropped>,
    }
    #[derive(Deserialize)]
    struct Dropped {
        code: String,
    }
    let answer: Data<Sent> = serde_json::from_str(body).map_err(|_| REFUSED)?;
    let sent = answer.data.into_iter().next().ok_or(REFUSED)?;
    if sent.is_sent {
        return Ok(());
    }
    Err(match sent.drop_reason.map(|reason| reason.code).as_deref() {
        Some("msg_duplicate") => DUPLICATE,
        Some("slow_mode") => SLOW_MODE,
        Some("followers_only_mode") => FOLLOWERS_ONLY,
        Some("subs_only_mode") => SUBS_ONLY,
        Some("emote_only_mode") => EMOTE_ONLY,
        Some("user_timed_out" | "user_warned") => TIMED_OUT,
        Some("user_banned" | "banned_email_alias" | "banned_phone_alias") => CHAT_BANNED,
        Some("automod_held") => HELD,
        _ => NOT_SENT,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badges_read_from_helix_and_the_channel_wins() {
        let global = r#"{"data":[{"set_id":"vip","versions":[{"id":"1","title":"VIP","description":"VIP",
            "image_url_1x":"https://static-cdn.jtvnw.net/badges/v1/b817aba4-fad8-49e2-b88a-7cc744dfa6ec/1",
            "image_url_2x":"https://static-cdn.jtvnw.net/badges/v1/b817aba4-fad8-49e2-b88a-7cc744dfa6ec/2",
            "image_url_4x":"https://static-cdn.jtvnw.net/badges/v1/b817aba4-fad8-49e2-b88a-7cc744dfa6ec/3",
            "click_action":"visit_url","click_url":"https://help.twitch.tv"}]}]}"#;
        let channel = r#"{"data":[{"set_id":"vip","versions":[{"id":"1","title":"Channel VIP",
            "image_url_1x":"x","image_url_2x":"https://static-cdn.jtvnw.net/badges/v1/own/2","image_url_4x":"x"}]}]}"#;
        let mut badges = Badges::default();
        badges.add(global).unwrap();
        assert_eq!(badges.get("vip", "1").unwrap().title, "VIP");
        badges.add(channel).unwrap();
        assert_eq!(badges.get("vip", "1").unwrap().url, "https://static-cdn.jtvnw.net/badges/v1/own/2");
        assert!(badges.get("vip", "2").is_none());
    }

    #[test]
    fn a_badge_from_another_site_is_left_out() {
        let body = r#"{"data":[{"set_id":"x","versions":[{"id":"1","title":"X","image_url_2x":"https://evil.example/x.png"}]}]}"#;
        let mut badges = Badges::default();
        badges.add(body).unwrap();
        assert!(badges.get("x", "1").is_none());
    }

    #[test]
    fn a_dropped_message_says_why() {
        assert_eq!(sent(r#"{"data":[{"message_id":"abc-123","is_sent":true,"drop_reason":null}]}"#), Ok(()));
        let dropped = |code: &str| sent(&format!(r#"{{"data":[{{"message_id":"","is_sent":false,"drop_reason":{{"code":"{code}","message":"x"}}}}]}}"#));
        assert_eq!(dropped("msg_duplicate"), Err(DUPLICATE));
        assert_eq!(dropped("slow_mode"), Err(SLOW_MODE));
        assert_eq!(dropped("followers_only_mode"), Err(FOLLOWERS_ONLY));
        assert_eq!(dropped("user_warned"), Err(TIMED_OUT));
        assert_eq!(dropped("automod_held"), Err(HELD));
        assert_eq!(dropped("something_new"), Err(NOT_SENT));
        assert_eq!(sent("not json"), Err(REFUSED));
    }

    #[test]
    fn helix_refusals_read_as_their_meaning() {
        assert_eq!(refusal(401), SESSION_EXPIRED);
        assert_eq!(refusal(403), CHAT_NOT_ALLOWED);
        assert_eq!(refusal(429), LIMITED);
        assert_eq!(refusal(503), UNAVAILABLE);
    }
}
