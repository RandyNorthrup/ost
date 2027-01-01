/*!

Shared secret-service access.

This module provides mutex-protected shared access from credentials
to the Secret Service. Each store holds the singleton used by its creds.

*/

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use secret_service::{
    EncryptionType, Error as ServiceError, blocking::Item, blocking::SecretService,
};
use zbus::OwnedObjectPath;

use crate::errors::{decode_error, platform_failure};
use keyring_core::{Error, Result};

/// The default content type of passwords; see the crate docs on content types.
pub(crate) const TEXT: &str = "text/plain";

/// The default content type of secrets; see the crate docs on content types.
pub(crate) const BINARY: &str = "application/octet-stream";

pub(crate) struct Service<'a> {
    open: Mutex<Open<'a>>,
}

/// The Secret Service, the connection to the message bus it's reached on, and
/// the program that answered there (its unique name on the bus).
struct Open<'a> {
    bus: zbus::Connection,
    keyring: Option<String>,
    ss: SecretService<'a>,
}

impl Open<'_> {
    /// On a thread of its own: zbus puts a connection that is made where a
    /// Tokio runtime is current on that runtime, and a call from one of its
    /// workers could then wait on itself.
    fn new() -> Result<Self> {
        std::thread::scope(|s| s.spawn(Self::connect).join())
            .unwrap_or(Err(ServiceError::Unavailable))
            .map_err(platform_failure)
    }

    fn connect() -> std::result::Result<Self, ServiceError> {
        // (`SecretService::connect` with its connection kept beside it.)
        let bus = zruntime::block_on(zbus::Connection::session()).map_err(ServiceError::Zbus)?;
        let ss = SecretService::connect_with_existing(EncryptionType::Dh, bus.clone())?;
        let keyring = keyring_on(&bus);
        Ok(Self { bus, keyring, ss })
    }

    /// Whether the encrypted session is gone: with the message bus (it was
    /// restarted), or with the keyring's program (another one answers now).
    fn is_over(&self) -> bool {
        self.bus.is_closed() || self.keyring != keyring_on(&self.bus)
    }
}

/// The unique name of the keyring's program on `bus`; None while none runs.
fn keyring_on(bus: &zbus::Connection) -> Option<String> {
    let answer = zruntime::block_on(bus.call_method(
        Some("org.freedesktop.DBus"),
        "/org/freedesktop/DBus",
        Some("org.freedesktop.DBus"),
        "GetNameOwner",
        &"org.freedesktop.secrets",
    ));
    answer.ok()?.body().deserialize().ok()
}

impl<'a> Service<'a> {
    pub(crate) fn new() -> Result<Self> {
        Ok(Self {
            open: Mutex::new(Open::new()?),
        })
    }

    /// The Secret Service, opened again if the message bus or the keyring
    /// was restarted since the last call.
    fn open(&self) -> Result<MutexGuard<'_, Open<'a>>> {
        let mut open = self
            .open
            .lock()
            .expect("Mutex failure in credential store: please report a bug");
        if open.is_over() {
            *open = Open::new()?;
        }
        Ok(open)
    }

    pub(crate) fn find_matching_items(
        &self,
        attributes: &HashMap<&str, &str>,
    ) -> Result<Vec<OwnedObjectPath>> {
        let ss = &self.open()?.ss;
        let search = ss.search_items(attributes.clone()).map_err(decode_error)?;
        if !search.locked.is_empty() {
            let item_refs: Vec<&Item> = search.locked.iter().collect();
            ss.unlock_all(item_refs.as_slice()).map_err(decode_error)?;
        }
        let results = search
            .unlocked
            .iter()
            .chain(search.locked.iter())
            .map(|i| i.item_path.clone())
            .collect();
        Ok(results)
    }

    pub(crate) fn create_item(
        &self,
        collection: &str,
        label: &str,
        attributes: HashMap<&str, &str>,
        secret: &[u8],
        content_type: &str,
    ) -> Result<()> {
        let ss = &self.open()?.ss;
        let collection = match util::get_collection(ss, collection) {
            Ok(c) => c,
            Err(Error::NoEntry) => util::create_collection(ss, collection)?,
            Err(e) => return Err(e),
        };
        collection
            .create_item(
                label,
                attributes,
                secret,
                true, // replace
                content_type,
            )
            .map_err(platform_failure)?;
        Ok(())
    }

    pub(crate) fn delete_collection(&self, collection: &str) -> Result<()> {
        let ss = &self.open()?.ss;
        if collection.eq("default") {
            return Err(Error::NotSupportedByStore(
                "You cannot delete the default collection".to_string(),
            ));
        }
        match util::get_collection(ss, collection) {
            Ok(c) => c.delete().map_err(decode_error),
            Err(e) => Err(e),
        }
    }

    /// Given an item's path, ensure it exists and is unlocked
    pub(crate) fn ensure_unlocked(&self, path: &OwnedObjectPath) -> Result<()> {
        let ss = &self.open()?.ss;
        let item = ss.get_item_by_path(path.clone()).map_err(decode_error)?;
        item.ensure_unlocked().map_err(decode_error)
    }

