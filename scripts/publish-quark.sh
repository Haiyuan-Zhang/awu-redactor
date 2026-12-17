#!/usr/bin/env bash
# Upload release artifacts to Quark Cloud Drive and obtain the permanent share link.
# Requires KUAKE_COOKIE (or KUAKE_PUS/KUAKE_PUUS) in the environment; never prints it.
# Usage: [KUAKE_BIN=kuake] [QUARK_SHARE_URL=https://pan.quark.cn/s/xxx] \
#        scripts/publish-quark.sh <version> <files...>
set -euo pipefail

VERSION="${1:?usage: publish-quark.sh <version> <files...>}"
shift
if [ "$#" -eq 0 ]; then
  echo "no files to upload" >&2
  exit 2
fi

KUAKE_BIN="${KUAKE_BIN:-kuake}"
REMOTE_DIR="${QUARK_REMOTE_DIR:-/阿悟文件脱敏工具}"
if [ -z "${KUAKE_COOKIE:-}" ] && { [ -z "${KUAKE_PUS:-}" ] || [ -z "${KUAKE_PUUS:-}" ]; }; then
  echo "KUAKE_COOKIE is not configured" >&2
  exit 2
fi

"$KUAKE_BIN" user >/dev/null
if ! "$KUAKE_BIN" info "$REMOTE_DIR" >/dev/null 2>&1; then
  if ! "$KUAKE_BIN" create "$(basename "$REMOTE_DIR")" "/" >/dev/null 2>&1; then
    echo "failed to create remote directory $REMOTE_DIR" >&2
    exit 1
  fi
fi

for file in "$@"; do
  echo "uploading $(basename "$file")"
  "$KUAKE_BIN" upload "$file" "$REMOTE_DIR/$(basename "$file")" >/dev/null
done

latest_dir="$(mktemp -d)"
latest_file="$latest_dir/LATEST_VERSION.txt"
printf '%s\n' "$VERSION" > "$latest_file"
"$KUAKE_BIN" upload "$latest_file" "$REMOTE_DIR/LATEST_VERSION.txt" >/dev/null
rm -rf "$latest_dir"

SHARE_URL="${QUARK_SHARE_URL:-}"
share_output=""
if [ -z "$SHARE_URL" ]; then
  share_output="$("$KUAKE_BIN" share "$REMOTE_DIR" 0 false 2>&1 || true)"
  SHARE_URL="$(printf '%s' "$share_output" | grep -oE 'https://pan\.quark\.cn/s/[A-Za-z0-9]+' | head -n1 || true)"
fi
if [ -z "$SHARE_URL" ]; then
  echo "failed to create or parse Quark share link" >&2
  printf '%s\n' "$share_output" | head -n 20 >&2
  exit 1
fi
LINK_OUT="${QUARK_LINK_OUT:-dist/quark-share-link.txt}"
mkdir -p "$(dirname "$LINK_OUT")"
printf '%s\n' "$SHARE_URL" > "$LINK_OUT"
echo "QUARK_SHARE_URL=$SHARE_URL"
echo "remote listing for $REMOTE_DIR:"
"$KUAKE_BIN" list "$REMOTE_DIR" || true
