use mod_api::{self, Hooks};

pub mod config;
pub mod messages;
pub mod mod_state;
pub mod skin;
pub mod store;

pub use mod_state::SkinsRestorer;

#[mod_api::horizon_mod]
impl Hooks for SkinsRestorer {
    fn register_configs(&self, _: mod_api::HostSide<'_>, event: &mut mod_api::RegisterConfigsEvent<'_>) {
        event.configs.push(mod_api::Config::new(
            "skinsrestorer",
            mod_api::ConfigKind::Common,
            config::DEFAULT_TOML,
        ));
    }

    fn config_loading(&self, _: mod_api::HostSide<'_>, event: &mut mod_api::ConfigLoadingEvent<'_>) {
        self.on_config(&event.config);
    }

    fn config_reloading(&self, _: mod_api::HostSide<'_>, event: &mut mod_api::ConfigReloadingEvent<'_>) {
        self.on_config(&event.config);
    }

    fn player_login_profile(&self, event: &mut mod_api::PlayerLoginProfileEvent<'_>) {
        let mut state = self.state_mut();
        let stored = state.store.get(event.player).cloned();
        let mut original = state.originals.get(&event.player).cloned();
        let properties =
            skin::resolved_login_properties(&event.properties, stored.as_ref(), &mut original);
        *event.properties = properties;
        if let Some(orig) = original {
            state.originals.insert(event.player, orig);
        }
    }
}

impl SkinsRestorer {
    fn on_config(&self, config: &mod_api::ConfigFile) {
        if config.mod_id == "skinsrestorer" && config.kind == mod_api::ConfigKind::Common {
            self.apply_config_text(&config.text);
        }
    }
}
