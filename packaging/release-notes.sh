#!/usr/bin/env bash
# Print the notes of one version from CHANGELOG.md: the lines under "## VERSION" up to the next
# "## " heading. Fails if the section is missing or empty, so a release cannot go out without
# notes.
#
#   bash packaging/release-notes.sh 0.2.0
set -euo pipefail
version="${1:?usage: release-notes.sh VERSION}"
root="$(cd "$(dirname "$0")/.." && pwd)"
notes="$(awk -v v="$version" '
  /^## / { if (found) exit; split($0, h, " "); found = (h[2] == v); next }
  found { print }
' "$root/CHANGELOG.md" | sed -e '/./,$!d')"
[ -n "$notes" ] || { echo "CHANGELOG.md has no notes under \"## $version\"" >&2; exit 1; }
printf '%s\n' "$notes"
