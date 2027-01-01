//! The assembly fixture crate. Every `asm_case_*.rs` is one of its modules;
//! one crate is built per target, opt-level and [`Mode`] under
//! [`fixture_root`]. Cargo features and `TYPEKIN_UNSAFE` count for a whole
//! build, so each case names the modes it is built in, and a case that contrasts safe code with
//! `unsafe` code is one source built in both. Keeping modes in separate
//! crates also prevents LLVM merging a probe with its twin. Each test
//! compares its own case symbol by symbol.
//!
//! A probe is an `#[unsafe(no_mangle)]`, `#[inline(never)]` function whose
//! parameters keep its inputs opaque to the optimizer. Probe names are unique
//! across cases, and each case declares its own types and gives its probes
//! bodies no other case has: LLVM merges identical functions of one crate
//! into an alias or a jump.

use std::collections::HashMap;
use std::fmt;
use std::fmt::Write;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::sync::{
    Arc,
    LazyLock,
    Mutex,
    OnceLock,
};

use proc_macro2::TokenTree;

use crate::{
    ALWAYS_UNSAFE,
    Operation,
    OptLevel,
    exe,
    fixture_cargo,
    fixture_root,
    nightly_toolchain,
    seed_lock,
    typekin_crate,
    write_if_changed,
};

/// A module of the assembly fixture crate.
pub struct AsmCase {
    /// The module name.
    pub name: &'static str,
    pub source: &'static str,
    /// The builds it is a module of.
    modes: &'static [Mode],
}

/// What one build of the fixture crate compiles its cases with. ADR 0040:
/// the same comparisons run in each mode that applies to a case.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Mode {
    /// The types take the facet crate's traits. Otherwise the build has no
    /// facet crate, and every type gets `without = external`.
    facet: bool,
    /// Every type uses `unsafe` ([`ALWAYS_UNSAFE`]).
    vouches: bool,
    /// Typekin's feature `nightly`.
    nightly: bool,
}

impl Mode {
    const DEFAULT: Self = Self {
        facet: true,
        vouches: false,
        nightly: false,
    };
    const INLINE: Self = Self {
        facet: false,
        ..Self::DEFAULT
    };
    const NIGHTLY: Self = Self {
        nightly: true,
        ..Self::DEFAULT
    };
    const UNSAFE: Self = Self {
        vouches: true,
        ..Self::DEFAULT
    };
    const INLINE_UNSAFE: Self = Self {
        vouches: true,
        ..Self::INLINE
    };
    const UNSAFE_NIGHTLY: Self = Self {
        nightly: true,
        ..Self::UNSAFE
    };
    const INLINE_UNSAFE_NIGHTLY: Self = Self {
        nightly: true,
        ..Self::INLINE_UNSAFE
    };
}

const MODES: [Mode; 7] = [
    Mode::DEFAULT,
    Mode::INLINE,
    Mode::NIGHTLY,
    Mode::UNSAFE,
    Mode::INLINE_UNSAFE,
    Mode::UNSAFE_NIGHTLY,
    Mode::INLINE_UNSAFE_NIGHTLY,
];

/// Safe code on stable: the probes assume nothing about a value.
const SAFE: &[Mode] = &[
    Mode::DEFAULT,
    Mode::INLINE,
];

/// `unsafe` code on stable: storage and reads tell LLVM the domain.
const UNSAFE: &[Mode] = &[
    Mode::UNSAFE,
    Mode::INLINE_UNSAFE,
];

/// What only a nightly compiler has. One pair of builds serves the cases
/// that need `unsafe` as well and those it does not affect.
const UNSAFE_NIGHTLY: &[Mode] = &[
    Mode::UNSAFE_NIGHTLY,
    Mode::INLINE_UNSAFE_NIGHTLY,
];

pub const MY_U32: AsmCase = AsmCase {
    name: "my_u32",
    source: include_str!("../asm_case_my_u32.rs"),
    modes: SAFE,
};

/// In every kind of constness. Its type has no domain, so `unsafe` changes
/// nothing in it.
pub const MY_U64_CONST: AsmCase = AsmCase {
    name: "my_u64_const",
    source: include_str!("../asm_case_my_u64_const.rs"),
    modes: &[
        Mode::DEFAULT,
        Mode::INLINE,
        Mode::NIGHTLY,
        Mode::INLINE_UNSAFE_NIGHTLY,
    ],
};

pub const MY_SEQUENCE: AsmCase = AsmCase {
    name: "my_sequence",
    source: include_str!("../asm_case_my_sequence.rs"),
    modes: SAFE,
};

pub const MY_F64: AsmCase = AsmCase {
    name: "my_f64",
    source: include_str!("../asm_case_my_f64.rs"),
    modes: SAFE,
};

pub const MY_F32: AsmCase = AsmCase {
    name: "my_f32",
    source: include_str!("../asm_case_my_f32.rs"),
    modes: SAFE,
};

pub const MY_UNIT: AsmCase = AsmCase {
    name: "my_unit",
    source: include_str!("../asm_case_my_unit.rs"),
    modes: SAFE,
};

pub const MY_I32: AsmCase = AsmCase {
    name: "my_i32",
    source: include_str!("../asm_case_my_i32.rs"),
    modes: SAFE,
};

pub const DOMAIN_INT: AsmCase = AsmCase {
    name: "domain_int",
    source: include_str!("../asm_case_domain_int.rs"),
    modes: SAFE,
};

pub const COMPILE_TIME: AsmCase = AsmCase {
    name: "compile_time",
    source: include_str!("../asm_case_compile_time.rs"),
    modes: SAFE,
};

pub const WITHIN: AsmCase = AsmCase {
    name: "within",
    source: include_str!("../asm_case_within.rs"),
    modes: UNSAFE,
};

/// `WITHIN`'s source without `unsafe`.
pub const WITHIN_SAFE: AsmCase = AsmCase {
    modes: SAFE,
    ..WITHIN
};

pub const PACKED: AsmCase = AsmCase {
    name: "packed",
    source: include_str!("../asm_case_packed.rs"),
    modes: UNSAFE,
};

pub const ERROR: AsmCase = AsmCase {
    name: "error",
    source: include_str!("../asm_case_error.rs"),
    modes: SAFE,
};

