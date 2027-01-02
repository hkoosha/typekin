//! Consumer crates checked with `cargo check`, many cases per crate.
//!
//! Each case becomes `mod <case>` in one `src/lib.rs`, so one build checks
//! every case of a fixture. Cargo reports rustc's diagnostics as JSON
//! (`--message-format=json`), and each error is attributed by its primary
//! span: a span inside a macro of another crate counts at the macro's
//! outermost call site, where rustc's human-readable output reports it. A
//! case is rejected only by errors on lines of its own module in the
//! fixture package's `src/lib.rs`, each containing the expected text. Any
//! other error (outside every case, in another file of the fixture, in a
//! dependency, or without a span) fails every rejection of the fixture;
//! only rustc's closing summary ("aborting due to N previous errors") is
//! ignored. An error's text is its message followed by the labels of its
//! primary spans, as in rustc's short format.
//! Compile-pass and rejection cases never share a crate: rustc may skip
//! later checks (such as constant evaluation) once it has reported errors.
//! [`compile`] runs `cargo build` instead, for errors only monomorphization
//! reports, such as constants evaluated in generic code, [`miri`] runs the
//! cases' tests under Miri, which reports undefined behavior, and
//! [`test_asserted`] runs them with debug assertions and without overflow
//! checks, so every proof's `debug_assert!` sees wrapped results.
//!
//! Each fixture keeps its crate and target directory under [`fixture_root`],
//! so dependencies build once and later runs only re-check what changed:
//! `$TYPEKIN_FIXTURE_ROOT` when set and not empty (relative to the working
//! directory of the test process), so independent invocations need not share
//! one, else `target/typekin-fixtures/` of the workspace. A fixture crate
//! without a `Cargo.lock` starts from a copy of the workspace's, so offline
//! cargo resolves the versions the workspace pins and adjusts only what the
//! fixture's dependencies differ in. Files are written only when their
//! content changed, and atomically ([`write_if_changed`]): a concurrent test
//! process sees the old file or the new one. Nightly commands run the
//! toolchain `$TYPEKIN_NIGHTLY`, `nightly` when unset ([`nightly_toolchain`]).

use std::hash::{
    DefaultHasher,
    Hash,
    Hasher,
};
use std::ops::RangeInclusive;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::sync::LazyLock;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

use crate::{
    exe,
    render_command,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Toolchain {
    Stable,
    Nightly,
}

/// A consumer crate: everything shared by its cases.
pub struct Fixture {
    /// Package name and directory; unique per fixture.
    pub name: &'static str,
    pub toolchain: Toolchain,
    /// `--target`; the host when `None`.
    pub target: Option<&'static str>,
    /// Crate-level lines before the cases: `#![...]` and `extern crate`.
    /// [`NIGHTLY_GATES`] come on their own.
    pub header: &'static str,
    /// Features of `typekin`. They count for every typekin type of the build,
    /// those of `dependencies` included.
    pub features: &'static [&'static str],
    /// `[dependencies]` lines besides `typekin`.
    pub dependencies: &'static str,
}

/// The Rust features that a crate needs for what typekin's `nightly` feature
/// generates by default. A fixture with that feature gets them.
pub const NIGHTLY_GATES: &str = "#![feature(
    const_clone,
    const_cmp,
    const_convert,
    const_destruct,
    const_ops,
    const_trait_impl,
    const_unsigned_bigint_helpers,
    derive_const,
)]
";

/// A module of a fixture crate that must compile.
pub struct Case {
    /// The module name.
    pub name: &'static str,
    pub source: &'static str,
}

/// A module of a fixture crate that rustc must reject with `expected`.
pub struct Rejection {
    /// The module name.
    pub name: &'static str,
    /// Text of the error's first line.
    pub expected: &'static str,
    pub source: &'static str,
}

/// An error rustc reported while cargo built a fixture crate.
#[derive(Debug)]
struct Error {
    /// The line of the fixture package's `src/lib.rs` the error is reported
    /// at; `None` when it lies elsewhere or has no span.
    line: Option<usize>,
    /// The crate and position of the error's primary span, for reports.
    location: String,
    /// The message, then the labels of its primary spans.
    message: String,
}

