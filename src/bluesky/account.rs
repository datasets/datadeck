//! Where the Bluesky account lives: the handle in the preferences (`bluesky-handle`),
//! the app password in the macOS Keychain (generic password, service
//! `org.datadeck.bluesky`, account = handle). `DATADECK_BLUESKY_HANDLE` plus
//! `DATADECK_BLUESKY_APP_PASSWORD` take precedence when both are set, for agents and
//! CI; on other systems they are the only way.

use super::{Credentials, normalize_handle};

pub const KEYCHAIN_SERVICE: &str = "org.datadeck.bluesky";
pub const HANDLE_PREFERENCE: &str = "bluesky-handle";
pub const HANDLE_ENV: &str = "DATADECK_BLUESKY_HANDLE";
pub const PASSWORD_ENV: &str = "DATADECK_BLUESKY_APP_PASSWORD";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Environment,
    Keychain,
}

impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Self::Environment => "from the environment",
            Self::Keychain => "in the Keychain",
        }
    }
}

/// What is configured, without the password itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub handle: String,
    pub source: Source,
    pub has_password: bool,
}

/// The password store. The Keychain on macOS; tests use a map.
pub trait Store {
    fn has(&self, account: &str) -> Result<bool, String>;
    fn get(&self, account: &str) -> Result<Option<String>, String>;
    fn set(&self, account: &str, password: &str) -> Result<(), String>;
    fn delete(&self, account: &str) -> Result<(), String>;
}

/// The two environment variables, read once.
#[derive(Clone, Default)]
pub struct EnvAccount {
    pub handle: Option<String>,
    pub password: Option<String>,
}

impl EnvAccount {
    pub fn read() -> Self {
        let get = |key| std::env::var(key).ok().filter(|v| !v.trim().is_empty());
        Self {
            handle: get(HANDLE_ENV),
            password: get(PASSWORD_ENV),
        }
    }

    fn both(&self) -> Option<Credentials> {
        Some(Credentials {
            handle: normalize_handle(self.handle.as_deref()?),
            password: self.password.as_deref()?.trim().to_owned(),
        })
    }
}

/// The configured account, if any: the environment pair first, then the saved
/// handle and whether the store holds its password. Never reads the password.
pub fn status_with(
    env: &EnvAccount,
    saved_handle: Option<String>,
    store: &dyn Store,
) -> Result<Option<Account>, String> {
    if let Some(creds) = env.both() {
        return Ok(Some(Account {
            handle: creds.handle,
            source: Source::Environment,
            has_password: true,
        }));
    }
    let Some(handle) = saved_handle
        .map(|h| normalize_handle(&h))
        .filter(|h| !h.is_empty())
    else {
        return Ok(None);
    };
    Ok(Some(Account {
        has_password: store.has(&handle)?,
        handle,
        source: Source::Keychain,
    }))
}

/// The handle and password to post with, or why there are none.
pub fn credentials_with(
    env: &EnvAccount,
    saved_handle: Option<String>,
    store: &dyn Store,
) -> Result<(Credentials, Source), String> {
    if let Some(creds) = env.both() {
        return Ok((creds, Source::Environment));
    }
    let handle = saved_handle
        .map(|h| normalize_handle(&h))
        .filter(|h| !h.is_empty())
        .ok_or("No Bluesky account is set up.")?;
    let password = store
        .get(&handle)?
        .ok_or_else(|| format!("No app password is stored for @{handle}."))?;
    Ok((Credentials { handle, password }, Source::Keychain))
}

/// A handle people can type: `name.bsky.social` or a domain, without spaces.
pub fn check_handle(handle: &str) -> Result<String, String> {
    let handle = normalize_handle(handle);
    let valid = handle.contains('.')
        && !handle.starts_with('.')
        && !handle.ends_with('.')
        && handle
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    if valid {
        Ok(handle)
    } else {
        Err("Enter a handle such as name.bsky.social.".into())
    }
}

/// Saves the handle and its password. Nothing is checked over the network.
pub fn save_with(
    handle: &str,
    password: &str,
    previous: Option<String>,
    store: &dyn Store,
    save_handle: &dyn Fn(&str) -> Result<(), String>,
) -> Result<String, String> {
    let handle = check_handle(handle)?;
    if password.trim().is_empty() {
        return Err("Enter the app password.".into());
    }
    store.set(&handle, password.trim())?;
    save_handle(&handle)?;
    if let Some(old) = previous
        .map(|h| normalize_handle(&h))
        .filter(|h| !h.is_empty() && *h != handle)
    {
        store.delete(&old)?;
    }
    Ok(handle)
}

