#!/usr/bin/env bash
# The newest-compatible-dependencies lane: a disposable copy of the
# workspace whose `Cargo.lock` is re-resolved to the newest versions the
# manifests allow, then checked and run through the fast test set of each
# lane of `just test`. The checkout's own `Cargo.lock` stays the reproducible
# baseline, which the fixture crates start from (`fixture::seed_lock`); this
# lane shows an upstream regression without moving that baseline.
#
# Usage: xscript/compat/latest_deps.sh [TOOLCHAIN]   (default: nightly)
# Needs the network (it resolves and downloads); it fails, never skips,
# without it. Prints the versions that moved.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
toolchain="${1:-nightly}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

tar -C "$root" --exclude=./target --exclude=./.git --exclude=./arena -cf - . |
    tar -C "$work" -xf -
cd "$work"
cargo "+$toolchain" update
export CARGO_TARGET_DIR="$root/target/latest-deps"

# lane FEATURES POLICY TEST_ARGUMENTS..
lane() {
    local features="$1"
    export TYPEKIN_UNSAFE="$2"
    shift 2
    cargo "+$toolchain" clippy --locked --workspace --lib --features "$features" \
        -- -D warnings
    cargo "+$toolchain" test --locked --workspace --features "$features" \
        -- "$@"
}

lane '' '' --skip slow::
lane nightly '' --skip slow::
lane nightly always_required --skip slow:: --skip unsafe_off::
echo "the newest compatible dependencies pass on $toolchain"
