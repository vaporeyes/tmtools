#!/usr/bin/env bash
# ABOUTME: Builds the browser version into pages/ with the game asset export copied in as api/, then deploys it to
# ABOUTME: Cloudflare Pages. Usage: TMTOOLS_ASSETS_DIR=/path/to/export ./deploy-pages.sh [--build-only]
set -euo pipefail
cd "$(dirname "$0")"

project="${TMTOOLS_PAGES_PROJECT:-tmreplays}"
assets="${TMTOOLS_ASSETS_DIR:?Set TMTOOLS_ASSETS_DIR to the asset export (the folder holding api/, or api/ itself)}"
if [ -d "$assets/api" ]; then assets="$assets/api"; fi
if [ ! -f "$assets/collections/TMF" ]; then
    echo "$assets isn't an asset export: collections/TMF is missing" >&2
    exit 1
fi

# Its own output folder, so a running trunk serve's dist/ is left alone. The export is copied rather than linked by
# Trunk's hook, so the upload holds real files.
env -u TMTOOLS_ASSETS_DIR NO_COLOR=true trunk build --release --dist pages
cp -R "$assets" pages/api
echo "Built pages/ ($(find pages -type f | wc -l | tr -d ' ') files, $(du -sh pages | cut -f1))"

if [ "${1:-}" = "--build-only" ]; then
    exit 0
fi
npx wrangler pages deploy pages --project-name "$project" --branch main
