use std::collections::HashMap;
use std::sync::RwLock;

use crate::config::Config;
use crate::store::{SkinStore, StoredSkin};

pub const MOD_ID: &str = "skinsrestorer";
pub const STORE_FILE: &str = "skins.json";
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

    /// Replaces the active config with the parsed text (defaults on malformed input).
    pub(crate) fn apply_config_text(&self, text: &str) {
        self.state_mut().config = crate::config::parse_config(text);
    }

}

pub(crate) fn log_warn(host: &dyn mod_api::ServerHost, line: &str) {
    let _ = host
        .messages()
        .console_log(MOD_ID, mod_api::ConsoleLevel::Warn, line);
}

pub(crate) fn save_store(
    host: &mut dyn mod_api::ServerHost,
    state: &mut Runtime,
) -> Result<(), ()> {
    let path = match mod_api::ConfigPath::new(STORE_FILE) {
        Ok(path) => path,
        Err(error) => {
            log_warn(host, &format!("{MOD_ID}: cannot build data path: {error}"));
            return Err(());
        }
    };
    match host
        .data_files()
        .write(&path, &crate::store::to_json(&state.store))
    {
        Ok(()) => {
            state.store.clear_dirty();
            Ok(())
        }
        Err(error) => {
            log_warn(host, &format!("{MOD_ID}: cannot write {STORE_FILE}: {error}"));
            Err(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn apply_config_text_updates_state_config() {
        let mod_ = SkinsRestorer::new();
        assert_eq!(mod_.state().config.cooldown_seconds, 30);
        mod_.apply_config_text("cooldown_seconds = 5\nurl_allowed_hosts = [\"example.com\"]\n");
        assert_eq!(mod_.state().config.cooldown_seconds, 5);
        assert_eq!(mod_.state().config.url_allowed_hosts, vec!["example.com".to_owned()]);
        mod_.apply_config_text("invalid = [");
        assert_eq!(mod_.state().config, crate::config::Config::default());
    }

}
