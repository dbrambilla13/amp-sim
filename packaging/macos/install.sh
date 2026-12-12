#!/usr/bin/env bash
# Install (or update) Amp Sim on a Mac: the VST3 plugin, the standalone app and three free
# cabinet IRs, from the latest green build of `main`.
#
# The repository is private, so downloads go through the GitHub CLI (`gh`), signed in to an
# account that can read it. Usage:
#
#   bash install.sh             # plugin, app and IRs
#   bash install.sh --no-app    # also --no-vst3, --no-irs
#
# Or straight from GitHub, without downloading this file first (once gh is signed in):
#
#   bash <(gh api -H 'Accept: application/vnd.github.raw' repos/dbrambilla13/amp-sim/contents/packaging/macos/install.sh)
#
# Build artifacts are kept 30 days: if the last push to main is older, re-run the
# "macOS VST3" workflow on GitHub (Actions › macOS VST3 › Run workflow) first.
set -euo pipefail

REPO="dbrambilla13/amp-sim"
WORKFLOW="macos.yml"
VST3_DIR="$HOME/Library/Audio/Plug-Ins/VST3"
IR_DIR="$HOME/Music/Amp Sim/IR"

want_vst3=1 want_app=1 want_irs=1
for arg in "$@"; do
  case "$arg" in
    --no-vst3) want_vst3=0 ;;
    --no-app) want_app=0 ;;
    --no-irs) want_irs=0 ;;
    -h | --help) echo "Opzioni: --no-vst3, --no-app, --no-irs"; exit 0 ;;
    *) echo "Opzione sconosciuta: $arg (vedi --help)" >&2; exit 2 ;;
  esac
done

say() { printf '\n\033[1m%s\033[0m\n' "$*"; }
fail() { printf '\n\033[31m%s\033[0m\n' "$*" >&2; exit 1; }

[ "$(uname -s)" = Darwin ] || fail "Questo script è per macOS."

# --- GitHub CLI ---------------------------------------------------------------------------
if ! command -v gh >/dev/null; then
  if command -v brew >/dev/null; then
    say "Installo la GitHub CLI (gh) con Homebrew…"
    brew install gh
  else
    fail "Serve la GitHub CLI (gh). Scarica l'installer per macOS da https://cli.github.com, installalo e rilancia questo script."
  fi
fi
if ! gh auth status >/dev/null 2>&1; then
  say "Accedi a GitHub (si apre il browser):"
  gh auth login --hostname github.com --git-protocol https --web
fi

# --- Download -----------------------------------------------------------------------------
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

if [ "$want_vst3" = 1 ] || [ "$want_app" = 1 ]; then
  say "Cerco l'ultima build verde di main…"
  run_id="$(gh run list -R "$REPO" --workflow "$WORKFLOW" --branch main --status success \
    --limit 1 --json databaseId --jq '.[0].databaseId')"
  [ -n "$run_id" ] && [ "$run_id" != null ] || fail "Nessuna build verde di main trovata."
  echo "Build $run_id: https://github.com/$REPO/actions/runs/$run_id"
fi

# Let macOS run a bundle: drop the quarantine flag and, if the build's ad-hoc signature does
# not verify here, sign it again on this Mac (Apple Silicon refuses unsigned code).
authorize() {
  xattr -dr com.apple.quarantine "$1" 2>/dev/null || true
  if ! codesign --verify --deep "$1" 2>/dev/null; then
    codesign --force --deep --sign - "$1" || fail "Non riesco a firmare $1."
  fi
}

# Download one artifact of the run and unpack the zip inside it into $work/<name>.
fetch() {
  local name="$1"
  gh run download "$run_id" -R "$REPO" -n "$name" -D "$work/$name.dl" \
    || fail "Non riesco a scaricare $name: forse è scaduto (30 giorni). Rilancia il workflow «macOS VST3» su GitHub e riprova."
  mkdir -p "$work/$name"
  ditto -x -k "$work/$name.dl/$name.zip" "$work/$name"
}

if [ "$want_vst3" = 1 ]; then
  say "Installo il plugin VST3…"
  fetch Amp-Sim-VST3-macOS
  mkdir -p "$VST3_DIR"
  rm -rf "$VST3_DIR/Amp Sim.vst3"
  ditto "$work/Amp-Sim-VST3-macOS/Amp Sim.vst3" "$VST3_DIR/Amp Sim.vst3"
  authorize "$VST3_DIR/Amp Sim.vst3"
  echo "→ $VST3_DIR/Amp Sim.vst3 (in Reaper: Settings › Plug-ins › VST › Re-scan)"
fi

if [ "$want_app" = 1 ]; then
  say "Installo l'app…"
  fetch Amp-Sim-App-macOS
  apps="/Applications"
  [ -w "$apps" ] || { apps="$HOME/Applications"; mkdir -p "$apps"; }
  pkill -x amp-sim-app 2>/dev/null || true
  rm -rf "$apps/Amp Sim.app"
  ditto "$work/Amp-Sim-App-macOS/Amp Sim.app" "$apps/Amp Sim.app"
  authorize "$apps/Amp Sim.app"
  echo "→ $apps/Amp Sim.app"
fi

# --- Cabinet IRs --------------------------------------------------------------------------
# Free downloads that may not be redistributed, so they are fetched from a public copy and
# checked against known hashes, never bundled. Saved under names that say style and cabinet.
if [ "$want_irs" = 1 ]; then
  say "Scarico gli IR delle casse in ${IR_DIR}…"
  mkdir -p "$IR_DIR"
  base="https://media.githubusercontent.com/media/fnpngn/IR/master"
  while IFS='|' read -r file path sum; do
    if [ -f "$IR_DIR/$file" ]; then
      echo "già presente: $file"
      continue
    fi
    curl -fsSL -o "$work/ir.wav" "$base/$path" || fail "Download fallito: $file"
    echo "$sum  $work/ir.wav" | shasum -a 256 -c --quiet - || fail "File diverso dall'atteso: $file"
    mv "$work/ir.wav" "$IR_DIR/$file"
    echo "→ $file"
  done <<'EOF'
Chime - Vox AC30.wav|DYNAX/2%20Speaker/DY%20VX%20AC30C%20C.wav|8ffc13138c09beda7531d9cd147d00293baf8d1eeede699eecdf1ebb177f9acf
Clean - Fender Twin Reverb.wav|DYNAX/2%20Speaker/DY%20Fend%20Twin%20Rev%20A.wav|934456486bbb613e9a448c2d99d325e79cb466f25f21954d04b2ee63165af43d
Crunch - Marshall 1960AHW.wav|DYNAX/4%20Speaker/DY%20Mars%20412%201960AHW%20A.wav|b123210664df66b815429cbbf8d0c3846c1d08f8014b3634a699e84444aef820
Lead - 4x12 V30.wav|0Miscellaneous/SMG_UK_V30%2057_dc.wav|0c4a7f4444c387db36a2c6f8461692abb4caf2bd15aca54ad67c65d8bada13a0
EOF
fi

say "Fatto."
if [ "$want_app" = 1 ]; then
  echo "Apri Amp Sim dalle Applicazioni. La prima volta consenti l'accesso al microfono."
fi
