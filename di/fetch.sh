#!/usr/bin/env bash
# Download real guitar DI recordings for listening tests into di/. They stay out of git.
# 1. Guitar-TECHS (Pedroza et al., ICASSP 2025), CC BY 4.0, on Zenodo: twelve musical
#    excerpts by a professional guitarist, each as a DI and as a microphone on a real amp.
# 2. Alec Wright's amp-modelling dataset (DAFx 2019), in a GPL-3.0 repository. The guitar
#    used is not stated. The first file starts with about 35 s of bass.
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

# Guitar-TECHS, musical excerpts (129 MB zip, of which the audio is kept).
zip="gtechs-music.zip.tmp"
curl -fsSL -o "$zip" "https://zenodo.org/api/records/14963133/files/P3_music.zip/content"
echo "033489e22600751fb5a1633e7d856b901c6782e0486fa02135e830780d9dbfe2  $zip" | $sha -c --quiet -
tmp="$(mktemp -d)"
unzip -q "$zip" 'P3_music/audio/*' -d "$tmp"
for f in "$tmp"/P3_music/audio/directinput/directinput_*.wav; do
  n="${f##*_}"; n="${n%.wav}"
  mv "$f" "gtechs-$n.wav"
  mv "$tmp/P3_music/audio/micamp/micamp_$n.wav" "gtechs-$n-amp.wav"
done
rm -rf "$tmp" "$zip"
echo "di/gtechs-01..12.wav (DI) and di/gtechs-NN-amp.wav (real amp, microphone) ← Guitar-TECHS"
