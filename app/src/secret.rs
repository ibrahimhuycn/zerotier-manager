//! The API token's home: the Secret Service, never a file.
//!
//! `Token` zeroizes on drop and hides itself from `Debug`. `SecretStore` is
//! async so the keyring is read immediately before each API call and the value
//! dropped right after, never cached for the process lifetime.

use std::future::Future;
use std::pin::Pin;

use zeroize::Zeroizing;

pub const KEYRING_APPLICATION: &str = "zerotier-manager";
pub const KEYRING_PURPOSE: &str = "zerotier-central-api-token";
pub const KEYRING_LABEL: &str = "ZeroTier Central API token";

/// A ZeroTier Central API token. Never printed, never persisted outside the keyring.
pub struct Token(Zeroizing<String>);

impl Token {
    pub fn new(raw: impl Into<String>) -> Self {
        Self(Zeroizing::new(raw.into().trim().to_string()))
    }

    pub fn expose(&self) -> &str {
        self.0.as_str()
    }

    /// The spec requires at least 32 characters; whitespace is never part of one.
    pub fn looks_valid(&self) -> bool {
        let token = self.expose();
        token.chars().count() >= 32 && !token.chars().any(char::is_whitespace)
    }
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Token(<redacted>)")
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    #[error("no Secret Service is running — install gnome-keyring and try again")]
    Unavailable(String),
    #[error("the keyring is locked")]
    Locked(String),
    #[error("the keyring could not be used: {0}")]
    Backend(String),
}

impl SecretError {
    /// Whether the UI should point the user at installing/unlocking the keyring.
    pub fn is_environmental(&self) -> bool {
        matches!(self, Self::Unavailable(_) | Self::Locked(_))
    }
}

pub type SecretFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait SecretStore: Send + Sync {
    fn load<'a>(&'a self) -> SecretFuture<'a, Result<Option<String>, SecretError>>;
    fn store<'a>(&'a self, token: &'a str) -> SecretFuture<'a, Result<(), SecretError>>;
    fn delete<'a>(&'a self) -> SecretFuture<'a, Result<(), SecretError>>;
}

pub fn attributes_for(user: &str) -> Vec<(String, String)> {
    vec![
        ("application".into(), KEYRING_APPLICATION.into()),
        ("purpose".into(), KEYRING_PURPOSE.into()),
        ("user".into(), user.into()),
    ]
}

pub fn current_user() -> String {
    std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .unwrap_or_else(|_| "default".to_string())
}

/// The real store: one Secret Service item, replaced in place on change.
pub struct Oo7Store {
    keyring: oo7::Keyring,
    attributes: Vec<(String, String)>,
}

impl Oo7Store {
    pub async fn open() -> Result<Self, SecretError> {
        let keyring = oo7::Keyring::new().await.map_err(map_oo7)?;
        Ok(Self {
            keyring,
            attributes: attributes_for(&current_user()),
        })
    }

    async fn ensure_unlocked(&self) -> Result<(), SecretError> {
        match self.keyring.is_locked().await {
            Ok(false) => Ok(()),
            Ok(true) => self.keyring.unlock().await.map_err(map_oo7),
            // If we cannot even ask, let the unlock attempt produce the error.
            Err(_) => self.keyring.unlock().await.map_err(map_oo7),
        }
    }
}

impl SecretStore for Oo7Store {
    fn load<'a>(&'a self) -> SecretFuture<'a, Result<Option<String>, SecretError>> {
        Box::pin(async move {
            self.ensure_unlocked().await?;
            let items = self
                .keyring
                .search_items(&self.attributes)
                .await
                .map_err(map_oo7)?;
            let Some(item) = items.into_iter().next() else {
                return Ok(None);
            };
            let secret = item.secret().await.map_err(map_oo7)?;
            Ok(secret.as_str().map(str::to_owned))
        })
    }

    fn store<'a>(&'a self, token: &'a str) -> SecretFuture<'a, Result<(), SecretError>> {
        Box::pin(async move {
            self.ensure_unlocked().await?;
            self.keyring
                .create_item(KEYRING_LABEL, &self.attributes, token.as_bytes(), true)
                .await
                .map_err(map_oo7)
        })
    }

    fn delete<'a>(&'a self) -> SecretFuture<'a, Result<(), SecretError>> {
        Box::pin(async move { self.keyring.delete(&self.attributes).await.map_err(map_oo7) })
    }
}

/// oo7 exposes no typed "service missing" error, so classify by message.
fn map_oo7(error: oo7::Error) -> SecretError {
    let text = error.to_string();
    let lower = text.to_lowercase();
    if lower.contains("locked") {
        SecretError::Locked(text)
    } else if lower.contains("no such")
        || lower.contains("not provided")
        || lower.contains("no owner")
        || lower.contains("unknown")
        || lower.contains("service")
    {
        SecretError::Unavailable(text)
    } else {
        SecretError::Backend(text)
    }
}

/// Test double; also lets the UI run without a keyring during development.
#[derive(Default)]
pub struct MemoryStore {
    value: std::sync::Mutex<Option<String>>,
}

impl MemoryStore {
    fn lock(&self) -> std::sync::MutexGuard<'_, Option<String>> {
        self.value
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }
}

impl SecretStore for MemoryStore {
    fn load<'a>(&'a self) -> SecretFuture<'a, Result<Option<String>, SecretError>> {
        Box::pin(async move { Ok(self.lock().clone()) })
    }

    fn store<'a>(&'a self, token: &'a str) -> SecretFuture<'a, Result<(), SecretError>> {
        Box::pin(async move {
            *self.lock() = Some(token.to_string());
            Ok(())
        })
    }

    fn delete<'a>(&'a self) -> SecretFuture<'a, Result<(), SecretError>> {
        Box::pin(async move {
            *self.lock() = None;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_debug_is_redacted() {
        let token = Token::new("super-secret-token-value-0123456789");
        let rendered = format!("{token:?}");
        assert!(!rendered.contains("super-secret"), "{rendered}");
        assert!(rendered.contains("<redacted>"), "{rendered}");
    }

    #[test]
    fn token_validity_follows_the_spec() {
        assert!(Token::new("a".repeat(32)).looks_valid());
        assert!(!Token::new("a".repeat(31)).looks_valid());
        assert!(!Token::new("").looks_valid());
        assert!(!Token::new(format!("{} {}", "a".repeat(20), "b".repeat(20))).looks_valid());
        assert!(Token::new(format!("  {}  ", "a".repeat(32))).looks_valid());
    }

    #[test]
    fn attributes_identify_the_app_and_user() {
        let attributes = attributes_for("ibrahim");
        assert!(attributes.contains(&("application".into(), "zerotier-manager".into())));
        assert!(attributes.contains(&("purpose".into(), "zerotier-central-api-token".into())));
        assert!(attributes.contains(&("user".into(), "ibrahim".into())));
    }

    #[tokio::test]
    async fn memory_store_contract() {
        let store = MemoryStore::default();
        assert!(store.load().await.unwrap().is_none());

        store.store("a".repeat(32).as_str()).await.unwrap();
        assert_eq!(store.load().await.unwrap(), Some("a".repeat(32)));

        store.store("b".repeat(32).as_str()).await.unwrap();
        assert_eq!(store.load().await.unwrap(), Some("b".repeat(32)));

        store.delete().await.unwrap();
        assert!(store.load().await.unwrap().is_none());
    }
}
