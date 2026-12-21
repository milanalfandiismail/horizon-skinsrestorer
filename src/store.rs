use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

pub const CURRENT_VERSION: u32 = 1;
pub const MAX_STORE_BYTES: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredSkin {
    pub value: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    TooLarge,
    Json,
    Version(u32),
    Uuid(String),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => write!(f, "skins.json is larger than {MAX_STORE_BYTES} bytes"),
            Self::Json => f.write_str("skins.json is not a valid store"),
            Self::Version(version) => write!(f, "unsupported skins.json version {version}"),
            Self::Uuid(key) => write!(f, "skins.json has an invalid UUID key {key:?}"),
        }
    }
}

impl std::error::Error for StoreError {}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SkinStore {
    skins: BTreeMap<u128, StoredSkin>,
    dirty: bool,
}

#[derive(Deserialize)]
struct RawEnvelope {
    version: u32,
    #[serde(default)]
    skins: BTreeMap<String, StoredSkin>,
}

#[derive(Serialize)]
struct OutEnvelope<'a> {
    version: u32,
    skins: BTreeMap<String, &'a StoredSkin>,
}

impl SkinStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, uuid: u128) -> Option<&StoredSkin> {
        self.skins.get(&uuid)
    }

    pub fn set(&mut self, uuid: u128, skin: StoredSkin) {
        if self.skins.get(&uuid) == Some(&skin) {
            return;
        }
        self.skins.insert(uuid, skin);
        self.dirty = true;
    }

    pub fn remove(&mut self, uuid: u128) -> bool {
        let removed = self.skins.remove(&uuid).is_some();
        if removed {
            self.dirty = true;
        }
        removed
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn clear_dirty(&mut self) {
        self.dirty = false;
    }

    pub fn len(&self) -> usize {
        self.skins.len()
    }

    pub fn is_empty(&self) -> bool {
        self.skins.is_empty()
    }
}

pub fn from_json(bytes: &[u8]) -> Result<SkinStore, StoreError> {
    if bytes.len() > MAX_STORE_BYTES {
        return Err(StoreError::TooLarge);
    }
    let raw: RawEnvelope = serde_json::from_slice(bytes).map_err(|_| StoreError::Json)?;
    if raw.version != CURRENT_VERSION {
        return Err(StoreError::Version(raw.version));
    }
    let mut skins = BTreeMap::new();
    for (key, skin) in raw.skins {
        let uuid = key
            .parse::<u128>()
            .map_err(|_| StoreError::Uuid(key.clone()))?;
        skins.insert(uuid, skin);
    }
    Ok(SkinStore { skins, dirty: false })
}

pub fn to_json(store: &SkinStore) -> Vec<u8> {
    let envelope = OutEnvelope {
        version: CURRENT_VERSION,
        skins: store.skins.iter().map(|(uuid, skin)| (uuid.to_string(), skin)).collect(),
    };
    serde_json::to_vec_pretty(&envelope).unwrap_or_else(|_| b"{}".to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skin(value: &str, signature: Option<&str>) -> StoredSkin {
        StoredSkin {
            value: value.to_owned(),
            signature: signature.map(str::to_owned),
        }
    }

    #[test]
    fn roundtrip_preserves_skins() {
        let mut store = SkinStore::new();
        store.set(1, skin("abc", None));
        store.set(u128::MAX, skin("def", Some("sig")));
        let bytes = to_json(&store);
        let loaded = from_json(&bytes).expect("valid store");
        assert_eq!(loaded.get(1), Some(&skin("abc", None)));
        assert_eq!(loaded.get(u128::MAX), Some(&skin("def", Some("sig"))));
        assert_eq!(loaded.len(), 2);
        assert!(!loaded.is_dirty(), "a freshly loaded store is clean");
    }

    #[test]
    fn remove_only_reports_existing_and_marks_dirty() {
        let mut store = SkinStore::new();
        assert!(!store.remove(7));
        assert!(!store.is_dirty());
        store.set(7, skin("abc", None));
        assert!(store.remove(7));
        assert!(store.is_dirty());
        assert!(!store.remove(7));
    }

    #[test]
    fn set_same_value_does_not_mark_dirty() {
        let mut store = SkinStore::new();
        store.set(7, skin("abc", None));
        store.clear_dirty();
        store.set(7, skin("abc", None));
        assert!(!store.is_dirty());
        store.set(7, skin("xyz", None));
        assert!(store.is_dirty());
    }

    #[test]
    fn unknown_version_is_rejected() {
        let bytes = br#"{"version":2,"skins":{}}"#;
        assert_eq!(from_json(bytes), Err(StoreError::Version(2)));
    }

    #[test]
    fn malformed_json_is_rejected() {
        assert_eq!(from_json(b"not json"), Err(StoreError::Json));
        assert_eq!(from_json(br#"{"skins":{}}"#), Err(StoreError::Json));
    }

    #[test]
    fn non_numeric_uuid_is_rejected() {
        let bytes = br#"{"version":1,"skins":{"abc":{"value":"x"}}}"#;
        assert_eq!(from_json(bytes), Err(StoreError::Uuid("abc".to_owned())));
    }

    #[test]
    fn oversized_input_is_rejected() {
        let bytes = vec![b' '; MAX_STORE_BYTES + 1];
        assert_eq!(from_json(&bytes), Err(StoreError::TooLarge));
    }

    #[test]
    fn missing_signature_is_omitted_from_json() {
        let mut store = SkinStore::new();
        store.set(5, skin("abc", None));
        let text = String::from_utf8(to_json(&store)).unwrap();
        assert!(text.contains("\"value\": \"abc\""));
        assert!(!text.contains("signature"));
    }
}
