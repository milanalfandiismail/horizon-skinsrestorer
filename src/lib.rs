use mod_api::{self, Hooks};

pub mod actions;
pub mod commands;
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

    fn register_commands(
        &self,
        _: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::RegisterCommandsEvent<'_>,
    ) {
        event.commands.push(mod_api::Command::new("skin set <skin:player_name>"));
        event.commands.push(mod_api::Command::new("skin own"));
        event.commands.push(mod_api::Command::new("skin clear"));
        event.commands.push(mod_api::Command::new("skin url <url:text>"));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::RunModCommandEvent<'_>,
    ) -> mod_api::Flow {
        let parsed = commands::parse(&event.command.literals, |name| {
            match event.command.argument(name) {
                Some(mod_api::CommandArgumentValue::String(value)) => Some(value.clone()),
                _ => None,
            }
        });
        let Some(command) = parsed else {
            return mod_api::Flow::Continue;
        };
        let player = match &event.source {
            mod_api::CommandSource::Player { player, .. } => *player,
            _ => {
                let _ = host
                    .commands()
                    .feedback(mod_api::Text::literal(messages::PLAYER_ONLY));
                return mod_api::Flow::Cancel;
            }
        };
        actions::handle(self, host, player, command)
    }

    fn server_started(
        &self,
        host: &mut dyn mod_api::ServerHost,
        _: &mut mod_api::ServerStartedEvent,
    ) {
        let mut state = self.state_mut();
        state.reset_session_state();
        let path = match mod_api::ConfigPath::new(mod_state::STORE_FILE) {
            Ok(path) => path,
            Err(error) => {
                mod_state::log_warn(
                    host,
                    &format!("{}: cannot build data path: {error}", mod_state::MOD_ID),
                );
                state.store = store::SkinStore::default();
                return;
            }
        };
        match host.data_files().read(&path) {
            Ok(bytes) => match store::from_json(&bytes) {
                Ok(loaded) => state.store = loaded,
                Err(error) => {
                    mod_state::log_warn(
                        host,
                        &format!(
                            "{}: cannot parse {} ({error}); starting empty",
                            mod_state::MOD_ID,
                            mod_state::STORE_FILE
                        ),
                    );
                    state.store = store::SkinStore::default();
                }
            },
            Err(mod_api::ConfigFileError::NotFound) => {
                state.store = store::SkinStore::default();
            }
            Err(error) => {
                mod_state::log_warn(
                    host,
                    &format!(
                        "{}: cannot read {}: {error}; starting empty",
                        mod_state::MOD_ID,
                        mod_state::STORE_FILE
                    ),
                );
                state.store = store::SkinStore::default();
            }
        }
    }

    fn server_tick(
        &self,
        host: &mut dyn mod_api::ServerHost,
        _: &mut mod_api::ServerTickEvent<'_>,
    ) {
        actions::on_tick(self, host);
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
