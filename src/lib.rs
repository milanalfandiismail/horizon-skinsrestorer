use mod_api::{self, Hooks};

pub mod config;
pub mod messages;
pub mod mod_state;
pub mod skin;
pub mod store;

pub use mod_state::SkinsRestorer;

#[mod_api::horizon_mod]
impl Hooks for SkinsRestorer {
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
