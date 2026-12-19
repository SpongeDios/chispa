//! One test fake per trait, so a test never touches the Credential Manager or the browser of the person who runs it.

use super::web_page::{is_web_page, NOT_A_WEB_PAGE};
use super::{Capabilities, Code, OnStop, Secret, SecretName, SecretStore, System, ViewWatch, WebPage};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

/// Secrets in memory.
#[derive(Default)]
pub struct Secrets(Mutex<HashMap<(String, String), Secret>>);

fn key(name: SecretName) -> (String, String) {
    (name.service.to_owned(), name.account.to_owned())
}

impl SecretStore for Secrets {
    fn get(&self, name: SecretName) -> Result<Option<Secret>, Code> {
        Ok(self.0.lock().unwrap().get(&key(name)).cloned())
    }

    fn set(&self, name: SecretName, value: &[u8]) -> Result<(), Code> {
        self.0.lock().unwrap().insert(key(name), Secret::new(value.to_vec()));
        Ok(())
    }

    fn delete(&self, name: SecretName) -> Result<(), Code> {
        self.0.lock().unwrap().remove(&key(name));
        Ok(())
    }
}

/// A browser that only remembers the pages it was asked to open.
#[derive(Default)]
pub struct Browser(pub Mutex<Vec<String>>);

impl WebPage for Browser {
    fn open(&self, url: &str) -> Result<(), Code> {
        if !is_web_page(url) {
            return Err(NOT_A_WEB_PAGE);
        }
        self.0.lock().unwrap().push(url.to_owned());
        Ok(())
    }
}

/// A watch that never hears a stop: a test cannot build a real window.
pub struct Watch;

impl ViewWatch for Watch {
    fn watch(&self, _: &tauri::WebviewWindow, _: OnStop) -> Result<(), Code> {
        Ok(())
    }
}

/// A system where everything works, in memory.
pub fn system() -> System {
    System {
        secrets: Arc::new(Secrets::default()),
        web_page: Arc::new(Browser::default()),
        view_watch: Arc::new(Watch),
        capabilities: Capabilities { secrets: true, web_page: true, view_watch: true },
    }
}
