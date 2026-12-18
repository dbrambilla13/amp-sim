#!/usr/bin/env bash
# Pack the source of a commit into a zip that installs Oxidize Amps on a Mac with no GitHub
# account: unzip it and open "Installa Oxidize Amps.command", which runs install.sh --source on the
# source inside. Runs on Linux or macOS, from anywhere in the repository.
#
#   bash packaging/macos/pack.sh [REV] [OUT_DIR]     # default: HEAD, the current directory
#
# The zip holds the tracked files of REV (no build output, no IRs) and a COMMIT file naming it.
set -euo pipefail

rev="${1:-HEAD}"
out="${2:-.}"
root="$(git rev-parse --show-toplevel)"
sha="$(git -C "$root" rev-parse --short "$rev")"
name="amp-sim-$sha"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
dir="$tmp/$name"
mkdir -p "$dir/codice"
git -C "$root" archive --format=tar "$rev" | tar -x -C "$dir/codice"
git -C "$root" log -1 --date=short --format='%h del %ad: %s' "$rev" >"$dir/codice/COMMIT"

cat >"$dir/Installa Oxidize Amps.command" <<'EOF'
#!/bin/bash
# Builds and installs Oxidize Amps from the source next to this file. No GitHub account needed.
here="$(cd "$(dirname "$0")" && pwd)"
bash "$here/codice/packaging/macos/install.sh" --source "$here/codice" "$@"
status=$?
echo
read -n 1 -s -r -p "Premi un tasto per chiudere questa finestra."
exit $status
EOF
chmod +x "$dir/Installa Oxidize Amps.command"

cat >"$dir/LEGGIMI.txt" <<EOF
Oxidize Amps, commit $(cat "$dir/codice/COMMIT")

Doppio clic su «Installa Oxidize Amps.command»: compila e installa il plugin VST3, l'app e gli IR.
La prima volta installa Rust e ci mette qualche minuto; i pacchetti successivi
ricompilano solo quello che è cambiato.

Se il Mac non lo apre («sviluppatore non identificato»), apri il Terminale e scrivi
bash seguito da uno spazio, trascina dentro il file «Installa Oxidize Amps.command» e premi Invio.
EOF

mkdir -p "$out"
(cd "$tmp" && zip -qrX "$name.zip" "$name")
mv "$tmp/$name.zip" "$out/"
echo "$(cd "$out" && pwd)/$name.zip"
