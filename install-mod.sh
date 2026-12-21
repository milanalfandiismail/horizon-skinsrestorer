#!/usr/bin/env bash
# Build the SkinsRestorer native export and attach it to an existing Horizon server.
# This script does NOT create a server and does NOT install game files.
set -euo pipefail

MOD_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
VERSION="${HORIZON_VERSION:-nightly-2026-12-20-c666da0}"
SERVER_DIR=""
EXPORT_DIR=""
LAUNCHER="${HORIZON_LAUNCHER:-}"
HORIZON_SERVER="${HORIZON_SERVER:-}"
REBUILD=0
RESTART=0
NO_CONFIG=0

usage() {
  cat <<'EOF'
Usage: ./install-mod.sh [options]

Builds the SkinsRestorer standalone server export with horizon-launcher and
points an existing Horizon server's engine.path at the exported engine.

Options:
  --server-dir DIR   Existing server folder containing server.toml
                     (default: current folder if it has server.toml, else ~/jomokers)
  --mod-dir DIR      Mod source folder (default: folder containing this script)
  --version TAG      Horizon version/tag to build against
                     (default: nightly-2026-12-20-c666da0 or $HORIZON_VERSION)
  --export-dir DIR   Export folder
                     (default: ~/skinsrestorer-export-<short-commit>)
  --launcher PATH    horizon-launcher executable (default: auto-detect on PATH)
  --rebuild          Build again even if the exported engine already exists
  --restart          Restart the server after updating engine.path
  --no-config        Only build the export; do not edit server config
  -h, --help         Show this help

Examples:
  ./install-mod.sh --server-dir ~/jomokers --restart
  ./install-mod.sh --server-dir ~/jomokers --rebuild --restart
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
    --rebuild)    REBUILD=1; shift ;;
    --restart)    RESTART=1; shift ;;
    --no-config)  NO_CONFIG=1; shift ;;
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

if [[ -z "$LAUNCHER" ]]; then
  for candidate in horizon-launcher "$HOME/.local/bin/horizon-launcher" /usr/local/bin/horizon-launcher; do
    if command -v "$candidate" >/dev/null 2>&1; then
      LAUNCHER="$candidate"
      break
    fi
  done
fi
[[ -n "$LAUNCHER" ]] || die "horizon-launcher not found; install it from https://playhorizon.dev/download and put it on PATH, or pass --launcher PATH"
command -v "$LAUNCHER" >/dev/null 2>&1 || [[ -x "$LAUNCHER" ]] || die "launcher is not executable: $LAUNCHER"

if [[ -z "$EXPORT_DIR" ]]; then
  EXPORT_DIR="$HOME/skinsrestorer-export-${VERSION##*-}"
fi
if [[ "$EXPORT_DIR" != /* ]]; then
  EXPORT_DIR="$PWD/$EXPORT_DIR"
fi
ENGINE="$EXPORT_DIR/horizon-engine"

if [[ "$NO_CONFIG" -eq 0 ]]; then
  if [[ -z "$SERVER_DIR" ]]; then
    if [[ -f "$PWD/server.toml" ]]; then
      SERVER_DIR="$PWD"
    elif [[ -f "$HOME/jomokers/server.toml" ]]; then
      SERVER_DIR="$HOME/jomokers"
    fi
  fi
  [[ -n "$SERVER_DIR" ]] || die "server folder not found; pass --server-dir DIR (must contain server.toml)"
  SERVER_DIR="$(cd "$SERVER_DIR" && pwd)"
  [[ -f "$SERVER_DIR/server.toml" ]] || die "$SERVER_DIR/server.toml not found"

  if [[ -z "$HORIZON_SERVER" ]]; then
    for candidate in horizon-server "$HOME/.local/bin/horizon-server"; do
      if command -v "$candidate" >/dev/null 2>&1; then
        HORIZON_SERVER="$candidate"
        break
      fi
    done
  fi
  [[ -n "$HORIZON_SERVER" ]] || die "horizon-server not found; install it or add it to PATH"
fi

if [[ ! -f "$ENGINE" || "$REBUILD" -eq 1 ]]; then
  echo "==> Building SkinsRestorer export ($VERSION)"
  echo "    mod:    $MOD_DIR"
  echo "    export: $EXPORT_DIR"
  mkdir -p "$(dirname "$EXPORT_DIR")"
  "$LAUNCHER" native-lock "$MOD_DIR"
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
