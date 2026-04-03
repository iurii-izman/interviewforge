use keyring::Entry;

const SERVICE: &str = "com.interviewforge.app.credentials";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialSlot {
    DeepgramApiKey,
    LitellmApiKey,
}

impl CredentialSlot {
    fn account_key(self) -> &'static str {
        match self {
            CredentialSlot::DeepgramApiKey => "deepgram_api_key",
            CredentialSlot::LitellmApiKey => "litellm_api_key",
        }
    }

    fn entry(self) -> Result<Entry, keyring::Error> {
        Entry::new(SERVICE, self.account_key())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CredentialError {
    #[error("KEYRING")]
    Keyring(#[from] keyring::Error),
}

pub fn present(slot: CredentialSlot) -> Result<bool, CredentialError> {
    let entry = slot.entry()?;
    match entry.get_password() {
        Ok(_) => Ok(true),
        Err(keyring::Error::NoEntry) => Ok(false),
        Err(e) => Err(CredentialError::Keyring(e)),
    }
}

pub fn save(slot: CredentialSlot, secret: &str) -> Result<(), CredentialError> {
    let entry = slot.entry()?;
    if secret.is_empty() {
        return delete(slot);
    }
    entry.set_password(secret)?;
    Ok(())
}

pub fn delete(slot: CredentialSlot) -> Result<(), CredentialError> {
    let entry = slot.entry()?;
    match entry.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(CredentialError::Keyring(e)),
    }
}

/// Returns stored secret or `NoEntry` if missing.
pub fn load(slot: CredentialSlot) -> Result<String, CredentialError> {
    let entry = slot.entry()?;
    entry.get_password().map_err(CredentialError::Keyring)
}
