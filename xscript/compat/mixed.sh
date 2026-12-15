#!/usr/bin/env bash
# The mixed feature graph: one consumer crate depends on two libraries, one
# declaring ordinary `with = rt` types with the stable runtime features and
# one opting into `rt_nightly`. Cargo unifies the features of `typekin` and
# `typekin-rt`, so the first library compiles against the runtime's nightly
# (`const trait`) module too; this checks that it still builds and that the
# consumer can use both.
#
# Usage: xscript/compat/mixed.sh [TOOLCHAIN]   (default: nightly)
# Runs offline; needs the toolchain and the registry cache.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
toolchain="${1:-nightly}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

library() {
    local name="$1" features="$2" header="$3" source="$4"
    mkdir -p "$work/$name/src"
    cat > "$work/$name/Cargo.toml" <<EOF
[package]
name = "$name"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
typekin = { path = "$root/typekin", features = [$features] }
EOF
    printf '%s\n%s\n' "$header" "$source" > "$work/$name/src/lib.rs"
}

library stable_lib '"rt", "rt_alloc"' '' '
#[typekin::integral(domain = 1..=1023, with = rt)]
pub struct Port(u16);

#[typekin::text(len = 1..=8, with = rt)]
pub struct Tag(String);
'
library nightly_lib '"rt_nightly"' \
    '#![feature(const_clone, const_cmp, const_convert, const_destruct, const_ops, const_trait_impl, derive_const)]' '
#[typekin::integral(domain = 1..=1023, konst = nightly, with = rt)]
pub struct Level(u16);
'
mkdir -p "$work/consumer/src"
cat > "$work/consumer/Cargo.toml" <<EOF
[package]
name = "consumer"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
stable_lib = { path = "../stable_lib" }
nightly_lib = { path = "../nightly_lib" }
EOF
cat > "$work/Cargo.toml" <<EOF
[workspace]
resolver = "3"
members = ["consumer", "stable_lib", "nightly_lib"]
EOF
cat > "$work/consumer/src/lib.rs" <<'EOF'
pub fn both(port: stable_lib::Port, level: nightly_lib::Level) -> u32 {
    return u32::from(port.raw()) + u32::from(level.raw());
}
EOF
cd "$work"
cargo "+$toolchain" generate-lockfile --offline --quiet
CARGO_TARGET_DIR="$root/target/compat-mixed" \
    cargo "+$toolchain" check --offline --locked --workspace --quiet
echo "the mixed feature graph compiled on $toolchain"
