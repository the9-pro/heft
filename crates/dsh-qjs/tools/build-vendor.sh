#!/bin/sh
# DEV-TIME: rebuild js/vendor.js (pure-JS URL and WHATWG streams for QuickJS) from pinned npm packages.
# Needs node and npm in PATH; nothing of this is needed to build Heft itself (js/vendor.js is committed).
set -e
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cp tools/vendor-entry.mjs "$tmp/"
(cd "$tmp" && npm install --no-save --no-audit --no-fund --silent esbuild@0.28.1 whatwg-url@16.0.1 web-streams-polyfill@3.3.3)
"$tmp/node_modules/.bin/esbuild" "$tmp/vendor-entry.mjs" --bundle --format=iife --target=es2022 --platform=neutral --main-fields=module,main --minify --outfile=js/vendor.js --log-level=warning
ls -l js/vendor.js