/// The outcome of checking a fixture crate once.
pub struct Checked {
    fixture: &'static str,
    success: bool,
    command: String,
    /// rustc's rendered diagnostics, then cargo's standard error.
    stderr: String,
    /// `(case, lines of its module)`.
    cases: Vec<(&'static str, RangeInclusive<usize>)>,
    /// Every error of the build, in any file or crate.
    errors: Vec<Error>,
}

impl Checked {
    fn lines_of(
        &self,
        case: &str,
    ) -> &RangeInclusive<usize> {
        return self
            .cases
            .iter()
            .find(|(name, _)| *name == case)
            .map(|(_, lines)| lines)
            .unwrap_or_else(|| {
                panic!(
                    "case `{case}` is not part of fixture `{}`",
                    self.fixture
                )
            });
    }

    /// The case whose module holds `error`.
    fn case_of(
        &self,
        error: &Error,
    ) -> Option<&'static str> {
        let line = error.line?;
        return self
            .cases
            .iter()
            .find(|(_, lines)| lines.contains(&line))
            .map(|(name, _)| *name);
    }

    /// The errors reported at lines of `lines` in the fixture's
    /// `src/lib.rs`, each with its line.
    fn error_lines_in<'a>(
        &'a self,
        lines: &'a RangeInclusive<usize>,
    ) -> impl Iterator<Item = (usize, &'a Error)> {
        return self.errors.iter().filter_map(|it| {
            return it
                .line
                .filter(|line| lines.contains(line))
                .map(|line| (line, it));
        });
    }

    fn report(&self) -> String {
        let errors = self
            .errors
            .iter()
            .map(|it| {
                let case = self.case_of(it).unwrap_or("<outside cases>");
                return format!("  {case} ({}): {}", it.location, it.message);
            })
            .collect::<Vec<_>>()
            .join("\n");
        return format!(
            "fixture `{}`, command `{}`\nerrors:\n{errors}\nstderr:\n{}",
            self.fixture, self.command, self.stderr
        );
    }

    fn assert_no_error_outside_cases(&self) {
        let outside = self.errors.iter().any(|it| self.case_of(it).is_none());
        assert!(!outside, "error outside every case; {}", self.report());
    }
}

/// The directory holding fixture crates and their target directories:
/// `$TYPEKIN_FIXTURE_ROOT` when set and not empty, else
/// `target/typekin-fixtures/` of the workspace.
#[must_use]
pub fn fixture_root() -> PathBuf {
    if let Some(root) = std::env::var_os("TYPEKIN_FIXTURE_ROOT")
        && !root.is_empty()
    {
        return std::path::absolute(&root).unwrap_or_else(|error| {
            panic!("cannot resolve TYPEKIN_FIXTURE_ROOT {root:?}: {error}")
        });
    }
    return workspace().join("target").join("typekin-fixtures");
}

/// The `typekin` crate fixture crates depend on, as a downstream crate does.
#[must_use]
pub fn typekin_crate() -> PathBuf {
    return workspace().join("typekin");
}

fn workspace() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .expect("canonicalize the workspace root");
}

/// The `+<toolchain>` argument of nightly `cargo`, `rustc` and `rustup`
/// commands: `$TYPEKIN_NIGHTLY` when set, so a run can pin a dated nightly,
/// else `nightly`.
#[must_use]
pub fn nightly_toolchain() -> String {
    let toolchain = std::env::var("TYPEKIN_NIGHTLY")
        .unwrap_or_else(|_| String::from("nightly"));
    return format!("+{toolchain}");
}

/// Variables of a Cargo invocation: set to a value, or removed.
pub type Env<'a> = &'a [(&'a str, Option<&'a str>)];

/// Every typekin type of the build uses `unsafe`, without its overlay.
pub const ALWAYS_UNSAFE: Env =
    &[("TYPEKIN_TEST_FLAGS", Some("unsafe__always_required"))];

/// Strip caller flags: `-Zmacro-backtrace` moves a const panic's diagnostic
/// into `core`, and other flags could change the code under comparison. So
/// could `TYPEKIN_UNSAFE` and `TYPEKIN_TEST_FLAGS`, which overrule the types'
/// own overlays.
#[must_use]
pub fn fixture_cargo() -> Command {
    let mut command = Command::new("cargo");
    command
        .env_remove("RUSTFLAGS")
        .env_remove("CARGO_ENCODED_RUSTFLAGS")
        .env_remove("CARGO_BUILD_RUSTFLAGS")
        .env_remove("TYPEKIN_UNSAFE")
        .env_remove("TYPEKIN_TEST_FLAGS");
    return command;
}

