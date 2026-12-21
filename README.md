# SkinsRestorer for Horizon

Native Horizon server mod that ports the core SkinsRestorer features: per-player skins, `/skin set|own|clear|url`, persistence, cooldown and config.

## Usage

- `/skin set <player_name>` — look up a Mojang account by name and apply its skin (asynchronous; result is reported when the lookup finishes or times out after 30 seconds).
- `/skin own` — restore the player's own original skin.
- `/skin clear` — remove the stored skin for the player. In offline mode the previous textures can stay until the player reconnects.
- `/skin url <url>` — apply a skin from an `http`/`https` image URL. Only available in offline mode; the URL host must be present in `url_allowed_hosts`. Online-mode URL skins are not supported yet.

All players may use the commands (no permission system integration yet).

## Config

The mod config is stored by the game in the mod's config file (`skinsrestorer` common config). Defaults:

```toml
cooldown_seconds = 30
url_allowed_hosts = []
```

- `cooldown_seconds` — delay between skin changes per player, in seconds (`0` disables the cooldown). Default 30.
- `url_allowed_hosts` — allowlist of hosts (or subdomains) accepted by `/skin url`, for example `url_allowed_hosts = ["example.com", "cdn.example.net"]`. Empty refuses every URL.

Skin data is stored in `skins.json` inside the mod data directory managed by Horizon (`data/` in this repository is the local data placeholder).

## Build and test

Local tests use a path dependency to the Horizon checkout (`../horizon/crates/horizon-mod-api`):

```sh
cargo test
cargo check
```

Packaging into an `.hmod` needs the Horizon mod tool (`cargo horizon-mod build`), which is not installed in this environment yet. The manifest in `horizon-mod.toml` pins the Horizon and mixins commits.

## Verification

Recorded locally on 2026-12-21:

- `cargo test`: 37 passed; 0 failed (0 ignored), doc-tests 0 passed.
- `cargo check`: finished with no warnings.

Manual tests still to run once an `.hmod` package can be built:

- Offline dedicated server: `/skin url <url>` from an allowed host applies; other hosts are rejected; `/skin clear` reverts after reconnect.
- Restart the server: stored skins are still applied at login.
- `/skin set Notch` applies its skin; unknown names report not found; slow lookups time out after 30 seconds.
- The 30-second cooldown rejects a second change; `cooldown_seconds = 0` disables it.
- Online mode: `/skin url` is rejected; `/skin set` and `/skin own` work with signed textures; `/skin clear` restores the account textures on reconnect/apply.

## Layout

- `horizon-mod.toml` — mod manifest and native SDK pins.
- `src/` — mod crate (`skinsrestorer_mod`).
- `data/` — mod data directory.
