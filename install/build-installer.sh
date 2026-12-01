#!/usr/bin/env bash
# Builds the Phantom Windows installer with makensis.
#
# Usage: build-installer.sh <phantom.exe> <output.exe>
# Environment:
#   VERSION   release version string (default 0.1.0)
#   MAKENSIS  makensis binary (default: makensis on PATH)
#
# makensis may be extracted outside the system prefix (root-free setups);
# set NSISDIR to its share/nsis directory in that case.
set -euo pipefail

APP_EXE="${1:?usage: build-installer.sh <phantom.exe> <output.exe>}"
OUT="${2:?usage: build-installer.sh <phantom.exe> <output.exe>}"
VERSION="${VERSION:-0.1.0}"
MAKENSIS_BIN="${MAKENSIS:-makensis}"

dir="$(cd "$(dirname "$0")" && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

cp "$APP_EXE" "$work/phantom.exe"
"$MAKENSIS_BIN" \
  -DVERSION="$VERSION" \
  -DAPP_EXE="$work/phantom.exe" \
  -DOUTFILE="$OUT" \
  "$dir/phantom-installer.nsi"

echo "installer written: $OUT"