/// The `step` overlay needs `nightly`. Its type has no domain, so `unsafe`
/// changes nothing in it.
pub const STEP: AsmCase = AsmCase {
    name: "step",
    source: include_str!("../asm_case_step.rs"),
    modes: UNSAFE_NIGHTLY,
};

pub const STORAGE: AsmCase = AsmCase {
    name: "storage",
    source: include_str!("../asm_case_storage.rs"),
    modes: UNSAFE,
};

/// `STORAGE`'s source without `unsafe`.
pub const STORAGE_SAFE: AsmCase = AsmCase {
    modes: SAFE,
    ..STORAGE
};

pub const PATTERN_STORAGE: AsmCase = AsmCase {
    name: "pattern_storage",
    source: include_str!("../asm_case_pattern_storage.rs"),
    modes: UNSAFE_NIGHTLY,
};

pub const FACET_INT: AsmCase = AsmCase {
    name: "facet_int",
    source: include_str!("../asm_case_facet_int.rs"),
    modes: &[Mode::DEFAULT],
};

pub const FACET_KINDS: AsmCase = AsmCase {
    name: "facet_kinds",
    source: include_str!("../asm_case_facet_kinds.rs"),
    modes: &[Mode::DEFAULT],
};

pub const FACET_OPS: AsmCase = AsmCase {
    name: "facet_ops",
    source: include_str!("../asm_case_facet_ops.rs"),
    modes: &[
        Mode::DEFAULT,
        Mode::NIGHTLY,
    ],
};

/// It compares an inline with a facet `Rescale` target itself.
pub const RESCALE: AsmCase = AsmCase {
    name: "rescale",
    source: include_str!("../asm_case_rescale.rs"),
    modes: &[Mode::UNSAFE],
};

pub const SATURATING: AsmCase = AsmCase {
    name: "saturating",
    source: include_str!("../asm_case_saturating.rs"),
    modes: UNSAFE,
};

/// `SATURATING`'s source without `unsafe`.
pub const SATURATING_SAFE: AsmCase = AsmCase {
    modes: SAFE,
    ..SATURATING
};

pub const FLAG_OPS: AsmCase = AsmCase {
    name: "flag_ops",
    source: include_str!("../asm_case_flag_ops.rs"),
    modes: SAFE,
};

pub const TEXT_SCAN: AsmCase = AsmCase {
    name: "text_scan",
    source: include_str!("../asm_case_text_scan.rs"),
    modes: SAFE,
};

/// No typekin type takes part.
pub const PARTIAL_ORD: AsmCase = AsmCase {
    name: "partial_ord",
    source: include_str!("../asm_case_partial_ord.rs"),
    modes: &[Mode::DEFAULT],
};

/// No typekin type takes part.
pub const DATA: AsmCase = AsmCase {
    name: "data",
    source: include_str!("../asm_case_data.rs"),
    modes: &[Mode::DEFAULT],
};

/// The cases also compile as ordinary modules of the e2e test binary,
/// which uses the default facet. `main_source` sets the same constant
/// for the fixture so raw probes can use the corresponding panic path.
pub const WITH_FACET: bool = true;

/// Every case. The two entries of one source have no mode in common.
const CASES: [&AsmCase; 27] = [
    &MY_U32,
    &MY_U64_CONST,
    &MY_SEQUENCE,
    &MY_F64,
    &MY_F32,
    &MY_UNIT,
    &MY_I32,
    &DOMAIN_INT,
    &COMPILE_TIME,
    &WITHIN,
    &WITHIN_SAFE,
    &PACKED,
    &ERROR,
    &STEP,
    &STORAGE,
    &STORAGE_SAFE,
    &PATTERN_STORAGE,
    &FACET_INT,
    &FACET_KINDS,
    &FACET_OPS,
    &RESCALE,
    &SATURATING,
    &SATURATING_SAFE,
    &FLAG_OPS,
    &TEXT_SCAN,
    &PARTIAL_ORD,
    &DATA,
];

impl Mode {
    fn cases(self) -> impl Iterator<Item = &'static AsmCase> {
        return CASES.into_iter().filter(move |it| it.modes.contains(&self));
    }

    /// The features of `typekin`, as its dependency entry lists them.
    fn features(self) -> String {
        let features = [
            (self.facet, "facet_std"),
            (self.nightly, "nightly"),
        ];
        let enabled = features
            .into_iter()
            .filter_map(|(enabled, name)| enabled.then_some(name))
            .collect::<Vec<_>>();
        return format!("{enabled:?}");
    }

    fn source(
        self,
        case: &AsmCase,
    ) -> &str {
        // Parse once per source, not per build.
        static INLINE: LazyLock<HashMap<&str, String>> = LazyLock::new(|| {
            return CASES
                .into_iter()
                .filter(|case| case.modes.iter().any(|it| !it.facet))
                .map(|case| (case.name, inline_source(case)))
                .collect();
        });
        return match self.facet {
            true => case.source,
            false => &INLINE[case.name],
        };
    }
}

/// `case` with `without = external` on every type, inserted at the parsed
/// attribute's argument list (or in the existing `without = [...]` list).
/// Every other byte is copied verbatim: in particular, never rewrite a
/// probe, a literal or a comment.
fn inline_source(case: &AsmCase) -> String {
    let option = "without = external";
    let file = syn::parse_file(case.source).unwrap();
    let mut source = String::with_capacity(case.source.len());
    let mut start = 0;
    for item in file.items {
        let attrs = match item {
            syn::Item::Struct(it) => it.attrs,
            syn::Item::Enum(it) => it.attrs,
            _ => continue,
        };
        for attr in attrs {
            let path = attr.path();
            if path.segments.len() != 2 || path.segments[0].ident != "typekin" {
                continue;
            }
            match attr.meta {
                syn::Meta::Path(path) => {
                    let at = path.segments[1].ident.span().byte_range().end;
                    source.push_str(&case.source[start..at]);
                    write!(source, "({option})").unwrap();
                    start = at;
                }
                syn::Meta::List(list) => {
                    let mut open = list.delimiter.span().open();
                    let mut insert = option;
                    let mut args = list.tokens.into_iter();
                    if args.any(|it| {
                        matches!(it, TokenTree::Ident(id) if id == "without")
                    }) {
                        let Some(TokenTree::Group(flags)) = args.nth(1)
                        else {
                            panic!("{}: write `without` as a list", case.name);
                        };
                        open = flags.span_open();
                        insert = "external";
                    }
                    let at = open.byte_range().end;
                    source.push_str(&case.source[start..at]);
                    write!(source, "{insert}, ").unwrap();
                    start = at;
                }
                syn::Meta::NameValue(_) => unreachable!(),
            };
        }
    }
    assert_ne!(start, 0, "no typekin declarations in {}", case.name);
    source.push_str(&case.source[start..]);
    return source;
}

