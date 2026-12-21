use crate::commands::SkinCommand;
use crate::config;
use crate::messages;
use crate::mod_state::{self, LOOKUP_TIMEOUT_TICKS, PendingLookup, Runtime, SkinsRestorer};
use crate::skin;
use crate::store::StoredSkin;
use mod_api::prelude::*;
use mod_api::{Flow, PlayerRef, ProfileResolution, ServerHost, Text};

pub fn cooldown_remaining(last_tick: Option<u64>, now: u64, cooldown_seconds: u64) -> u64 {
    if cooldown_seconds == 0 {
        return 0;
    }
    let Some(last) = last_tick else {
        return 0;
    };
    let elapsed_seconds = now.saturating_sub(last) / 20;
    cooldown_seconds.saturating_sub(elapsed_seconds)
}

/// Validates an `/skin url` value and returns the stored texture value.
pub fn check_url(
    online_mode: Option<bool>,
    url: &str,
    allowed: &[String],
) -> Result<String, &'static str> {
    if online_mode != Some(false) {
        return Err(messages::URL_DISABLED_ONLINE);
    }
    if config::url_host(url).is_none() {
        return Err(messages::URL_INVALID);
    }
    if !config::url_allowed(url, allowed) {
        return Err(messages::URL_NOT_ALLOWED);
    }
    Ok(config::texture_url_value(url))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnDecision {
    ApplyOriginal,
    Unavailable,
}

pub fn own_decision(original: Option<&StoredSkin>) -> OwnDecision {
    match original {
        Some(_) => OwnDecision::ApplyOriginal,
        None => OwnDecision::Unavailable,
    }
}

pub fn pending_is_expired(started_tick: u64, now: u64) -> bool {
    now.saturating_sub(started_tick) >= LOOKUP_TIMEOUT_TICKS
}

fn feedback(host: &mut dyn ServerHost, line: &str) {
    let _ = host.commands().feedback(Text::literal(line));
}

fn apply_skin(host: &mut dyn ServerHost, player: PlayerRef, skin: &StoredSkin) {
    let _ = player.set_profile_property(
        host,
        "textures",
        &skin.value,
        skin.signature.as_deref(),
    );
    let _ = player.apply_skin(host);
}

fn save_after_change(host: &mut dyn ServerHost, state: &mut Runtime) {
    if mod_state::save_store(host, state).is_err() {
        feedback(host, messages::STORE_SAVE_FAILED);
    }
}

/// Advances lookups started by `/skin set` and reports completed or expired ones.
pub fn on_tick(mod_: &SkinsRestorer, host: &mut dyn ServerHost) {
    let (now, pending) = {
        let mut state = mod_.state_mut();
        state.ticks = state.ticks.wrapping_add(1);
        (
            state.ticks,
            state
                .pending
                .iter()
                .map(|(uuid, lookup)| (*uuid, lookup.clone()))
                .collect::<Vec<_>>(),
        )
    };
    for (uuid, lookup) in pending {
        match host.profiles().resolve_name(&lookup.name) {
            ProfileResolution::Pending => {
                if pending_is_expired(lookup.started_tick, now) {
                    let removed = mod_.state_mut().pending.remove(&uuid).is_some();
                    if removed {
                        if host.player(uuid).is_some() {
                            feedback(host, messages::LOOKUP_TIMEOUT);
                        }
                    }
                }
            }
            ProfileResolution::Done(Some(profile)) => {
                let _ = mod_.state_mut().pending.remove(&uuid);
                match skin::stored_from_profile(&profile) {
                    Some(stored) => {
                        {
                            let mut state = mod_.state_mut();
                            state.store.set(uuid, stored.clone());
                        }
                        if let Some(player) = host.player(uuid) {
                            apply_skin(host, player, &stored);
                            feedback(host, messages::SKIN_APPLIED);
                        }
                        let mut state = mod_.state_mut();
                        save_after_change(host, &mut state);
                    }
                    None => {
                        if let Some(player) = host.player(uuid) {
                            feedback(host, messages::SKIN_NOT_FOUND);
                        }
                    }
                }
            }
            ProfileResolution::Done(None) => {
                let _ = mod_.state_mut().pending.remove(&uuid);
                if let Some(player) = host.player(uuid) {
                    feedback(host, messages::SKIN_NOT_FOUND);
                }
            }
            _ => {}
        }
    }
}

