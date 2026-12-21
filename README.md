# SkinsRestorer for Horizon

Unofficial native Horizon server mod that ports the core SkinsRestorer features: per-player skins, `/skin set|own|clear|url`, persistence, cooldown and config.

Inspired by [SkinsRestorer](https://github.com/SkinsRestorer/SkinsRestorer) (GPL-3.0). This project is not affiliated with or endorsed by the SkinsRestorer team.

## Features

- `/skin set <player_name>` — look up a Mojang account by name and apply its skin (asynchronous; the result is reported when the lookup finishes or times out after 30 seconds).
- `/skin own` — restore the player's own original skin.
- `/skin clear` — remove the stored skin for the player.
- `/skin url <url>` — apply a skin from an `http`/`https` image URL. Only available in offline mode; the URL host must be in `url_allowed_hosts`.
- Applies immediately to the player's own view and to other players (needs Horizon `c666da0` or newer; older builds only update other players and need a rejoin).
- All players may use the commands (no permission system integration yet).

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

- Horizon server/client build `c666da0ce8ba97d5542e9d321d40f9df10455e29` or newer. `horizon-mod.toml` pins the exact Horizon and mixins commits.
- The mod uses native registry crates (`serde`, `serde_json`, `toml`, `base64`), so `horizon-mod.toml` enables the `registries` capability and `Cargo.lock` must be kept.
- The standalone server export and the server must be built for the **same OS and CPU architecture** (Windows x64, Linux x86-64, etc.).
- Build users must trust native code: the mod and its registry dependencies compile and run with your rights.

## Quick start (Windows)

Run the PowerShell commands in an ordinary (non-admin) PowerShell.

### 1. Install Horizon

```powershell
irm https://dl.playhorizon.dev/install/install.ps1 | iex
```

This installs `horizon-server` and `horizon-prepare` into `%LOCALAPPDATA%\Horizon` and adds them to `PATH`. It needs OpenSSL 3 to verify the signed release list; Git for Windows provides OpenSSL 3.

For the server you also need the game files. Either use the Horizon launcher (recommended for a headless/server box) or prepare from your own Minecraft copy.

Install the launcher from <https://playhorizon.dev/download> (Windows zip or `horizon-launcher-setup.exe`), put `horizon-launcher.exe` on `PATH`, then:

```powershell
horizon-launcher account sign-in
horizon-launcher prepare --download
horizon-launcher install nightly-2026-12-20-c666da0
```

`account sign-in` prints a link and code for the Microsoft account that owns Minecraft: Java Edition. `prepare --download` downloads the matching game files from Mojang.

### 2. Get the mod source

```powershell
git clone https://github.com/milanalfandiismail/horizon-skinsrestorer.git horizon-skinsrestorer
cd horizon-skinsrestorer
```

If you received a source tarball instead, extract it with `tar xzf skinsrestorer-mod.tar.gz --no-same-owner` on Linux, or `tar -xzf skinsrestorer-mod.tar.gz` in PowerShell.

### 3. Build the mod

For local unit tests/development you need Rust 1.95+ (`rustup`), plus Git. The launcher route below does **not** use your system Rust: it installs and manages its own pinned Rust toolchain and SDK slices.

Launcher build against the pinned version:

```powershell
horizon-launcher native-lock . --update-lock
horizon-launcher native-build . `
  --server-output C:\skinsrestorer-export `
  --version nightly-2026-12-20-c666da0 `
  --trust-native-code
```

Output: `C:\skinsrestorer-export\horizon-engine.exe` plus the prepared resources and staged native libraries. Keep the whole export folder together.

To build an `.hmod` package for sharing/testing with `cargo horizon-mod` (Rust 1.95+):

```powershell
cargo install --locked --git https://github.com/horizon-rust/horizon cargo-horizon-mod
cargo horizon-mod build
```

The package is written to `target\horizon-mod\skinsrestorer.hmod`. Share the `.hmod`; users' Horizon launchers compile it for their own instance/build. For a client instance you can instead build directly:

```powershell
horizon-launcher native-build C:\path\to\horizon-skinsrestorer --instance <instance-name> --trust-native-code
```

Or open the launcher's Mods page and press **Build**.

### 4. Run the server with the mod

```powershell
horizon-server --dir C:\servers\my-server config set engine.path=C:\skinsrestorer-export\horizon-engine.exe
horizon-server --dir C:\servers\my-server restart
horizon-server --dir C:\servers\my-server status
```

The server must use the exported engine; pointing at the old `horizon-engine.exe` will not load this mod.

### Windows DLL and compiler notes

- You do **not** download Horizon runtime DLLs manually. `horizon-launcher native-build` downloads the matching SDK slices and manages the Rust toolchain. On Windows x64 it places the GNU runtime DLLs (`libgcc_s_seh-1.dll`, `libwinpthread-1.dll`) beside the built executable, and the compiled mod library (`horizon_mod_*.dll`) stays in the launcher's staged native build folder. Keep that folder intact.
- Windows release binaries link the C runtime in; only Windows system DLLs are expected at runtime. If you get a missing-DLL error, make sure you are running the engine from the export/staged build folder (with its DLLs beside it), not a copied standalone EXE.
- If the build asks for a linker or MSVC tools, install Visual Studio Build Tools with **Desktop development with C++** (the launcher installs/uses its pinned Rust toolchain, but Windows still needs the linker for native registry crates).
- Do not copy a Linux export to Windows or vice versa; build on the same OS/architecture as the server.

## Quick start (Ubuntu / Linux server)

Tested on Ubuntu 22.04+ (the launcher requires glibc 2.35 or newer).

### One-command automatic install (existing server)

If `horizon-server` is already installed and the server folder already contains `server.toml`, the script can do everything automatically: install missing apt dependencies, download and SHA-256-verify `horizon-launcher` 0.2.111, update `horizon-server` to `nightly-2026-12-20-c666da0`, install that version in the launcher, reuse the server's prepared `game-files` (or run `prepare --download`), build the mod export, set `engine.path`, and restart.

```bash
# Folder server yang berisi server.toml (ganti sesuai lokasi server Anda)
SERVER_DIR="/path/to/your-server"

git clone https://github.com/milanalfandiismail/horizon-skinsrestorer.git ~/horizon-skinsrestorer
cd ~/horizon-skinsrestorer
chmod +x install-mod.sh
./install-mod.sh --server-dir "$SERVER_DIR" --restart

# Untuk setup ulang dari awal (hapus launcher, versi launcher, dan export; world/server.toml/game-files tetap aman):
./install-mod.sh --server-dir "$SERVER_DIR" --fresh --restart
```

Then verify the server and logs:

```bash
horizon-server --dir "$SERVER_DIR" status
horizon-server --dir "$SERVER_DIR" logs -n 80
pgrep -af horizon-engine
```

The output of `pgrep` should show `--resources .../skinsrestorer-export-c666da0/.local/horizon-client/...` and the exported engine path. Use `--fresh` to wipe only the generated launcher/version/export and redo the setup from scratch while keeping the server world, `server.toml`, and prepared `game-files`. Use `--no-bootstrap`, `--no-update-server`, `--rebuild`, or `--version TAG` when you need manual control; the steps below are the manual equivalent.

### Manual Ubuntu setup

### 1. Install system packages

```bash
sudo apt update
sudo apt install -y curl git unzip build-essential openssl ca-certificates \
  libxkbcommon-x11-0 libxcb-xkb1
```

- `build-essential` provides `cc`/linker for native mod builds.
- `openssl` (OpenSSL 3) is needed by the Horizon installer to verify the signed release list.
- `libxkbcommon-x11-0` and `libxcb-xkb1` are needed by the launcher on Linux (including headless/WSL setups).
- Rust (`rustup`) is only required for `cargo test`/`cargo horizon-mod`; the launcher build uses its own managed toolchain.

### 2. Install Horizon server tools and launcher

Install the server tools:

```bash
curl -fsSL https://dl.playhorizon.dev/install/install.sh | sh
export PATH="$HOME/.local/bin:$PATH"
```

This installs `horizon-server`, `horizon-prepare`, and the release under `~/.local/share/horizon/`.

The installer does **not** install `horizon-launcher`. Download the Linux launcher (`.tar.gz` or AppImage) from <https://playhorizon.dev/download>, then for example:

```bash
mkdir -p /tmp/horizon-launcher
tar -xzf ~/horizon-launcher-linux-x86_64.tar.gz -C /tmp/horizon-launcher
sudo install -m 755 /tmp/horizon-launcher/horizon-launcher /usr/local/bin/horizon-launcher
horizon-launcher --version
```

Install the exact build matching the mod and prepare game files. On a headless server:

```bash
horizon-launcher install nightly-2026-12-20-c666da0
horizon-launcher account sign-in
horizon-launcher prepare --download
```

`account sign-in` prints a link/code for a Microsoft account that owns Minecraft: Java Edition. `prepare --download` fetches the matching game files from Mojang (Java 25 is downloaded automatically if needed). If the server already has prepared files from another installed version, `horizon-launcher install` may say they are prepared already; that is fine as long as the version directory has a real `.local/horizon-client` directory.

### 3. Get the mod source

```bash
git clone https://github.com/milanalfandiismail/horizon-skinsrestorer.git ~/horizon-skinsrestorer
cd ~/horizon-skinsrestorer
```

From a tarball (recommended if you copy from Windows to Linux):

```bash
scp skinsrestorer-mod.tar.gz root@<server>:/root/
# on the server
tar xzf ~/skinsrestorer-mod.tar.gz --no-same-owner
cd ~/skinsrestorer-mod
```

`--no-same-owner` avoids harmless `Cannot change ownership` warnings when the archive was made on Windows.

### 4. Build and export the server engine

```bash
cd ~/skinsrestorer-mod
horizon-launcher native-lock . --update-lock
horizon-launcher native-build . \
  --server-output ~/skinsrestorer-export-c666da0 \
  --version nightly-2026-12-20-c666da0 \
  --trust-native-code
```

Successful output ends with `Built the server engine: /root/skinsrestorer-export-c666da0/horizon-engine`.

If the launcher fails with `the source path is neither a regular file nor a symlink to a regular file` while copying `.local`, the version directory's `.local` contains a symlink/dirty copy. Replace it with a real directory:

```bash
V=/root/.local/share/horizon-launcher/versions/nightly-2026-12-20-c666da0
rm -rf "$V/.local"
mkdir -p "$V/.local"
cp -aL /root/.local/share/horizon/game-files/horizon-client \
  "$V/.local/horizon-client"
find "$V/.local" -type l | head   # should print nothing
```

Then run the `native-build` command again.

### 5. Point the server at the exported engine

```bash
horizon-server --dir "$SERVER_DIR" config set \
  engine.path=/root/skinsrestorer-export-c666da0/horizon-engine
horizon-server --dir "$SERVER_DIR" restart
pgrep -af horizon-engine
```

The process should show `--resources /root/skinsrestorer-export-c666da0/.local/horizon-client/...` and the new engine path. Restarting disconnects online players.

### Linux runtime/DLL notes

- The Linux engine is a native ELF executable, not a DLL; the compiled mod is a shared library (`.so`) kept inside the launcher's staged build/export folder. Keep the export folder together.
- If the engine fails with `GLIBC_2.xx not found`, build the export on the same or an older-glibc Linux than the server (the launcher itself needs glibc 2.35+).
- If `native-build` fails with a missing compiler/linker (`cc`), install `build-essential`.
- If a desktop or headless launcher fails to start with a missing `libxkbcommon`/`libxcb` library, install `libxkbcommon-x11-0 libxcb-xkb1`.
- For a copy of prepared files made by hand, the target folder must be a real directory, not a symlink; use `cp -aL`.

## One-command install scripts (existing server only)

These scripts attach the mod to an **existing** Horizon server by building/exporting it and pointing `engine.path` at the exported engine. They do not create a new server/world.

On Ubuntu/Linux, `install-mod.sh` is self-contained: by default it installs missing apt dependencies (`curl`, `build-essential`, `libxkbcommon-x11-0`, `libxcb-xkb1`, etc.), downloads `horizon-launcher` 0.2.111 and verifies its SHA-256 when the launcher is missing, installs the requested Horizon version in the launcher, updates `horizon-server` to that version, reuses the server's prepared `game-files` (or runs `horizon-launcher prepare --download`), builds the export, and sets `engine.path`. No manual setup step is needed on a fresh Ubuntu server.

### Ubuntu / Linux

```bash
SERVER_DIR="/path/to/your-server"   # folder yang berisi server.toml
chmod +x install-mod.sh
./install-mod.sh --server-dir "$SERVER_DIR" \
  --version nightly-2026-12-20-c666da0 --restart
```

- Defaults: server folder is the current folder if it contains `server.toml`, otherwise pass `--server-dir DIR`; mod folder is the folder containing `install-mod.sh`; version is `nightly-2026-12-20-c666da0`; export folder is `~/skinsrestorer-export-c666da0`.
- If the export already exists, the script uses it without rebuilding. Pass `--rebuild` to rebuild after changing the mod source.
- Server auto-update happens before files are copied; prepared files are copied from the server's existing `game-files/horizon-client` into the launcher version directory with symlinks dereferenced (`cp -aL`). If none are found, the script runs `horizon-launcher prepare --download`, which needs a signed-in Microsoft account owning Minecraft: Java Edition (`horizon-launcher account sign-in`).
- `--no-update-server` skips `horizon-server update`; `--no-bootstrap` skips dependency/launcher/version/game-file setup and behaves like the manual workflow.
- Requires `horizon-server` on `PATH` (or set `HORIZON_SERVER`); the launcher is auto-downloaded unless present, or pass `--launcher PATH`.
- `--no-config` only builds the export without editing `server.toml`. `--version TAG` selects another Horizon version, and `--export-dir DIR` changes the export folder.
- Run `./install-mod.sh --help` for all options.

### Windows (PowerShell or cmd)

```powershell
.\install-mod.ps1 -ServerDir C:\servers\my-server -Restart
# after changing the mod source:
.\install-mod.ps1 -ServerDir C:\servers\my-server -Rebuild -Restart
```

From `cmd.exe`, use the batch wrapper (it forwards all arguments to the PowerShell script):

```bat
install-mod.bat -ServerDir C:\servers\my-server -Restart
```

- Defaults: server folder is the current folder if it contains `server.toml`, otherwise pass `-ServerDir DIR`; mod folder is the folder containing `install-mod.ps1`; version is `nightly-2026-12-20-c666da0`; export folder is `%USERPROFILE%\skinsrestorer-export-c666da0`.
- If the export already exists, the script uses it without rebuilding. Pass `-Rebuild` to rebuild after changing the mod source.
- Requires `horizon-launcher.exe` and `horizon-server.exe` on `PATH` (or pass `-Launcher PATH` / `-HorizonServer PATH`; `horizon-server.exe` is also auto-detected in `%LOCALAPPDATA%\Horizon`). Unlike `install-mod.sh`, the PowerShell script does not yet auto-download the launcher, update the server, or copy prepared game files; run the manual Windows steps above first if needed.
- `-NoConfig` only builds the export without editing `server.toml`. `-Version TAG` selects another Horizon version, and `-ExportDir DIR` changes the export folder.
- Run `.\install-mod.ps1 -Help` for all options.

Both scripts disconnect online players only when you pass `--restart` / `-Restart`; otherwise they print the restart command for you to run later. Running scripts are not needed on a client-only install; after `-Rebuild`, make sure the server is stopped if Windows refuses to overwrite a running `horizon-engine.exe`.

## Create a new server from scratch

These steps create a new server folder, not just attach the mod to an existing one. Use the **same Horizon version** as the mod pin (`nightly-2026-12-20-c666da0`) and build/export on the same OS and CPU architecture as the server.

### Game files without logging in

Microsoft sign-in is only needed when Horizon has to download Minecraft files for the first time (`prepare --download`). The recommended route is still the official launcher/installer from <https://playhorizon.dev/download> (and the signed release/install tools), because Horizon downloads and verifies its files against their SHA-256/size checks.

Copying prepared files is a fallback for when the official download/prepare fails (for example, no Microsoft login, a headless host, or a download error). Only copy a **complete, already-prepared** folder for the exact same Horizon/Minecraft version from an existing Horizon installation; do not mix files from different versions or copy partial folders, because the prepared files and their manifests are verified against the expected SHA-256 values. Prefer re-downloading from the official site if a file is missing or corrupted.

A note about LWJGL and other game libraries: the files under `libraries/org/lwjgl/` in a Minecraft installation are Mojang's Java-client libraries, not Horizon runtime DLLs, and Horizon's native client/server and this mod do not load them. They are only relevant if you are repairing/reusing a Minecraft Java installation. Their official upstream downloads are on <https://www.lwjgl.org/browse/release/3.4.3/bin> (there are many modules, not just `lwjgl-stb`), but Minecraft's version JSON pins specific modules, classifiers, and hashes (SHA-1/SHA-256), so download only the exact files/versions the version JSON lists and verify their checksums. Do not copy arbitrary LWJGL builds into `libraries/`; the launcher checks them and will reject mismatches. For normal Horizon use, let the official launcher download these files from Mojang (or reuse an existing prepared folder).

If Horizon reports that a checksum/SHA verification failed, do **not** bypass or edit the manifest: delete the affected file or prepared version folder, then re-download/re-run the official `prepare`/`prepare --download` (or re-download the exact signed release from Horizon's official source). For manually repaired libraries, fetch the exact file from the official source that matches the version JSON hash and verify it with `sha1sum`/`sha256sum`; a copy from another installation is only valid when it is the same version and passes verification.

A common cause of library verification failures is mixing LWJGL variants: Horizon usually expects the standard `lwjgl-<module>-3.4.3...` artifacts (`org.lwjgl:<module>:3.4.3`), while some official Minecraft installs ship patched `lwjgl-<module>-...-minecraft` / `...-mojang-...` builds. Those have different names/hashes and normally fail verification; do not rename them to pretend they match. If the standard module is missing, download the matching module from <https://www.lwjgl.org/browse/release/3.4.3/bin/> and verify its checksum, or let Horizon's official prepare fetch the exact file from its manifest.

If you already have prepared files from another Horizon installation, reuse them instead:

```bash
# On an existing Horizon server, copy the prepared files into the new server:
horizon-server --dir ~/server-baru import-resources /root/.local/share/horizon/game-files/horizon-client/26.3
```

On Windows the equivalent is:

```powershell
horizon-server --dir C:\servers\server-baru import-resources "C:\path\to\prepared\26.3"
```

You can also put the prepared folder in the new server's `resources/` directory, or point `engine.resources` at it in `server.toml`. A prepared folder must contain `horizon-resources.json` and be a real directory (not a symlink).

If you want the client/launcher itself to run without Microsoft sign-in, use the unofficial [Horizon Free](https://github.com/0CYBER/horizon-free/releases/latest) fork. It still requires your own Minecraft: Java Edition assets. For a dedicated offline server, `online_mode = false` already needs no player Microsoft account; use the whitelist/firewall if it is exposed publicly.

### Create the server folder

```bash
mkdir -p ~/server-baru && cd ~/server-baru
horizon-server init --eula --offline \
  --world world --port 25565 \
  --whitelist --player YourName --op YourName --yes
```

`--offline` sets `online_mode = false` (players join with offline UUIDs); omit it for an online-mode server and add `--no-whitelist` if you do not want a whitelist. On Windows use the same command in PowerShell with a Windows folder, for example `C:\servers\server-baru`. Running `init` without flags asks the same questions interactively.

Attach the exported engine from this mod before the first start:

```bash
horizon-server --dir ~/server-baru config set \
  engine.path=/root/skinsrestorer-export-c666da0/horizon-engine
horizon-server --dir ~/server-baru start
horizon-server --dir ~/server-baru status
```

On Windows:

```powershell
horizon-server --dir C:\servers\server-baru config set engine.path=C:\skinsrestorer-export\horizon-engine.exe
horizon-server --dir C:\servers\server-baru start
```

If the server cannot find the game files, set `engine.resources` to the prepared `26.3` folder and restart. To run another server with the same mod, repeat the folder creation and point `engine.path` at the same export folder; keep one export per Horizon version/OS architecture.

## Build and test locally

```bash
horizon-launcher native-lock . --update-lock
cargo test
```

`cargo test` uses the SDK fetched into `.horizon/sdk/`. If you are building against a local Horizon checkout instead, adjust the `horizon-mod-api` path dependency in `Cargo.toml` to `../horizon/crates/horizon-mod-api`.

## Verification

- `cargo test`: 35 passed; 0 failed; 0 ignored.
- Tested on a dedicated offline server with Horizon `nightly-2026-12-20-c666da0`: `/skin set`, `/skin url`, and `/skin clear` apply immediately to both the player's own view and other players, with chat feedback.

## Troubleshooting

- **`Cargo.lock already exists; use --update-lock` saat `horizon-launcher native-lock`** — the repository ships a `Cargo.lock`, so let the launcher re-pin it explicitly: `horizon-launcher native-lock . --update-lock` (the install scripts already pass `--update-lock`).
- **`has no signed SDK ... 404`** — the pinned Horizon version has no published SDK yet. Use an installed/available Nightly version or update the `[native] horizon` pin with `cargo horizon-mod update --horizon <commit>` and rebuild.
- **`Could not copy .../.local`** — see the Ubuntu `.local` fix above; the prepared resources must contain real files, not symlinks.
- **`/skin` only autocompletes `clear|own|set|url` and nothing happens** — verify the server engine is the exported engine (step 5) and the mod is loaded; the server logs go to `horizon-server --dir <server-dir> logs`.
- **Skin updates for other players but not yourself** — your engine is older than `c666da0`; rebuild the export with a newer version.

## Layout

- `horizon-mod.toml` — mod manifest and native SDK pins.
- `src/` — mod crate (`skinsrestorer_mod`).
- `LICENSE` — GPL-3.0.

## License

GPL-3.0. See [LICENSE](LICENSE).