/// The nightly modes of `my_u64_const`, `facet_ops` and `pattern_storage` need
/// the const-trait features, `step` the `Step` trait, `pattern_storage`
/// pattern types.
const HEADER: &str = "
#![feature(const_clone)]
#![feature(const_cmp)]
#![feature(const_convert)]
#![feature(const_destruct)]
#![feature(const_ops)]
#![feature(const_trait_impl)]
#![feature(const_unsigned_bigint_helpers)]
#![feature(derive_const)]
#![feature(pattern_types)]
#![feature(step_trait)]
";

/// The case of every probe.
static PROBES: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| {
    let mut result = HashMap::new();
    for case in CASES {
        for probe in probes(case.source) {
            if let Some(other) = result.insert(probe, case.name)
                && other != case.name
            {
                panic!(
                    "probe `{probe}` is declared by `{other}` and `{}`",
                    case.name
                );
            }
        }
    }
    return result;
});

/// The `#[unsafe(no_mangle)]` functions of `source`.
fn probes(source: &str) -> Vec<&str> {
    let mut result = Vec::new();
    let mut exported = false;
    for line in source.lines().map(str::trim) {
        if line == "#[unsafe(no_mangle)]" {
            exported = true;
        }
        else if exported && let Some((_, rest)) = line.split_once("fn ") {
            let end = rest
                .find(|it: char| !(it.is_ascii_alphanumeric() || it == '_'))
                .unwrap_or(rest.len());
            result.push(&rest[..end]);
            exported = false;
        }
    }
    return result;
}

/// The case `symbol` (canonical) belongs to: one of its probes, or an item
/// of its module.
fn owner(symbol: &str) -> Option<&'static str> {
    if let Some(case) = PROBES.get(symbol) {
        return Some(case);
    }
    return CASES
        .iter()
        .map(|it| it.name)
        .find(|it| symbol.contains(&format!("crate::{it}::")));
}

type Builds = HashMap<
    (Mode, Option<&'static str>, OptLevel, Option<&'static str>),
    Arc<OnceLock<Arc<Build>>>,
>;

/// Each mode's build holding `case`. The first caller builds it;
/// concurrent callers wait. Only `outlines` requires a case on its own.
pub fn builds(
    case: &'static AsmCase,
    target: Option<&'static str>,
    opt_level: OptLevel,
) -> impl Iterator<Item = Arc<Build>> {
    return case
        .modes
        .iter()
        .map(move |mode| build(*mode, case, target, opt_level));
}

fn build(
    mode: Mode,
    case: &'static AsmCase,
    target: Option<&'static str>,
    opt_level: OptLevel,
) -> Arc<Build> {
    static BUILDS: LazyLock<Mutex<Builds>> = LazyLock::new(Default::default);

    let alone = outlines(target, opt_level).then_some(case.name);
    let cell = Arc::clone(
        BUILDS
            .lock()
            .unwrap()
            .entry((mode, target, opt_level, alone))
            .or_default(),
    );
    let build = cell.get_or_init(|| {
        let mut name = crate_name(mode, target, opt_level);
        let build = match alone {
            Some(it) => {
                write!(name, "_{it}").unwrap();
                Build::new(&name, mode, &[case], target, opt_level)
            }
            None => {
                let cases = mode.cases().collect::<Vec<_>>();
                Build::new(&name, mode, &cases, target, opt_level)
            }
        };
        return Arc::new(build);
    });
    return Arc::clone(build);
}

/// LLVM's machine outliner runs by default for AArch64 at opt-level z: it
/// moves instruction sequences that repeat anywhere in the crate into
/// shared functions, so other cases would change a case's code. Probes with
/// different IR can still compile to the same instructions, so distinct
/// bodies do not prevent it.
fn outlines(
    target: Option<&str>,
    opt_level: OptLevel,
) -> bool {
    return opt_level == OptLevel::Oz
        && target.is_some_and(|it| it.starts_with("aarch64"));
}

/// The batched crate of `target` (the host when `None`) at `opt_level`; a
/// crate holding one case alone appends `_<case>`.
fn crate_name(
    mode: Mode,
    target: Option<&str>,
    opt_level: OptLevel,
) -> String {
    let suffixes = [
        (!mode.facet, "_inline"),
        (mode.vouches, "_unsafe"),
        (mode.nightly, "_nightly"),
    ];
    let mut name = format!(
        "asm_{}_o{}",
        target.unwrap_or("host").replace('-', "_"),
        opt_level.cargo_value()
    );
    for (enabled, suffix) in suffixes {
        if enabled {
            name.push_str(suffix);
        }
    }
    return name;
}

