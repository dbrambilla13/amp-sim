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
# Line 6 Allure Pack: a free download that may not be redistributed, so it is fetched from its
# public copy and checked against known hashes, never bundled.
if [ "$want_irs" = 1 ]; then
  say "Scarico gli IR delle casse in ${IR_DIR}…"
  mkdir -p "$IR_DIR"
  base="https://media.githubusercontent.com/media/fnpngn/IR/master/Allure%20Pack"
  while read -r file sum; do
    if [ -f "$IR_DIR/$file" ]; then
      echo "già presente: $file"
      continue
    fi
    curl -fsSL -o "$work/$file" "$base/$file" || fail "Download fallito: $file"
    echo "$sum  $work/$file" | shasum -a 256 -c --quiet - || fail "File diverso dall'atteso: $file"
    mv "$work/$file" "$IR_DIR/$file"
    echo "→ $file"
  done <<'EOF'
Allure_64_A30_G12.wav 0258ff671633a4d5abee372e6dc6478c40307780a9ced78fb2721425ebd66beb
Allure_64_USDeluxe_P12N.wav f2e06e7ba70f4204de10362968e457d29e367501d62a32a7b1a586182c9d4a09
Allure_67_Brit_Greenback.wav cd1db3f5543ae3898e716f773e319c76a630732c3d02614ed120a83b8b00e226
EOF
fi

say "Fatto."
if [ "$want_app" = 1 ]; then
  echo "Apri Amp Sim dalle Applicazioni. La prima volta consenti l'accesso al microfono."
fi
