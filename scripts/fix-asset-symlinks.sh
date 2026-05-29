#!/usr/bin/env bash
# Recreates the assets symlink needed for the Android build.
# Survives `configure` self-destruct so it can be re-run after a fresh clone.
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LINK="$REPO_ROOT/platform/android/app/src/main/assets"
TARGET="../../../../../assets"
rm -rf "$LINK"
ln -sfn "$TARGET" "$LINK"
echo "Recreated: $LINK -> $TARGET"
