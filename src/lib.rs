use mod_api::{self, Hooks};

pub mod config;

#[derive(Default)]
pub struct SkinsRestorer;

#[mod_api::horizon_mod]
impl Hooks for SkinsRestorer {}
