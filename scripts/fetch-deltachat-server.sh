#!/bin/sh
# Fetches the pinned deltachat-rpc-server binary for arm64 (static musl) into
# os/out/files. os/build.sh fetch does the same inside the build container.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
lock=$root/os/lock.json
out=${1:-$root/os/out/files}
url=$(jq -r '.files[] | select(.name == "deltachat-rpc-server") | .url' "$lock")
sha=$(jq -r '.files[] | select(.name == "deltachat-rpc-server") | .sha256' "$lock")
[ -n "$url" ] && [ "$url" != null ] || { echo "deltachat-rpc-server is not in os/lock.json" >&2; exit 1; }
file=$out/deltachat-rpc-server
hash() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{print $1}'
    else
        shasum -a 256 "$1" | awk '{print $1}'
    fi
}
if [ -f "$file" ] && [ "$(hash "$file")" = "$sha" ]; then
    exit 0
fi
mkdir -p "$out"
curl -fsSL --retry 3 -o "$file.part" "$url"
got=$(hash "$file.part")
if [ "$got" != "$sha" ]; then
    rm -f "$file.part"
    echo "deltachat-rpc-server: SHA-256 mismatch" >&2
    exit 1
fi
chmod 0755 "$file.part"
mv "$file.part" "$file"
echo "fetched $file"