/// Writes a crate depending on `typekin` with `features` and returns its
/// directory. Its `[workspace]` table keeps it out of the typekin workspace
/// it lies in.
#[must_use]
pub fn write_crate(
    name: &str,
    features: &[&str],
    dependencies: &str,
    source: &str,
) -> PathBuf {
    let directory = fixture_root().join(name);
    let features = features
        .iter()
        .map(|it| format!("{it:?}"))
        .collect::<Vec<_>>()
        .join(", ");
    let manifest = format!(
        r#"[package]
name = "{name}"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
typekin = {{ path = "{}", features = [{features}] }}
{dependencies}
"#,
        typekin_crate().display(),
    );
    write_if_changed(&directory.join("Cargo.toml"), &manifest);
    write_if_changed(&directory.join("src").join("lib.rs"), source);
    seed_lock(&directory);
    return directory;
}

/// Writes `content` to `path`, creating its directory, unless the file
/// already holds it: cargo then reuses its results. The content goes to a
/// temporary file in the same directory that is renamed over `path`, so a
/// reader, such as cargo in another test process, sees the old file or the
/// new one, never a part.
pub fn write_if_changed(
    path: &Path,
    content: &str,
) {
    static TEMPORARIES: AtomicUsize = AtomicUsize::new(0);

    if std::fs::read_to_string(path).is_ok_and(|it| it == content) {
        return;
    }
    let parent = path.parent().expect("a written file has a directory");
    std::fs::create_dir_all(parent).unwrap_or_else(|error| {
        panic!("cannot create {}: {error}", parent.display())
    });
    let name = path.file_name().expect("a written file has a name");
    let temporary = parent.join(format!(
        ".{}.{}.{}.tmp",
        name.display(),
        std::process::id(),
        TEMPORARIES.fetch_add(1, Ordering::Relaxed),
    ));
    std::fs::write(&temporary, content).unwrap_or_else(|error| {
        panic!("cannot write {}: {error}", temporary.display())
    });
    std::fs::rename(&temporary, path).unwrap_or_else(|error| {
        panic!(
            "cannot rename {} to {}: {error}",
            temporary.display(),
            path.display()
        )
    });
}

/// Gives the crate in `directory` a copy of the workspace's `Cargo.lock`
/// unless it has a lock file already; offline cargo then keeps the pinned
/// versions and adjusts only what the crate's dependencies differ in.
pub fn seed_lock(directory: &Path) {
    let lock = directory.join("Cargo.lock");
    if lock.exists() {
        return;
    }
    let pinned = workspace().join("Cargo.lock");
    let content = std::fs::read_to_string(&pinned).unwrap_or_else(|error| {
        panic!("cannot read {}: {error}", pinned.display())
    });
    write_if_changed(&lock, &content);
}

/// Checks one crate holding every case of `fixture`.
#[must_use]
pub fn check(
    fixture: &Fixture,
    cases: &[(&'static str, &'static str)],
) -> Checked {
    return check_with_env(fixture, cases, &[]);
}

/// Like [`check`], with variables set or removed on this Cargo invocation
/// only. In particular, changing a build switch must invalidate the same
/// target directory without changing the fixture's files.
#[must_use]
pub fn check_with_env(
    fixture: &Fixture,
    cases: &[(&'static str, &'static str)],
    env: Env,
) -> Checked {
    return run(fixture, cases, &["check"], env);
}

/// Builds one crate holding every case of `fixture`: unlike [`check`], this
/// instantiates generic code and evaluates the constants it uses.
#[must_use]
pub fn compile(
    fixture: &Fixture,
    cases: &[(&'static str, &'static str)],
) -> Checked {
    return run(fixture, cases, &["build"], &[]);
}

