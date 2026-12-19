//! The pieces that keep running: the login that waits for the person, the chat that streams, and the hourly check of
//! the session. They tell the webview what happens through events:
//!
//! - `session`: the session changed; the webview asks for it again.
//! - `login`: the login ended without a session (`{ code }`).
//! - `chat`: a status or a line of the chat (`eventsub::Update`).

use crate::emotes::{self, Emotes};
use crate::platform::{Code, SecretStore, System};
use crate::recovery::Log;
use crate::session::{self, Stored};
use crate::twitch::chat::Pictures;
use crate::twitch::{self, auth, eventsub, helix};
use futures_util::future::join3;
use serde::Serialize;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::async_runtime::JoinHandle;
use tauri::{AppHandle, Emitter, Manager};

/// The state of the running pieces, kept by Tauri.
pub struct Service {
    pub http: reqwest::Client,
    login: Mutex<Option<Waiting>>,
    chat: Mutex<Option<JoinHandle<()>>>,
    /// The Twitch id of the channel being read, where messages are sent.
    channel_id: Mutex<Option<String>>,
    /// The global emotes of 7TV, BetterTTV and FrankerFaceZ, read once per run.
    global_emotes: Mutex<Option<Emotes>>,
}

/// A login that waits for the person to enter the code.
struct Waiting {
    task: JoinHandle<()>,
    verification_uri: String,
}

/// What the webview shows while it waits.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginCode {
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    /// False when the browser did not open, so the webview says to open the page by hand.
    pub opened: bool,
}

/// The chat the person follows.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Channel {
    pub login: String,
    pub display_name: String,
    /// The emote words of 7TV, BetterTTV and FrankerFaceZ in this chat, for Tab completion.
    pub emotes: Vec<String>,
}

#[derive(Clone, Serialize)]
struct LoginEnded {
    code: Code,
}

impl Service {
    pub fn new() -> Self {
        Self { http: twitch::http(), login: Mutex::new(None), chat: Mutex::new(None), channel_id: Mutex::new(None), global_emotes: Mutex::new(None) }
    }

    /// Starts a login: asks Twitch for a code, opens the page to enter it, and waits for the person in the background.
    pub async fn log_in(&self, app: &AppHandle) -> Result<LoginCode, Code> {
        self.cancel_login();
        let start = auth::start(&self.http).await?;
        let system = app.state::<System>();
        let opened = system.web_page.open(&start.verification_uri).is_ok();
        let code = LoginCode {
            user_code: start.user_code.clone(),
            verification_uri: start.verification_uri.clone(),
            expires_in: start.expires_in,
            opened,
        };
        let task = tauri::async_runtime::spawn(wait_for_login(app.clone(), start));
        *self.login.lock().map_err(|_| "workerUnavailable")? = Some(Waiting { task, verification_uri: code.verification_uri.clone() });
        Ok(code)
    }

    /// Opens the page of the waiting login again.
    pub fn reopen_login_page(&self, system: &System) -> Result<(), Code> {
        let uri = self.login.lock().map_err(|_| "workerUnavailable")?.as_ref().map(|waiting| waiting.verification_uri.clone());
        match uri {
            Some(uri) => system.web_page.open(&uri),
            None => Err(twitch::LOGIN_EXPIRED),
        }
    }

    pub fn cancel_login(&self) {
        if let Some(waiting) = self.login.lock().ok().and_then(|mut login| login.take()) {
            waiting.task.abort();
        }
    }

    /// Follows the chat of `name`, replacing any chat followed before.
    pub async fn join(&self, app: &AppHandle, name: &str) -> Result<Channel, Code> {
        let name = name.trim().trim_start_matches('#').to_ascii_lowercase();
        if !twitch::is_channel_name(&name) {
            return Err(twitch::CHANNEL_NOT_FOUND);
        }
        let system = app.state::<System>();
        let reader = session::reader(system.secrets.as_ref(), &self.http).await?;
        let channel = helix::user_by_login(&self.http, &reader.access_token, &name).await?;
        let (badges, global, own) =
            join3(helix::badges(&self.http, &reader.access_token, &channel.id), self.global_emotes(), emotes::channel(&self.http, &channel.id)).await;
        let pictures = Pictures { badges: badges?, emotes: Emotes::layered([own, global]) };
        let emote_words = pictures.emotes.words();
        self.leave();
        let (app, http, broadcaster_id) = (app.clone(), self.http.clone(), channel.id.clone());
        let readers = SessionReaders { secrets: system.secrets.clone(), http: http.clone() };
        let task = tauri::async_runtime::spawn(async move {
            let send = |update: eventsub::Update| {
                if let (eventsub::Update::Status { status: eventsub::Status::Failed, code }, Some(log)) = (&update, app.try_state::<Arc<Log>>()) {
                    log.record(&format!("chat ended: {}", code.unwrap_or("no code")));
                }
                let _ = app.emit("chat", update);
            };
            eventsub::follow(&http, &broadcaster_id, &pictures, &readers, send).await;
        });
        *self.chat.lock().map_err(|_| "workerUnavailable")? = Some(task);
        *self.channel_id.lock().map_err(|_| "workerUnavailable")? = Some(channel.id);
        Ok(Channel { login: channel.login, display_name: channel.display_name, emotes: emote_words })
    }

