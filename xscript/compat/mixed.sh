#!/usr/bin/env bash
# Exercise proof identity across modes and facade versions, offline. The
# facet libraries share a nightly-enabled facet; the inline library uses
# a separately versioned facade and proc macro, but the same proof crate.
set -euo pipefail
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
toolchain="${1:-nightly}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# A second release built from the same sources keeps the lane reproducible
# before the first release with typekin-proof. Only the version and dependency
# paths differ. Keep this workspace outside the consumer's workspace.
other="$work/other"
mkdir -p "$other" "$work/graph"
version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml")"
sed -e '/^    "typekin-examples",$/d' \
    -e '/^    "typekin-proof",$/d' \
    -e "s/\"=\?$version\"/\"0.0.0-compat\"/g" \
    -e "s|path = \"typekin-proof\"|path = \"$root/typekin-proof\"|" \
    "$root/Cargo.toml" > "$other/Cargo.toml"
for package in typekin typekin-macros typekin-facet; do
    mkdir -p "$other/$package"
    cp "$root/$package/Cargo.toml" "$other/$package/"
    ln -s "$root/$package/src" "$other/$package/src"
done
cp "$root/typekin-macros/build.rs" "$other/typekin-macros/"
cd "$work/graph"

library() {
    local name="$1" facade="$2" settings="$3"
    mkdir -p "$name/src"
    cat > "$name/Cargo.toml" <<EOF
[package]
name = "$name"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
typekin = { path = "$facade/typekin", $settings }
EOF
    cat > "$name/src/lib.rs"
}

library stable_lib "$root" 'features = ["facet_alloc"]' <<'EOF'
#[typekin::integral(domain = 1..=1023)]
pub struct Port(u16);

#[typekin::text(len = 1..=8)]
pub struct Tag(String);
EOF
library nightly_lib "$root" 'features = ["facet_nightly"]' <<'EOF'
#![feature(const_clone, const_cmp, const_convert, const_destruct, const_ops, const_trait_impl, derive_const)]
#[typekin::integral(domain = 1..=1023, konst = nightly)]
pub struct Level(u16);
EOF
library inline_lib "$other" 'default-features = false' <<'EOF'
use stable_lib::Port;
use nightly_lib::Level;

#[typekin::integral(without = external, domain = 1..=2047, friend = [_(Port) -> Within, _(Level) -> Within])]
pub struct Code(u16);
EOF
cat >> inline_lib/Cargo.toml <<'EOF'
stable_lib = { path = "../stable_lib" }
nightly_lib = { path = "../nightly_lib" }
EOF
library consumer "$root" 'features = []' <<'EOF'
use inline_lib::Code;
use typekin::prelude::*;

#[typekin::integral(domain = 1..=4095, friend = _(Code) -> Within)]
pub struct Identifier(u16);

const _: () = assert!(Code::DOMAIN.max().unwrap().raw() == 2047);

pub fn both(port: stable_lib::Port, level: nightly_lib::Level) -> (Identifier, Identifier) {
    (Identifier::of(Code::of(port)), Identifier::of(Code::of(level)))
}
EOF
cat >> consumer/Cargo.toml <<'EOF'
stable_lib = { path = "../stable_lib" }
nightly_lib = { path = "../nightly_lib" }
inline_lib = { path = "../inline_lib" }
EOF
cat > Cargo.toml <<'EOF'
[workspace]
resolver = "3"
members = ["consumer", "stable_lib", "nightly_lib", "inline_lib"]
EOF
cargo "+$toolchain" generate-lockfile --offline --quiet
CARGO_TARGET_DIR="$root/target/compat-mixed" \
    cargo "+$toolchain" check --offline --locked --workspace --quiet
echo "all three modes and two facade versions share proofs on $toolchain"