/// Miri builds its own standard library from the selected installation's
/// rust-src. Two installs of the same nightly can give `core` different
/// crate hashes without invalidating Cargo's cached fixture dependencies.
static MIRI_TARGET: LazyLock<String> = LazyLock::new(|| {
    let mut rustc = Command::new("rustc");
    rustc.arg(nightly_toolchain()).args([
        "--print",
        "sysroot",
    ]);
    let mut key = DefaultHasher::new();
    exe("rustc_sysroot", rustc).trim().hash(&mut key);
    std::env::var_os("MIRI_LIB_SRC").hash(&mut key);
    std::env::var_os("MIRI_SYSROOT").hash(&mut key);
    return format!("target/miri-{:016x}", key.finish());
});

/// Runs the tests of every case of `fixture` under Miri (nightly), in a
/// release build: no `debug_assert!` stands before what Miri checks. `env` as
/// in [`check_with_env`].
#[must_use]
pub fn miri(
    fixture: &Fixture,
    cases: &[(&'static str, &'static str)],
    env: Env,
) -> Checked {
    assert!(
        fixture.toolchain == Toolchain::Nightly,
        "Miri runs on nightly"
    );
    return run(
        fixture,
        cases,
        &[
            "miri",
            "test",
            "--release",
        ],
        env,
    );
}

/// Runs the tests of every case of `fixture` in a release build with debug
/// assertions on and overflow checks off: every `debug_assert!` runs, and
/// arithmetic wraps where a release build's does. `env` as in
/// [`check_with_env`].
#[must_use]
pub fn test_asserted(
    fixture: &Fixture,
    cases: &[(&'static str, &'static str)],
    env: Env,
) -> Checked {
    return run(
        fixture,
        cases,
        &[
            "test",
            "--release",
            "--config",
            "profile.release.debug-assertions=true",
            "--config",
            "profile.release.overflow-checks=false",
        ],
        env,
    );
}

/// Runs `cargo <subcommand>` on one crate holding every case of `fixture`.
fn run(
    fixture: &Fixture,
    cases: &[(&'static str, &'static str)],
    subcommand: &[&str],
    env: Env,
) -> Checked {
    let mut source = match fixture.features.contains(&"nightly") {
        true => String::from(NIGHTLY_GATES),
        false => String::new(),
    };
    source.push_str(fixture.header);
    if !source.ends_with('\n') {
        source.push('\n');
    }
    let mut ranges = Vec::new();
    for (name, body) in cases {
        assert!(
            ranges.iter().all(|(it, _)| it != name),
            "duplicate case `{name}` in fixture `{}`",
            fixture.name
        );
        let start = source.lines().count() + 1;
        source.push_str(&format!("mod {name} {{\n{body}\n}}\n"));
        let end = source.lines().count();
        ranges.push((*name, start..=end));
    }

    let directory = write_crate(
        fixture.name,
        fixture.features,
        fixture.dependencies,
        &source,
    );
    let manifest = directory.join("Cargo.toml");
    let mut command = fixture_cargo();
    // rustc abbreviates paths in JSON trait errors to fit the terminal.
    // Fix the width, not the matching rule, for every diagnostic fixture.
    let target_dir = match subcommand {
        [
            "check" | "build",
            ..,
        ] => {
            command.env("RUSTFLAGS", "--diagnostic-width=120");
            "target"
        }
        [
            "miri",
            ..,
        ] => MIRI_TARGET.as_str(),
        _ => "target",
    };
    for &(name, value) in env {
        if let Some(value) = value {
            command.env(name, value);
        }
        else {
            command.env_remove(name);
        }
    }
    command
        .arg(match fixture.toolchain {
            Toolchain::Stable => String::from("+stable"),
            Toolchain::Nightly => nightly_toolchain(),
        })
        .args(subcommand)
        .args([
            "--offline",
            "--quiet",
            "--message-format=json",
        ])
        .arg("--manifest-path")
        .arg(&manifest)
        .arg("--target-dir")
        .arg(directory.join(target_dir));
    if let Some(target) = fixture.target {
        command.arg("--target").arg(target);
    }
    let rendered = render_command(&command);
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("cannot run `{rendered}`: {error}"));

    let manifest = manifest.canonicalize().unwrap_or_else(|error| {
        panic!("cannot resolve {}: {error}", manifest.display())
    });
    let mut stderr = String::new();
    let mut errors = Vec::new();
    // Cargo's messages are JSON lines on standard output; a test run's own
    // output lies between them.
    for line in String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|it| it.starts_with(r#"{"reason":"#))
    {
        let message = Json::parse(line).unwrap_or_else(|error| {
            panic!("cannot parse cargo's message: {error}\n{line}")
        });
        if message.get("reason").as_str() != Some("compiler-message") {
            continue;
        }
        if let Some(diagnostic) =
            message.get("message").get("rendered").as_str()
        {
            stderr.push_str(diagnostic);
        }
        errors.extend(error_of(&message, &manifest));
    }
    stderr.push_str(&String::from_utf8_lossy(&output.stderr));

    return Checked {
        fixture: fixture.name,
        success: output.status.success(),
        command: rendered,
        stderr,
        cases: ranges,
        errors,
    };
}

