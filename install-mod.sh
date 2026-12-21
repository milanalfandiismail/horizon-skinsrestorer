#!/usr/bin/env bash
# Build the SkinsRestorer native export and attach it to an existing Horizon server.
# On Linux it also bootstraps what is needed for the build: dependencies, launcher,
# the matching launcher version, server update and prepared game files.
set -euo pipefail

MOD_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
VERSION="${HORIZON_VERSION:-nightly-2026-12-20-c666da0}"
LAUNCHER_VERSION="${HORIZON_LAUNCHER_VERSION:-0.2.111}"
LAUNCHER_URL="https://github.com/horizon-rust/horizon/releases/download/launcher%40${LAUNCHER_VERSION}/horizon-launcher-linux-x86_64.tar.gz"
LAUNCHER_SHA256="87d846b80a4817e68548234d7cc1944b88fbf1fa11c7243eb2fb5b998ed39b21"
SERVER_DIR=""
EXPORT_DIR=""
LAUNCHER="${HORIZON_LAUNCHER:-}"
HORIZON_SERVER="${HORIZON_SERVER:-}"
BOOTSTRAP=1
UPDATE_SERVER=1
REBUILD=0
RESTART=0
NO_CONFIG=0
FRESH=0

usage() {
  cat <<'EOF'
Usage: ./install-mod.sh [options]

Builds the SkinsRestorer standalone server export with horizon-launcher and
points an existing Horizon server's engine.path at the exported engine.

On Ubuntu/Linux (default, --bootstrap): also installs missing apt dependencies,
downloads horizon-launcher 0.2.111 with its SHA-256 check when missing, installs
the requested Horizon version in the launcher, updates horizon-server to that
version, and reuses the server's prepared game files (or runs
`horizon-launcher prepare --download` if none can be found).

Options:
  --server-dir DIR   Existing server folder containing server.toml
                     (default: current folder if it has server.toml; otherwise pass this option)
  --mod-dir DIR      Mod source folder (default: folder containing this script)
  --version TAG      Horizon version/tag to build against
                     (default: nightly-2026-12-20-c666da0 or $HORIZON_VERSION)
  --export-dir DIR   Export folder
                     (default: ~/skinsrestorer-export-<short-commit>)
  --launcher PATH    horizon-launcher executable (default: auto-detect on PATH)
  --no-bootstrap     Do not install dependencies/launcher/version/game files
  --no-update-server Do not update horizon-server automatically
  --rebuild          Build again even if the exported engine already exists
  --restart          Restart the server after updating engine.path
  --no-config        Only build the export; do not edit server config
  --fresh            Remove generated launcher version, launcher binary, and export first, then set up from scratch
  -h, --help         Show this help

Examples:
  ./install-mod.sh --server-dir /path/to/your-server --restart
  ./install-mod.sh --server-dir /path/to/your-server --fresh --restart
  ./install-mod.sh --server-dir /path/to/your-server --no-bootstrap --rebuild --restart
EOF
}

die() { echo "error: $*" >&2; exit 1; }
need_arg() { [[ $# -ge 2 ]] || die "missing argument for $1"; }

while [[ $# -gt 0 ]]; do
  case "$1" in
    --server-dir) need_arg "$@"; SERVER_DIR="$2"; shift 2 ;;
    --mod-dir)    need_arg "$@"; MOD_DIR="$2"; shift 2 ;;
    --version)    need_arg "$@"; VERSION="$2"; shift 2 ;;
    --export-dir) need_arg "$@"; EXPORT_DIR="$2"; shift 2 ;;
    --launcher)   need_arg "$@"; LAUNCHER="$2"; shift 2 ;;
    --no-bootstrap) BOOTSTRAP=0; shift ;;
    --no-update-server) UPDATE_SERVER=0; shift ;;
    --rebuild)    REBUILD=1; shift ;;
    --restart)    RESTART=1; shift ;;
    --no-config)  NO_CONFIG=1; shift ;;
    --fresh)      FRESH=1; shift ;;
    -h|--help)    usage; exit 0 ;;
    --)           shift; break ;;
    -*)           echo "error: unknown option: $1" >&2; usage >&2; exit 2 ;;
    *)
      if [[ -z "$SERVER_DIR" && -f "$1/server.toml" ]]; then
        SERVER_DIR="$1"; shift
      else
        echo "error: unexpected argument: $1" >&2; usage >&2; exit 2
      fi
      ;;
  esac
