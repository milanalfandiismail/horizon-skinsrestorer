use mod_api::{self, Hooks};

#[derive(Default)]
pub struct SkinsRestorer;

#[mod_api::horizon_mod]
impl Hooks for SkinsRestorer {}