/// The error a cargo `compiler-message` reports: `None` for other levels
/// and for rustc's closing summary. It counts at a line of the fixture only
/// when its primary span lies in `src/lib.rs` of the package `manifest`
/// describes, after following macros of other crates to their call site.
fn error_of(
    message: &Json,
    manifest: &Path,
) -> Option<Error> {
    let diagnostic = message.get("message");
    let level = diagnostic.get("level").as_str()?;
    if !level.starts_with("error") {
        return None;
    }
    let text = diagnostic.get("message").as_str().unwrap_or_default();
    let primary = diagnostic
        .get("spans")
        .items()
        .iter()
        .filter(|it| it.get("is_primary").as_bool() == Some(true))
        .collect::<Vec<_>>();
    let crate_name = message.get("target").get("name").as_str();
    let crate_name = crate_name.unwrap_or("<unknown crate>");
    let labels = primary
        .iter()
        .filter_map(|it| it.get("label").as_str())
        .collect::<Vec<_>>();
    let mut full = String::from(text);
    if !labels.is_empty() {
        full.push_str(": ");
        full.push_str(&labels.join(", "));
    }

    let Some(span) = primary.first()
    else {
        if text.starts_with("aborting due to") {
            return None;
        }
        return Some(Error {
            line: None,
            location: format!("{crate_name}, no span"),
            message: full,
        });
    };
    let span = call_site(span);
    let file = span.get("file_name").as_str().unwrap_or("<unknown file>");
    let line = span.get("line_start").as_usize();
    let own = file == "src/lib.rs"
        && message
            .get("manifest_path")
            .as_str()
            .and_then(|it| Path::new(it).canonicalize().ok())
            .is_some_and(|it| it == manifest);
    return Some(Error {
        line: line.filter(|_| own),
        location: format!("{crate_name} {file}:{}", line.unwrap_or(0)),
        message: full,
    });
}

/// `span`, or where it lies in a file of another crate (an absolute path,
/// or a name such as `<anon>`), the outermost call site of the macro it
/// comes from: rustc's human-readable output reports it there.
fn call_site(span: &Json) -> &Json {
    let file = span.get("file_name").as_str().unwrap_or_default();
    if Path::new(file).is_relative() && !file.starts_with('<') {
        return span;
    }
    let mut site = span;
    loop {
        let outer = site.get("expansion").get("span");
        if matches!(outer, Json::Null) {
            return site;
        }
        site = outer;
    }
}

/// A JSON value: as much of the format as reading cargo's messages needs.
#[derive(Debug)]
enum Json {
    Null,
    Bool(bool),
    /// The number's text.
    Number(String),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

static NULL: Json = Json::Null;

impl Json {
    fn parse(text: &str) -> Result<Self, String> {
        let mut parser = JsonParser { rest: text };
        let value = parser.value()?;
        let rest = parser.rest.trim_start();
        if !rest.is_empty() {
            return Err(format!("trailing text at `{}`", head(rest)));
        }
        return Ok(value);
    }

    /// The value of `key`; `Null` when it is absent or `self` is no object.
    fn get(
        &self,
        key: &str,
    ) -> &Self {
        if let Self::Object(fields) = self
            && let Some((_, value)) = fields.iter().find(|(it, _)| it == key)
        {
            return value;
        }
        return &NULL;
    }

    fn as_str(&self) -> Option<&str> {
        return match self {
            Self::String(it) => Some(it),
            _ => None,
        };
    }

    fn as_bool(&self) -> Option<bool> {
        return match self {
            Self::Bool(it) => Some(*it),
            _ => None,
        };
    }

