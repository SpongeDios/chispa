//! Secrets in the Windows Credential Manager, under the account of the person.

use crate::platform::{Code, Secret, SecretName, SecretStore};
use keyring::{Entry, Error};

const UNAVAILABLE: Code = "secretsUnavailable";

pub struct CredentialManager;

fn entry(name: SecretName) -> Result<Entry, Code> {
    Entry::new(name.service, name.account).map_err(|_| UNAVAILABLE)
}

impl SecretStore for CredentialManager {
    fn get(&self, name: SecretName) -> Result<Option<Secret>, Code> {
        match entry(name)?.get_secret() {
            Ok(value) => Ok(Some(Secret::new(value))),
            Err(Error::NoEntry) => Ok(None),
            Err(_) => Err(UNAVAILABLE),
        }
    }

    fn set(&self, name: SecretName, value: &[u8]) -> Result<(), Code> {
        entry(name)?.set_secret(value).map_err(|_| "saveFailed")
    }

    fn delete(&self, name: SecretName) -> Result<(), Code> {
        match entry(name)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(_) => Err(UNAVAILABLE),
        }
    }
}
