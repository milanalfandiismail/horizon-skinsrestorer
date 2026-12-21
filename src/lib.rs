use mod_api::{self, Hooks};

pub mod config;
pub mod store;

#[derive(Default)]
pub struct SkinsRestorer;

#[mod_api::horizon_mod]
impl Hooks for SkinsRestorer {}