/// What `compare_layouts` found for one target and opt-level.
pub struct LayoutComparison {
    /// The target and opt-level.
    pub label: String,
    /// Whether `outlines` holds, so `build` compiles each case alone and
    /// differences are expected.
    pub outlines: bool,
    /// The probes of all cases.
    pub declared: usize,
    /// The probes present in both builds; a linked binary drops the probes
    /// nothing calls.
    pub compared: usize,
    /// Per probe whose normalized instructions differ, or that only one
    /// build has: its name and the line diff, batched against alone.
    pub differences: Vec<(&'static str, String)>,
}

/// Builds every case for `target` (the host when `None`) at `opt_level`
/// twice, batched in one crate and each case in a crate of its own, and
/// compares the normalized instructions of every probe across the two.
/// Batching (ADR 0040) rests on them agreeing wherever `outlines` does not
/// hold; `xscript/asm_layout.py` runs this for every target and level.
#[must_use]
pub fn compare_layouts(
    target: Option<&str>,
    opt_level: OptLevel,
) -> [LayoutComparison; MODES.len()] {
    return MODES.map(|mode| compare_mode(mode, target, opt_level));
}

fn compare_mode(
    mode: Mode,
    target: Option<&str>,
    opt_level: OptLevel,
) -> LayoutComparison {
    let name = crate_name(mode, target, opt_level);
    let cases = mode.cases().collect::<Vec<_>>();
    let batched = Build::new(&name, mode, &cases, target, opt_level);
    // The crates of single cases share one target directory, so the
    // dependencies build once.
    let alone_root = fixture_root().join(format!("{name}_alone"));
    let mut result = LayoutComparison {
        label: batched.label.clone(),
        outlines: outlines(target, opt_level),
        declared: 0,
        compared: 0,
        differences: Vec::new(),
    };
    for case in cases {
        let alone = Build::new_in(
            &format!("{name}_{}", case.name),
            &alone_root.join(case.name),
            &alone_root.join("target"),
            mode,
            &[case],
            target,
            opt_level,
        );
        for probe in probes(case.source) {
            result.declared += 1;
            let present = (
                batched.symbols.contains_key(probe),
                alone.symbols.contains_key(probe),
            );
            let difference = match present {
                (false, false) => continue,
                (true, false) => "only in the batched build\n".to_owned(),
                (false, true) => "only in the build of its case\n".to_owned(),
                (true, true) => {
                    result.compared += 1;
                    let lhs = batched.disassembly(probe).lines;
                    let rhs = alone.disassembly(probe).lines;
                    if lhs == rhs {
                        continue;
                    }
                    let mut diff = String::new();
                    write_line_diff(&mut diff, &lhs, &rhs);
                    diff
                }
            };
            result.differences.push((probe, difference));
        }
    }
    return result;
}

/// Each of `probes`, which `case` declares, has at most as many instructions
/// in a build with `unsafe` as in the build of `safe`, the same source, that
/// differs only in that feature.
pub fn assert_unsafe_not_longer(
    case: &'static AsmCase,
    safe: &'static AsmCase,
    opt_level: OptLevel,
    probes: &[&str],
) {
    for mode in case.modes {
        let safe_mode = Mode {
            vouches: false,
            ..*mode
        };
        let actual = build(*mode, case, None, opt_level);
        let reference = build(safe_mode, safe, None, opt_level);
        for (build, case) in [
            (&actual, case),
            (&reference, safe),
        ] {
            build.run(case);
            build.assert_isolated(case, &[]);
        }
        let longer = probes
            .iter()
            .filter_map(|probe| {
                let actual = actual.disassembly(probe).lines;
                let reference = reference.disassembly(probe).lines;
                return (actual.len() > reference.len()).then(|| {
                    let mut diff = format!("`{probe}`, safe (-):\n");
                    write_line_diff(&mut diff, &reference, &actual);
                    return diff;
                });
            })
            .collect::<Vec<_>>();
        assert!(
            longer.is_empty(),
            "case `{}` ({actual}), longer than without `unsafe`:\n\n{}",
            case.name,
            longer.join("\n")
        );
    }
}

/// One build of a fixture crate: its function symbols and disassembly.
pub struct Build {
    /// The target and opt-level, for messages.
    label: String,
    /// Paths of the crate's own items start with it.
    crate_name: String,
    /// The linked host executable or the cross-target object.
    binary: PathBuf,
    /// The `(section, address)` of every function symbol.
    symbols: HashMap<String, (String, u64)>,
    /// Every function symbol at a `(section, address)`.
    aliases: HashMap<(String, u64), Vec<String>>,
    /// The size of the function at a `(section, address)`: alignment
    /// padding and the next function's data lie past it.
    sizes: HashMap<(String, u64), u64>,
    /// The `(address, line)` instructions of the function at a
    /// `(section, address)`, each followed by its relocations.
    functions: HashMap<(String, u64), Vec<(u64, String)>>,
    /// The data of an object; `None` for a linked binary.
    data: Option<ObjectData>,
}

impl fmt::Display for Build {
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return f.write_str(&self.label);
    }
}

impl Build {
    /// Writes the crate `name` holding `cases` under [`fixture_root`] and
    /// builds it for `target` (the host when `None`) at `opt_level`. A cross
    /// target is compiled to one relocatable object and never linked, so it
    /// needs no cross linker or target C library.
    fn new(
        name: &str,
        mode: Mode,
        cases: &[&AsmCase],
        target: Option<&str>,
        opt_level: OptLevel,
    ) -> Self {
        let root = fixture_root();
        let directory = root.join(name);
        // The mode-specific binaries have distinct names, but Cargo can
        // reuse the macro and proof crates across modes at this level. Not
        // across `TYPEKIN_UNSAFE`: every change of it builds the macro again.
        let shared = Mode {
            vouches: mode.vouches,
            ..Mode::DEFAULT
        };
        let target_dir = root
            .join(crate_name(shared, target, opt_level))
            .join("target");
        return Self::new_in(
            name,
            &directory,
            &target_dir,
            mode,
            cases,
            target,
            opt_level,
        );
    }

    /// `new`, with the crate written to `directory` and cargo's output in
    /// `target_dir`, which several crates can share.
    fn new_in(
        name: &str,
        directory: &Path,
        target_dir: &Path,
        mode: Mode,
        cases: &[&AsmCase],
        target: Option<&str>,
        opt_level: OptLevel,
    ) -> Self {
        write_if_changed(
            &directory.join("Cargo.toml"),
            &manifest(name, mode, opt_level),
        );
        write_if_changed(
            &directory.join("src").join("main.rs"),
            &main_source(mode, cases),
        );
        seed_lock(directory);

        let mut command = fixture_cargo();
        if mode.vouches {
            for &(name, value) in ALWAYS_UNSAFE {
                command.env(name, value.expect("the variable has a value"));
            }
        }
        command
            .arg(nightly_toolchain())
            .arg(if target.is_some() { "rustc" } else { "build" })
            .args([
                "--offline",
                "--quiet",
                "--release",
                "--manifest-path",
            ])
            .arg(directory.join("Cargo.toml"))
            .arg("--target-dir")
            .arg(target_dir);
        let binary = match target {
            None => target_dir.join("release").join(name),
            Some(target) => {
                // In the target directory, so it goes when Cargo's own output
                // does: Cargo does not know this file.
                let object = target_dir.join(format!("{name}.o"));
                command
                    .arg("--target")
                    .arg(target)
                    .arg("--")
                    .arg(format!("--emit=obj={}", object.display()))
                    // One `.text` section: merged functions keep sharing an
                    // address, as they do in a linked binary.
                    .arg("-Zfunction-sections=no")
                    // Cargo still requests a link; skip it.
                    .arg(concat!(
                        "-Clinker=",
                        env!("CARGO_MANIFEST_DIR"),
                        "/src/ztests/e2e/machinery/skip_link.sh",
                    ));
                object
            }
        };
        exe("build_asm_fixture", command);

        let label = format!(
            "{} at opt-level {}, features {}{}",
            target.unwrap_or("host"),
            opt_level.cargo_value(),
            mode.features(),
            if mode.vouches { ", always unsafe" } else { "" },
        );
        return Self::read(label, name, binary);
    }

