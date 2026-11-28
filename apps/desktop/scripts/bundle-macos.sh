#!/bin/sh
set -eu

test "$(uname -s)" = Darwin || { echo "This target requires macOS." >&2; exit 1; }

contents=bin/Folio.app/Contents
iconset=bin/Folio.iconset
mkdir -p "$contents/MacOS" "$contents/Resources" "$iconset"

for size in 16 32 128 256 512; do
    sips -z "$size" "$size" icon.png --out "$iconset/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z "$double" "$double" icon.png --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done

iconutil -c icns "$iconset" -o "$contents/Resources/icon.icns"
cp bin/folio-desktop "$contents/MacOS/folio-desktop"
cp packaging/Info.plist "$contents/Info.plist"
