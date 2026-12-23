#!/bin/sh
set -eu
crate=$1
shift
lib=""
targets=""
for file in "$@"; do
	case "$file" in
	tests/*.rs)
		name=${file#tests/}
		targets="$targets --test ${name%.rs}"
		;;
	*.rs) lib="--lib --bins" ;;
	esac
done
if [ $# -gt 0 ] && [ -z "$lib$targets" ]; then
	echo "cargo-test: no Rust test file in: $*" >&2
	exit 2
fi
exec cargo test -p "$crate" $lib $targets
