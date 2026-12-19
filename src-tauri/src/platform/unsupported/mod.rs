//! The answers of a system without adapters: nothing is stored and nothing opens.

use super::{Capabilities, Code, OnStop, Secret, SecretName, SecretStore, System, ViewWatch, WebPage, UNSUPPORTED};
use std::sync::Arc;

pub struct Nothing;

impl SecretStore for Nothing {
    fn get(&self, _: SecretName) -> Result<Option<Secret>, Code> {
        Ok(None)
    }

    fn set(&self, _: SecretName, _: &[u8]) -> Result<(), Code> {
        Err(UNSUPPORTED)
    }

    fn delete(&self, _: SecretName) -> Result<(), Code> {
        Ok(())
    }
}

impl WebPage for Nothing {
    fn open(&self, _: &str) -> Result<(), Code> {
        Err(UNSUPPORTED)
    }
}

impl ViewWatch for Nothing {
    fn watch(&self, _: &tauri::WebviewWindow, _: OnStop) -> Result<(), Code> {
        Err(UNSUPPORTED)
    }
}

pub fn system() -> System {
    System { secrets: Arc::new(Nothing), web_page: Arc::new(Nothing), view_watch: Arc::new(Nothing), capabilities: Capabilities::none() }
}
