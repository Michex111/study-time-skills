#!/usr/bin/env bash
# Builds one .zip per skill in dist/, ready to upload on claude.ai (Settings > Capabilities > Skills).
set -euo pipefail
cd "$(dirname "$0")/.."
rm -rf dist && mkdir -p dist
for dir in plugins/*/skills/*/; do
  name=$(basename "$dir")
  (cd "$(dirname "$dir")" && zip -qr "../../../dist/$name.zip" "$name")
  echo "dist/$name.zip"
done
