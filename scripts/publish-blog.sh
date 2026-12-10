#!/usr/bin/env bash
# Bundle the project (the trace player playing a network, and its instances) into the blog's
# gizmo folder.
#
#   scripts/publish-blog.sh [site-gizmo-dir]   (default ../jleugeri.github.io/public/assets/gizmos)
#
# Writes gizmo-host.js, gizmo.css, packages/trace-player/ and this project's instances (a figure is
# `<figure data-gizmo-src="/assets/gizmos/instances/<slug>/"></figure>`); other packages and
# instances there stay. Review and commit the blog yourself.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SITE="${1:-$ROOT/../jleugeri.github.io/public/assets/gizmos}"
[ -d "$SITE" ] || { echo "No site gizmo folder at $SITE" >&2; exit 1; }
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

# This project's own `gizmo` (src/bin/gizmo.rs) builds the package module.
(cd "$ROOT" && cargo run -q --bin gizmo -- bundle . --tar "$TMP/dpc.tar")
mkdir "$TMP/out" && tar -xf "$TMP/dpc.tar" -C "$TMP/out"
rm "$TMP/out/index.html"   # the bundle's overview page; the blog has its own

# (dpc-svg: the gizmo these figures had before.)
rm -rf "$SITE/packages/dpc-svg"
for pkg in "$TMP"/out/packages/*/; do rm -rf "$SITE/packages/$(basename "$pkg")"; done
for inst in "$TMP"/out/instances/*/; do rm -rf "$SITE/instances/$(basename "$inst")"; done
cp -R "$TMP/out/." "$SITE/"
echo "Published to $SITE"