done

MOD_DIR="$(cd "$MOD_DIR" && pwd)"
[[ -f "$MOD_DIR/horizon-mod.toml" && -f "$MOD_DIR/Cargo.toml" ]] \
  || die "$MOD_DIR does not look like the SkinsRestorer mod source folder"
[[ -f "$MOD_DIR/Cargo.lock" ]] \
  || echo "warning: Cargo.lock is missing; native-lock will recreate it" >&2

# Resolve the existing server first so bootstrap can update it and reuse its files.
if [[ "$NO_CONFIG" -eq 0 ]]; then
  if [[ -z "$SERVER_DIR" ]]; then
    if [[ -f "$PWD/server.toml" ]]; then
      SERVER_DIR="$PWD"
    fi
  fi
  [[ -n "$SERVER_DIR" ]] || die "server folder not found; pass --server-dir DIR (must contain server.toml)"
  SERVER_DIR="$(cd "$SERVER_DIR" && pwd)"
  [[ -f "$SERVER_DIR/server.toml" ]] || die "$SERVER_DIR/server.toml not found"

  if [[ -z "$HORIZON_SERVER" ]]; then
    for candidate in horizon-server "$HOME/.local/bin/horizon-server" /usr/local/bin/horizon-server; do
      if command -v "$candidate" >/dev/null 2>&1; then
        HORIZON_SERVER="$candidate"
        break
      elif [[ -x "$candidate" ]]; then
        HORIZON_SERVER="$candidate"
        break
      fi
    done
  fi
  [[ -n "$HORIZON_SERVER" ]] || die "horizon-server not found; install it or add it to PATH"
fi

find_launcher() {
  [[ -n "$LAUNCHER" ]] && return 0
  for candidate in horizon-launcher "$HOME/.local/bin/horizon-launcher" /usr/local/bin/horizon-launcher; do
    if command -v "$candidate" >/dev/null 2>&1; then
      LAUNCHER="$candidate"
      return 0
    elif [[ -x "$candidate" ]]; then
      LAUNCHER="$candidate"
      return 0
    fi
  done
}

