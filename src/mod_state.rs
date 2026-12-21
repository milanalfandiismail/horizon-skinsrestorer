use std::collections::HashMap;
use std::sync::RwLock;
use std::sync::atomic::AtomicBool;

use crate::config::Config;
use crate::store::{SkinStore, StoredSkin};

pub const LOOKUP_TIMEOUT_TICKS: u64 = 600;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingLookup {
    pub name: String,
    pub started_tick: u64,
}

#[derive(Debug, Default)]
pub struct Runtime {
    pub store: SkinStore,
    pub originals: HashMap<u128, StoredSkin>,
    pub config: Config,
    pub cooldowns: HashMap<u128, u64>,
    pub pending: HashMap<u128, PendingLookup>,
    pub ticks: u64,
}

impl Runtime {
    pub fn reset_session_state(&mut self) {
        self.originals.clear();
        self.cooldowns.clear();
        self.pending.clear();
        self.ticks = 0;
    }
}

#[derive(Default)]
pub struct SkinsRestorer {
    state: RwLock<Runtime>,
    loaded: AtomicBool,
}

impl SkinsRestorer {
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn state(&self) -> std::sync::RwLockReadGuard<'_, Runtime> {
        self.state.read().unwrap_or_else(|e| e.into_inner())
    }

    pub(crate) fn state_mut(&self) -> std::sync::RwLockWriteGuard<'_, Runtime> {
        self.state.write().unwrap_or_else(|e| e.into_inner())
    }

    #[cfg(test)]
    fn with_test_skin(uuid: u128, skin: StoredSkin) -> Self {
        let mod_ = Self::new();
        mod_.state_mut().store.set(uuid, skin);
        mod_
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::{ModEntry, ProfileProperty, dispatch_player_login_profile};

    fn prop(name: &str, value: &str, signature: Option<&str>) -> ProfileProperty {
        ProfileProperty::new(
            name.to_owned(),
            value.to_owned(),
            signature.map(str::to_owned),
        )
    }

    #[test]
    fn reset_session_state_keeps_store_and_config() {
        let mut runtime = Runtime::default();
        runtime.store.set(1, StoredSkin { value: "v".into(), signature: None });
        runtime.config.cooldown_seconds = 5;
        runtime.originals.insert(1, StoredSkin { value: "o".into(), signature: None });
        runtime.cooldowns.insert(1, 99);
        runtime.pending.insert(1, PendingLookup { name: "Alex".into(), started_tick: 1 });
        runtime.ticks = 42;
        runtime.reset_session_state();
        assert_eq!(runtime.originals.len(), 0);
        assert_eq!(runtime.cooldowns.len(), 0);
        assert_eq!(runtime.pending.len(), 0);
        assert_eq!(runtime.ticks, 0);
        assert_eq!(runtime.store.get(1).map(|s| s.value.as_str()), Some("v"));
        assert_eq!(runtime.config.cooldown_seconds, 5);
    }

    #[test]
    fn login_profile_hook_replaces_textures_with_stored_skin() {
        let stored = StoredSkin {
            value: "stored".to_owned(),
            signature: Some("storedsig".to_owned()),
        };
        let mod_ = SkinsRestorer::with_test_skin(7, stored.clone());
        let mut props = vec![
            prop("other", "x", None),
            prop("textures", "login", Some("loginsig")),
        ];
        mod_api::testing::with_mods(
            vec![ModEntry::new("skinsrestorer", Box::new(mod_))].into(),
            || dispatch_player_login_profile(7, "Alex", &mut props),
        );
        assert_eq!(
            props,
            vec![
                prop("other", "x", None),
                prop("textures", "stored", Some("storedsig")),
            ]
        );
    }

    #[test]
    fn login_profile_hook_without_stored_skin_keeps_login_textures() {
        let mod_ = SkinsRestorer::new();
        let mut props = vec![prop("textures", "login", Some("loginsig"))];
        mod_api::testing::with_mods(
            vec![ModEntry::new("skinsrestorer", Box::new(mod_))].into(),
            || dispatch_player_login_profile(9, "Alex", &mut props),
        );
        assert_eq!(props, vec![prop("textures", "login", Some("loginsig"))]);
    }
}
