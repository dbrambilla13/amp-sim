#!/usr/bin/env bash
# Puts the app's icon in a Mac bundle: draws it at every size with amp-ui's icon example and
# packs it with iconutil into Contents/Resources/AppIcon.icns (Info.plist names it).
#   bash packaging/macos/icon.sh SOURCE_DIR "Oxidize Amps.app"
set -euo pipefail
src=$1
app=$2
set_dir=$(mktemp -d)/AppIcon.iconset
(cd "$src" && cargo run --quiet --release -p amp-ui --example icon -- "$set_dir")
mkdir -p "$app/Contents/Resources"
iconutil -c icns "$set_dir" -o "$app/Contents/Resources/AppIcon.icns"
rm -rf "$(dirname "$set_dir")"
