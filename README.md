# SkinsRestorer for Horizon

Unofficial native Horizon server mod that ports the core SkinsRestorer features: per-player skins, `/skin set|own|clear|url`, persistence, cooldown and config.

Inspired by [SkinsRestorer](https://github.com/SkinsRestorer/SkinsRestorer) (GPL-3.0). This project is not affiliated with or endorsed by the SkinsRestorer team.

## Usage

- `/skin set <player_name>` — look up a Mojang account by name and apply its skin (asynchronous; the result is reported when the lookup finishes or times out after 30 seconds).
- `/skin own` — restore the player's own original skin.
- `/skin clear` — remove the stored skin for the player.
- `/skin url <url>` — apply a skin from an `http`/`https` image URL. Only available in offline mode; the URL host must be in `url_allowed_hosts`.

All players may use the commands (no permission system integration yet).

## Config

The mod config is stored by the game in the mod's config file (`skinsrestorer` common config). Defaults:

```toml
cooldown_seconds = 30
url_allowed_hosts = []
```

- `cooldown_seconds` — delay between skin changes per player, in seconds (`0` disables the cooldown). Default 30.
- `url_allowed_hosts` — allowlist of hosts (or subdomains) accepted by `/skin url`, for example `url_allowed_hosts = ["example.com", "cdn.example.net"]`. Empty refuses every URL.

Skin data is stored in `skins.json` in the mod data directory managed by Horizon.

## Requirements

- Horizon server/engine built from `c666da0` or newer for immediate own-view skin refresh (`player_apply_skin`); older builds only update other players and require rejoin.
- The manifest `horizon-mod.toml` pins the exact Horizon and mixins commits and uses the `registries` capability for native dependencies.

## Build and test

Run unit tests with the SDK fetched into `.horizon/sdk`:

```sh
horizon-launcher native-lock .
cargo test
cargo horizon-mod build
```

Build a standalone server export (same OS/architecture as the server):

```sh
horizon-launcher native-build . \
  --server-output ~/skinsrestorer-export \
  --version nightly-2026-12-20-c666da0 \
  --trust-native-code
```

Then point the server at the exported engine in `server.toml`:

```sh
horizon-server --dir ~/jomokers config set \
  engine.path=/root/skinsrestorer-export/horizon-engine
horizon-server --dir ~/jomokers restart
```

For offline dedicated servers, the launcher version directory needs prepared game files at `.local/horizon-client` as a real directory (not a symlink) before `native-build`.

## Verification

- `cargo test`: 35 passed; 0 failed; 0 ignored.
- Tested on a dedicated offline server: `/skin set`, `/skin url`, and `/skin clear` apply immediately to both the player's own view and other players, with chat feedback.

## Layout

- `horizon-mod.toml` — mod manifest and native SDK pins.
- `src/` — mod crate (`skinsrestorer_mod`).
- `LICENSE` — GPL-3.0.

## License

GPL-3.0. See [LICENSE](LICENSE).
