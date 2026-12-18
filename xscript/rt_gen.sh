#!/usr/bin/env bash
# Regenerates typekin-rt's stable and nightly traits and primitive impls
# from typekin-macros' tables. The proof engines are not generated.
#
# The renderer is a test of `typekin-macros`, whose dev-dependency builds
# `typekin-rt`, so a broken or stale checked-in runtime could keep it from
# running. It therefore runs in a disposable copy of the workspace whose
# generated modules are emptied first, renders every module into a staging
# directory (formatted there), and the copy then builds the runtime from the
# staged set (stable, every stable feature; nightly, `nightly`) and runs the
# read-only freshness test against it. Only then are the changed files copied
# into the checkout, under a lock, so one writer publishes at a time. Any
# failure leaves the checkout's files byte for byte as they were.
set -euo pipefail
# The caller's rustc flags would reach the `+stable` builds below (the
# `justfile` can export `-Zmacro-backtrace`, which stable rejects) and the
# rendered code; the generator runs without them.
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# The nightly the tests and rustfmt run on (`just`'s `TYPEKIN_NIGHTLY`).
nightly="${TYPEKIN_NIGHTLY:-nightly}"
export TYPEKIN_NIGHTLY="$nightly"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
copy="$work/workspace"
# Inside the copy, so rustfmt finds the workspace's `rustfmt.toml`.
stage="$copy/target/rt-gen-stage"

# The copy shares the checkout's target directory, under its own name, so
# repeated runs reuse their builds without touching the checkout's.
target="$root/target/rt-gen"

mkdir -p "$copy"
tar -C "$root" --exclude=./target --exclude=./.git --exclude=./arena -cf - . |
    tar -C "$copy" -xf -
modules=(zz_gen_{,num_}{stable,nightly}.rs)
for module in "${modules[@]}"; do
    : > "$copy/typekin-rt/src/$module"
done
# The facade re-exports the prelude even while the renderer is being built.
echo 'pub mod prelude {}' > "$copy/typekin-rt/src/zz_gen_stable.rs"

TYPEKIN_RT_STAGE="$stage" CARGO_TARGET_DIR="$target" \
    cargo "+$nightly" test --locked --manifest-path "$copy/Cargo.toml" \
    -p typekin-macros --lib ztests::unit::t_rt_gen::tests::runtime_

for module in "${modules[@]}"; do
    cp "$stage/$module" "$copy/typekin-rt/src/$module"
done

CARGO_TARGET_DIR="$target" cargo +stable check --locked \
    --manifest-path "$copy/Cargo.toml" -p typekin-rt \
    --features traits,alloc,std,serde
CARGO_TARGET_DIR="$target" cargo "+$nightly" check --locked \
    --manifest-path "$copy/Cargo.toml" -p typekin-rt \
    --features traits,alloc,std,serde,nightly
CARGO_TARGET_DIR="$target" cargo "+$nightly" test --locked \
    --manifest-path "$copy/Cargo.toml" -p typekin-macros --lib \
    ztests::unit::t_rt_gen

exec 9>"$root/target/rt-gen.lock"
flock 9
changed=0
for module in "${modules[@]}"; do
    file="$stage/$module"
    live="$root/typekin-rt/src/$module"
    if ! cmp -s "$file" "$live"; then
        cp "$file" "$live.rt-gen"
        mv "$live.rt-gen" "$live"
        echo "updated ${live#"$root"/}"
        changed=1
    fi
done
if [[ "$changed" == 0 ]]; then
    echo "typekin-rt's generated modules are current"
fi
