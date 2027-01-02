#!/usr/bin/env bash
# Exercise proof identity across constness levels and facade versions, offline.
# Cargo features count per package, so the types of one facade are all stable
# or all nightly. The two stable libraries therefore share a separately
# versioned facade and proc macro without the `nightly` feature; the nightly
# library and the consumer enable it. Both use the same proof crate.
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
sed -e '/^    "typekin-proof",$/d' \
    -e "s/\"=\?$version\"/\"0.0.0-compat\"/g" \
    -e "s|path = \"typekin-proof\"|path = \"$root/typekin-proof\"|" \
    "$root/Cargo.toml" > "$other/Cargo.toml"
for package in typekin typekin-macro; do
    mkdir -p "$other/$package"
    cp "$root/$package/Cargo.toml" "$other/$package/"
    ln -s "$root/$package/src" "$other/$package/src"
done
# The manifest of typekin names some of its examples.
ln -s "$root/typekin/examples" "$other/typekin/examples"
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

library stable_lib "$other" 'features = ["facet_alloc"]' <<'EOF'
#[typekin::integral(domain = 1..=1023)]
pub struct Port(u16);

#[typekin::text(len = 1..=8)]
pub struct Tag(String);
EOF
library nightly_lib "$root" 'features = ["nightly"]' <<'EOF'
#![feature(const_clone, const_cmp, const_convert, const_destruct, const_ops, const_trait_impl, derive_const)]
#![feature(const_unsigned_bigint_helpers)]
#[typekin::integral(domain = 1..=1023)]
pub struct Level(u16);
EOF
library code_lib "$other" 'features = []' <<'EOF'
use stable_lib::Port;
use nightly_lib::Level;

#[typekin::integral(domain = 1..=2047, friend = [Within for Port, Within for Level])]
pub struct Code(u16);
EOF
cat >> code_lib/Cargo.toml <<'EOF'
stable_lib = { path = "../stable_lib" }
nightly_lib = { path = "../nightly_lib" }
EOF
library consumer "$root" 'features = ["nightly"]' <<'EOF'
#![feature(const_ops, const_trait_impl)]
use code_lib::Code;
use nightly_lib::Level;
use stable_lib::Port;
use typekin::prelude::*;

#[typekin::integral(domain = 1..=4095, without = konst, friend = Within for Code)]
pub struct Identifier(u16);

const _: () = assert!(Code::DOMAIN.max().unwrap().raw() == 2047);
const PORT: Port = Port::DOMAIN.min().unwrap();
const LEVEL: Level = Level::DOMAIN.min().unwrap();
const _: () = assert!(PORT.count_ones() == 1);
const _: () = assert!(LEVEL.count_ones() == 1);
const _: () = assert!((LEVEL + LEVEL).raw() == 2);

#[test]
fn addition_at_both_levels() {
    assert_eq!((PORT + PORT).raw(), 2);
    assert_eq!((LEVEL + LEVEL).raw(), 2);
}

#[test]
fn within_across_levels_and_facades() {
    assert_eq!(Identifier::of(Code::of(PORT)).raw(), 1);
    assert_eq!(Identifier::of(Code::of(LEVEL)).raw(), 1);
}
EOF
cat >> consumer/Cargo.toml <<'EOF'
stable_lib = { path = "../stable_lib" }
nightly_lib = { path = "../nightly_lib" }
code_lib = { path = "../code_lib" }
EOF
cat > Cargo.toml <<'EOF'
[workspace]
resolver = "3"
members = ["consumer", "stable_lib", "nightly_lib", "code_lib"]
EOF
cargo "+$toolchain" generate-lockfile --offline --quiet
export CARGO_TARGET_DIR="$root/target/compat-mixed"
test_consumer=(cargo "+$toolchain" test --offline --locked --quiet -p consumer --lib)
"${test_consumer[@]}"

# Keep the compiler, feature gates, dependencies and operands unchanged.
# Only the stable library's operator in a constant should fail, on its own
# source line.
echo 'include!("stable.rs");' >> consumer/src/lib.rs
echo 'const _: Port = PORT + PORT;' > consumer/src/stable.rs
if "${test_consumer[@]}" --no-run --message-format=short --color=never 2>errors; then
    echo 'the facade without `nightly` unexpectedly permits const addition' >&2
    exit 1
fi
if ! awk '
    /^consumer\/src\/stable\.rs:1:[0-9]+: error\[E0015\]: cannot call non-const operator/ ||
    /^consumer\/src\/stable\.rs:1:[0-9]+: error\[E0277\]: .*Port: .*const.*Add/ { expected++; next }
    /^error: could not compile `consumer` .* due to 1 previous error/ { next }
    /(^|: )error(\[|:)/ { unexpected++ }
    END { exit (expected != 1 || unexpected) }
' errors; then
    cat errors >&2
    exit 1
fi
echo "both modes and two facade versions share proofs and respect konst levels on $toolchain"