    fn as_usize(&self) -> Option<usize> {
        return match self {
            Self::Number(it) => it.parse().ok(),
            _ => None,
        };
    }

    /// The items of an array; none for other values.
    fn items(&self) -> &[Self] {
        return match self {
            Self::Array(it) => it,
            _ => &[],
        };
    }
}

struct JsonParser<'a> {
    rest: &'a str,
}

impl JsonParser<'_> {
    fn value(&mut self) -> Result<Json, String> {
        self.rest = self.rest.trim_start();
        return match self.rest.chars().next() {
            Some('{') => self.object(),
            Some('[') => self.array(),
            Some('"') => self.string().map(Json::String),
            Some('t') => self.keyword("true", Json::Bool(true)),
            Some('f') => self.keyword("false", Json::Bool(false)),
            Some('n') => self.keyword("null", Json::Null),
            Some('-' | '0'..='9') => Ok(self.number()),
            _ => Err(format!("expected a value at `{}`", head(self.rest))),
        };
    }

    /// Consumes `token` after whitespace if it comes next.
    fn eat(
        &mut self,
        token: char,
    ) -> bool {
        self.rest = self.rest.trim_start();
        let Some(rest) = self.rest.strip_prefix(token)
        else {
            return false;
        };
        self.rest = rest;
        return true;
    }

    fn expect(
        &mut self,
        token: char,
    ) -> Result<(), String> {
        if self.eat(token) {
            return Ok(());
        }
        return Err(format!("expected `{token}` at `{}`", head(self.rest)));
    }

    fn keyword(
        &mut self,
        word: &str,
        value: Json,
    ) -> Result<Json, String> {
        self.rest = self.rest.strip_prefix(word).ok_or_else(|| {
            format!("expected `{word}` at `{}`", head(self.rest))
        })?;
        return Ok(value);
    }

    fn number(&mut self) -> Json {
        let end = self
            .rest
            .find(|it: char| {
                return !(it.is_ascii_digit()
                    || matches!(it, '-' | '+' | '.' | 'e' | 'E'));
            })
            .unwrap_or(self.rest.len());
        let (number, rest) = self.rest.split_at(end);
        self.rest = rest;
        return Json::Number(String::from(number));
    }

    fn array(&mut self) -> Result<Json, String> {
        self.expect('[')?;
        let mut items = Vec::new();
        if self.eat(']') {
            return Ok(Json::Array(items));
        }
        loop {
            items.push(self.value()?);
            if self.eat(']') {
                return Ok(Json::Array(items));
            }
            self.expect(',')?;
        }
    }

    fn object(&mut self) -> Result<Json, String> {
        self.expect('{')?;
        let mut fields = Vec::new();
        if self.eat('}') {
            return Ok(Json::Object(fields));
        }
        loop {
            let key = self.string()?;
            self.expect(':')?;
            fields.push((key, self.value()?));
            if self.eat('}') {
                return Ok(Json::Object(fields));
            }
            self.expect(',')?;
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.expect('"')?;
        let mut result = String::new();
        let mut chars = self.rest.char_indices();
        while let Some((at, it)) = chars.next() {
            match it {
                '"' => {
                    self.rest = &self.rest[at + 1..];
                    return Ok(result);
                }
                '\\' => result.push(escaped(&mut chars)?),
                _ => result.push(it),
            }
        }
        return Err(String::from("unterminated string"));
    }
}

/// The character of the escape sequence after a backslash.
fn escaped(chars: &mut std::str::CharIndices<'_>) -> Result<char, String> {
    let (_, escape) = chars.next().ok_or("unterminated escape")?;
    return match escape {
        '"' | '\\' | '/' => Ok(escape),
        'b' => Ok('\u{8}'),
        'f' => Ok('\u{c}'),
        'n' => Ok('\n'),
        'r' => Ok('\r'),
        't' => Ok('\t'),
        'u' => {
            let mut code = hex_unit(chars)?;
            if (0xD800..0xDC00).contains(&code) {
                let low = match (chars.next(), chars.next()) {
                    (Some((_, '\\')), Some((_, 'u'))) => hex_unit(chars)?,
                    _ => return Err(String::from("unpaired surrogate")),
                };
                if !(0xDC00..0xE000).contains(&low) {
                    return Err(String::from("unpaired surrogate"));
                }
                code = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
            }
            char::from_u32(code)
                .ok_or_else(|| format!("invalid escape `\\u{code:04x}`"))
        }
        _ => Err(format!("invalid escape `\\{escape}`")),
    };
}

