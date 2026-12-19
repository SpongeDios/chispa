//! The one command the webview can call, and the barrier in front of every operation.
//!
//! Every request declares its access in `Request::access`. The origin of a request comes from the label of the window
//! that sent it, never from data in the request.

mod origin;
mod request;

pub use origin::Origin;
pub use request::Request;

use crate::platform::{Capabilities, Code, System};
use crate::session;
use serde::Serialize;
use serde_json::Value;
use tauri::{Manager, WebviewWindow};

#[tauri::command]
pub async fn dispatch(window: WebviewWindow, request: Value) -> Result<Value, Code> {
    let origin = Origin::of_window(window.label())?;
    let request: Request = serde_json::from_value(request).map_err(|_| "badRequest")?;
    let system = window.state::<System>();
    handle(&system, origin, request)
}

/// Runs one request for an origin, after checking that the origin may send it.
pub fn handle(system: &System, origin: Origin, request: Request) -> Result<Value, Code> {
    origin.permits(request.access())?;
    run(system, request)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    version: &'static str,
    capabilities: Capabilities,
}

fn run(system: &System, request: Request) -> Result<Value, Code> {
    match request {
        Request::AppInfo => json(AppInfo { version: env!("CARGO_PKG_VERSION"), capabilities: system.capabilities }),
        Request::Session => json(session::current(system.secrets.as_ref())?),
        Request::LogOut => session::log_out(system.secrets.as_ref()).map(|()| Value::Null),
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

    #[test]
    fn only_the_main_window_is_an_origin() {
        assert_eq!(Origin::of_window("main"), Ok(Origin::Main));
        assert_eq!(Origin::of_window("evil"), Err("notPermitted"));
    }

    #[test]
    fn requests_parse_from_the_webview_shape() {
        assert_eq!(parse(json!({ "kind": "appInfo" })).unwrap(), Request::AppInfo);
        assert_eq!(parse(json!({ "kind": "logOut" })).unwrap(), Request::LogOut);
        assert!(parse(json!({ "kind": "formatDisk" })).is_err());
    }

    #[test]
    fn every_request_declares_whether_it_changes_something() {
        assert!(Request::Session.is_read());
        assert!(!Request::LogOut.is_read());
        assert_eq!(Request::LogOut.access(), Access::Account);
    }

    #[test]
    fn a_new_device_answers_logged_out() {
        let system = fake::system();
        let answer = handle(&system, Origin::Main, Request::Session).unwrap();
        assert_eq!(answer, json!({ "state": "loggedOut" }));
    }

    #[test]
    fn app_info_carries_the_version_and_capabilities() {
        let answer = handle(&fake::system(), Origin::Main, Request::AppInfo).unwrap();
        assert_eq!(answer["version"], env!("CARGO_PKG_VERSION"));
        assert_eq!(answer["capabilities"], json!({ "secrets": true, "webPage": true }));
    }
}
