use std::collections::BTreeSet;
use std::sync::LazyLock;

use crate::*;

/// What the modes of [`consumer`] share.
const HEADER: &str = r#"
#![allow(dead_code)]
#![feature(
    const_clone,
    const_cmp,
    const_convert,
    const_destruct,
    const_ops,
    const_trait_impl,
    const_unsigned_bigint_helpers,
    derive_const,
)]

const fn is_even(value: u8) -> bool {
    return value % 2 == 0;
}

/// A source that does not vouch for its domain, so that its targets check it.
#[derive(Clone, Copy)]
pub struct Unvouched(u8);

impl Unvouched {
    pub const fn raw(self) -> u8 {
        return self.0;
    }
}

impl typekin::proof::IntKin for Unvouched {
    const DOMAIN: typekin::proof::IntDomain<Self> =
        typekin::proof::IntDomain::new(false, 8);
}

"#;

/// Every kind of generated code that names `typekin-proof`: friends of each
/// capability, proofs, tables, literal lists, and records. `SETTING` stands
/// for the arguments that select a mode.
const TYPES: &str = r#"
#[typekin::integral(domain = 1..=100, SETTING)]
pub struct Percent(u8);

#[typekin::integral(domain = ..=127, prove = bitand, SETTING)]
pub struct Mask(u8);

#[typekin::integral(
    domain = 1..=100,
    overlay = checked,
    friend = _(Percent) -> Within,
    SETTING
)]
pub struct Checked(u8);

#[typekin::integral(domain = -50..=50, SETTING)]
pub struct Offset(i8);

#[typekin::integral(
    domain = -1000..=1000,
    error = TiltError,
    storage = niche,
    friend = [_(Offset) -> [Within, Rescale], typekin _(Even) -> Make],
    SETTING
)]
pub struct Tilt(i16);

#[typekin::integral(domain = super::is_even(_), SETTING)]
pub struct Even(u8);

#[typekin::integral(
    domain = 0..=1000,
    friend = [
        _(Percent) -> [Within, Rescale, Math],
        _(super::Unvouched) -> [Within, Rescale],
        _(u8) -> [Within, Rescale],
        typekin _(Even) -> Make,
    ],
    SETTING
)]
pub struct Mille(u16);

#[typekin::integral(
    domain = ..=170141183460469231731687303715884105727,
    friend = _(Percent) -> Rescale,
    SETTING
)]
pub struct Huge(u128);

#[typekin::float(
    domain = 0.0..=1000.0,
    friend = [
        _(Percent) -> Within,
        _(super::Unvouched) -> Within,
        typekin _(Even) -> Make,
    ],
    SETTING
)]
pub struct Ratio(f64);

#[typekin::text(domain = {"draft", "published"}, SETTING)]
pub struct Stage(&'static str);

#[typekin::text(
    len = 1..=64,
    chars = ascii_lowercase,
    friend = typekin _(Stage) -> Make,
    SETTING
)]
pub struct Label(String);

#[typekin::bitflag(repr = u8, SETTING)]
pub enum Mode {
    Ready = 1,
    Busy = 2,
}

#[typekin::packed(repr = u32, with = non_zero, SETTING)]
pub struct Header {
    #[bits(0..7)]
    pub percent: Percent,
    #[bits(8..16)]
    pub mode: ModeValue,
    #[bits(16..24)]
    pub even: Even,
    #[bits(24..31)]
    pub offset: Offset,
    #[bit(31)]
    pub flag: bool,
}
"#;

/// One consumer of the inline, stable, and nightly modes. Rustc keeps every
/// function the types generate, so none needs a call.
fn consumer() -> String {
    let modes = [
        ("inline", "without = external"),
        ("stable", ""),
        ("nightly", "konst = nightly"),
    ];
    let mut source = String::from(HEADER);
    for (mode, setting) in modes {
        let types = TYPES.replace("SETTING", setting);
        source.push_str(&format!("pub mod {mode} {{{types}}}\n"));
    }
    return source;
}

/// The functions of `typekin-proof` that rustc emits for [`consumer`], by path
/// within the crate. A function that runs only in constants is never emitted.
///
/// This is a debug build: a release build drops calls whose result it knows.
pub(crate) static EMITTED: LazyLock<BTreeSet<String>> = LazyLock::new(|| {
    const NAME: &str = "hot_functions";

    let directory = write_crate(
        NAME,
        &[
            "facet_std",
            "facet_nightly",
        ],
        "",
        &consumer(),
    );
    let cargo = |arguments: &[&str]| {
        let mut command = fixture_cargo();
        command
            .current_dir(&directory)
            // Else rustc emits a function of another crate there, unless it is
            // generic or small.
            .env("RUSTFLAGS", "-Zcross-crate-inline-threshold=always")
            .arg(nightly_toolchain())
            .args(arguments);
        return exe("functions a consumer emits", command);
    };
    // Rustc prints the list only when it runs.
    cargo(&[
        "clean",
        "--offline",
        "--quiet",
        "--package",
        NAME,
    ]);
    let output = cargo(&[
        "rustc",
        "--offline",
        "--quiet",
        "--lib",
        "--",
        "-Zprint-mono-items=yes",
        "-Clink-dead-code=yes",
    ]);
    let emitted = output
        .lines()
        .filter_map(|it| it.strip_prefix("MONO_ITEM fn "))
        .collect::<Vec<_>>();
    assert!(!emitted.is_empty(), "rustc listed no functions:\n{output}");
    return emitted.into_iter().filter_map(proof_function).collect();
});

/// The path within `typekin-proof` of a listed function, without generic
/// arguments: `internal::hot::map`. `None` for a function of another crate,
/// which includes a consumer's impl of a proof trait.
fn proof_function(item: &str) -> Option<String> {
    let (path, _) = item.split_once(" @@ ").unwrap_or((item, ""));
    // An impl for a proof type: `<typekin_proof::IntValue as Clone>::clone`.
    let path = path.strip_prefix('<').unwrap_or(path);
    let path = path.strip_prefix("typekin::").unwrap_or(path);
    let path = path.strip_prefix("typekin_proof::")?;
    let mut depth = 0;
    let mut plain = String::new();
    for it in path.chars() {
        match it {
            '<' => depth += 1,
            '>' if depth > 0 => depth -= 1,
            _ if depth == 0 => plain.push(it),
            _ => {}
        }
    }
    return Some(plain.replace("::::", "::"));
}

/// The path of the module whose functions may run in a finished program.
pub(crate) const HOT: &str = "internal::hot::";

/// The names of the functions that module defines.
pub(crate) fn hot_functions() -> BTreeSet<&'static str> {
    let sources = [
        include_str!("../../../../typekin-proof/src/internal/hot.rs"),
        include_str!(
            "../../../../typekin-proof/src/internal/hot/field_reader.rs"
        ),
    ];
    return sources
        .iter()
        // Without the tests at the end of `hot.rs`.
        .flat_map(|it| it.lines().take_while(|it| *it != "#[cfg(test)]"))
        .filter(|it| !it.trim_start().starts_with("//"))
        .filter_map(|it| it.split_once("fn "))
        .filter_map(|(_, it)| {
            it.split([
                '(',
                '<',
            ])
            .next()
        })
        .collect();
}
