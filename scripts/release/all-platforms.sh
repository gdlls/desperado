#!/usr/bin/env bash
# Packs the archives of every platform (scripts/release/package.sh, Windows already code-signed)
# into one zip: one folder per platform with its binaries and its THIRD-PARTY-LICENSES (the
# platforms embed different dependencies), LICENSE, NOTICE and a README.txt for all systems once
# at the top. Deflate at the strongest setting, so Windows' built-in extractor opens it; the
# binaries keep their executable bit (Unix file modes in the zip). Needs 7-Zip, unzip, zipinfo.
#
#   scripts/release/all-platforms.sh <dist dir>
#
# Reads <dist dir>/desperado-<version>-mc<minecraft>-<os>-<arch>.<tar.xz|zip> and writes
# <dist dir>/desperado-<version>-mc<minecraft>-all-platforms.zip.
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
dist="$(cd "$1" && pwd)"
platforms=(windows-x86_64 linux-x86_64 linux-aarch64 macos-aarch64 macos-x86_64)

eval "$("$root/scripts/release/meta.sh")"
stem="${name}-all-platforms"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
top="$stage/$stem"
mkdir -p "$top" "$stage/unpack"

for platform in "${platforms[@]}"; do
    archive="$dist/$name-$platform.tar.xz"
    [[ "$platform" == windows-* ]] && archive="$dist/$name-$platform.zip"
    [[ -f "$archive" ]] || { echo "missing $archive" >&2; exit 1; }
    unpack="$stage/unpack/$platform"
    mkdir -p "$unpack"
    if [[ "$archive" == *.zip ]]; then
        unzip -q "$archive" -d "$unpack"
    else
        tar -C "$unpack" -xJf "$archive"
    fi
    src="$unpack/$name-$platform"
    mkdir -p "$top/$platform"
    for file in "$src"/*; do
        case "$(basename "$file")" in
            LICENSE | NOTICE | README.txt) ;;
            THIRD-PARTY-LICENSES) install -m 644 "$file" "$top/$platform/" ;;
            *) install -m 755 "$file" "$top/$platform/" ;;
        esac
    done
done

cp "$root/LICENSE" "$root/NOTICE" "$top/"
chmod 644 "$top/LICENSE" "$top/NOTICE"
readme="$(sed -e "s/@VERSION@/$version/g" -e "s/@MC@/$mc/g" -e 's|@START@|./desperado|g' \
    "$root/scripts/release/README.txt")"
{
    # The title and its underline, then which folder is for which system.
    head -n 3 <<<"$readme"
    echo "This archive holds Desperado for every supported system, one folder each:"
    echo
    echo "    windows-x86_64   Windows (64-bit)"
    echo "    linux-x86_64     Linux (x86-64)"
    echo "    linux-aarch64    Linux (ARM64)"
    echo "    macos-aarch64    macOS (Apple silicon)"
    echo "    macos-x86_64     macOS (Intel)"
    echo
    echo "Copy the files of the folder for your system into a new folder and start the"
    echo "server there as described below. Each folder holds the THIRD-PARTY-LICENSES of"
    echo "its programs. The Linux folders also hold desperado-gnu (started for plugins)"
    echo "and linux-x86_64 desperado-x86-64-v3 (started in place of desperado on CPUs with"
    echo "AVX2): keep them next to desperado."
    echo
    tail -n +4 <<<"$readme"
} > "$top/README.txt"
chmod 644 "$top/README.txt"

out="$dist/$stem.zip"
rm -f "$out"
# 7-Zip's Deflate encoder at its strongest (also on the GitHub runners, as `7z`): a few percent
# smaller than `zip -9`, and it stores the Unix file modes, which Windows ignores.
sevenzip="$(command -v 7z || command -v 7zz)" || { echo "7-Zip (7z or 7zz) is needed" >&2; exit 1; }
(cd "$stage" && "$sevenzip" a -tzip -mx=9 -mm=Deflate -mfb=258 -mpass=15 -bso0 -bsp0 "$out" "$stem")
unzip -tq "$out" > /dev/null
# Every binary must come out executable on Linux and macOS.
listing="$(zipinfo "$out")"
for platform in "${platforms[@]}"; do
    for file in "$top/$platform"/*; do
        [[ "$(basename "$file")" == THIRD-PARTY-LICENSES ]] && continue
        grep -qE "^-rwxr-xr-x .* $stem/$platform/$(basename "$file")\$" <<<"$listing" \
            || { echo "$platform/$(basename "$file") is not executable in $out" >&2; exit 1; }
    done
done
echo "$out"