/// Runs a parsed `/skin` command for an online player.
pub fn handle(
    mod_: &SkinsRestorer,
    host: &mut dyn ServerHost,
    player: PlayerRef,
    command: SkinCommand,
) -> Flow {
    let uuid = player.uuid();
    let (last_tick, now, cooldown_seconds, allowed) = {
        let state = mod_.state();
        (
            state.cooldowns.get(&uuid).copied(),
            state.ticks,
            state.config.cooldown_seconds,
            state.config.url_allowed_hosts.clone(),
        )
    };
    let remaining = cooldown_remaining(last_tick, now, cooldown_seconds);
    if remaining > 0 {
        feedback(
            host,
            &format!("{} ({}s remaining)", messages::COOLDOWN, remaining),
        );
        return Flow::Cancel;
    }

    match command {
        SkinCommand::Clear => {
            let mut state = mod_.state_mut();
            state.store.remove(uuid);
            state.pending.remove(&uuid);
            let original = state.originals.get(&uuid).cloned();
            if let Some(original) = original {
                apply_skin(host, player, &original);
            }
            let tick = state.ticks;
            state.cooldowns.insert(uuid, tick);
            save_after_change(host, &mut state);
            feedback(host, messages::SKIN_CLEARED);
        }
        SkinCommand::Own => {
            let mut state = mod_.state_mut();
            let original = state.originals.get(&uuid).cloned();
            match own_decision(original.as_ref()) {
                OwnDecision::ApplyOriginal => {
                    let original = original.expect("decision guarantees original");
                    state.store.remove(uuid);
                    state.pending.remove(&uuid);
                    apply_skin(host, player, &original);
                    let tick = state.ticks;
                    state.cooldowns.insert(uuid, tick);
                    save_after_change(host, &mut state);
                    feedback(host, messages::SKIN_APPLIED);
                }
                OwnDecision::Unavailable => {
                    feedback(host, messages::OWN_SKIN_UNAVAILABLE);
                }
            }
        }
        SkinCommand::Url(url) => {
            let online_mode = host.server_online_mode();
            match check_url(online_mode, &url, &allowed) {
                Err(message) => feedback(host, message),
                Ok(value) => {
                    let skin = StoredSkin {
                        value,
                        signature: None,
                    };
                    let mut state = mod_.state_mut();
                    state.store.set(uuid, skin.clone());
                    state.pending.remove(&uuid);
                    apply_skin(host, player, &skin);
                    let tick = state.ticks;
                    state.cooldowns.insert(uuid, tick);
                    save_after_change(host, &mut state);
                    feedback(host, messages::SKIN_APPLIED);
                }
            }
        }
        SkinCommand::Set(name) => match host.profiles().resolve_name(&name) {
            ProfileResolution::Done(Some(profile)) => match skin::stored_from_profile(&profile) {
                Some(stored) => {
                    {
                        let mut state = mod_.state_mut();
                        state.store.set(uuid, stored.clone());
                        state.pending.remove(&uuid);
                        let tick = state.ticks;
                        state.cooldowns.insert(uuid, tick);
                    }
                    apply_skin(host, player, &stored);
                    let mut state = mod_.state_mut();
                    save_after_change(host, &mut state);
                    feedback(host, messages::SKIN_APPLIED);
                }
                None => feedback(host, messages::SKIN_NOT_FOUND),
            },
            ProfileResolution::Pending => {
                let mut state = mod_.state_mut();
                let tick = state.ticks;
                state
                    .pending
                    .insert(uuid, PendingLookup { name, started_tick: tick });
                state.cooldowns.insert(uuid, tick);
                feedback(host, messages::LOOKING_UP);
            }
            _ => feedback(host, messages::SKIN_NOT_FOUND),
        },
    }
    Flow::Cancel
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cooldown_counts_down_in_seconds_and_expires() {
        assert_eq!(cooldown_remaining(None, 100, 30), 0);
        assert_eq!(cooldown_remaining(Some(0), 0, 30), 30);
        assert_eq!(cooldown_remaining(Some(0), 20 * 10, 30), 20);
        assert_eq!(cooldown_remaining(Some(0), 20 * 29, 30), 1);
        assert_eq!(cooldown_remaining(Some(0), 20 * 30, 30), 0);
        assert_eq!(cooldown_remaining(Some(0), 20 * 100, 30), 0);
        assert_eq!(cooldown_remaining(Some(0), 0, 0), 0);
    }

    #[test]
    fn url_requires_offline_mode_valid_url_and_allowed_host() {
        let allowed = vec!["example.com".to_owned()];
        assert_eq!(
            check_url(Some(true), "https://example.com/a.png", &allowed),
            Err(messages::URL_DISABLED_ONLINE)
        );
        assert_eq!(
            check_url(None, "https://example.com/a.png", &allowed),
            Err(messages::URL_DISABLED_ONLINE)
        );
        assert_eq!(
            check_url(Some(false), "not a url", &allowed),
            Err(messages::URL_INVALID)
        );
        assert_eq!(
            check_url(Some(false), "https://example.com/a.png", &[]),
            Err(messages::URL_NOT_ALLOWED)
        );
        assert_eq!(
            check_url(Some(false), "https://evil.example.org/a.png", &allowed),
            Err(messages::URL_NOT_ALLOWED)
        );
        let value = check_url(Some(false), "https://example.com/a.png", &allowed).unwrap();
        assert_eq!(
            value,
            config::texture_url_value("https://example.com/a.png")
        );
    }

    #[test]
    fn own_requires_an_original_skin() {
        let skin = StoredSkin {
            value: "v".into(),
            signature: None,
        };
        assert_eq!(own_decision(None), OwnDecision::Unavailable);
        assert_eq!(own_decision(Some(&skin)), OwnDecision::ApplyOriginal);
    }

    #[test]
    fn pending_expires_at_timeout_tick() {
        assert!(!pending_is_expired(100, 100));
        assert!(!pending_is_expired(100, 100 + LOOKUP_TIMEOUT_TICKS - 1));
        assert!(pending_is_expired(100, 100 + LOOKUP_TIMEOUT_TICKS));
        assert!(pending_is_expired(100, 100 + LOOKUP_TIMEOUT_TICKS + 5));
    }
}
