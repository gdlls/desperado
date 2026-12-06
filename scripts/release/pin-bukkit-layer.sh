#!/usr/bin/env bash
# Pins a published soulshale-bukkit release for `plugins.bukkit.auto-setup`: downloads the
# release's SHA256SUMS, verifies its build provenance attestation (made by the layer's release
# workflow) and writes crates/soulshale-server/bukkit-layer.txt from it. Creates no tag and no
# release; commit the changed file like any other change.
#
#   scripts/release/pin-bukkit-layer.sh <version> [<owner/repository>]
#
# Needs an authenticated `gh` (GitHub CLI 2.49 or newer for `gh attestation verify`).
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
pin="$root/crates/soulshale-server/bukkit-layer.txt"

version="${1:?usage: $0 <version> [<owner/repository>]}"
repo="${2:-hthoene/soulshale-bukkit}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+([.-][0-9A-Za-z.-]+)?$ ]] || { echo "not a version: $version" >&2; exit 1; }

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
gh release download "v$version" --repo "$repo" --pattern SHA256SUMS --dir "$tmp"
gh attestation verify "$tmp/SHA256SUMS" --repo "$repo" >/dev/null
echo "SHA256SUMS of v$version: attestation verified" >&2

sums="$(grep -E "^[0-9a-f]{64}  soulshale-bukkit-${version//./\\.}-[A-Za-z0-9_-]+\.tar\.gz$" "$tmp/SHA256SUMS" || true)"
[[ -n "$sums" ]] || { echo "SHA256SUMS of v$version names no soulshale-bukkit-$version archive" >&2; exit 1; }
if [[ "$(grep -c . "$tmp/SHA256SUMS")" != "$(grep -c . <<<"$sums")" ]]; then
    echo "SHA256SUMS of v$version has lines that are no archive of this version" >&2
    exit 1
fi

# The comment block at the top of the pin file stays.
{
    sed -n '/^#/p;/^[^#]/q' "$pin"
    echo "version $version"
    echo "$sums"
} >"$tmp/pin"
mv "$tmp/pin" "$pin"
echo "Pinned soulshale-bukkit $version in ${pin#"$root/"}:" >&2
cat "$pin" >&2