/// The UTF-16 code unit of the four hex digits after `\u`.
fn hex_unit(chars: &mut std::str::CharIndices<'_>) -> Result<u32, String> {
    let mut unit = 0;
    for _ in 0..4 {
        let (_, digit) = chars.next().ok_or("unterminated `\\u` escape")?;
        let digit = digit
            .to_digit(16)
            .ok_or_else(|| format!("invalid hex digit `{digit}`"))?;
        unit = unit * 16 + digit;
    }
    return Ok(unit);
}

/// The start of `text`, for parse errors.
fn head(text: &str) -> &str {
    let end = text.char_indices().nth(40).map_or(text.len(), |(at, _)| at);
    return &text[..end];
}

/// The whole fixture compiled, and `case` is part of it.
pub fn assert_compiles(
    checked: &Checked,
    case: &Case,
) {
    let _ = checked.lines_of(case.name);
    assert!(checked.success, "fixture failed; {}", checked.report());
}

/// rustc rejected `case`: its module has errors, and each of them contains
/// `case.expected`, so a broken fixture cannot pass for the wrong reason.
/// An error anywhere else fails it as well, whatever the case's own errors.
pub fn assert_rejected(
    checked: &Checked,
    case: &Rejection,
) {
    let lines = checked.lines_of(case.name);
    assert!(!checked.success, "fixture compiled; {}", checked.report());
    checked.assert_no_error_outside_cases();
    let mut errors = checked.error_lines_in(lines).peekable();
    assert!(
        errors.peek().is_some(),
        "`{}` was not rejected; {}",
        case.name,
        checked.report()
    );
    let unexpected = errors.find(|(_, it)| !it.message.contains(case.expected));
    assert!(
        unexpected.is_none(),
        "`{}` was rejected for another reason than `{}`: {:?}; {}",
        case.name,
        case.expected,
        unexpected,
        checked.report()
    );
}

/// [`assert_rejected`], and each of the errors lies on the line of
/// `case.source` that contains `at`: rustc reports them where the span says.
pub fn assert_rejected_at(
    checked: &Checked,
    case: &Rejection,
    at: &str,
) {
    assert_rejected(checked, case);
    let lines = checked.lines_of(case.name);
    // `mod <case> {` comes first, then the source line by line.
    let source = case.source.lines().collect::<Vec<_>>();
    let elsewhere = checked.error_lines_in(lines).find(|(line, _)| {
        let line = source.get(line - lines.start() - 1);
        return !line.is_some_and(|line| line.contains(at));
    });
    assert!(
        elsewhere.is_none(),
        "`{}` was rejected elsewhere than at `{at}`: {:?}; {}",
        case.name,
        elsewhere,
        checked.report()
    );
}

/// A dependency failed to compile with `expected`, before rustc could
/// diagnose any case.
pub fn assert_build_failure(
    checked: &Checked,
    expected: &str,
) {
    assert!(!checked.success, "fixture compiled; {}", checked.report());
    let expected_only = checked.errors.iter().all(|it| {
        return checked.case_of(it).is_none() && it.message.contains(expected);
    });
    assert!(
        !checked.errors.is_empty() && expected_only,
        "expected a build failure containing `{expected}`; {}",
        checked.report()
    );
}

/// Miri reported undefined behavior while running the fixture's tests.
pub fn assert_undefined(checked: &Checked) {
    assert!(!checked.success, "fixture passed; {}", checked.report());
    assert!(
        checked.stderr.contains("Undefined Behavior"),
        "fixture failed for another reason than undefined behavior; {}",
        checked.report()
    );
}

/// The `(name, source)` pairs of compile-pass cases.
#[must_use]
pub fn cases(cases: &[&Case]) -> Vec<(&'static str, &'static str)> {
    return cases.iter().map(|it| (it.name, it.source)).collect();
}

/// The `(name, source)` pairs of rejection cases.
#[must_use]
pub fn rejections(cases: &[&Rejection]) -> Vec<(&'static str, &'static str)> {
    return cases.iter().map(|it| (it.name, it.source)).collect();
}