    /// Reads the function symbols and disassembly of `binary`, a linked
    /// executable or a relocatable `.o` object of the crate `crate_name`.
    #[must_use]
    pub fn read(
        label: String,
        crate_name: &str,
        binary: PathBuf,
    ) -> Self {
        let mut symbols = HashMap::new();
        let mut aliases: HashMap<_, Vec<_>> = HashMap::new();
        let mut sizes = HashMap::new();
        for (name, key, size) in function_symbols(&binary) {
            aliases.entry(key.clone()).or_default().push(name.clone());
            sizes.insert(key.clone(), size);
            symbols.insert(name, key);
        }
        let functions = functions(&disassemble(&binary));
        let data = is_object(&binary).then(|| ObjectData::read(&binary));
        return Self {
            label,
            crate_name: crate_name.to_owned(),
            binary,
            symbols,
            aliases,
            sizes,
            functions,
            data,
        };
    }

    /// Runs `case`'s `main`, which checks that its probes compute the same
    /// results.
    pub fn run(
        &self,
        case: &AsmCase,
    ) {
        let mut command = Command::new(&self.binary);
        command.arg(case.name);
        exe("run_asm_case", command);
    }

    /// The normalized instructions of the function `symbol`; an alias reads
    /// the function at its address.
    #[must_use]
    pub fn disassembly(
        &self,
        symbol: &str,
    ) -> Disassembly {
        let key = self.symbols.get(symbol).unwrap_or_else(|| {
            panic!("missing symbol `{symbol}` in {self}");
        });
        // A size of zero leaves the function to the next symbol.
        let end = match self.sizes[key] {
            0 => u64::MAX,
            size => key.1 + size,
        };
        let lines = self
            .functions
            .get(key)
            .map(|it| {
                return it
                    .iter()
                    .filter(|(address, _)| *address < end)
                    .map(|(_, line)| line.as_str())
                    .collect::<Vec<_>>();
            })
            .filter(|it| !it.is_empty())
            .unwrap_or_else(|| {
                panic!("no instructions for `{symbol}` in {self}")
            });
        return normalize(
            &lines,
            &self.aliases[key],
            &self.crate_name,
            self.data.as_ref(),
        );
    }

    /// Panics unless `operations` name probes of `case` and no probe of
    /// `case` shares code with another case: an alias at its address, or a
    /// reference to another case's code.
    pub fn assert_isolated(
        &self,
        case: &AsmCase,
        operations: &[Operation],
    ) {
        let mut violations = operations
            .iter()
            .flat_map(|it| {
                [
                    it.raw,
                    it.wrapped,
                ]
            })
            .filter(|it| owner(it) != Some(case.name))
            .map(|it| format!("`{it}` is not a probe of this case"))
            .collect::<Vec<_>>();
        for probe in probes(case.source) {
            // A linked binary drops the probes nothing calls.
            let Some(key) = self.symbols.get(probe)
            else {
                continue;
            };
            for alias in &self.aliases[key] {
                let alias = canonical(alias, &self.crate_name);
                if let Some(other) = owner(&alias).filter(|it| *it != case.name)
                {
                    violations.push(format!(
                        "`{probe}` shares its address with `{alias}` of `{other}`"
                    ));
                }
            }
            for reference in self.disassembly(probe).references {
                if let Some(other) =
                    owner(&reference).filter(|it| *it != case.name)
                {
                    violations.push(format!(
                        "`{probe}` refers to `{reference}` of `{other}`"
                    ));
                }
            }
        }
        assert!(
            violations.is_empty(),
            "case `{}` ({self}) shares code with other cases; give each case \
             its own types and probe bodies:\n{}",
            case.name,
            violations.join("\n")
        );
    }
}

fn manifest(
    name: &str,
    mode: Mode,
    opt_level: OptLevel,
) -> String {
    let typekin = typekin_crate();
    let features = mode.features();
    let level = match opt_level {
        OptLevel::Os | OptLevel::Oz => {
            format!("\"{}\"", opt_level.cargo_value())
        }
        _ => opt_level.cargo_value().to_owned(),
    };
    return format!(
        r#"[package]
name = "{name}"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
typekin = {{ path = "{}", default-features = false, features = {features} }}

[profile.release]
opt-level = {level}
codegen-units = 1
debug = false
incremental = false
lto = false
overflow-checks = false
panic = "abort"
"#,
        typekin.display(),
    );
}

/// One module per case, and a `main` running the case its first argument
/// names.
fn main_source(
    mode: Mode,
    cases: &[&AsmCase],
) -> String {
    let mut result = String::from(HEADER);
    writeln!(result, "pub const WITH_FACET: bool = {};", mode.facet).unwrap();
    for case in cases {
        let source = mode.source(case);
        write!(result, "\nmod {} {{\n{source}}}\n", case.name).unwrap();
    }
    result.push_str(
        "
fn main() {
    let case = std::env::args().nth(1).unwrap_or_default();
    match case.as_str() {
",
    );
    for case in cases {
        writeln!(result, "        \"{0}\" => {0}::main(),", case.name).unwrap();
    }
    result.push_str(
        "        _ => panic!(\"unknown case `{case}`\"),
    }
}
",
    );
    return result;
}

