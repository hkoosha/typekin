#!/usr/bin/env bash
# The minimum-supported-Rust lane: small downstream consumers, each its own
# crate (its own manifest and lock, so a dev-dependency of the workspace
# cannot lend it a feature), checked with exactly the toolchain the
# workspace declares as `rust-version`. They exercise the default `konst`
# both inline (no facet) and with the core-only facet, the facet crate with
# `alloc` and `std`, its Serde helpers beside the consumer's own `serde`, and
# the `unsafe` feature, which needs no nightly compiler.
#
# Usage: xscript/msrv.sh [--install]   (--install only installs the toolchain)
# Needs the toolchain installed (`rustup toolchain install 1.101.0`) and the
# registry cache filled (it runs offline); it fails, never skips, otherwise.
set -euo pipefail
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS TYPEKIN_NO_UNSAFE

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
msrv="$(sed -n 's/^rust-version = "\(.*\)"$/\1/p' "$root/Cargo.toml")"
# A two-component rustup channel tracks patch releases, not the minimum.
toolchain="$msrv"
if [[ $msrv =~ ^[0-9]+\.[0-9]+$ ]]; then
    toolchain="$msrv.0"
fi
if [[ $# == 1 && $1 == --install ]]; then
    exec rustup toolchain install "$toolchain" --profile minimal
elif (( $# )); then
    echo "usage: $0 [--install]" >&2
    exit 1
fi
if ! rustup run "$toolchain" rustc --version >/dev/null 2>&1; then
    echo "toolchain $toolchain is not installed: rustup toolchain install $toolchain" >&2
    exit 1
fi
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
target="$root/target/msrv"

cargo "+$toolchain" check --offline --locked --manifest-path "$root/Cargo.toml" -p typekin-proof

# `FACET` selects the inline expansion or leaves the default unchanged.
common='
use typekin::prelude::*;

#[typekin::integral(domain = 1..=1023 FACET)]
pub struct Port(u16);

#[typekin::integral(domain = ..=100 FACET)]
pub struct Percent(u8);

#[typekin::integral(domain = ..=255, friend = Within for Percent FACET)]
pub struct Byte(u16);

#[typekin::ieee_float(domain = 0.0..=1.0 FACET)]
pub struct Ratio(f64);

#[typekin::bitflag(repr = u8 FACET)]
pub enum Perm {
    Read = 1,
    Write = 2,
}

#[typekin::packed(repr = u16 FACET)]
pub struct Header {
    #[bits(0..7)]
    pub share: Percent,
    #[bits(8..16)]
    pub count: u8,
}

#[typekin::text(len = 1..=8, chars = ascii_lowercase FACET)]
pub struct Tag(&'"'"'static str);

const _: () = assert!(Port::DOMAIN.min().unwrap().raw() == 1);
const _: u32 = percent!(10).into_u32();
const _: u32 = port!(10).count_ones();
const _: Port = port!(3).funnel_shl(port!(1), 1);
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
#[typekin::text(len = 1..=8, chars = ascii_lowercase FACET)]
pub struct Name(String);

pub fn named(name: Name) -> usize {
    return name.as_str().len();
}

#[typekin::text(std = true FACET)]
pub struct Note(String);

// Move the owner into the result without borrowing or dropping it.
pub const fn wrap_note(text: String) -> Result<Note, ()> {
    return Note::try_make(text);
}
'
serde='
#[typekin::integral(domain = 1..=1023, with = serde)]
pub struct Served(u16);
'
# Storage that only the feature gives: an enum, so `Option` has a niche.
unsafe='
#[typekin::integral(domain = ..=200, overlay = narrow_storage)]
pub struct Level(u32);

const _: () = assert!(size_of::<Option<Percent>>() == 1);
const _: () = assert!(size_of::<Option<Level>>() == 1);
'

# consumer NAME FEATURES DEPENDENCIES SOURCES [INLINE]
consumer() {
    local name="$1" features="$2" dependencies="$3" sources="$4"
    local facet='' defaults=true
    if [[ "${5:-}" == inline ]]; then
        facet=', without = external'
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
    printf '%s\n' "$sources" | sed "s/ FACET)/$facet)/g" > "$dir/src/lib.rs"
    echo "== $name on $toolchain"
    (cd "$dir" &&
        cargo "+$toolchain" generate-lockfile --offline --quiet &&
        CARGO_TARGET_DIR="$target" cargo "+$toolchain" check --offline --locked --quiet)
}

consumer inline '' '' "$common$alloc" inline
consumer facet '' '' "$common"
consumer facet_alloc_std '"facet_alloc", "facet_std"' '' "$common$alloc"
consumer facet_serde '"facet_serde"' \
    'serde = { version = "1", default-features = false }' "$serde"
consumer unsafe '"unsafe"' '' "$common$unsafe"
echo "every consumer compiled on $toolchain"