ensure_deps() {
  local missing=()
  command -v curl >/dev/null 2>&1 || missing+=(curl)
  command -v tar >/dev/null 2>&1 || missing+=(tar)
  command -v sha256sum >/dev/null 2>&1 || missing+=(coreutils)
  command -v unzip >/dev/null 2>&1 || missing+=(unzip)
  command -v git >/dev/null 2>&1 || missing+=(git)
  if command -v dpkg >/dev/null 2>&1; then
    dpkg -s ca-certificates >/dev/null 2>&1 || missing+=(ca-certificates)
    dpkg -s openssl >/dev/null 2>&1 || missing+=(openssl)
    dpkg -s build-essential >/dev/null 2>&1 || missing+=(build-essential)
    dpkg -s libxkbcommon-x11-0 >/dev/null 2>&1 || missing+=(libxkbcommon-x11-0)
    dpkg -s libxcb-xkb1 >/dev/null 2>&1 || missing+=(libxcb-xkb1)
  fi
  [[ ${#missing[@]} -gt 0 ]] || return 0
  if [[ "$(uname -s)" == "Linux" ]] && command -v apt-get >/dev/null 2>&1 && [[ "$EUID" -eq 0 ]]; then
    echo "==> Installing missing dependencies: ${missing[*]}"
    apt-get update
    DEBIAN_FRONTEND=noninteractive apt-get install -y "${missing[@]}"
  else
    die "missing dependencies: ${missing[*]}; install them first (on Ubuntu: sudo apt install ${missing[*]})"
  fi
}

download_launcher() {
  [[ "$(uname -s)" == "Linux" ]] || die "automatic launcher download is Linux-only; install horizon-launcher manually from https://playhorizon.dev/download"
  [[ "$(uname -m)" == "x86_64" ]] || die "automatic launcher download is for x86_64 only; install horizon-launcher manually from https://playhorizon.dev/download"
  command -v curl >/dev/null 2>&1 || die "curl is required to download horizon-launcher"
  command -v sha256sum >/dev/null 2>&1 || die "sha256sum is required to verify horizon-launcher"

  local tmp target
  tmp="$(mktemp -d)"
  target="/usr/local/bin/horizon-launcher"
  if [[ "$EUID" -ne 0 ]]; then
    target="$HOME/.local/bin/horizon-launcher"
  fi
  echo "==> Downloading horizon-launcher ${LAUNCHER_VERSION}"
  curl -fL "$LAUNCHER_URL" -o "$tmp/horizon-launcher.tar.gz"
  (cd "$tmp" && echo "${LAUNCHER_SHA256}  horizon-launcher.tar.gz" | sha256sum -c -)
  tar -xzf "$tmp/horizon-launcher.tar.gz" -C "$tmp"
  local binary="$tmp/horizon-launcher"
  if [[ ! -f "$binary" ]]; then
    binary="$(find "$tmp" -maxdepth 3 -type f -name horizon-launcher -print -quit)"
  fi
  [[ -n "$binary" && -f "$binary" ]] || die "horizon-launcher binary not found in the downloaded archive"
  mkdir -p "$(dirname "$target")"
  install -m 755 "$binary" "$target"
  rm -rf "$tmp"
  LAUNCHER="$target"
}

version_dir() {
  echo "$HOME/.local/share/horizon-launcher/versions/$VERSION"
}

has_prepared_files() {
  local dir
  dir="$(version_dir)/.local/horizon-client"
  [[ -d "$dir" ]] || return 1
  [[ -n "$(find "$dir" -maxdepth 3 -name horizon-resources.json -print -quit 2>/dev/null)" ]]
}

ensure_version_installed() {
  local dir
  dir="$(version_dir)"
  if [[ ! -d "$dir" ]]; then
    echo "==> Installing Horizon ${VERSION} in horizon-launcher"
    "$LAUNCHER" install "$VERSION"
  fi
  [[ -d "$dir" ]] || die "launcher version not installed: $dir (run: $LAUNCHER install $VERSION)"
}

ensure_server_updated() {
  [[ "$NO_CONFIG" -eq 0 ]] || return 0
  local out short
  out="$("$HORIZON_SERVER" --version 2>&1 || true)"
  short="${VERSION%-*}"
  if [[ "$out" == *"$VERSION"* || ( "$short" != "$VERSION" && "$out" == *"$short"* ) ]]; then
    echo "==> Horizon server is already on ${VERSION}"
    return 0
  fi
  echo "==> Updating horizon-server to ${VERSION} (current: ${out:-unknown})"
  if ! "$HORIZON_SERVER" --dir "$SERVER_DIR" update --version "$VERSION"; then
    die "horizon-server update failed; check the version tag or run the update manually"
  fi
}

ensure_prepared_files() {
  has_prepared_files && return 0

  local src="" cand
  for cand in "$HOME/.local/share/horizon/game-files/horizon-client" \
              ${SERVER_DIR:+"$SERVER_DIR/game-files/horizon-client"}; do
    if [[ -e "$cand" && -n "$(find -L "$cand" -maxdepth 3 -name horizon-resources.json -print -quit 2>/dev/null)" ]]; then
      src="$cand"
      break
    fi
  done

  if [[ -n "$src" ]]; then
    echo "==> Reusing prepared game files from: $src"
    local dest
    dest="$(version_dir)"
    rm -rf "$dest/.local"
    mkdir -p "$dest/.local"
    cp -aL "$src" "$dest/.local/horizon-client"
  else
    echo "==> No prepared game files found; running horizon-launcher prepare --download"
    echo "    (needs a signed-in Microsoft account that owns Minecraft: Java Edition)"
    if ! "$LAUNCHER" prepare --version "$VERSION" --download; then
      die "prepare failed; run '$LAUNCHER account sign-in' first, or copy prepared files into $(version_dir)/.local/horizon-client"
    fi
  fi

  has_prepared_files || die "prepared files are incomplete under $(version_dir)/.local/horizon-client (horizon-resources.json missing)"
}

if [[ "$FRESH" -eq 1 ]]; then
  echo "==> Fresh setup: removing generated launcher/version/export state (keeping server world, config, and prepared game files)"
  rm -rf "$(version_dir)"
  fresh_export="${EXPORT_DIR:-$HOME/skinsrestorer-export-${VERSION##*-}}"
  rm -rf "$fresh_export"
  rm -f /usr/local/bin/horizon-launcher "$HOME/.local/bin/horizon-launcher"
  LAUNCHER=""
fi

if [[ "$BOOTSTRAP" -eq 1 ]]; then
  ensure_deps
  find_launcher
  if [[ -z "$LAUNCHER" ]]; then
    download_launcher
  fi
  command -v "$LAUNCHER" >/dev/null 2>&1 || [[ -x "$LAUNCHER" ]] || die "launcher is not executable: $LAUNCHER"
  ensure_version_installed
  if [[ "$UPDATE_SERVER" -eq 1 ]]; then
    ensure_server_updated
  fi
  ensure_prepared_files
else
  find_launcher
  [[ -n "$LAUNCHER" ]] || die "horizon-launcher not found; remove --no-bootstrap or pass --launcher PATH"
  command -v "$LAUNCHER" >/dev/null 2>&1 || [[ -x "$LAUNCHER" ]] || die "launcher is not executable: $LAUNCHER"
fi

if [[ -z "$EXPORT_DIR" ]]; then
  EXPORT_DIR="$HOME/skinsrestorer-export-${VERSION##*-}"
fi
if [[ "$EXPORT_DIR" != /* ]]; then
  EXPORT_DIR="$PWD/$EXPORT_DIR"
fi
ENGINE="$EXPORT_DIR/horizon-engine"

if [[ ! -f "$ENGINE" || "$REBUILD" -eq 1 ]]; then
  echo "==> Building SkinsRestorer export ($VERSION)"
  echo "    mod:    $MOD_DIR"
  echo "    export: $EXPORT_DIR"
  mkdir -p "$(dirname "$EXPORT_DIR")"
  "$LAUNCHER" native-lock "$MOD_DIR" --update-lock
  "$LAUNCHER" native-build "$MOD_DIR" \
    --server-output "$EXPORT_DIR" \
    --version "$VERSION" \
    --trust-native-code
else
  echo "==> Using existing export: $ENGINE (pass --rebuild to rebuild)"
fi

[[ -f "$ENGINE" ]] || die "export did not produce $ENGINE"
chmod +x "$ENGINE" 2>/dev/null || true

if [[ "$NO_CONFIG" -eq 1 ]]; then
  echo "==> Export ready: $ENGINE"
  echo "    Set engine.path in your server config to this file."
  exit 0
fi

echo "==> Updating server config: $SERVER_DIR"
"$HORIZON_SERVER" --dir "$SERVER_DIR" config set "engine.path=$ENGINE"

if [[ "$RESTART" -eq 1 ]]; then
  echo "==> Restarting server"
  "$HORIZON_SERVER" --dir "$SERVER_DIR" restart
else
  echo "==> Done. Restart the server to load the mod:"
  echo "    horizon-server --dir \"$SERVER_DIR\" restart"
fi