    /// Given an item's path, set its secret.
    pub(crate) fn set_secret(
        &self,
        path: &OwnedObjectPath,
        secret: &[u8],
        content_type: &str,
    ) -> Result<()> {
        let ss = &self.open()?.ss;
        let item = ss.get_item_by_path(path.clone()).map_err(decode_error)?;
        item.set_secret(secret, content_type).map_err(decode_error)
    }

    /// Given an existing item's path, retrieve the content type of its secret.
    pub(crate) fn get_content_type(&self, path: &OwnedObjectPath) -> Result<String> {
        let ss = &self.open()?.ss;
        let item = ss.get_item_by_path(path.clone()).map_err(decode_error)?;
        item.get_secret_content_type().map_err(decode_error)
    }

    /// Given an existing item's path, store its secret again with the given
    /// content type.
    pub(crate) fn set_content_type(
        &self,
        path: &OwnedObjectPath,
        content_type: &str,
    ) -> Result<()> {
        let ss = &self.open()?.ss;
        let item = ss.get_item_by_path(path.clone()).map_err(decode_error)?;
        let secret = item.get_secret().map_err(decode_error)?;
        item.set_secret(&secret, content_type).map_err(decode_error)
    }

    /// Given an existing item's path, retrieve its secret.
    pub(crate) fn get_secret(&self, path: &OwnedObjectPath) -> Result<Vec<u8>> {
        let ss = &self.open()?.ss;
        let item = ss.get_item_by_path(path.clone()).map_err(decode_error)?;
        let secret = item.get_secret().map_err(decode_error)?;
        Ok(secret)
    }

    /// Given an existing item's path, retrieve its attributes.
    pub(crate) fn get_attributes(&self, path: &OwnedObjectPath) -> Result<HashMap<String, String>> {
        let ss = &self.open()?.ss;
        let item = ss.get_item_by_path(path.clone()).map_err(decode_error)?;
        let attributes = item.get_attributes().map_err(decode_error)?;
        Ok(attributes)
    }

    /// Given an existing item's path, update its attributes.
    pub(crate) fn update_attributes(
        &self,
        path: &OwnedObjectPath,
        attributes: &HashMap<&str, &str>,
    ) -> Result<()> {
        let ss = &self.open()?.ss;
        let item = ss.get_item_by_path(path.clone()).map_err(decode_error)?;
        let existing = item.get_attributes().map_err(decode_error)?;
        let mut updated: HashMap<&str, &str> = HashMap::new();
        for (k, v) in existing.iter() {
            updated.insert(k, v);
        }
        for (k, v) in attributes.iter() {
            updated.insert(k, v);
        }
        item.set_attributes(updated).map_err(decode_error)?;
        Ok(())
    }

    // Given an existing item's path, delete it.
    pub(crate) fn delete(&self, path: &OwnedObjectPath) -> Result<()> {
        let ss = &self.open()?.ss;
        let item = ss.get_item_by_path(path.clone()).map_err(decode_error)?;
        item.delete().map_err(decode_error)
    }

    // Given an existing item's path, return its label.
    pub(crate) fn get_label(&self, path: &OwnedObjectPath) -> Result<String> {
        let ss = &self.open()?.ss;
        let item = ss.get_item_by_path(path.clone()).map_err(decode_error)?;
        let label = item.get_label().map_err(decode_error)?;
        Ok(label)
    }

    // Given an existing item's path, set its label.
    pub(crate) fn set_label(&self, path: &OwnedObjectPath, label: &str) -> Result<()> {
        let ss = &self.open()?.ss;
        let item = ss.get_item_by_path(path.clone()).map_err(decode_error)?;
        item.set_label(label).map_err(decode_error)
    }
}

/// Secret Service utilities: this module is private because these can't
/// be called except from the methods of the Service struct which has
/// made the service singleton available.
mod util {
    use super::{Error, Result, decode_error};

    use secret_service::blocking::{Collection, SecretService};

    /// Find the secret service collection whose label is the given name.
    ///
    /// The name `default` is treated specially and is interpreted as naming
    /// the default collection regardless of its label (which might be different).
    pub(crate) fn get_collection<'a>(ss: &'a SecretService, name: &str) -> Result<Collection<'a>> {
        let collection = if name.eq("default") {
            ss.get_default_collection().map_err(decode_error)?
        } else {
            let all = ss.get_all_collections().map_err(decode_error)?;
            let found = all
                .into_iter()
                .find(|c| c.get_label().map(|l| l.eq(name)).unwrap_or(false));
            found.ok_or(Error::NoEntry)?
        };
        if collection.is_locked().map_err(decode_error)? {
            collection.unlock().map_err(decode_error)?;
        }
        Ok(collection)
    }

    /// Create a secret service collection labeled with the given name.
    ///
    /// If a collection with that name already exists, it is returned.
    ///
    /// The name `default` is specially interpreted to mean the default collection.
    pub(crate) fn create_collection<'a>(
        ss: &'a SecretService,
        name: &str,
    ) -> Result<Collection<'a>> {
        let collection = if name.to_ascii_lowercase().eq("default") {
            ss.get_default_collection().map_err(decode_error)?
        } else {
            ss.create_collection(name, "").map_err(decode_error)?
        };
        Ok(collection)
    }
}