    /// Writes `text` in the chat being read, as an answer to the message `reply_to` when there is one. The saved token
    /// goes first; if Twitch says it ran out, the session is renewed and the message goes once more.
    pub async fn send(&self, app: &AppHandle, text: &str, reply_to: Option<&str>) -> Result<(), Code> {
        let text = text.trim();
        if text.is_empty() || text.chars().count() > twitch::MESSAGE_LIMIT {
            return Err(twitch::MESSAGE_TOO_LONG);
        }
        if reply_to.is_some_and(|id| id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')) {
            return Err("badRequest");
        }
        let broadcaster_id = self.channel_id.lock().map_err(|_| "workerUnavailable")?.clone().ok_or(twitch::NOT_IN_CHANNEL)?;
        let system = app.state::<System>();
        let stored = session::stored(system.secrets.as_ref())?.ok_or(twitch::NOT_LOGGED_IN)?;
        let outgoing = |sender_id| helix::Outgoing { broadcaster_id: &broadcaster_id, sender_id, text, reply_to };
        match helix::send_chat(&self.http, &stored.access_token, &outgoing(&stored.user_id)).await {
            Err(twitch::SESSION_EXPIRED) => {
                let reader = session::reader(system.secrets.as_ref(), &self.http).await?;
                helix::send_chat(&self.http, &reader.access_token, &outgoing(&reader.user_id)).await
            }
            sent => sent,
        }
    }

    /// The global emotes, read the first time and kept. A read that brought none is tried again at the next join.
    async fn global_emotes(&self) -> Emotes {
        if let Some(kept) = self.global_emotes.lock().ok().and_then(|kept| kept.clone()) {
            return kept;
        }
        let read = emotes::global(&self.http).await;
        if read.len() > 0
            && let Ok(mut kept) = self.global_emotes.lock()
        {
            *kept = Some(read.clone());
        }
        read
    }

    pub fn leave(&self) {
        if let Some(task) = self.chat.lock().ok().and_then(|mut chat| chat.take()) {
            task.abort();
        }
        if let Ok(mut channel_id) = self.channel_id.lock() {
            channel_id.take();
        }
    }

    /// Stops everything that runs for the session, as the person logs out.
    pub fn stop(&self) {
        self.cancel_login();
        self.leave();
    }
}

/// The session of this device as the token source of the chat stream.
struct SessionReaders {
    secrets: Arc<dyn SecretStore>,
    http: reqwest::Client,
}

impl eventsub::Readers for SessionReaders {
    fn reader(&self) -> impl Future<Output = Result<eventsub::Reader, Code>> + Send {
        session::reader(self.secrets.as_ref(), &self.http)
    }
}

async fn wait_for_login(app: AppHandle, start: auth::DeviceStart) {
    let service = app.state::<Service>();
    let mut interval = start.interval.max(1);
    let deadline = tokio::time::Instant::now() + Duration::from_secs(start.expires_in);
    let ended = loop {
        tokio::time::sleep(Duration::from_secs(interval)).await;
        if tokio::time::Instant::now() >= deadline {
            break Err(twitch::LOGIN_EXPIRED);
        }
        match auth::poll(&service.http, &start.device_code).await {
            Ok(auth::Poll::Pending) | Err(twitch::UNAVAILABLE) => {}
            Ok(auth::Poll::SlowDown) => interval += 5,
            Ok(auth::Poll::Granted(tokens)) => break keep(&app, &service.http, &tokens).await,
            Ok(auth::Poll::Ended(code)) | Err(code) => break Err(code),
        }
    };
    if let Ok(mut login) = service.login.lock() {
        login.take();
    }
    match ended {
        Ok(()) => {
            let _ = app.emit("session", ());
        }
        Err(code) => {
            let _ = app.emit("login", LoginEnded { code });
        }
    }
}

/// Saves a granted login with whom it belongs to.
async fn keep(app: &AppHandle, http: &reqwest::Client, tokens: &auth::Tokens) -> Result<(), Code> {
    let who = match auth::validate(http, &tokens.access_token).await? {
        auth::Validity::Valid(who) => who,
        auth::Validity::Invalid => return Err(twitch::REFUSED),
    };
    let stored = Stored {
        login: who.login,
        user_id: who.user_id,
        access_token: tokens.access_token.clone(),
        refresh_token: tokens.refresh_token.clone(),
    };
    session::save(app.state::<System>().secrets.as_ref(), &stored)
}

/// Twitch asks every app that keeps a session to validate it each hour. A session that ended tells the webview.
pub fn check_every_hour(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(60 * 60)).await;
            let (system, service) = (app.state::<System>(), app.state::<Service>());
            let had_session = matches!(session::stored(system.secrets.as_ref()), Ok(Some(_)));
            if had_session && matches!(session::check(system.secrets.as_ref(), &service.http).await, Ok(None)) {
                service.stop();
                let _ = app.emit("session", ());
            }
        }
    });
}
