#!/usr/bin/env bash
# Download real guitar DI recordings for listening tests into di/. They stay out of git.
# Source: Alec Wright's amp-modelling dataset (DAFx 2019), in a GPL-3.0 repository. The
# guitar used is not stated. The first file starts with about 35 s of bass.
set -euo pipefail
# sha256sum on Linux, shasum on macOS.
if command -v sha256sum >/dev/null; then sha="sha256sum"; else sha="shasum -a 256"; fi
cd "$(dirname "$0")"
base="https://raw.githubusercontent.com/Alec-Wright/Automated-GuitarAmpModelling/main/Data"
fetch() { # name path sha256
  curl -fsSL -o "$1.wav.tmp" "$base/$2"
  echo "$3  $1.wav.tmp" | $sha -c --quiet -
  mv "$1.wav.tmp" "$1.wav"
  echo "di/$1.wav ← $2"
}
fetch wright-a test/ht1-input.wav 0cacb5c6830151c9bd3d8d711e17678634cc9c83d06afe35f3ef41abd6ef6465
fetch wright-b val/ht1-input.wav  bbea75a41989f2ff7da8028de37ff9b67cfab6006e2cf6ea53689bf7ad3fa410
