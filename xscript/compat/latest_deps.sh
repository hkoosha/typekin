#!/usr/bin/env bash
# The newest-compatible-dependencies lane: a disposable copy of the
# workspace whose `Cargo.lock` is re-resolved to the newest versions the
# manifests allow, then checked and run through the tests not marked slow in
# both lanes of `just test`. The checkout's own `Cargo.lock` stays the reproducible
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

unset TYPEKIN_UNSAFE TYPEKIN_TEST_FLAGS
for features in '' nightly; do
    cargo "+$toolchain" clippy --locked --workspace --lib --features "$features" \
        -- -D warnings
    cargo "+$toolchain" test --locked --workspace --features "$features" \
        -- --skip slow::
done
echo "the newest compatible dependencies pass on $toolchain"
