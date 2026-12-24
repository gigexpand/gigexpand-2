#!/usr/bin/env bash
# Build the trimmed GigExpand engine (rclone) and place it where Tauri expects
# the sidecar: src-tauri/binaries/rclone-<target-triple>[.exe]
#
# Usage:
#   engine/build-engine.sh                     # build for the host Rust target
#   engine/build-engine.sh --target x86_64-pc-windows-msvc
#   engine/build-engine.sh --prebuilt /path/to/rclone   # install an existing binary instead of building
#
# Environment: GO (default "go"), OUT_DIR (default <repo>/src-tauri/binaries)
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo="$(cd "$here/.." && pwd)"
out_dir="${OUT_DIR:-$repo/src-tauri/binaries}"
go_bin="${GO:-go}"
target=""
prebuilt=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --target) target="$2"; shift 2 ;;
    --prebuilt) prebuilt="$2"; shift 2 ;;
    -h|--help) sed -n '2,10p' "$0"; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done

# shellcheck disable=SC1091
rclone_version="$(grep -E '^RCLONE_VERSION=' "$here/VERSION" | cut -d= -f2)"
engine_version="$(grep -E '^ENGINE_VERSION=' "$here/VERSION" | cut -d= -f2)"
if ! grep -qE "^require github.com/rclone/rclone ${rclone_version}\$" "$here/go.mod"; then
  echo "error: engine/VERSION ($rclone_version) does not match go.mod" >&2
  exit 1
fi

if [[ -z "$target" ]]; then
  target="$(rustc -vV | sed -n 's/^host: //p')"
fi

case "$target" in
  x86_64-unknown-linux-gnu)  goos=linux;   goarch=amd64; ext="";     tags="" ;;
  aarch64-unknown-linux-gnu) goos=linux;   goarch=arm64; ext="";     tags="" ;;
  x86_64-pc-windows-msvc|x86_64-pc-windows-gnu)
                             goos=windows; goarch=amd64; ext=".exe"; tags="cmount" ;;
  aarch64-pc-windows-msvc)   goos=windows; goarch=arm64; ext=".exe"; tags="cmount" ;;
  x86_64-apple-darwin)       goos=darwin;  goarch=amd64; ext="";     tags="" ;;
  aarch64-apple-darwin)      goos=darwin;  goarch=arm64; ext="";     tags="" ;;
  *) echo "error: unsupported target triple: $target" >&2; exit 1 ;;
esac

mkdir -p "$out_dir"
dest="$out_dir/rclone-$target$ext"

if [[ -n "$prebuilt" ]]; then
  install -m 0755 "$prebuilt" "$dest"
else
  echo "building engine $engine_version for $target (GOOS=$goos GOARCH=$goarch tags=${tags:-none})"
  (
    cd "$here"
    GOOS="$goos" GOARCH="$goarch" "$go_bin" build -trimpath \
      ${tags:+-tags "$tags"} \
      -ldflags "-s -w -X github.com/rclone/rclone/fs.Version=$engine_version" \
      -o "$dest" .
  )
fi

echo "engine installed: $dest"
if [[ "$goos" == "$("$go_bin" env GOHOSTOS 2>/dev/null || echo none)" && "$goarch" == "$("$go_bin" env GOHOSTARCH 2>/dev/null || echo none)" ]]; then
  "$dest" version | head -1
fi
