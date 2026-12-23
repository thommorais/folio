#!/usr/bin/env bash
set -euo pipefail

REVIEW_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT_DIR="$(cd "$REVIEW_DIR/../.." && pwd)"
PREFIX="${PREFIX:-$HOME/.local/bin}"
BINARY="folio-review"

if [[ -n ${NO_COLOR:-} ]]; then
	GREEN='' YELLOW='' NC=''
else
	GREEN='\033[0;32m' YELLOW='\033[1;33m' NC='\033[0m'
fi

echo "Building $BINARY..."
cargo build --release --manifest-path "$ROOT_DIR/Cargo.toml" -p folio-review

mkdir -p "$PREFIX"
if [[ ! -w $PREFIX ]]; then
	echo -e "${YELLOW}$PREFIX is not writable. Re-run with PREFIX pointing somewhere you own, or prefix this command with sudo.${NC}" >&2
	exit 1
fi

install -m 0755 "$ROOT_DIR/target/release/$BINARY" "$PREFIX/$BINARY"
echo -e "${GREEN}✓${NC} installed $PREFIX/$BINARY"
echo "Run $BINARY plugin install to load the Claude Code plugin in every new session."

if ! printf '%s' ":$PATH:" | grep -q ":$PREFIX:"; then
	echo -e "${YELLOW}$PREFIX is not on your PATH. Add this to your shell profile:${NC}"
	echo "  export PATH=\"$PREFIX:\$PATH\""
fi
