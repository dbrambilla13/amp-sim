#!/usr/bin/env bash
# Print the workspace version from the root Cargo.toml ([workspace.package] version), e.g. 0.1.0.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
version="$(sed -n 's/^version = "\([^"]*\)"$/\1/p' "$root/Cargo.toml" | head -n 1)"
[ -n "$version" ] || { echo "No version in $root/Cargo.toml" >&2; exit 1; }
echo "$version"
