use mod_api::{self, Hooks};

pub mod config;
pub mod messages;
pub mod skin;
pub mod store;

#[derive(Default)]
pub struct SkinsRestorer;

#[mod_api::horizon_mod]
impl Hooks for SkinsRestorer {}
