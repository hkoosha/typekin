#!/usr/bin/env bash
# Regenerates typekin-facet's stable and nightly traits and primitive impls
# from typekin-macro' tables. The proof engines are not generated.
#
# The renderer is a test of `typekin-macro`, whose dev-dependency builds
# `typekin-facet`, so a broken or stale checked-in facet could keep it from
# running. It therefore runs in a disposable copy of the workspace whose
# generated modules are emptied first, renders every module into a staging
# directory (formatted there), and the copy then builds the facet crate from the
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
stage="$copy/target/facet-gen-stage"

# The copy shares the checkout's target directory, under its own name, so
# repeated runs reuse their builds without touching the checkout's.
target="$root/target/facet-gen"

mkdir -p "$copy"
tar -C "$root" --exclude=./target --exclude=./.git --exclude=./arena -cf - . |
    tar -C "$copy" -xf -
modules=(zz_gen_{,num_}{stable,nightly}.rs)
for module in "${modules[@]}"; do
    : > "$copy/typekin-facet/src/$module"
done
# The facade re-exports the prelude even while the renderer is being built.
echo 'pub mod prelude {}' > "$copy/typekin-facet/src/zz_gen_stable.rs"

TYPEKIN_FACET_STAGE="$stage" CARGO_TARGET_DIR="$target" \
    cargo "+$nightly" test --locked --manifest-path "$copy/Cargo.toml" \
    -p typekin-macro --lib ztests::unit::t_facet_gen::tests::slow::facet_

for module in "${modules[@]}"; do
    cp "$stage/$module" "$copy/typekin-facet/src/$module"
done

CARGO_TARGET_DIR="$target" cargo +stable check --locked \
    --manifest-path "$copy/Cargo.toml" -p typekin-facet \
    --features traits,alloc,std,serde
CARGO_TARGET_DIR="$target" cargo "+$nightly" check --locked \
    --manifest-path "$copy/Cargo.toml" -p typekin-facet \
    --features traits,alloc,std,serde,nightly
CARGO_TARGET_DIR="$target" cargo "+$nightly" test --locked \
    --manifest-path "$copy/Cargo.toml" -p typekin-macro --lib \
    ztests::unit::t_facet_gen

exec 9>"$root/target/facet-gen.lock"
flock 9
changed=0
for module in "${modules[@]}"; do
    file="$stage/$module"
    live="$root/typekin-facet/src/$module"
    if ! cmp -s "$file" "$live"; then
        cp "$file" "$live.facet-gen"
        mv "$live.facet-gen" "$live"
        echo "updated ${live#"$root"/}"
        changed=1
    fi
done
if [[ "$changed" == 0 ]]; then
    echo "typekin-facet's generated modules are current"
fi
