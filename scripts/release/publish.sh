#!/usr/bin/env bash
# Publishes a release end to end; every step is skipped when it is done already, so the script
# can run again after a failure.
#
#   VERSION=0.1.0-beta.8 [MC=26.3] scripts/release/publish.sh
#
# 1. Checks dev: Cargo.toml version and Minecraft id match, CHANGELOG.md has a section for the
#    version, and CI passed on dev (on the dev commit itself, or on an earlier one when only files
#    CI ignores changed since).
# 2. Promotes dev to main (fast-forward only) and pushes the tag v<VERSION>+mc<MC> on that commit,
#    which starts .github/workflows/release.yml.
# 3. Waits for the release workflow and checks the GitHub release has its files.
# 4. Switches the website (WEBSITE_REPO, main) to the new version; its own workflow builds and
#    pushes the image, the server picks it up by itself.
#
# Works only on origin refs and temporary clones: the local checkout is never touched, so a
# dirty or switched clone does not matter. Needs git and an authenticated gh.
set -euo pipefail

: "${VERSION:?set VERSION, e.g. 0.1.0-beta.8}"
REPO="${REPO:-hthoene/soulshale}"
WEBSITE_REPO="${WEBSITE_REPO:-hthoene/soulshale-website}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
step() { printf '\n== %s\n' "$*"; }
fail() { echo "error: $*" >&2; exit 1; }

step "Fetch"
git -C "$root" fetch -q origin dev main --tags --force
dev="$(git -C "$root" rev-parse origin/dev)"
echo "dev = $dev"

ver="$(git -C "$root" show "$dev:Cargo.toml" | sed -n 's/^version = "\(.*\)"$/\1/p' | head -n 1)"
mc_src="$(git -C "$root" show "$dev:data/vanilla/version.toml" | sed -n 's/^id = "\(.*\)"$/\1/p')"
MC="${MC:-$mc_src}"
TAG="v${VERSION}+mc${MC}"
echo "tag = $TAG"

step "1. Check dev"
[[ "$ver" == "$VERSION" ]] || fail "Cargo.toml on dev has version $ver, not $VERSION"
[[ "$mc_src" == "$MC" ]] || fail "dev targets Minecraft $mc_src, not $MC"
git -C "$root" show "$dev:CHANGELOG.md" | grep -qx "## ${VERSION}" \
    || fail "CHANGELOG.md on dev has no section '## ${VERSION}'"

if git -C "$root" rev-parse -q --verify "refs/tags/$TAG^{commit}" >/dev/null; then
    target="$(git -C "$root" rev-parse "refs/tags/$TAG^{commit}")"
    echo "tag exists on $target: skipping the dev checks and the promotion"
else
    target="$dev"
    # CI runs on dev pushes except for Markdown-only changes (ci.yml paths), so the newest
    # successful run may be on an earlier commit.
    green="$(gh api "repos/$REPO/actions/workflows/ci.yml/runs?branch=dev&event=push&status=success&per_page=30" \
        -q '.workflow_runs[].head_sha' | while read -r sha; do
            git -C "$root" merge-base --is-ancestor "$sha" "$dev" 2>/dev/null && { echo "$sha"; break; }
        done || true)"
    [[ -n "$green" ]] || fail "no successful CI run on dev found"
    if [[ "$green" != "$dev" ]]; then
        changed="$(git -C "$root" diff --name-only "$green" "$dev" \
            | grep -v -E '\.md$' || true)"
        changed+="$(git -C "$root" diff --name-only "$green" "$dev" -- docs/configuration.md)"
        if [[ -n "$changed" ]]; then
            running="$(gh run list -R "$REPO" --workflow ci.yml --branch dev --commit "$dev" \
                --json status,conclusion -q '.[0] | "\(.status) \(.conclusion)"' || true)"
            fail "CI has not passed on dev $dev (newest green: $green; run on dev: ${running:-none})"
        fi
        echo "CI green on $green; only Markdown changed since"
    else
        echo "CI green on dev"
    fi

    step "2. Promote dev to main and tag"
    if [[ "$(git -C "$root" rev-parse origin/main)" != "$dev" ]]; then
        git -C "$root" merge-base --is-ancestor origin/main "$dev" \
            || fail "main is not an ancestor of dev; cannot fast-forward"
        git -C "$root" push origin "$dev:refs/heads/main"
    fi
    git -C "$root" tag -a "$TAG" -m "Soulshale $VERSION (Minecraft $MC)" "$dev"
    git -C "$root" push origin "refs/tags/$TAG"
fi

step "3. Release workflow"
run=""
for _ in $(seq 1 30); do
    run="$(gh run list -R "$REPO" --workflow release.yml --branch "$TAG" --event push \
        --json databaseId,conclusion -q 'map(select(.conclusion != "cancelled"))[0].databaseId // empty')"
    [[ -n "$run" ]] && break
    sleep 10
done
[[ -n "$run" ]] || fail "no release workflow run for $TAG"
gh run watch -R "$REPO" "$run" --interval 60 --exit-status >/dev/null \
    || fail "release workflow run $run failed: gh run view -R $REPO $run --log-failed"
name="soulshale-${VERSION}-mc${MC}"
assets="$(gh release view "$TAG" -R "$REPO" --json assets -q '.assets[].name')"
for f in "$name-linux-x86_64" "$name-windows-x86_64.exe" "$name-macos-aarch64" \
    "$name-linux-x86_64.tar.xz" "$name-linux-aarch64.tar.xz" "$name-windows-x86_64.zip" \
    "$name-macos-aarch64.tar.xz" "$name-macos-x86_64.tar.xz" "$name-all-platforms.zip" \
    SHA256SUMS; do
    grep -qx "$f" <<<"$assets" || fail "release $TAG lacks $f"
done
echo "release $TAG has all files"

step "4. Website"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
gh repo clone "$WEBSITE_REPO" "$tmp/site" -- -q --depth 1 --branch main
page="$tmp/site/site/index.html"
old="$(sed -n 's/.*"softwareVersion": "\([^"]*\)".*/\1/p' "$page" | head -n 1)"
[[ -n "$old" ]] || fail "cannot read softwareVersion from the website"
if [[ "$old" == "$VERSION" ]]; then
    echo "website shows $VERSION already"
else
    old_esc="${old//./\\.}"
    sed -i "s/${old_esc}/${VERSION}/g" "$page"
    # The Linux and macOS archives are .tar.xz (#677); the website may still link .tar.gz.
    sed -i -E "s/(soulshale-${VERSION//./\\.}-mc[0-9.]+-(linux|macos)-[a-z0-9_]+)\.tar\.gz/\1.tar.xz/g" "$page"
    grep -q "$old" "$page" && fail "website still names $old after the switch"
    git -C "$tmp/site" commit -q -am "Switch the download page to the Soulshale $VERSION release" \
        -m "Download links, structured data and heading now point to the $TAG GitHub release."
    git -C "$tmp/site" push -q origin HEAD:main
    echo "website switched from $old to $VERSION; the image builds on push and deploys itself"
fi
