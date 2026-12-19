//! The answers of a system without adapters: nothing is stored and nothing opens.

use super::{Capabilities, Code, Secret, SecretName, SecretStore, System, WebPage, UNSUPPORTED};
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

pub fn system() -> System {
    System { secrets: Arc::new(Nothing), web_page: Arc::new(Nothing), capabilities: Capabilities::none() }
}
