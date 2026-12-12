#!/usr/bin/env bash
# Download the cabinet IRs used for listening tests into irs/. They stay out of git: they are
# free downloads whose licences do not grant redistribution.
set -euo pipefail
cd "$(dirname "$0")"
# sha256sum on Linux, shasum on macOS.
if command -v sha256sum >/dev/null; then sha="sha256sum"; else sha="shasum -a 256"; fi
base="https://media.githubusercontent.com/media/fnpngn/IR/master"
fetch() { # name path-in-repository sha256
  curl -fsSL -o "$1.wav.tmp" "$base/$2"
  echo "$3  $1.wav.tmp" | $sha -c --quiet -
  mv "$1.wav.tmp" "$1.wav"
  echo "irs/$1.wav ← $2"
}
fetch chime  "DYNAX/2%20Speaker/DY%20VX%20AC30C%20C.wav"            8ffc13138c09beda7531d9cd147d00293baf8d1eeede699eecdf1ebb177f9acf
fetch clean  "DYNAX/2%20Speaker/DY%20Fend%20Twin%20Rev%20A.wav"     934456486bbb613e9a448c2d99d325e79cb466f25f21954d04b2ee63165af43d
fetch crunch "DYNAX/4%20Speaker/DY%20Mars%20412%201960AHW%20A.wav"  b123210664df66b815429cbbf8d0c3846c1d08f8014b3634a699e84444aef820
fetch lead   "0Miscellaneous/SMG_UK_V30%2057_dc.wav"                0c4a7f4444c387db36a2c6f8461692abb4caf2bd15aca54ad67c65d8bada13a0
