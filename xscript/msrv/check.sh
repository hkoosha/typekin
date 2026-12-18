#!/usr/bin/env bash
# The minimum-supported-Rust lane: small downstream consumers, each its own
# crate (its own manifest and lock, so a dev-dependency of the workspace
# cannot lend it a feature), checked with exactly the toolchain the
# workspace declares as `rust-version`. One consumer per feature set: inline
# (no runtime), the core-only runtime, the runtime with `alloc` and `std`,
# and the runtime's Serde helpers beside the consumer's own `serde`.
#
# Usage: xscript/msrv/check.sh [TOOLCHAIN]   (default: the `rust-version`)
# Needs the toolchain installed (`rustup toolchain install 1.97`) and the
# registry cache filled (it runs offline); it fails, never skips, otherwise.
set -euo pipefail
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
msrv="$(sed -n 's/^rust-version = "\(.*\)"$/\1/p' "$root/Cargo.toml")"
toolchain="${1:-$msrv}"
if ! rustup run "$toolchain" rustc --version >/dev/null 2>&1; then
    echo "toolchain $toolchain is not installed: rustup toolchain install $toolchain" >&2
    exit 1
fi
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
target="$root/target/msrv"

cargo "+$toolchain" check --offline --locked --manifest-path "$root/Cargo.toml" -p typekin-proof

# `RT` selects the inline expansion or leaves the default unchanged.
common='
use typekin::prelude::*;

#[typekin::integral(domain = 1..=1023 RT)]
pub struct Port(u16);

#[typekin::integral(domain = ..=100 RT)]
pub struct Percent(u8);

#[typekin::integral(domain = ..=255, friend = _(Percent) -> Within RT)]
pub struct Byte(u16);

#[typekin::float(domain = 0.0..=1.0 RT)]
pub struct Ratio(f64);

#[typekin::bitflag(repr = u8 RT)]
pub enum Perm {
    Read = 1,
    Write = 2,
}

#[typekin::packed(repr = u16 RT)]
pub struct Header {
    #[bits(0..7)]
    pub share: Percent,
    #[bits(8..16)]
    pub count: u8,
}

#[typekin::text(len = 1..=8, chars = ascii_lowercase RT)]
pub struct Tag(&'"'"'static str);

const _: () = assert!(Port::DOMAIN.min().unwrap().raw() == 1);
const _: u32 = percent!(10).into_u32();
const _: u32 = port!(10).count_ones();
const _: usize = tag!("tag").as_str().len();

pub fn use_them(port: Port, percent: Percent) -> (u16, u16, f64) {
    let byte = Byte::of(percent);
    let ratio = Ratio::try_make(0.5).unwrap();
    let header = Header::make(HeaderValues { share: percent, count: 3 });
    let _ = (PermValue::from(Perm::Read), header.count(), Tag::try_make("tag"));
    return (port.raw(), byte.raw(), ratio.raw());
}
'
alloc='
#[typekin::text(len = 1..=8, chars = ascii_lowercase RT)]
pub struct Name(String);

pub fn named(name: Name) -> usize {
    return name.as_str().len();
}
'
serde='
#[typekin::integral(domain = 1..=1023, with = serde)]
pub struct Served(u16);
'

# consumer NAME FEATURES DEPENDENCIES SOURCES [INLINE]
consumer() {
    local name="$1" features="$2" dependencies="$3" sources="$4"
    local rt='' defaults=true
    if [[ "${5:-}" == inline ]]; then
        rt=', without = rt'
        defaults=false
    fi
    local dir="$work/$name"
    mkdir -p "$dir/src"
    cat > "$dir/Cargo.toml" <<EOF
[package]
name = "msrv_$name"
version = "0.0.0"
edition = "2024"
rust-version = "$msrv"
publish = false

[workspace]

[dependencies]
typekin = { path = "$root/typekin", default-features = $defaults, features = [$features] }
$dependencies
EOF
    printf '%s\n' "$sources" | sed "s/ RT)/$rt)/g" > "$dir/src/lib.rs"
    echo "== $name on $toolchain"
    (cd "$dir" &&
        cargo "+$toolchain" generate-lockfile --offline --quiet &&
        CARGO_TARGET_DIR="$target/$name" cargo "+$toolchain" check --offline --locked --quiet)
}

consumer inline '' '' "$common" inline
consumer rt '' '' "$common"
consumer rt_alloc_std '"rt_alloc", "rt_std"' '' "$common$alloc"
consumer rt_serde '"rt_serde"' \
    'serde = { version = "1", default-features = false }' "$serde"
echo "every consumer compiled on $toolchain"
