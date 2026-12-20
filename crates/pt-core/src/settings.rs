//! Settings seam for PowerfulToys.
//!
//! Settings are keyed JSON blobs stored per utility. The [`Settings`] trait
//! abstracts *where* they live (local JSON file on Windows, in-memory for
//! tests, platform storage later) so utilities never touch the filesystem
//! directly and the core remains host-agnostic.
//!
//! Implementations: [`MemorySettings`] (tests / non-Windows builds) and a
//! [`JsonFileSettings`] used on Windows (and available for testing on any
//! host via temp files).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{PowerfulToysError, PowerfulToysResult};

/// A single settings value is arbitrary JSON.
pub type SettingsValue = Value;

/// A settings store maps keys to JSON values.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SettingsStore(pub BTreeMap<String, SettingsValue>);

impl SettingsStore {
    pub fn get(&self, key: &str) -> Option<&SettingsValue> {
        self.0.get(key)
    }

    pub fn insert(&mut self, key: String, value: SettingsValue) -> Option<SettingsValue> {
        self.0.insert(key, value)
    }

    pub fn remove(&mut self, key: &str) -> Option<SettingsValue> {
        self.0.remove(key)
    }

    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.0.keys()
    }
}

/// Abstraction over a persistent settings store.
pub trait Settings: Send + Sync {
    fn get(&self, key: &str) -> PowerfulToysResult<Option<SettingsValue>>;
    fn set(&mut self, key: &str, value: SettingsValue) -> PowerfulToysResult<()>;
    fn remove(&mut self, key: &str) -> PowerfulToysResult<Option<SettingsValue>>;
    fn flush(&mut self) -> PowerfulToysResult<()>;
}

/// In-memory settings store, useful for tests and non-Windows builds where no
/// platform storage backend is wired up yet.
#[derive(Debug, Clone, Default)]
pub struct MemorySettings {
    store: SettingsStore,
}

impl MemorySettings {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_store(store: SettingsStore) -> Self {
        Self { store }
    }

    pub fn store(&self) -> &SettingsStore {
        &self.store
    }
}

impl Settings for MemorySettings {
    fn get(&self, key: &str) -> PowerfulToysResult<Option<SettingsValue>> {
        Ok(self.store.get(key).cloned())
    }

    fn set(&mut self, key: &str, value: SettingsValue) -> PowerfulToysResult<()> {
        self.store.insert(key.to_string(), value);
        Ok(())
    }

    fn remove(&mut self, key: &str) -> PowerfulToysResult<Option<SettingsValue>> {
        Ok(self.store.remove(key))
    }

    fn flush(&mut self) -> PowerfulToysResult<()> {
        // In-memory store is always consistent.
        Ok(())
    }
}

/// JSON-file-backed settings store. Values are serialized with `serde_json`.
#[derive(Debug, Clone)]
pub struct JsonFileSettings {
    path: PathBuf,
    store: SettingsStore,
    dirty: bool,
}

impl JsonFileSettings {
    /// Create (or load) settings at `path`. Missing files start empty.
    pub fn load<P: Into<PathBuf>>(path: P) -> PowerfulToysResult<Self> {
        let path = path.into();
        let store = if path.exists() {
            let text = std::fs::read_to_string(&path)
                .map_err(|e| PowerfulToysError::Io(e))?;
            serde_json::from_str::<SettingsStore>(&text).map_err(|e| {
                PowerfulToysError::Parse(format!("settings file {path:?}: {e}"))
            })?
        } else {
            SettingsStore::default()
        };
        Ok(Self {
            path,
            store,
            dirty: false,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Default for JsonFileSettings {
    fn default() -> Self {
        Self {
            path: PathBuf::new(),
            store: SettingsStore::default(),
            dirty: false,
        }
    }
}

impl Settings for JsonFileSettings {
    fn get(&self, key: &str) -> PowerfulToysResult<Option<SettingsValue>> {
        Ok(self.store.get(key).cloned())
    }

    fn set(&mut self, key: &str, value: SettingsValue) -> PowerfulToysResult<()> {
        self.store.insert(key.to_string(), value);
        self.dirty = true;
        Ok(())
    }

    fn remove(&mut self, key: &str) -> PowerfulToysResult<Option<SettingsValue>> {
        let removed = self.store.remove(key);
        self.dirty = true;
        Ok(removed)
    }

    fn flush(&mut self) -> PowerfulToysResult<()> {
        if !self.dirty {
            return Ok(());
        }
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| PowerfulToysError::Io(e))?;
        }
        let text = serde_json::to_string_pretty(&self.store)
            .map_err(|e| PowerfulToysError::Parse(format!("serializing settings: {e}")))?;
        std::fs::write(&self.path, text).map_err(|e| PowerfulToysError::Io(e))?;
        self.dirty = false;
        Ok(())
    }
}

impl Drop for JsonFileSettings {
    fn drop(&mut self) {
        // Best-effort flush on drop; ignore errors because we cannot report
        // them from Drop and the process may be shutting down.
        let _ = self.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_round_trip() {
        let mut settings = MemorySettings::new();
        assert!(settings.get("missing").unwrap().is_none());

        settings
            .set("hotkey", serde_json::json!({"mod": "ctrl", "key": "space"}))
            .unwrap();
        let val = settings.get("hotkey").unwrap().unwrap();
        assert_eq!(val["mod"], "ctrl");
        assert_eq!(val["key"], "space");

        settings.remove("hotkey").unwrap();
        assert!(settings.get("hotkey").unwrap().is_none());
    }

    #[test]
    fn json_file_persists() {
        let dir = std::env::temp_dir().join(format!("pt-settings-test-{}", std::process::id()));
        let path = dir.join("settings.json");
        {
            let mut settings = JsonFileSettings::load(&path).unwrap();
            settings.set("color", serde_json::json!("#ff0000")).unwrap();
            settings.flush().unwrap();
        }
        let loaded = JsonFileSettings::load(&path).unwrap();
        assert_eq!(
            loaded.get("color").unwrap().unwrap(),
            serde_json::json!("#ff0000")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn json_file_missing_is_empty() {
        let dir = std::env::temp_dir().join(format!("pt-settings-missing-{}", std::process::id()));
        let path = dir.join("nope.json");
        let settings = JsonFileSettings::load(&path).unwrap();
        assert!(settings.get("anything").unwrap().is_none());
    }
}
