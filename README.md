# SkinsRestorer for Horizon

Native Horizon server mod that ports the core SkinsRestorer features: per-player skins, `/skin set|own|clear|url`, persistence, cooldown and config.

## Build and test

Local tests use a path dependency to the Horizon checkout (`../horizon/crates/horizon-mod-api`):

```sh
cargo test
```

Packaging into an `.hmod` needs the Horizon mod tool (`cargo horizon-mod build`), which is not installed in this environment yet.

## Layout

- `horizon-mod.toml` — mod manifest and native SDK pins.
- `src/` — mod crate (`skinsrestorer_mod`).
- `data/` — mod data directory.