/// The Keychain (macOS) or nothing (elsewhere: environment only).
pub fn system_store() -> Box<dyn Store> {
    #[cfg(target_os = "macos")]
    {
        Box::new(Keychain)
    }
    #[cfg(not(target_os = "macos"))]
    {
        Box::new(NoStore)
    }
}

fn saved_handle() -> Option<String> {
    crate::read_preference(HANDLE_PREFERENCE)
}

pub fn status() -> Result<Option<Account>, String> {
    status_with(&EnvAccount::read(), saved_handle(), system_store().as_ref())
}

pub fn credentials() -> Result<(Credentials, Source), String> {
    credentials_with(&EnvAccount::read(), saved_handle(), system_store().as_ref())
}

pub fn save(handle: &str, password: &str) -> Result<String, String> {
    if crate::preferences_read_only() {
        return Err("A scripted launch does not save accounts.".into());
    }
    save_with(
        handle,
        password,
        saved_handle(),
        system_store().as_ref(),
        &|h| crate::save_preference(HANDLE_PREFERENCE, h).map_err(|e| e.to_string()),
    )
}

/// Removes the saved handle and its password. Returns the handle that was removed.
pub fn remove() -> Result<Option<String>, String> {
    if crate::preferences_read_only() {
        return Err("A scripted launch does not change accounts.".into());
    }
    let Some(handle) = saved_handle()
        .map(|h| normalize_handle(&h))
        .filter(|h| !h.is_empty())
    else {
        return Ok(None);
    };
    system_store().delete(&handle)?;
    crate::remove_preference(HANDLE_PREFERENCE).map_err(|e| e.to_string())?;
    Ok(Some(handle))
}

#[cfg(target_os = "macos")]
pub struct Keychain;

#[cfg(target_os = "macos")]
impl Keychain {
    fn not_found(error: &security_framework::base::Error) -> bool {
        // errSecItemNotFound
        error.code() == -25300
    }
}

#[cfg(target_os = "macos")]
impl Store for Keychain {
    /// Looks for the item's attributes only, so macOS does not ask to unlock it.
    fn has(&self, account: &str) -> Result<bool, String> {
        use security_framework::item::{ItemClass, ItemSearchOptions, Limit};
        match ItemSearchOptions::new()
            .class(ItemClass::generic_password())
            .service(KEYCHAIN_SERVICE)
            .account(account)
            .load_attributes(true)
            .limit(Limit::Max(1))
            .search()
        {
            Ok(found) => Ok(!found.is_empty()),
            Err(e) if Self::not_found(&e) => Ok(false),
            Err(e) => Err(format!("Keychain: {e}")),
        }
    }

    fn get(&self, account: &str) -> Result<Option<String>, String> {
        match security_framework::passwords::get_generic_password(KEYCHAIN_SERVICE, account) {
            Ok(bytes) => String::from_utf8(bytes)
                .map(Some)
                .map_err(|_| "Keychain: the stored password is not text.".into()),
            Err(e) if Self::not_found(&e) => Ok(None),
            Err(e) => Err(format!("Keychain: {e}")),
        }
    }

    fn set(&self, account: &str, password: &str) -> Result<(), String> {
        security_framework::passwords::set_generic_password(
            KEYCHAIN_SERVICE,
            account,
            password.as_bytes(),
        )
        .map_err(|e| format!("Keychain: {e}"))
    }

    fn delete(&self, account: &str) -> Result<(), String> {
        match security_framework::passwords::delete_generic_password(KEYCHAIN_SERVICE, account) {
            Ok(()) => Ok(()),
            Err(e) if Self::not_found(&e) => Ok(()),
            Err(e) => Err(format!("Keychain: {e}")),
        }
    }
}

/// No password store: accounts come from the environment only.
#[cfg_attr(target_os = "macos", allow(dead_code))]
pub struct NoStore;

impl Store for NoStore {
    fn has(&self, _: &str) -> Result<bool, String> {
        Ok(false)
    }
    fn get(&self, _: &str) -> Result<Option<String>, String> {
        Ok(None)
    }
    fn set(&self, _: &str, _: &str) -> Result<(), String> {
        Err(format!(
            "There is no password store on this system; set {HANDLE_ENV} and {PASSWORD_ENV} instead."
        ))
    }
    fn delete(&self, _: &str) -> Result<(), String> {
        Ok(())
    }
}
