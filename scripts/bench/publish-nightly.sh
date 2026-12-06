#!/usr/bin/env bash
# Usage: scripts/bench/publish-nightly.sh [--dry-run] [--force]
#
# Publishes the newest finished run of the nightly benchmark series (soulshale-bench-auto,
# scripts/testserver/provision.sh) when it is normal (#762):
# 1. takes the run `latest` points to on the benchmark machine ($SOULSHALE_NIGHTLY_HOST, an ssh
#    host); nothing to do when origin/dev already has it or an earlier call skipped it;
# 2. runs the gate (`cargo xtask bench gate`, thresholds in benchmarks/gate.toml) in a worktree
#    of origin/dev against the published results, for the 4c8g and the 1c1g results;
# 3. normal: `cargo xtask bench publish` there, the 1c1g files into benchmarks/1c1g/, commits
#    on bench/results-<date> and pushes it; prints `PUBLISHED <branch>` (hand the branch to the
#    normal landing). Not normal: publishes nothing, prints `SKIPPED` with the reasons, stores
#    them as gate.txt in the run directory on the benchmark machine and exits with 3.
# --dry-run: only the gate, nothing pushed or stored. --force: gate the run even when it was
# published or skipped before (the gate still refuses a run that is not newer than dev's).
# Work directory: $SOULSHALE_PUBLISH_DIR (default target/bench/publish of this checkout);
# $SOULSHALE_PUBLISH_REF: another commit than origin/dev to gate and publish from (tests).
set -euo pipefail
dry=false
force=false
for arg in "$@"; do
    case $arg in
        --dry-run) dry=true ;;
        --force) force=true ;;
        *) sed -n '2,/^set /p' "$0" | sed '$d' | cut -c3- >&2; exit 2 ;;
    esac
done
host=${SOULSHALE_NIGHTLY_HOST:?set SOULSHALE_NIGHTLY_HOST to the ssh host of the nightly benchmark machine}
repo=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
work=${SOULSHALE_PUBLISH_DIR:-$repo/target/bench/publish}
ref=${SOULSHALE_PUBLISH_REF:-origin/dev}
auto=/opt/soulshale/bench/auto
# One connection for all the calls below (a short socket path: unix sockets have a length limit).
sock=$(mktemp -u /tmp/publish-nightly.XXXXXX)
trap 'ssh -o ControlPath="$sock" -O exit "$host" 2> /dev/null || true' EXIT
remote() {
    ssh -o BatchMode=yes -o ConnectTimeout=30 -o ControlMaster=auto \
        -o ControlPath="$sock" -o ControlPersist=120 "$host" "$@"
}

id=$(remote "readlink $auto/latest") || { echo "cannot reach the benchmark machine"; exit 1; }
id=${id##*/}
dir=$auto/runs/$id
stamp=${id%%-*}
date=$(date -u -d "${stamp:0:4}-${stamp:4:2}-${stamp:6:2}" +%F)

git -C "$repo" fetch --quiet origin dev
published=$(git -C "$repo" show "$ref:benchmarks/results/latest.json" | jq -r '.date // ""')
if ! $force && [[ ! $stamp > $published ]]; then
    echo "NOTHING NEW: the newest finished run $id is published already ($published)"
    exit 0
fi
if ! $force && remote "test -s $dir/gate.txt"; then
    echo "NOTHING NEW: run $id was decided before:"
    remote "cat $dir/gate.txt"
    exit 0
fi

rm -rf "$work/run"
install -d "$work/run"
for f in results.json results-1c1g.json done.txt README-1c1g.md history-1c1g.json; do
    if remote "test -f $dir/$f"; then remote "cat $dir/$f" > "$work/run/$f"; fi
done
[ -s "$work/run/results.json" ] || { echo "run $id has no results.json"; exit 1; }

tree=$work/tree
if [ -d "$tree/.git" ] || [ -f "$tree/.git" ]; then
    git -C "$tree" checkout --quiet --force --detach "$ref"
    git -C "$tree" clean -fdq -- benchmarks
else
    git -C "$repo" worktree prune
    git -C "$repo" worktree add --quiet --detach "$tree" "$ref"
fi
# Its own target directory: never share one with another checkout's `cargo xtask`.
xtask() { (cd "$tree" && CARGO_TARGET_DIR=$work/target cargo run --locked -q -p xtask -- "$@"); }

verdict=$work/run/gate.txt
ok=true
{
    echo "run $id (dev $(remote "cut -c1-12 $dir/code" 2> /dev/null || echo '?')), gated $(date -u '+%F %H:%M UTC')"
    xtask bench gate "$work/run/results.json" --steps "$work/run/done.txt" 2>&1 || ok=false
    if [ -s "$work/run/results-1c1g.json" ]; then
        echo "1c1g:"
        xtask bench gate "$work/run/results-1c1g.json" --present-only \
            --baseline "$tree/benchmarks/1c1g/results-1c1g.json" 2>&1 || ok=false
    fi
} > "$verdict"

if ! $ok; then
    echo "SKIPPED: run $id is not normal, nothing published"
    grep -v '^error: gate' "$verdict"
    $dry || remote "cat > $dir/gate.txt" < "$verdict"
    exit 3
fi
cat "$verdict"
if $dry; then
    echo "DRY RUN: run $id would be published"
    exit 0
fi

xtask bench publish "$work/run/results.json"
if [ -s "$work/run/results-1c1g.json" ]; then
    for f in results-1c1g.json README-1c1g.md history-1c1g.json; do
        if [ -s "$work/run/$f" ]; then cp "$work/run/$f" "$tree/benchmarks/1c1g/$f"; fi
    done
fi
branch=bench/results-$date
git -C "$tree" checkout --quiet -B "$branch"
git -C "$tree" add benchmarks
git -C "$tree" commit --quiet -m "Benchmarks: publish the nightly run of $date on dev ${id#*-} (#762)

The run passed the publish gate (cargo xtask bench gate, benchmarks/gate.toml): its 4c8g
results go into benchmarks/README.md and benchmarks/results/, the 1c1g results into
benchmarks/1c1g/.

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
git -C "$tree" push --quiet --force origin "$branch"
echo "published $(date -u '+%F %H:%M UTC') on $branch" >> "$verdict"
remote "cat > $dir/gate.txt" < "$verdict"
echo "PUBLISHED $branch"
