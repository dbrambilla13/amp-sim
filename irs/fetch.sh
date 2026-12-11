#!/usr/bin/env bash
# Download the cabinet IRs used for listening tests into irs/. They stay out of git: the
# Line 6 Allure Pack is a free download, but its licence does not grant redistribution.
set -euo pipefail
cd "$(dirname "$0")"
# sha256sum on Linux, shasum on macOS.
if command -v sha256sum >/dev/null; then sha="sha256sum"; else sha="shasum -a 256"; fi
base="https://media.githubusercontent.com/media/fnpngn/IR/master/Allure%20Pack"
fetch() { # name file sha256
  curl -fsSL -o "$1.wav.tmp" "$base/$2"
  echo "$3  $1.wav.tmp" | $sha -c --quiet -
  mv "$1.wav.tmp" "$1.wav"
  echo "irs/$1.wav ← $2"
}
fetch chime  Allure_64_A30_G12.wav        0258ff671633a4d5abee372e6dc6478c40307780a9ced78fb2721425ebd66beb
fetch clean  Allure_64_USDeluxe_P12N.wav  f2e06e7ba70f4204de10362968e457d29e367501d62a32a7b1a586182c9d4a09
fetch crunch Allure_67_Brit_Greenback.wav cd1db3f5543ae3898e716f773e319c76a630732c3d02614ed120a83b8b00e226
