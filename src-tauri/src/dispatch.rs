//! The one command the webview can call, and the barrier in front of every operation.
//!
//! Every request declares its access in `Request::access`. The origin of a request comes from the label of the window
//! that sent it, never from data in the request.

mod origin;
mod request;

pub use origin::Origin;
pub use request::{Request, WindowAction};

use crate::platform::{Capabilities, Code, System};
use crate::service::Service;
use crate::session;
use serde::Serialize;
use serde_json::Value;
use tauri::{Manager, WebviewWindow};

#[tauri::command]
pub async fn dispatch(window: WebviewWindow, request: Value) -> Result<Value, Code> {
    let origin = Origin::of_window(window.label())?;
    let request: Request = serde_json::from_value(request).map_err(|_| "badRequest")?;
    origin.permits(request.access())?;
    let app = window.app_handle();
    let (system, service) = (app.state::<System>(), app.state::<Service>());
    match request {
        Request::LogIn => json(service.log_in(app).await?),
        Request::ReopenLoginPage => service.reopen_login_page(&system).map(|()| Value::Null),
        Request::CancelLogIn => {
            service.cancel_login();
            Ok(Value::Null)
        }
        Request::Join { channel } => json(service.join(app, &channel).await?),
        Request::Leave => {
            service.leave();
            Ok(Value::Null)
        }
        Request::Window { action } => {
            let done = match action {
                WindowAction::Minimize => window.minimize(),
                WindowAction::ToggleMaximize if window.is_maximized().unwrap_or(false) => window.unmaximize(),
                WindowAction::ToggleMaximize => window.maximize(),
                WindowAction::Close => window.close(),
            };
            done.map(|()| Value::Null).map_err(|_| "workerUnavailable")
        }
        Request::Send { text, reply_to } => service.send(app, &text, reply_to.as_deref()).await.map(|()| Value::Null),
        Request::LogOut => {
            service.stop();
            run(&system, &service.http, Request::LogOut).await
        }
        request @ (Request::AppInfo | Request::Session) => run(&system, &service.http, request).await,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    version: &'static str,
    capabilities: Capabilities,
}

/// The requests that need no running piece, so tests can run them with a fake system.
async fn run(system: &System, http: &reqwest::Client, request: Request) -> Result<Value, Code> {
    match request {
        Request::AppInfo => json(AppInfo { version: env!("CARGO_PKG_VERSION"), capabilities: system.capabilities }),
        Request::Session => json(session::checked(system.secrets.as_ref(), http).await?),
        Request::LogOut => session::log_out(system.secrets.as_ref()).map(|()| Value::Null),
        _ => Err("badRequest"),
    }
}

fn json<T: Serialize>(value: T) -> Result<Value, Code> {
    serde_json::to_value(value).map_err(|_| "workerUnavailable")
}

#[cfg(test)]
mod tests {
    use super::origin::Access;
    use super::*;
    use crate::platform::fake;
    use serde_json::json;

    fn parse(value: Value) -> Result<Request, serde_json::Error> {
        serde_json::from_value(value)
    }

    fn http() -> reqwest::Client {
        reqwest::Client::builder().build().unwrap()
    }

    #[test]
    fn only_the_main_window_is_an_origin() {
        assert_eq!(Origin::of_window("main"), Ok(Origin::Main));
        assert_eq!(Origin::of_window("evil"), Err("notPermitted"));
    }

    #[test]
    fn requests_parse_from_the_webview_shape() {
        assert_eq!(parse(json!({ "kind": "appInfo" })).unwrap(), Request::AppInfo);
        assert_eq!(parse(json!({ "kind": "logOut" })).unwrap(), Request::LogOut);
        assert_eq!(parse(json!({ "kind": "join", "channel": "x" })).unwrap(), Request::Join { channel: "x".into() });
        assert!(parse(json!({ "kind": "formatDisk" })).is_err());
        assert!(parse(json!({ "kind": "join" })).is_err());
        assert_eq!(
            parse(json!({ "kind": "send", "text": "hola", "replyTo": "abc-1" })).unwrap(),
            Request::Send { text: "hola".into(), reply_to: Some("abc-1".into()) }
        );
        assert_eq!(parse(json!({ "kind": "send", "text": "hola" })).unwrap(), Request::Send { text: "hola".into(), reply_to: None });
        assert_eq!(
            parse(json!({ "kind": "window", "action": "toggleMaximize" })).unwrap(),
            Request::Window { action: WindowAction::ToggleMaximize }
        );
        assert!(parse(json!({ "kind": "window", "action": "destroy" })).is_err());
    }

    #[test]
    fn every_request_declares_whether_it_changes_something() {
        assert!(Request::Session.is_read());
        assert!(!Request::LogOut.is_read());
        assert!(!Request::Join { channel: "x".into() }.is_read());
        assert!(!Request::Send { text: "x".into(), reply_to: None }.is_read());
        assert_eq!(Request::LogIn.access(), Access::Account);
    }

    #[tokio::test]
    async fn a_new_device_answers_logged_out() {
        let answer = run(&fake::system(), &http(), Request::Session).await.unwrap();
        assert_eq!(answer, json!({ "state": "loggedOut" }));
    }

    #[tokio::test]
    async fn app_info_carries_the_version_and_capabilities() {
        let answer = run(&fake::system(), &http(), Request::AppInfo).await.unwrap();
        assert_eq!(answer["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(answer["capabilities"], json!({ "secrets": true, "webPage": true, "viewWatch": true }));
    }
}