/// Cross-target objects need LLVM's tools: the host's GNU binutils read only
/// the host architecture.
fn is_object(binary: &Path) -> bool {
    return binary.extension().is_some_and(|it| it == "o");
}

/// `name` itself when it is on `PATH`, otherwise the copy that rustup's
/// `llvm-tools` component installs in the nightly sysroot (not on `PATH`).
/// A tool found in neither place keeps its bare name, so running it fails.
fn llvm_tool(name: &str) -> PathBuf {
    let on_path = std::env::var_os("PATH").is_some_and(|path| {
        return std::env::split_paths(&path).any(|it| it.join(name).is_file());
    });
    if on_path {
        return PathBuf::from(name);
    }
    let installed = LLVM_TOOLS.join(name);
    if installed.is_file() {
        return installed;
    }
    return PathBuf::from(name);
}

/// `<sysroot>/lib/rustlib/<host>/bin` of the nightly toolchain.
static LLVM_TOOLS: LazyLock<PathBuf> = LazyLock::new(|| {
    let mut sysroot = Command::new("rustc");
    sysroot.arg(nightly_toolchain()).args([
        "--print",
        "sysroot",
    ]);
    let mut version = Command::new("rustc");
    version.arg(nightly_toolchain()).arg("-vV");
    let version = exe("rustc_version", version);
    let host = version
        .lines()
        .find_map(|it| it.strip_prefix("host: "))
        .expect("rustc -vV names the host");
    let sysroot = exe("rustc_sysroot", sysroot);
    let sysroot = sysroot.lines().next().expect("rustc prints its sysroot");
    return PathBuf::from(sysroot)
        .join("lib")
        .join("rustlib")
        .join(host)
        .join("bin");
});

/// `(name, (section, address), size)` of every function symbol, from the
/// SysV listing `name|value|class|type|size|line|section`.
fn function_symbols(binary: &Path) -> Vec<(String, (String, u64), u64)> {
    let mut command = match is_object(binary) {
        true => Command::new(llvm_tool("llvm-nm")),
        false => Command::new("nm"),
    };
    command
        .args([
            "--demangle",
            "--defined-only",
            "--format=sysv",
        ])
        .arg(binary);
    return exe("read_symbols", command)
        .lines()
        .filter_map(|line| {
            let fields = line.split('|').map(str::trim).collect::<Vec<_>>();
            let [
                name,
                value,
                _,
                "FUNC",
                size,
                _,
                section,
            ] = fields[..]
            else {
                return None;
            };
            let address = u64::from_str_radix(value, 16).ok()?;
            let size = u64::from_str_radix(size, 16).ok()?;
            return Some((
                name.to_owned(),
                (section.to_owned(), address),
                size,
            ));
        })
        .collect();
}

fn disassemble(binary: &Path) -> String {
    let mut command = match is_object(binary) {
        true => Command::new(llvm_tool("llvm-objdump")),
        false => Command::new("objdump"),
    };
    command.args([
        "--disassemble",
        "--demangle",
        "--no-show-raw-insn",
    ]);
    if is_object(binary) {
        command.arg("--reloc");
    }
    command.arg(binary);
    return exe("disassemble", command);
}

/// The `(address, line)`s of every function in `disassembly`, by
/// `(section, address)`: both tools stop a function at the next symbol.
fn functions(disassembly: &str) -> HashMap<(String, u64), Vec<(u64, String)>> {
    let mut result: HashMap<_, Vec<_>> = HashMap::new();
    let mut section = "";
    let mut current = None;
    for line in disassembly.lines() {
        if let Some(it) = line.strip_prefix("Disassembly of section ") {
            section = it.trim_end_matches(':');
            current = None;
        }
        else if let Some((address, rest)) = line.split_once(" <")
            && rest.ends_with(">:")
            && let Ok(address) = u64::from_str_radix(address, 16)
        {
            let key = (section.to_owned(), address);
            result.entry(key.clone()).or_default();
            current = Some(key);
        }
        else if let Some(key) = &current
            && let Some((offset, text)) = line.trim_start().split_once(':')
            && let Ok(address) = u64::from_str_radix(offset, 16)
            && !text.trim().is_empty()
        {
            let line = (address, text.trim().to_owned());
            result.get_mut(key).unwrap().push(line);
        }
    }
    return result;
}

/// The section prefix of pooled constants; their size in bytes follows it.
const POOL: &str = ".rodata.cst";

/// Where the data of a relocatable object is, and its pooled constants.
struct ObjectData {
    /// The `(section, offset)` of every local label (`.LCPI3_0`).
    labels: HashMap<String, (String, i64)>,
    /// The bytes of every section of pooled constants (`.rodata.cst16`).
    pools: HashMap<String, Vec<u8>>,
}

impl ObjectData {
    fn read(binary: &Path) -> Self {
        let mut command = Command::new(llvm_tool("llvm-objdump"));
        command
            .args([
                "--syms",
                "--full-contents",
            ])
            .arg(binary);
        let mut labels = HashMap::new();
        let mut pools: HashMap<String, Vec<u8>> = HashMap::new();
        let mut pool = None;
        for line in exe("read_data", command).lines() {
            if let Some(it) = line.strip_prefix("Contents of section ") {
                let section = it.trim_end_matches(':');
                pool = section
                    .starts_with(POOL)
                    .then(|| pools.entry(section.to_owned()).or_default());
            }
            else if let Some(pool) = &mut pool {
                // ` 0010 00000000 0000e03f  .......?`
                let Some((_, rest)) = line.trim_start().split_once(' ')
                else {
                    continue;
                };
                let words = rest.split_once("  ").map_or(rest, |it| it.0);
                let digits = words.replace(' ', "");
                pool.extend((0..digits.len()).step_by(2).map(|it| {
                    return u8::from_str_radix(&digits[it..it + 2], 16)
                        .expect("a dump of bytes");
                }));
            }
            // `00000010 l     O .rodata.cst8	00000008 .LCPI3_0`
            else if let Some((head, tail)) = line.split_once('\t')
                && let Some(name) = tail.split_whitespace().next_back()
                && name.starts_with(".L")
                && let Some((address, rest)) = head.split_once(' ')
                && let Ok(address) = i64::from_str_radix(address, 16)
                && let Some(section) = rest.split_whitespace().next_back()
            {
                labels.insert(name.to_owned(), (section.to_owned(), address));
            }
        }
        return Self { labels, pools };
    }

