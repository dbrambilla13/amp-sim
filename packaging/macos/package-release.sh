#!/usr/bin/env bash
# Assemble the macOS release zip from the built, signed bundles. Runs on macOS (ditto).
#
#   bash packaging/macos/package-release.sh "Amp Sim.vst3" "Amp Sim.app" Amp-Sim-macOS.zip
#
# The zip holds one folder, "Amp Sim": the two bundles, install.sh and "Install Amp Sim.command"
# (which runs `install.sh --bundles` on that folder: it installs both and downloads the IRs),
# README.txt (English), LEGGIMI.txt (Italian), LICENSE.txt and VERSIONE.
set -euo pipefail
vst3="${1:?usage: package-release.sh VST3 APP OUT.zip}"
app="${2:?usage: package-release.sh VST3 APP OUT.zip}"
out="${3:?usage: package-release.sh VST3 APP OUT.zip}"
root="$(cd "$(dirname "$0")/../.." && pwd)"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
dir="$tmp/Amp Sim"
mkdir -p "$dir"
ditto "$vst3" "$dir/Amp Sim.vst3"
ditto "$app" "$dir/Amp Sim.app"
cp "$root/packaging/macos/install.sh" "$dir/install.sh"
cp "$root/packaging/macos/README.txt" "$root/packaging/macos/LEGGIMI.txt" "$dir/"
cp "$root/LICENSE" "$dir/LICENSE.txt"
bash "$root/packaging/version.sh" >"$dir/VERSIONE"

cat >"$dir/Install Amp Sim.command" <<'CMD'
#!/bin/bash
# Installs the plugin and the app next to this file and downloads the free cabinet IRs.
here="$(cd "$(dirname "$0")" && pwd)"
bash "$here/install.sh" --bundles "$here" "$@"
status=$?
echo
read -n 1 -s -r -p "Press any key to close / Premi un tasto per chiudere."
exit $status
CMD
chmod +x "$dir/Install Amp Sim.command" "$dir/install.sh"

rm -f "$out"
ditto -c -k --keepParent "$dir" "$out"
echo "$out"
