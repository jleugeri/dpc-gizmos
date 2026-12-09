#!/usr/bin/env bash
# Bundle the project (engine + the four instances) into the blog's gizmo folder.
#
#   scripts/publish-blog.sh [site-gizmo-dir]   (default ../jleugeri.github.io/public/assets/gizmos)
#
# Replaces runtime/, engines/dpc-svg/ and the instances this project has; other instances there
# stay. Review and commit the blog yourself.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SITE="${1:-$ROOT/../jleugeri.github.io/public/assets/gizmos}"
[ -d "$SITE" ] || { echo "No site gizmo folder at $SITE" >&2; exit 1; }
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

gizmo bundle "$ROOT" --tar "$TMP/dpc.tar"   # gizmos' `gizmo` (it has the dpc plugins)
mkdir "$TMP/out" && tar -xf "$TMP/dpc.tar" -C "$TMP/out"

rm -rf "$SITE/runtime" "$SITE/engines/dpc-svg"
for inst in "$TMP"/out/instances/*/; do rm -rf "$SITE/instances/$(basename "$inst")"; done
mkdir -p "$SITE"
cp -R "$TMP/out/." "$SITE/"
echo "Published to $SITE"