    /// What `addend` bytes past `symbol`, a section or a local label, is. A
    /// pooled constant is its bytes, because each function has its own copy
    /// until the linker merges them. Anything else is its place.
    fn target(
        &self,
        symbol: &str,
        addend: i64,
    ) -> String {
        let (section, start) = match self.labels.get(symbol) {
            Some((section, start)) => (section.as_str(), *start),
            None => (symbol, 0),
        };
        let offset = start + addend;
        let size = section
            .strip_prefix(POOL)
            .and_then(|it| it.parse::<usize>().ok());
        let Some(size) = size
        else {
            return format!("{section}+{offset:#x}");
        };
        let offset = usize::try_from(offset).expect("an offset in its pool");
        let (index, inner) = (offset / size, offset % size);
        let bytes = &self.pools[section][index * size..][..size];
        return format!("{bytes:02x?}+{inner}");
    }
}

/// `-0x4` of `symbol-0x4`, or 0.
fn parse_offset(text: &str) -> i64 {
    let (negative, digits) = match text.strip_prefix('-') {
        Some(it) => (true, it),
        None => (false, text.trim_start_matches('+')),
    };
    let value = digits
        .strip_prefix("0x")
        .and_then(|it| i64::from_str_radix(it, 16).ok())
        .unwrap_or(0);
    return if negative { -value } else { value };
}

/// `0x14` of `movl 0x14(%ebx), %eax`: i686 keeps an addend in the
/// instruction, and does not print a zero.
fn displacement(instruction: &str) -> i64 {
    let Some((before, _)) = instruction.split_once('(')
    else {
        return 0;
    };
    let start = before
        .rfind(|it: char| it.is_whitespace() || it == ',')
        .map_or(0, |it| it + 1);
    return parse_offset(&before[start..]);
}

/// One function's instructions, comparable across builds.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct Disassembly {
    /// One line per instruction, its relocations appended. Addresses inside
    /// the function are relative to its start; other symbols lose the crate
    /// name and crate-wide numbering; trailing alignment padding is dropped.
    pub lines: Vec<String>,
    /// What the instructions refer to outside the function, so the same
    /// instructions referring to different code or data still differ: the
    /// addresses in a linked binary, `ObjectData::target` in an object.
    pub targets: Vec<String>,
    /// The symbols the instructions refer to outside the function.
    pub references: Vec<String>,
}

fn normalize(
    raw: &[&str],
    own: &[String],
    crate_name: &str,
    object: Option<&ObjectData>,
) -> Disassembly {
    let mut result = Disassembly::default();
    let mut lines = raw.iter().copied().peekable();
    while let Some(instruction) = lines.next() {
        let mut relocations = Vec::new();
        while let Some(it) = lines.next_if(|it| it.starts_with("R_")) {
            let (kind, target) =
                it.split_once(char::is_whitespace).unwrap_or((it, ""));
            let (symbol, addend) = split_addend(target.trim());
            if let Some(object) = object
                && symbol.starts_with('.')
            {
                let offset = match kind {
                    "R_386_GOTOFF" => displacement(instruction),
                    _ => parse_offset(addend),
                };
                result.targets.push(object.target(symbol, offset));
            }
            let symbol = canonical(symbol, crate_name);
            // A section's addend places the item among the others, which
            // `targets` compares.
            let addend = if symbol.starts_with('.') { "" } else { addend };
            relocations.push(format!("{kind} {symbol}{addend}"));
            result.references.push(symbol);
        }
        let mut line = operands(
            instruction,
            own,
            crate_name,
            object.is_none(),
            !relocations.is_empty(),
            &mut result,
        );
        for it in relocations {
            write!(line, " ; {it}").unwrap();
        }
        result.lines.push(line);
    }
    while result.lines.last().is_some_and(|it| is_padding(it)) {
        result.lines.pop();
    }
    return result;
}

/// Alignment after the last instruction depends on what follows the
/// function, not on the function.
fn is_padding(line: &str) -> bool {
    return line == "int3"
        || line.split(' ').any(|token| token.starts_with("nop"));
}

/// Rewrites every address annotated with a symbol: `<self+0x10>` inside the
/// function, `<symbol>` for another function, and `<address>` inside other
/// code or data of a linked binary. A relocated field holds a placeholder
/// until linking, `<reloc>`, and on targets that keep the addend in the
/// instruction its numbers place the target among the crate's items:
/// `0x?`.
fn operands(
    instruction: &str,
    own: &[String],
    crate_name: &str,
    linked: bool,
    relocated: bool,
    result: &mut Disassembly,
) -> String {
    let collapsed = without_rip_displacement(
        &instruction.split_whitespace().collect::<Vec<_>>().join(" "),
    );
    let mut line = String::with_capacity(collapsed.len());
    let mut rest = collapsed.as_str();
    while let Some(open) = rest.find(" <")
        && let Some(length) = annotation_length(&rest[open + 1..])
    {
        let end = open + 1 + length;
        let before = &rest[..open];
        let start = before.rfind(' ').map_or(0, |it| it + 1);
        let digits = before[start..].trim_start_matches("0x");
        let Ok(address) = u64::from_str_radix(digits, 16)
        else {
            line.push_str(&rest[..end]);
            rest = &rest[end..];
            continue;
        };
        let (symbol, offset) = split_offset(&rest[open + 2..end - 1]);
        line.push_str(&before[..start]);
        if relocated {
            line.push_str("<reloc>");
        }
        else if own.iter().any(|it| it == symbol) {
            write!(line, "<self{offset}>").unwrap();
        }
        else if linked && !offset.is_empty() {
            result.targets.push(format!("{address:#x}"));
            line.push_str("<address>");
        }
        else {
            let symbol = canonical(symbol, crate_name);
            if linked {
                result.targets.push(format!("{address:#x}"));
            }
            write!(line, "<{symbol}{offset}>").unwrap();
            result.references.push(symbol);
        }
        rest = &rest[end..];
    }
    line.push_str(rest);
    if relocated {
        // A zero displacement is not printed: `0x14(%ebx)` and `(%ebx)` are
        // the same placeholder.
        line = without_numbers(&line).replace("0x?(", "(");
    }
    return line;
}

