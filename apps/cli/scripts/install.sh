#!/usr/bin/env bash
set -euo pipefail

# Builds the folio CLI from the Rust workspace and installs it on PATH.
# Defaults to ~/.local/bin so no sudo is needed; set PREFIX to override
# (e.g. PREFIX=/usr/local/bin, which may require sudo).

CLI_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT_DIR="$(cd "$CLI_DIR/../.." && pwd)"
PREFIX="${PREFIX:-$HOME/.local/bin}"
BINARY="folio"

if [[ -n ${NO_COLOR:-} ]]; then
	GREEN='' YELLOW='' NC=''
else
	GREEN='\033[0;32m' YELLOW='\033[1;33m' NC='\033[0m'
fi

echo "Building $BINARY..."
cargo build --release --manifest-path "$ROOT_DIR/Cargo.toml" -p folio-cli

mkdir -p "$PREFIX"
if [[ ! -w $PREFIX ]]; then
	echo -e "${YELLOW}$PREFIX is not writable. Re-run with PREFIX pointing somewhere you own, or prefix this command with sudo.${NC}" >&2
	exit 1
fi

install -m 0755 "$ROOT_DIR/target/release/$BINARY" "$PREFIX/$BINARY"
echo -e "${GREEN}✓${NC} installed $PREFIX/$BINARY"

if ! printf '%s' ":$PATH:" | grep -q ":$PREFIX:"; then
	echo -e "${YELLOW}$PREFIX is not on your PATH. Add this to your shell profile:${NC}"
	echo "  export PATH=\"$PREFIX:\$PATH\""
fi

echo "Next: run 'folio init --agent claude' (or codex) inside a repository."