/// `line` with every `0x…` number replaced by `0x?`.
fn without_numbers(line: &str) -> String {
    let mut result = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(start) = rest.find("0x") {
        result.push_str(&rest[..start + 2]);
        let tail = &rest[start + 2..];
        let digits = tail
            .find(|it: char| !it.is_ascii_hexdigit())
            .unwrap_or(tail.len());
        result.push_str(if digits == 0 { "" } else { "?" });
        rest = &tail[digits..];
    }
    result.push_str(rest);
    return result;
}

/// The length of the `<…>` annotation `text` starts with; symbols nest
/// angle brackets, and `->` closes none.
fn annotation_length(text: &str) -> Option<usize> {
    let mut depth = 0usize;
    let mut previous = ' ';
    for (index, it) in text.char_indices() {
        match it {
            '<' => depth += 1,
            '>' if previous != '-' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(index + 1);
                }
            }
            _ => {}
        }
        previous = it;
    }
    return None;
}

/// `("symbol", "+0x10")` from `symbol+0x10`.
fn split_offset(annotation: &str) -> (&str, &str) {
    return match annotation.rfind("+0x") {
        Some(index)
            if annotation[index + 3..]
                .chars()
                .all(|it| it.is_ascii_hexdigit()) =>
        {
            (&annotation[..index], &annotation[index..])
        }
        _ => (annotation, ""),
    };
}

/// `("symbol", "-0x4")` from the relocation target `symbol-0x4`.
fn split_addend(target: &str) -> (&str, &str) {
    let index = target
        .rfind("+0x")
        .into_iter()
        .chain(target.rfind("-0x"))
        .max();
    return match index {
        Some(index)
            if target[index + 3..].chars().all(|it| it.is_ascii_hexdigit()) =>
        {
            (&target[..index], &target[index..])
        }
        _ => (target, ""),
    };
}

/// `symbol` without what depends on the crate it was built in: the crate
/// name, and the crate-wide numbering of anonymous constants
/// (`anon.<hash>.<n>`) and local labels (`.LCPI3_0`).
fn canonical(
    symbol: &str,
    crate_name: &str,
) -> String {
    let prefix = format!("{crate_name}::");
    let mut result = String::with_capacity(symbol.len());
    let mut rest = symbol;
    while let Some(start) = rest.find(&prefix) {
        let segment = !rest[..start]
            .ends_with(|it: char| it.is_ascii_alphanumeric() || it == '_');
        result.push_str(&rest[..start]);
        result.push_str(if segment { "crate::" } else { &prefix });
        rest = &rest[start + prefix.len()..];
    }
    result.push_str(rest);

    let symbol = std::mem::take(&mut result);
    let mut rest = symbol.as_str();
    while let Some(start) = rest.find("anon.") {
        result.push_str(&rest[..start + 4]);
        let tail = &rest[start + 5..];
        let numbering = tail
            .find(|it: char| !(it.is_ascii_alphanumeric() || it == '.'))
            .unwrap_or(tail.len());
        rest = &tail[numbering..];
    }
    result.push_str(rest);
    if result.starts_with(".L") {
        let end = result
            .trim_end_matches(|it: char| it.is_ascii_digit() || it == '_')
            .len();
        result.truncate(end);
    }
    return result;
}

/// `-0x107e3(%rip) # 5240 <…>` depends on where the instruction is; the
/// disassembler's comment already names the absolute target, so the
/// displacement is dropped.
#[must_use]
fn without_rip_displacement(instruction: &str) -> String {
    if !instruction.contains("(%rip)") || !instruction.contains('#') {
        return instruction.to_owned();
    }
    return instruction
        .split(' ')
        .map(|token| {
            let Some(index) = token.find("(%rip)")
            else {
                return token.to_owned();
            };
            let displacement = &token[..index];
            let start = displacement
                .rfind(|it: char| {
                    !(it.is_ascii_hexdigit() || it == 'x' || it == '-')
                })
                .map_or(0, |it| it + 1);
            return format!("{}{}", &token[..start], &token[index..]);
        })
        .collect::<Vec<_>>()
        .join(" ");
}

/// `operation`'s two sides, line by line.
#[must_use]
pub fn text_diff(
    operation: &Operation,
    raw: &Disassembly,
    wrapped: &Disassembly,
) -> String {
    let mut result = String::new();
    writeln!(
        result,
        "[OP_DIFF::{}] {} != {}",
        operation.name, operation.raw, operation.wrapped
    )
    .unwrap();
    writeln!(result, "--- {}", operation.raw).unwrap();
    writeln!(result, "+++ {}", operation.wrapped).unwrap();

    write_line_diff(&mut result, &raw.lines, &wrapped.lines);
    if raw.targets != wrapped.targets {
        writeln!(result, "- targets {:?}", raw.targets).unwrap();
        writeln!(result, "+ targets {:?}", wrapped.targets).unwrap();
    }

    return result;
}

/// `lhs` against `rhs`, line by line: `  ` both, `- ` only `lhs`, `+ ` only
/// `rhs`.
fn write_line_diff(
    result: &mut String,
    lhs: &[String],
    rhs: &[String],
) {
    for index in 0..lhs.len().max(rhs.len()) {
        match (lhs.get(index), rhs.get(index)) {
            (Some(lhs), Some(rhs)) if lhs == rhs => {
                writeln!(result, "  {lhs}").unwrap();
            }
            (Some(lhs), Some(rhs)) => {
                writeln!(result, "- {lhs}").unwrap();
                writeln!(result, "+ {rhs}").unwrap();
            }
            (Some(lhs), None) => writeln!(result, "- {lhs}").unwrap(),
            (None, Some(rhs)) => writeln!(result, "+ {rhs}").unwrap(),
            (None, None) => unreachable!(),
        }
    }
}

/// `operation`'s two sides, identical.
#[must_use]
pub fn assembly_match(
    operation: &Operation,
    assembly: &Disassembly,
) -> String {
    let mut result = String::new();
    writeln!(
        result,
        "operation `{}` matched: {} and {}",
        operation.name, operation.raw, operation.wrapped
    )
    .unwrap();
    for line in &assembly.lines {
        writeln!(result, "  {line}").unwrap();
    }
    return result;
}
