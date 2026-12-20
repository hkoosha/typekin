# AGENTS.md

## What this repository is

`typekin` is a Rust 2024 workspace around a procedural-macro crate. It generates newtypes, capability protocols, and
marker hierarchies. Wrappers are transparent by default:

- `integral` and its fixed-overlay entry points `circular`, `delta`, `sequential`, `wrapping`, `point`, `nominal`,
  `counter`, `limit`, and `saturating`: integer newtypes, validation, conversions, math, and bitwise operations.
- `float` (and `point` on an `f32`/`f64` field): float newtypes sharing the integral configuration, with float-correct
  NaN, totality, and conversion semantics.
- `bitflag`: a unit enum plus a generated `{Enum}Value` wrapper for combined or unknown bits; the value type's name is
  configurable.
- `packed`: a named-field struct as a transparent unsigned integer whose fields are typed bit windows
  (`#[bits(LO..HI)]`, `#[bit(N)]`), with a generated `{Type}Values` struct for `make` and `fields`.
- `text`: validated text newtypes over a `String`, `Box<str>`, `Arc<str>`, or `&'static str` (ADR 0031), using `std` or
  `alloc` paths as configured, with literal domains, declarative constraints (`len`, `chars`, `forbid`, `allow`,
  `case`), `parsed = T`, and a compile-time-checked literal macro.
- `tree`: sealed branch traits and zero-sized marker leaves; trees can also be embedded in integral, bitflag, and text
  declarations.
- `friends`: capability protocols and a generated `of` constructor that calls the target's `of_parts`.

The public contract is the code generated for downstream crates. Treat compile-time diagnostics, generated trait
implementations, ownership, layout, constness, and runtime cost as API behavior.

## Repository map

The repository is a Cargo workspace of five crates:

- `typekin/`: the crate users depend on. It re-exports every macro of `typekin-macro`, always `typekin-proof` as
  `typekin::proof`, and, with its `facet` feature (on by default; it enables the optional `typekin-facet` dependency),
  `typekin-facet` as `typekin::facet`. `typekin::prelude` holds the facet prelude (with `facet`) and the traits `IntKin`,
  `FloatKin`, and `TextKin` (ADR 0041).
- `typekin-example/`: the unpublished package that owns `examples/` and rejects use as a dependency.
- `typekin-macro/`: the `typekin-macro` proc-macro crate and its tests. Every `src/`, `build.rs`, and `Cargo.toml` path below is
  relative to it. `build.rs` tracks the `TYPEKIN_NO_UNSAFE` kill switch (below).
- `typekin-proof/`: the compile-time proof crate every expansion mode depends on (ADR 0026; `no_std`, `nightly` for
  const trait methods via `facet_nightly`, `#![deny(unsafe_code)]` except the three `vouched` declarations, versioned
  separately and slowly, so every typekin version in a graph shares its domain types and traits): the domain types
  `IntDomain`, `FloatDomain`, and `TextDomain` with `Form` and `FloatForm`, the traits `IntKin`, `FloatKin`, and
  `TextKin`, and, `#[doc(hidden)]` as the expansions' interface, the engines (`within`, `rescale`, `implied`: subset
  checks, table walks, budgets, refutation messages, the closure enumeration, the rescale hull and map).
  `typekin-macro` calls the same functions at expansion and in its unit sweeps, so each engine has one compiled source
  and no expansion carries engine text.
- `typekin-facet/`: the facet traits that the facet modes implement (`no_std`; behind its default feature `traits`); it
  re-exports `typekin-proof` as `proof`, so `{external_path}::proof` resolves.

The workspace root holds the shared manifest and lock file, the docs (`*.md`, `adr/`, `arena/`), `xscript/`, the
`justfile`, and `target/`, with the fixture crates in `target/typekin-fixtures/`. Fixture crates depend on `typekin/`
and carry an empty `[workspace]` table so they stay outside the workspace.

- `src/lib.rs`: proc-macro entry points.
- `src/{bitflag,packed,friendship}.rs`, `src/integral/`, and `src/text/`: parsing and emission for each macro family.
- `src/integral/`: `maker.rs` holds the integral entry (`ekran`, `ekran_with`), the target model, and the emitter
  orchestration; its siblings hold the rest: `cfg.rs` (configuration, the wrapper-wide settings `WrapperWide`,
  resolution, the slot builder, and `translate`), `flags.rs` (`IntegralFlag` with its `FlagRow` table and `IntegralName`
  with its names table), `storage.rs` (the value field's storage: `Base`, `Niche`, `StoragePlan`, the one path that
  reads or writes it, and the `impl Cfg` methods that settle it), `compute.rs` (`Maker::compute`: the one writer of an
  operation's computation), `friend.rs` (friend protocol and operator dispatch), `impls.rs` (trait and operator impls),
  `items.rs` (inherent items), `forward.rs` (the emitter of the `core` forwards, integer and float, from their rows),
  `proof.rs` (closure-proof use and `prove`), `error.rs` (the error types of `error = Name`), `within.rs` (`Within`
  friends and the domain each type publishes for them), `rescale.rs` (`Rescale` friends; their map and hull check are
  `typekin-proof`'s `rescale` engine), `float.rs` (the float-only `impl Maker` emitters: the float bounds,
  domain-decided queries, exponent formatting, `Sum`/`Product`, `make_clamped`), `overlay.rs` and `conv.rs` (the
  integral overlay table `OverlayKind` and `OVERLAYS`, and operator-output conversion), and `cast.rs` (the bodies of the
  fallible `try_into_*` conversions: round trip, sign, `2^bits` bounds per pointer width; the integral wrappers and the
  facet's `TryIntoPrim` share them).
- `src/text/`: `maker.rs` holds the text entry (`ekran`) and its emitter (`TextMaker`); `cfg.rs` its configuration
  (`TextFlag`, callbacks, `TextValidation`, `Cfg`, `TextName`); `constraints.rs` its declarative constraints (their
  parsing, character sets, and emitted scan); `owner.rs` its owners, `TextOwner`, with every capability that differs
  between them; and `methods.rs` its methods as one table (`TextSite`), in groups (`TextGroup`: every owner's reads, a
  `String`'s reads, its edits): the inline forwards and the facet crate's `Text`, `TextString`, and `TextEdit` defaults are
  instances of it.
- `src/packed.rs`: the packed record: field windows, the `{Type}Values` struct and accessors, the validation callback it
  hands `integral::maker::ekran_with`, and the fit and `non_zero` proofs.
- `src/marker_tree.rs`: standalone and embedded marker-tree generation.
- `src/zmachinery/`: the shared machinery: one `zz_*` module each, and the facet crate's `facet/` (its `mod.rs` only declares
  them).
- `src/zmachinery/zz_runner.rs`: shared parsing, diagnostic, and macro-runner helpers.
- `src/zmachinery/zz_forward.rs`: the `core` forwards as rows (`CoreFwd`; the tables `CORE_BITS`, `CORE_BYTES`,
  `CORE_MATH`, `CORE_WRAPPING`, `CORE_SATURATING`, `CORE_OVERFLOWING`, `CORE_STRICT` (the integer groups, `INT_TABLES`),
  `CORE_FLOAT`, `FLOAT_MATH`, and `CORE_ASCII`): every generated function that calls the primitive function of its own
  name. The forward emitter and the facet crate's primitive layer build the functions from them, and `domain` typing reads
  which functions an expression may apply.
- `src/zmachinery/zz_flags.rs`: typed `with`/`without` flags: the `Flag` trait each family's hand-written flag enum
  implements with its `FlagRow` table, the `Flags` bitset, and the per-level `FlagSettings`.
- `src/zmachinery/zz_names.rs`: generated-name tables: the `NameKey` trait each family's key enum implements, the names
  a user chose (`Names`), the defaults with their spans (`ResolvedNames`), and the check that a chosen name is free
  beside its type (`ItemName`, `check_beside`).
- `src/zmachinery/zz_lib.rs`: shared name tables (`Named`, `parse_choice`), validation and construction emission
  (`Validation`, `Check`, `OnInvalid`, `unwrap_or_panic`), constness (`Konst`, `Konsts`), list parsing (`Key`,
  `parse_inner`, and the `Site` table of the keys a site rejects), item-shape, item-attribute (`check_attributes`,
  `take_derive`), `repr`, and generated-function form (`Form`) helpers.
- `src/zmachinery/zz_friend.rs`: the friend capability model (`Friend`, `Capability`), which integral, float, bitflag,
  text, and `friends` share, and protocol emission (`Protocol`, `emit_protocol`), which integral and float
  (`integral/friend.rs`) and bitflag call.
- `src/zmachinery/zz_values.rs`: primitive integer and float (`N`, `F`, `Num`), pointer width (`Width`, `IntTy`,
  `by_width`, `pointer_width_cfg`), interval-set (`IntervalSet`), operator (`Op`, `OpSpec`, `OPS`), and function-name
  (`FnName`) metadata.
- `src/zmachinery/zz_hide.rs`: hiding (`HideIn`), how far the caller's names reach into the module (`Imports`,
  `callback`) and the release of generated bindings where they do not (`Envelope::emission`), path re-anchoring, and
  module wrapping.
- `src/zmachinery/zz_quote.rs`: typekin's copy of `quote!`, which writes each generated binding with its final name.
- `src/zmachinery/zz_lit.rs`: the per-type literal macro (`Port` → `port!`): naming, export shape, guard, and arms.
- `src/zmachinery/zz_methods_bitflag.rs` (the value type's methods, the flag text grammar, and the iterators) serves
  bitflag and the facet crate's `FlagSet` and `facet::flags` the way `src/text/methods.rs` serves text and the facet crate's text
  traits.
- `src/zmachinery/facet/`: the shared traits for facet modes (ADR 0038, ADR 0041). `base.rs` holds its path (`Facet`), the
  failure kinds whose `FAILURE_*` constants `Typekin` holds (`FACET_FAILURES`), the base trait impl every family
  shares (`BaseParts`), and the domain's extremes (`DomainConsts`), from which the published domain's `with_extremes` is
  written; `rows.rs` places each forward row in one primitive trait and its wrapper trait (`ROW_TRAITS`). `render/`,
  test-only, renders `typekin-facet/src/zz_gen_*.rs` from typekin's tables: `traits.rs` (the trait modules and the
  `FAILURE_*` constants), `ops.rs` (the friend protocol traits, the operator aspects, `{Op}Rhs` and `{Op}Slot`, `Unary`,
  and `Shift`), `num.rs` (the primitive layer `typekin::facet::num`), `wrap.rs` (the wrapper traits: `CoreBits`, …,
  `TryIntoPrim`, `Counter`, `Text`, `TextString`, `TextEdit`), `flags.rs` (`FlagEnum`, `FlagSet`, `facet::flags`), and
  `serde.rs` (`facet::serde`); the unit test `src/ztests/unit/t_facet_gen.rs` only compares and fails when they are stale, and
  `just facet-gen` (`xscript/facet_gen.sh`) renders them in a disposable copy of the workspace, builds and checks the staged
  set there, and only then copies the changed files in, so a failed run leaves them untouched. Never edit the generated
  modules by hand.
- `src/domain/`: the `domain` expression language. `syntax.rs` holds its grammar, syntax, and parser; `int.rs` types,
  folds per pointer width, normalizes, evaluates, and emits integer domains; `float.rs` types, normalizes, probes, and
  emits float domains; `closure.rs` proves operations closed over integer interval domains (closure proofs); `within.rs`
  reduces integer domains to residue-class forms for `Within` proofs, whose subset check and enumeration engine live in
  `typekin-proof` (`within`).
- `src/ztests/unit`: unit tests of what the public surface cannot show (diagnostics, crate-private analysis, and token
  details; see "Tests and verification").
- `src/ztests/e2e`: the `e2e` integration-test target (`Cargo.toml` `[[test]]`, root `src/ztests/e2e/main.rs`) and the
  default home for tests; it uses typekin as a downstream crate does. It contains downstream behavior, allocation,
  compile-time absence, fixture-crate (compile-fail, `no_std`, cross-crate, 32-bit, Miri), and assembly tests in
  `test_*.rs`, their fixtures in the matching `fx_*.rs`, the assembly fixture crate's `asm_case_*.rs` modules, and the
  shared helpers in `src/ztests/e2e/machinery/` (`asserts.rs`, `absent.rs`, `alloc.rs`, `fixture.rs`, `asm.rs`, …).
- `examples/`: small source examples and checked-in `_exp.rs` expansions. Do not edit `_exp.rs` files directly;
  regenerate them all with `just expand` (`expandem --fix` over every example in one run, then `cargo +nightly fmt`,
  because the checked-in files are rustfmt-formatted). Regenerating expansions is slow: do not run `expandem` or
  `just expand` to update `_exp.rs` files until the user confirms that further development is done; until then, list the
  expansions a change makes stale.
- `README.md`: practical public usage documentation. Modify it only when the user explicitly asks to change that README.
- `PHILOSOPHY.md`: the project's design principles and intentional tradeoffs.
- `arena/`: investigations and reference material, not the public API contract. It is gitignored.
- `xscript/`: scripts that ADRs rely on, such as `facet_bench.py` (the measurement gate of ADR 0038),
  `macro_cost_bench.py` (expansion size and compile time; gate M of ADR 0041), and `asm_layout.py` (ADR
  0040's batched-against-per-case assembly check), and the lanes `facet_gen.sh`, `msrv.sh` (downstream consumers on
  exactly the `rust-version`, in the default and the inline mode), `compat/mixed.sh` (a graph mixing the three
  modes), and `compat/latest_deps.sh` (the newest compatible dependencies, in a copy).
  `KEEP_UP_TO_DATE_BUT_ALSO_DISABLED.gitlab-ci.DISABLED.yml` holds a pipeline for these lanes, disabled: keep it
  current, do not enable it.
- `justfile`: check, test, lane, and maintenance recipes; only the maintenance ones (`fmt`, `fmt-rust`, `markdown`,
  `fix`, `fix-all`, `expand`, `facet-gen`) rewrite files.

## Development rules

- Never change git state, except to merge the work of several sub-agents (below). The user owns the repository's
  history, index, and branches: they review the working tree and decide what to stage and commit. Agents may query git
  (`status`, `log`, `diff`, `show`, `blame`, `ls-files`, …) but never run a command that changes the repository, its
  index, refs, worktrees, stashes, remotes, or configuration: no `add`, `commit`, `rm`, `mv`, `restore`, `checkout`,
  `switch`, `reset`, `stash`, `merge`, `rebase`, `cherry-pick`, `branch`, `tag`, `worktree`, `config`, `fetch`, `pull`,
  or `push`. Edit, create, and delete files in the working tree with ordinary file operations, and leave staging and
  committing to the user.
- Exception: when changing git state helps merge the work of multiple sub-agents, it is allowed. For example, sub-agents
  may each work in their own `worktree` or branch, commit there, and the coordinating agent may `merge`, `cherry-pick`,
  or `rebase` their results to combine them. Never `push` or `fetch`, and never rewrite or discard the user's own
  commits, branches, stashes, or uncommitted changes. When the merge is done, bring the combined result into the user's
  working tree as uncommitted changes and remove the temporary worktrees and branches, so staging and committing stay
  with the user.
- Keep public documentation practical, concise, and code-first.
- Preserve the optimized assembly comparison for changes that claim facet erasure. The full `e2e` test set includes
  optimized comparisons and unoptimized negative controls; compilation or `#[inline]` alone is not proof.
- Favor explicit capabilities, ownership, and constness. Reuse shared parsing and emission machinery rather than adding
  parallel syntax or generators.
- Do not create macros solely to reduce repetition.
- Inspect generated code with `expandem` (from the `expandem` crate; `just init` installs it), not `cargo expand`.
  `expandem <file> 'typekin::**'` expands only typekin's macros in that source file and leaves Rust's, serde's, and
  every other macro as written, so the output shows exactly what typekin generates; `--fix` simplifies it for reading,
  as `just expand` does. Items declared inside function bodies stay unexpanded. `expandem` is much slower than rustc:
  where a comparison does not need typekin's expansion isolated, use rustc's
  (`cargo +nightly rustc --locked -p typekin-macro --test e2e -- -Zunpretty=expanded`), which expands every macro, and
  fall back to `expandem` only where that does not serve, such as when other macros' output differs between the two
  sides. To show that a change leaves generated code alone, diff rustc's expansion of the `e2e` target before and after
  (both sides share every other macro, so a difference is typekin's); if it is noisy, diff the `expandem` output of
  every `src/ztests/e2e` file with a typekin attribute instead, in one run per side
  (`expandem --out-dir DIR --file a.rs --file b.rs … 'typekin::**'`): sources sharing a workspace load it once, so one
  run over many files is much faster than one run per file. Differences in trailing commas and spacing don't count. Use
  `cargo expand` only when another macro's expansion matters.
- Ask the cheapest tool first when investigating generated code or codegen; each answers in seconds:
  - **One declaration's expansion:** rust-analyzer's `expandMacro` on the attribute, through the `lsp` tool:
    `lsp request --file F --query rust-analyzer/expandMacro --payload '{"textDocument":{"uri":"file:///ABS/F"}, "position":{"line":L,"character":C}}'`
    with `L`/`C` 0-based on the attribute's path. It needs the server indexed (the first call can take 30 s; pass
    `--timeout`), and it runs the proc macro as last built, so after editing `typekin-macro` run
    `cargo +nightly check -p typekin-macro` and `lsp reload` before trusting it.
  - **A snippet that is in no file yet:** `just expand-one snippet.rs`, `just expand-one --source '…'`, or `-` for stdin
    (`xscript/expand_one.py`). It compiles the snippet in a scratch crate under `target/typekin-scratch/` that
    depends on the workspace's `typekin` (with `facet_std`; `--serde` adds `serde` and `facet_serde`) under the `e2e` target's
    crate attributes, and prints rustc's full expansion. `--summary` prints, per generated module, each type's inherent
    items (the type's API and handle, the carrier's helpers), the `use super::*` imports left, and every `__` identifier
    with its count, then the call-site items: the quickest check of the naming and hiding rules. The summary reads
    rustc's pretty print with a small lexer; confirm a surprising line in the full output.
  - **Does LLVM fold it?** `just asm-probe snippet.rs` (`xscript/asm_probe.py`) builds a snippet of
    `#[unsafe(no_mangle)] #[inline(never)]` pairs `raw_<name>`/`wrapped_<name>` as objects for the host, AArch64, ARMv7,
    and i686 at opt-levels 1, 2, 3, s, and z (`--targets`, `--levels`) with the assembly fixtures' profile and prints
    instruction counts and whether each pair is equal (`--diff` prints differing listings). It is a probe for deciding,
    not a test: a finding that a decision rests on becomes an `asm_case_*.rs` case (ADR 0040).
  - **A slow module right after the change that can move it**, instead of the whole suite: `just test-fixtures`
    (compile-fail and compile-pass cases, `no_std`, pointer widths, vendored `quote`; tens of seconds warm),
    `just test-asm` (every assembly comparison), `just test-miri` (Miri and the operator sweep). Each takes a further
    test-name filter. A fixture crate holds all its cases, so one case cannot be built alone; diagnostics changes
    surface only here, never in the fast set.
- Before a long implementation or investigation, ask whether a tool or capability would shorten it: a script, a `just`
  recipe, a narrower test filter, a probe, an `lsp` or editor capability, or a setting only the user can enable. When
  you expect one to save more than it costs (you would otherwise repeat the same ad-hoc scripts or slow checks, or wait
  on a loop of minutes for an answer that could take seconds), tell the user before you start: what the tool would do,
  roughly what it would save, and what it costs to build. Let them decide whether to build it first; do not build it
  unasked, and do not hold the task back waiting for an answer when the work can proceed without it. Tools that prove
  useful belong in `xscript/` and the `justfile`, documented above.

## Design rules

### Preserve invariants on every path

- Generated constructors and transformations must not produce an invalid wrapper through their ordinary safe API.
  Validate ordinary ingress and value-changing results, including friend construction, operators, parsing, and
  deserialization. An unchanged clone of a valid value need not revalidate.
- Integral ANDs its `domain` expression (checked first) with its `valid` callbacks; text treats `valid` callbacks and
  literal `domain` membership as alternatives, and ANDs its declarative constraints (`len`, `chars`, `forbid`/`allow`,
  `case`; ADR 0032) and `parsed = T` (ADR 0033) with the callbacks, in that order; `domain` excludes them all.
- Every message typekin generates is `{static}` or `{static}: {context}` (ADR 0007). The static part is a literal built
  at expansion by `zz_lib::Messages`: `{Type}: {subject} {verdict}`, the subject a `zz_lib::Failure` row and the verdict
  the validation as written (`not in {domain}`, `rejected by {callbacks}`, both, a text set with members in `str`
  `Debug` form, packed's own). `noun = "..."` replaces `{Type}: value` in the ingress (`Value`) message and `{Type}` in
  the others; `message = "..."` replaces the whole ingress message. Both are wrapper-wide (integral and its entry
  points, float, text, packed, and the bitflag root, which forwards them to its value type). Every runtime panic is the
  static part alone, never formatted and never carrying the value; code typekin emits writes it with
  `zz_lib::panic_with` (braces escaped, typekin's edition), not `panic!("{}", ..)`, which keeps a formatting argument in
  the code. Code in `typekin-facet` panics with `facet::fail(Self::FAILURE_VALUE)` (and the other `FAILURE_*` constants), an
  `Option::expect` on `None`: core prints the `&str` in its cold `expect_failed`, and the call site holds no `Display`
  (ADR 0038). Context is only appended after `:` (`Messages::head`): the value, then a text callback's reason. The
  error's `Display` and typekin's Serde rejection append it, and the literal macro appends the literal's tokens
  (`{Type}: literal {verdict}: {tokens}`, a `concat!`). Typekin's words never contain `'`, `"`, or a backtick (text set
  members excepted); a `noun` or `message` holding one is rejected at the key. Proof failures at const evaluation
  (`Within`, packed fit and `non_zero`) follow the same format (`Byte not within Positive: value not in 1..: 0`).
  Typekin's internal invariant messages (`typekin … violated`) stay as they are.
- `error = ()` is the default. `error = Name` (integral, float, the fixed-overlay entry points, `text`, `packed`,
  bitflag's `integral = [..]`) generates the error: an enum with `Invalid(Raw)` where there is validation and
  `Arithmetic` under `checked` (variants follow the configuration), replacing `Raw` in `try_make`, `try_map`, `try_of`
  and the friend `Make::try_make`, and `Option<Raw>` in operator results; a zero-sized `{Type}ParseError` as
  `FromStr::Err`; text's own `Name` is zero-sized, except beside a `valid = check -> Reason` callback
  (`fn(&str) -> Result<(), Reason>`, `Reason: Display`), declarative constraints, or `parsed`: then an enum of what
  failed (`Length`, `Chars`/`Forbid`/`Case` with the character and its offset, `Parse(T::Err)`, `Invalid` beside a
  `bool` callback, `Rejected(Reason)`), and carrying a reason or `T::Err` is the one exception to "no `Result` may
  grow". `try_into_*` and `TryInto` keep `()`. No `Result` may grow: a payload is never wider than the raw type, and a
  payload-free error is zero-sized. Each error has `message()` (const by `konst_try_make`), `Display` (`message()`, then
  `:` and the value or reason), and `core::error::Error`, derives `Clone`, `Copy`, `Debug`, `PartialEq`, and `Eq` as far
  as its payload allows (a float drops `Eq`, a foreign payload drops them all) and never `Hash`, and is declared beside
  the item (outside the lint scope) and re-exported from the hidden module. A path, another type, or a configuration
  that rejects nothing is an error.
- The integral `domain` is a set expression (`(1..12 | 87..) & !{10} & !mul(3)`) with no comparisons and no arithmetic;
  its EBNF grammar, the source of truth, is the module doc of `domain/syntax.rs`. Typekin parses it untyped, resolves it
  where the value type is known (`integral::maker::ekran`, `ekran_with`, `bitflag::Maker::ekran`), rejects a constant
  outside its operand type at every pointer width (so any on a fixed-width type), folds `usize`/`isize` constants per
  pointer width, and normalizes without ever adding a comparison. Domains admitting every value or none are errors.
  NonZero storage is inferred only from exact zero membership of the resolved domain, so validated construction never
  reaches the zero test of `NonZeroX::new` (or the debug-build zero test before `new_unchecked`); keep that membership
  and the emitter on the same resolved tree. The `ilog2` lens folds into ranges of the value at typing (ADR 0002), so no
  resolved node carries it.
- `refine = SET` (integral, fixed-overlay entry points, bitflag's `integral = [..]`; it needs a `domain`) is the
  accepted domain, and `domain` is then the API domain (ADR 0006). Expansion checks that `refine` lies in `domain` at
  every pointer width with the shared `Form` subset check (`check_refines`) and fails with a counterexample.
  `refine = [domain = SET, valid = CALLBACKS]` adds callbacks only the accepted domain runs, after the root's (`SET`
  defaults to `domain`): its set may then reach outside `domain`, and a hidden constant rustc evaluates (non-generic:
  `cargo check`; generic: in each constructor) calls the accepted validation's callbacks on each such value
  (`refine_escapes`, at most 65536 per width), the root's first where validation is const and then `refine`'s, and fails
  with the first they all accept. `ValidationCfg`'s accessors (`callbacks` included) describe the accepted domain:
  validation, failure messages, closure proofs and `check_free`, storage, `FIRST`, `next`, and the domain's extremes
  follow it. `api_view` and the `api_*` accessors describe the API domain: the published domain, `Maker::held`,
  `prove`'s first check, and the "Cannot fail validation" doc lines follow it. Every proof query takes the view it
  proves over as an argument (`Proving::Accepted` or `Proving::Api`); there is no ambient selection.
- Closure proofs (`domain::closure`) decide at expansion time that an operation on valid operands always yields a valid
  result, at every pointer width. Only integer domains with an exact form at every width (`closure_form`: plain
  intervals, holes, lenses, and periodic atoms such as `mul`), without `valid` callbacks, qualify; results carry a
  congruence (`+`, `-`, `*`) and known bits (`&`, `|`, `^`, `>>`, `<<`) beside their interval (ADR 0005 E16-E26). Every
  proof step needs written evidence (`EVIDENCE` rows by `Rule`, which a unit test shows complete). The `proven` flag is
  on by default for every integer; a proof evaluates at most `DEFAULT_WORK` (64) operand part pairs per width, or
  `MAX_WORK` (256) with `with = max_proof_budget` or `prove = [...]`, widening larger operands by merging their nearest
  parts (E27) and checking results against the exact domain; a form of more than `MAX_PIECES` pieces gets no proof.
  `prove = [...]` lists operations that must be proven (beside `without = proven` it is an error): expansion fails with
  a counterexample when one is not closed over the API domain, or when the emitters still validate it (`slot_proven`,
  `core_fwd_closed`, over the accepted domain); a right-hand side type (`div(u8)`) must be a friend holding the
  operator's capability, the wrapper's own primitive by default. `Neg`/`abs`'s structural proofs don't depend on the
  flag. Proven results construct through `_proven`, which skips validation in release builds, and a proof also removes
  checks the domain makes impossible (`check_free`: `sequential`'s overflow tests and its `Neg` test), so a wrong proof
  stores an invalid value, or reaches undefined behavior under `unsafe_code = allow` (the default): keep proofs sound
  over-approximations, keep the exhaustive `u8`/`i8` soundness tests and the prover verification of
  `src/ztests/unit/t_domain_prover.rs` (every domain of one and two intervals of narrow types against a reference
  evaluator on Rust's own arithmetic, sampled wide types; ADR 0005), and keep `_proven`'s `debug_assert!`. A proof for
  same-type operands applies only to the same-type impls. Proven items carry a generated "Cannot fail validation" doc
  line, only where the proof also holds over the API domain (`domain`), which it names.
- `prove` entries over `valid` callbacks are proven by enumeration (ADR 0005 E28, E29) where the type is `u8` or `i8`,
  owns its value field, and validates in constants (`validation_konst`: `konst = stable` or `nightly`), without `refine`
  or the `checked` overlay (`Maker::enumerable`). Each listed entry becomes a hidden constant of the carrier
  (`make_closure_proofs`) that calls `typekin-proof`'s closure engine (`within`) over the type's 8-bit table, in every
  mode, and fails with the first valid operand whose result validation rejects
  (`Small + Small not closed: result rejected by is_small: 1 + 100 = 101`), forced as a `refine` proof is (non-generic:
  `cargo check`; generic: every constructor, `forced_proofs`). The entry then builds through `_proven` (`Maker::proven`
  asks `Enumeration::covers`); only listed entries do, since a constant that fails fails the build. Keep the engine's
  verification in `t_domain_prover.rs` (`enumeration`: every 8-bit operand against the reference evaluator).
- `Within` friends (`_(Source) -> Within`, `domain::within`) construct without validation once a proof shows every
  source value in the target's domain. Every integral wrapper, fixed-overlay entry point, bitflag value type, and packed
  record implements `typekin::proof::IntKin`, a float wrapper `FloatKin` (ADR 0026), in every mode (ADR 0041): its
  `const DOMAIN` is an `IntDomain<Self>` (`FloatDomain<Self>`) built by `const fn` builders (`new(signed, bits)`,
  per-width `with_form` or `with_no_form` why it has none, an 8-bit `with_table`, `with_extremes`, `with_declaration`,
  and under `unsafe_code = allow` the `unsafe` `vouched()`), all of the API domain `domain`, never `refine`; no flag
  withdraws it. Generated code reads a source fully qualified, `<Src as ::typekin::proof::IntKin>::DOMAIN`
  (`{external_path}::proof` under `external_path`), so no import is needed and no user inherent item collides, and reads the raw
  value through `raw()`. A target proves each wrapper source in a constant that rustc evaluates by calling the engines
  of `typekin-proof` (`within::int_from_int`, `float_from_float`, `float_from_int`): the source's table against the
  target's own validation when both are const-callable, else the two forms with the shared subset check. Non-generic
  targets force it during `cargo check`, and so do generic ones whose proof names none of their parameters (a free
  `const _`; `Rescale` hulls alike); other generic ones force it in the friend's conversion, so where it is
  instantiated. Primitive sources are decided at expansion with the same engines. A friend that is no typekin type
  proves itself through one it converts into: `_(Foo) via Bar -> Within` converts with `Into<Bar>` and reads `Bar`'s raw
  value; `Bar`'s proof (wrapper or primitive) decides (ADR 0025). Forms must be exact: a source's holds every value it
  can hold (every raw value with a visible field), a target's only valid ones; keep the forms, the tables, and
  `contains` agreeing and the differential tests exhaustive. A source's domain counts only where it is vouched
  (`is_vouched()`): only the `unsafe` builder `vouched()` mints that, and `Self` in `const DOMAIN: IntDomain<Self>`
  binds it to the type, so no type can vouch in another's name (a hand-written `impl IntKin` is allowed; its vouched
  domain is its author's `unsafe` promise). Proven values from a vouched source construct through the carrier's
  `within`, which keeps a `debug_assert!`, so a wrong proof can break the domain invariant; an unvouched source's raw
  value is validated in the seal conversion (panicking with the target's ingress message), or, under `checked`, the
  proof constant rejects it ("published domain not vouched for"). A source without the trait does not compile. Floats
  (F1): a float target takes a float source of the same primitive kind whose `FloatForm` (sorted intervals as exact bit
  patterns, NaN and zero flags) lies in its own; lenses and `mul` without an exact form are opaque, with a reason. Exact
  widenings (F2): `f32 → f64` (every `f32`, ±0, ±inf, and NaN included, is an `f64`; the form widens exactly), and
  integer → float where every value the source can hold is exact (|v| ≤ 2^24 for `f32`, 2^53 for `f64`, or larger values
  provably multiples of a sufficient power of two from the form's residues; decided at expansion for primitives, from
  the published `IntDomain` form for wrappers; a refutation names the first inexact value). Typekin computes a float
  only where the conversion is exact: `f64 → f32` `Within` and `typekin` friends and float `Rescale` are targeted
  errors, and an integer target rejects a float source at the capability (F3).
- `Rescale` friends (`_(Source) -> Rescale`, ADR 0027) map the source's hull linearly onto the target's and construct
  through `_rescaled`, which keeps a `debug_assert!`. Both hulls must be one interval at every pointer width: the
  target's and a primitive source's are decided at expansion, a wrapper source's from its published domain in an
  associated constant rustc evaluates with `typekin-proof`'s `rescale` engine (forced like a `Within` proof). Rounding
  is the wrapper-wide `round` (`half_away` by default); the map is exact for every integer type up to `u128`/`i128` (a
  256-bit product where a span exceeds 64 bits). Floats have no `Rescale`: a float target or source is an error. A
  target with `refine`, callbacks, or holes is an error. An unvouched wrapper source's mapped value is clamped to the
  target's hull, so it never panics. `Rescale` grants no `Make`.
- `make_clamped` and `from_f64_clamped` (overlay-only flags, ADR 0027) exist where the accepted domain is one interval
  at every pointer width (floats: `ResolvedFloatDomain::interval`, NaN excluded; `from_f64_clamped` is integer-only),
  and nowhere else. `nominal`, circular overlays, and bitflag value types have none. They build without validation
  behind a `debug_assert!`; float `make_clamped` panics on NaN, so the `checked` overlay leaves it out.
- Every validated integral, float, and bitflag value type with a const `try_make` gets a literal macro named after the
  snake-cased type (`lit_name` overrides; `without = lit_macro` removes it). `name!(v)` checks `v` in a block-level
  `const` item named with the declaration's hash (reported by `cargo check`); `name!(const v)` uses an inline `const`
  block for generic contexts, and a generic type's `name!([Args]: v)` names its arguments. Below `pub` the macro is a
  `macro_rules!` made path-addressable by a `use`; `pub` types export it with `#[macro_export]` and re-export it beside
  the type (absolute paths to macro-expanded exports are rejected by rustc). The expansion names the type as written,
  and a check against its published domain (`const _: () = assert!(<Type as IntKin>::DOMAIN.declaration() == HASH);`,
  `FloatKin` and `TextKin` alike, ADR 0034) rejects a different type of the same name; the export is then
  `__typekin_{name}_<hash>`, the hash of the type's name and its location (the file relative to `CARGO_MANIFEST_DIR`,
  line, column), so the same in every checkout. Two `pub` declarations at one location (a `macro_rules!` expanded twice)
  are a typekin error at the second that recommends `lit_path`. With `lit_path` (a crate-relative path) the expansion
  names `$crate::…`, a check beside the type proves the path names it (no guard), and the export is `__typekin__{name}`
  plus `__{module}` per module of the path (ADR 0034). Names, derived or `lit_name`, that are keywords or shadow prelude
  macros are rejected.
- Text gets one too (ADR 0034), by default where its whole validation is typekin's const code (a literal `domain` or
  declarative constraints) and `konst_text_access` is on; `valid` callbacks leave it off (explicit `with = lit_macro`:
  rustc reports a non-const callback), and `parsed`, `konst = none`, or `konst = read` beside callbacks with it is an
  error. `name!("lit")` is an expression, not a constant: the hidden `const fn` check (`__typekin_literal`, validating
  as `try_make` does, a reason forgotten rather than dropped) returns `Option<__{Type}Literal>`, a proof with a private
  field declared beside the type; a `const _` item checks it for `cargo check`, an inline `const` block yields it, and
  `__typekin_literal_proven` builds the owner from it behind a `debug_assert!`: at runtime, or for a `&'static str` text
  as a `const fn` (by `konst_try_make`), so `name!("lit")` is then a constant (ADR 0031). The expansion reaches both
  functions through the type: in the stable modes through the handle `__TYPEKIN` and the carrier (the one handle left,
  until const trait methods stabilize), under `konst = nightly` through the const trait methods `TextKin::literal` and
  `TextKin::literal_proven` (ADR 0026).
- Float domains use float constants (`fNN::MAX`, `fNN::consts::PI`, emitted through `::core`). Ranges, rosters, and
  multiples reject NaN; complement is taken within the type, so `!{0.5}` admits NaN. A domain that rejects NaN (decided
  at parse time, type-independently) makes the type NaN-free: only then, and only with a private value field, are `Eq`,
  `Ord`, and `Hash` generated; explicitly requesting them otherwise is an error. `Hash` hashes `to_bits()` and adds
  `+ 0.0` only when the domain admits both zeros. Float divisors must be exact decimals. With a private value field, a
  `core_float` query (`is_nan`, `is_normal`, …) returns a constant when every sign-and-`FpCategory` class the domain may
  admit gives the same answer; keep that analysis a sound over-approximation and keep the sampled soundness tests.
- Infallible operators and untrusted friend construction panic on invalid results. Integral `try_make`, `try_map`, and
  `try_of` return the rejected raw value; `try_map` validates only the final mapped value, while `map` panics on
  failure.
- `text` must not expose `DerefMut`, `AsMut<str>`, `&mut String`, or another alias that can leave a live wrapper
  invalid, whatever its owner. Checked mutation (a `String` text only: `map`, `+`, `try_push` …) consumes the wrapper,
  mutates its `String`, validates, and returns `Result`; on error it drops the candidate rather than returning or
  restoring the original. String operations can still panic on invalid indices or UTF-8 boundaries.
- A text's owner (`TextOwner`, ADR 0031) is decided once from the field type, and every capability that differs is a row
  field or method of it, never a `match` on the field type in an emitter: `Box<str>` and `Arc<str>` have no edits,
  `capacity`, `into_bytes`, or `EMPTY`; `&'static str` is `Copy` and has no `FromStr`, `try_from_str`, `TryFrom<&str>`,
  `TryFrom<String>`, `From<&str>`, or `Deserialize` (Serde generates `Serialize` only). What an owner cannot have is off
  by default, and an explicit `with` of it (`from_str`) is an error at the flag; `konst` makes `const` only what the
  owner can (`TextOwner::allows`). A `&'static str` text's `try_make`, `is_valid`, `into_inner`, and literal constructor
  are `const` by `konst_try_make` (stable, on under `konst = stable`), so its literal macro yields a constant; `parsed`
  beside it is an error under `stable` (`konst = read` accepts it), a non-`const` callback rustc's.
- A text item's own `#[derive(Default)]` (written below the attribute; bare or `core`/`std::default::Default`) is
  consumed (`zz_lib::take_derive`): a derive inside the private module would build `""` without validation. typekin
  generates `Default` as the owner's empty text without a runtime check, and `pub const EMPTY: Self` where that is a
  constant (`String`, `&'static str`; a `Box<str>` or `Arc<str>` `Default` allocates and is never `const`), decided at
  expansion: allowed without validation or with a `domain` holding `""`, an error at `Default` otherwise, and always an
  error with `valid` callbacks. For those, the opt-in `with = default_or_panic` (instead of the derive) generates a
  `Default` that runs the callbacks on `""` inline and panics on rejection, without `EMPTY`; beside the derive or
  without callbacks it is an error.
- An integral or float item's own `#[derive(Default)]` is consumed the same way (`Cfg::derived_default`, checked in
  `settle_default` once the domain is resolved): typekin generates `Default` from the primitive's default (`0`, `+0.0`)
  without a runtime check and without bounds on generic parameters, allowed when the domain admits zero at every pointer
  width and there are no callbacks, an error at `Default` otherwise. With callbacks, `with = default_or_panic` validates
  zero at runtime and panics; beside the derive, without callbacks, with a domain rejecting zero, or at the `checked`
  overlay it is an error. A bitflag value type takes the flag through its nested `integral = [..]`. Neither family gets
  a zero constant.
- Every generated `Default` (text, integral, float) is a `const impl` by the nightly-only `konst_default` (integral and
  text; text falls back to its `text` master), so `konst = nightly` turns it on and the caller needs `const_default`.
  Its validation is written inline, never through a helper whose constness another flag decides.
- The generated API cannot prevent direct access to a caller-declared public field. Keep validated value fields private
  for an external invariant boundary.
- Every single-field wrapper has `raw()`, always generated and always under that name (ADR 0018): a `Copy` field by
  value (integral and float `const fn raw(self) -> P`, a `&'static str` text's `&'static str`), any other by reference
  (an owned text lends `&str`, `const` where its `as_str` is). Generated code and other typekin types read the value
  through it; there is no key that renames or removes it.
- Hiding is always on for `integral` (and its overlay entry points), float, `text`, the `bitflag` root, and `packed`,
  and no key configures it (ADR 0013): the item, its generated code, and its embedded tree move into one private module
  (`__` + snake-cased name) that holds the item first, then the rest, and `$vis use` re-exports the type (bitflag: enum
  and value type) and the tree's nodes. No caller name reaches into the module by import: there is no `use super::*`,
  except `#[cfg(doc)]` for intra-doc links. Every caller path typekin writes there is anchored where it is emitted
  (`zz_hide::Anchor`): anchored paths and primitives stay, a first segment that is a prelude name, `core`, `alloc`,
  `std`, a generic parameter of the item, or a tree node stays bare, and every other path gains `super::`. So a bare
  path into a dependency crate (`uuid::Uuid`) fails to resolve (write `::uuid::Uuid` or import it), and a macro call
  where a path must be anchored (a discriminant `consts!()`) is an error. A private field is then unreachable even from
  the defining module. The item's visibility is re-anchored one level deeper (private → `pub(super)`), never widened.
  `self::`/`super::` paths in the configuration and item gain one level, except inside visibilities (`pub(in …)`): those
  stay as written, and each consumer re-anchors them where its item lands (`inner_visibility`: hidden fields, tree
  nodes; tree re-exports use them as written). String literals are not rewritten; the attributes an item takes hold no
  paths in strings. Types whose names snake-case alike (`HTTPServer`, `HttpServer`) cannot be hidden in one module (both
  declare `__http_server`, E0428); that is a documented limitation. `HideIn::Off`, the unhidden expansion, is reachable
  only from typekin's own tests: an unhidden private field lets the defining module store a value outside the domain, so
  an integral wrapper does not own it (`Cfg::owns_value`) and its generated code trusts no stored value. Fn-local
  declarations cannot see fn-local items from the module; that is rustc's error, not a typekin diagnostic.
- Every hidden expansion declares a carrier `{Type}Items` beside the item (ADR 0001, ADR 0026): a zero-sized `pub`
  struct with the item's generic parameters, which only typekin's code names. Every item only typekin's code calls is an
  unprefixed associated item of the carrier, never of the type (`or_panic`, `proven`, `within`, `is_valid`, proof
  constants, …), since a caller's inherent item of the name anywhere in the crate would collide with one on the type.
  The type's own expansion names the carrier directly; other expansions read what a type publishes only through its
  `Kin` trait. The one exception is a text type with a literal macro in the stable modes: it gets
  `#[doc(hidden)] pub const __TYPEKIN`, the carrier, through which its literal macro reaches the literal functions.
  Carrier bodies write the type as `Type::<Args>` where its own impls write `Self`.
- Integral `typekin` friends (`friend = typekin _(Source) -> Make`, also with `Math` or `Bit`) take a typekin integral
  source and convert through its raw value (`raw()`, never `Into`): `Make` tests that the value fits the target's raw
  type before the `as`, then skips each conjunct of the target's validation that the source's published domain implies
  (hidden per-conjunct constants calling `typekin-proof`'s `implied` engine, whose table tier runs each callback only on
  values the conjuncts and earlier callbacks passed) and validates the rest; with `Rel`, `Math`, or `Bit` those
  constants also fail where the source can hold a value outside the target's raw type. With `via Bar` the friend
  converts into `Bar` with `Into` and reads `Bar`'s raw value and published domain. Float `typekin` friends skip what
  the source's `FloatDomain` implies, by the subset engines of `Within` (F5, from F1's and F2's sources). Text `typekin`
  friends (`-> Make` only, `Source` a typekin text type) convert through `Source::into_inner`, then to the target's
  owner (the private `TextOwnerInto`: moved for the same owner, else `From` or a copy through `&str`; an owned source of
  a `&'static str` target fails a `const` check on the owner of its `TextKin` domain), and skip the implied part of
  validation when every literal of the source's domain (`values()`) lies in the target's literal domain, or when the
  source's published length and characters (`length()`, `chars()`) or literals satisfy the target's declarative
  constraints (hidden constants evaluated by `cargo check`); `parsed` and `valid` callbacks are never implied and still
  run. A source with a visible field publishes no literals, every length, and every character. Implied checks are
  skipped only where the source's domain is vouched (`DOMAIN.is_vouched() && implied[n]`, ADR 0025); an unvouched source
  is fully validated.
- Serde is opt-in with `with = serde`, or on a bitflag root with `serde = auto | name | value`; consuming crates supply
  `serde` directly. Deserialization is an ingress and must revalidate. A bitflag's `auto` uses text for human-readable
  serializers and raw bits otherwise.
- Unsupported attributes and combinations must produce a targeted macro diagnostic, not be ignored or silently
  downgraded.
- A typekin type accepts a key exactly where it uses it and lets its value change something; a key it does not use, or
  whose value it does not let the caller choose there, is an error at the key. This is the one rule for which family or
  site takes which key: do not record per-family lists of rejected keys elsewhere, and when a family starts using a key
  (as `text` and `packed` did with `unsafe_code`, which decides whether they vouch), it accepts it.
- An annotated item takes only the attributes typekin handles (integral and its entry points, float, text, bitflag,
  packed; `tree` and `friends` items are not checked). rustc hands typekin every attribute below its own, and inert ones
  above it, as the item's attributes, so one shared check (`zz_lib::check_attributes`, after `take_derive`) sees them
  all: doc comments and lint attributes (`allow`, `expect`, `warn`, `deny`, `forbid`) on the item, its fields, and its
  variants (packed fields: doc comments and their position), and on the item `#[derive]` of a standard trait only where
  the family's `ITEM_ATTRS` row names the flag of typekin's own and that flag is off (`without = debug` beside
  `#[derive(Debug)]`). Anything else, a `#[repr]` or another macro's attribute or derive included, is an error: it could
  reshape the type or build it without validation.
- `packed` (hidden, exporting the record and its values struct) takes a non-generic named-field struct and an unsigned
  fixed-width `repr` (no `usize`). Fields are typed: `bool` takes one bit, a primitive integer exactly its width, and a
  typekin integer type (integral wrapper, bitflag value, packed record) any window that provably holds it. Windows are
  proven, never masked: each wrapper field gets a constant rustc evaluates during `cargo check` (`typekin-proof`'s
  window check over the field type's `IntKin` domain) that its raw type is at least as wide as the window and, when
  wider, that its 8-bit table (exact; below 8 bits, where published), else its form, lies in the window's range (signed
  raw types sign-extend on read); a packed record's form is the hull of its claimed bits, `0..=` their mask. Unclaimed
  bits are zero, so the representation is canonical and raw `Eq`/`Hash` are field equality. `make` and `with_*` never
  validate vouched fields: they build behind a `debug_assert!`, through the same safe storage path as every other
  constructor; an unvouched wrapper field's value is masked to its window on encode, and `make`/setters then validate
  the record in release (panicking with its ingress message). Raw ingress (`try_make`, Serde) validates through one
  generated callback: unclaimed bits, then each wrapper field's `try_make`. Getters re-check through the field's
  `try_make` with an unreachable `Err`, which LLVM folds when the window implies validity (`within_read` is gone: the
  stable modes match on `try_make`, `konst = nightly` calls the const trait method `IntKin::read`). `with = non_zero` is
  opt-in: validation also rejects zero, and a constant proves some vouched field excludes zero, so `make` cannot panic.
  Encodings are typekin built-ins (v1: natural only); no user codecs. `unsafe_code` decides only whether the record
  vouches for its published domain (U8): packed writes no other `unsafe`.

### Make ownership and capability explicit

- Friend conversions consume the friend and return the relation by value. Do not restore blanket forwarding through `&T`
  or `&mut T`. Friendship is an infallible contract; use Rust's `TryFrom`/`TryInto` for expected rejection.
- Every type with `Make` friends has `try_of`, and the friend `Make` trait `try_make`, with and without `checked` (ADR
  0052), reporting what the type's `try_make` reports; without it they sit beside `of` and `make`. The shared protocol
  emitter owns both (`Construction::reporting`: `_or_err` instead of `make`, or a reporting constructor beside it;
  `TryMakeWith` per friend: the target's, a `typekin` friend's own so implied checks stay skipped, or `Ok` of a `Within`
  friend's `make`). `of` and `try_of` always exist, except on a packed record's core (`Cfg::without_of`).
- Root integral friends recognize `Make`, `Math`, `Bit`, `Rel`, `Within`, and `Rescale`, and the `typekin` marker.
  `Math` implies `Make` and `Bit`, `Bit` implies `Make`, and `Rel` enables comparisons with `Copy` friends. `Within`
  implies `Make` and changes how `Make` constructs; it has a protocol trait only under `checked`, where it keeps `of`.
  It converts through the source's raw value (a `via` friend through its `via` type's, after `Into`), so an explicit
  conversion beside it is an error; so does `Rescale`, whose own trait's `make` rescales instead of using the seal
  conversion.
- The wrapper's own primitive is a friend without being declared (ADR 0024): `Cfg::primitive`, `Math`, `Bit` (integers),
  and `Rel` by default, each overlay's `OverlaySpec::primitive` replacing it (`Rel` under `limit`, nothing under the
  other restricted overlays), plus `Make` for an unvalidated wrapper (and every primitive that casts into it safely);
  the wrapper is its own `Make` friend for `of`. A declared friend only adds capabilities; no flag removes them. The
  friend protocol emits each capability trait where something uses it (a friend holding it, an operator slot dispatching
  on it, `of`), the seal where a trait or the wrapper's own friendship needs it.
- Each `Rel` friend `R` gets its own `PartialEq<R>` and `PartialOrd<R>`, never one impl over a parameter, so a caller's
  own comparison with another type compiles beside them (ADR 0020). A friend type naming the wrapper's generic
  parameters bounds them on `R: Seal + Copy`; a concrete friend's on `R: Copy` alone, which a friend without `Copy`
  makes false, so rustc reports only that and skips borrow-checking the body. A declared friend's `Copy` is also
  asserted where it is declared (`zz_friend::assert_copy`), so a `Rel` friend without `Copy` fails there, even where
  nothing compares with it.
- `W == P` is the wrapper's own primitive's `Rel` friend impl. The primitive compares on the left only with
  `with = primitive_left` (off by default; ADR 0024): typekin then emits `PartialEq<W> for P` and `PartialOrd<W> for P`
  beside the friend impls, under the same comparison flags and constness (the orphan rule allows them because `W` is
  local); without the primitive's `Rel` the flag is an error. By default they are absent because an impl on a primitive
  breaks inference (`byte == "5".parse().unwrap()`, E0283) in every crate that links the wrapper's. Only the raw
  primitive gets them; another `Rel` friend may be a typekin wrapper whose own friend impls could overlap.
- Same-type comparisons are core's derives wherever typekin can derive them (`Cfg::derived_comparison`, ADR 0019),
  `derive_const` where each is const: `PartialEq`, and on integers `Eq`, where `==` is structural
  (`Cfg::structural_eq`), so constants match as patterns; `PartialOrd`, and on integers `Ord`, where ordering is too
  (`Cfg::structural_ord`: not niche storage, which encodes the value; enum storage's enum derives the same comparisons).
  The wrapper is then not its own `Rel` friend, not even when declared (`_(Self) -> Rel`), since those impls would
  overlap the derive. Generic wrappers (a derive would bound the parameters), a bitflag value type the user declares,
  and pattern storage (a pattern type has no `PartialEq`) keep comparing with themselves as a `Rel` friend; what is not
  derived is written by hand. A float has no derivable `Eq` or `Ord`, and derives `PartialOrd` only off AArch64 and ARM:
  there core's default `ge` costs instructions, so every float `PartialOrd` impl writes `lt`, `le`, `gt`, and `ge` out
  (`impls::explicit_float_order`, guarded by `test_partial_ord_asm.rs`). Text derives all four.
- Integral and float wrappers are always `Copy` and `Clone`, typekin's (ADR 0019): generated code reads
  `Self::raw(*self)`, a `Rel` friend's `Copy` is asserted, and packed values structs derive `Copy` over their fields.
  There is no `copy` or `clone` flag on them (unknown flags), and an item's own `#[derive(Copy)]`/`#[derive(Clone)]` is
  the unsupported-attribute error. `PartialOrd` needs `PartialEq` in the settlement's `REQUIRES`, like `Eq` and `Ord`.
- Text recognizes `Make` and `typekin` `Make` friends; it compares with itself (derived) and, by `PartialEq<str>` and
  `PartialEq<&str>`, with a string slice on its right (never mirrored: an impl on `str` reaches every `str` comparison
  in the consumer's crate), so a `Rel` friend is an error, and so is a friend without capabilities. Its `TextMake` trait
  (in a facet mode, the facet crate's `Make` and `TryMake`) has `make_text` (for `of`, panicking) and `try_make_text` (for
  `try_of`, `try_make`'s error). Bitflag's root friend protocol controls enum-left operations; its nested integral
  friends control value operations and use integral capabilities, `Within` included.
- Float friends: `Math` implies `Make` only; `Bit` and `Rescale` are rejected. `Within` and `typekin` require an exact
  source as in ADR 0026. Primitive friends without a written conversion convert with `as` (a written one is always
  called), so `Make` may round, while `Rel` and `Math` need a lossless source. Integer primitive friends likewise:
  `Rel`, `Math`, and `Bit` need a source lossless at every pointer width (else an error at the capability), and `Make`
  from a wider one tests the value against the raw type's range before the `as` and fails on it as on an invalid value,
  never storing a truncated value.
- Same-type integral arithmetic and bitwise operations are controlled by `self_math` and `self_bit`, not by declaring
  the wrapper as a friend.
- Prefer consuming transformations over cloning or rollback allocation.

### Preserve overlays, operators, and storage

- Integral overlays are layers (ADR 0014), like a layered filesystem: the base is typekin's defaults, each overlay in
  order applies its settings, and for each setting it either has a say (on, off, or a value) or none (the layer below
  shows through). Its body's `with`/`without` belongs to its layer, on top of its own settings; the root
  `with`/`without` is the top layer. A later overlay with a say brings back what an earlier one removed
  (`[point, circular]` is circular, `[circular, point]` keeps only `-`, `[nominal, int]` gets int's operators and
  ordering but keeps nominal's conversion and formatting removals). Conflicts are checked on the resolved result, at the
  overlay that set the later of the two (a counter API with circular arithmetic). No overlay is not `int` (an empty
  list). `sequential` uses checked arithmetic; `circular`, `delta`, and `wrapping` wrap, on ordinary storage. `point`,
  `limit`, and `nominal` have no say about arithmetic; `nominal` keeps only identity (construction, `raw()`, `Eq`,
  `Hash`). Fixed-overlay entry points do not accept `overlay`. `circular` always has `precedes`; `delta` never does.
  Which operators, `map`, the counter API, the clamping constructors, and `range` exist is the overlays' alone (ADR
  0014): their flags are overlay-only flags, which `with`/`without` cannot name; each `OverlaySpec` row gives every flag
  its say (on, off, or none).
- `saturating` (ADR 0016; integers only) saturates `+`, `-`, `*`, `/`, their assignments, and `Neg` at the accepted
  domain's bounds: `Maker::compute` writes the primitive's `saturating_*`, then a clamp to the hull per pointer width
  (`Maker::saturation`, `clamped_to_domain`; the test of an end that is the raw type's own is left out), and the result
  builds through `_proven` with and without `checked`, so the form is never a `Result` except for a division whose
  divisor may be 0 (a same-type divisor of a domain without 0 may not), which fails as division does. The accepted
  domain must be one interval at every width without `valid` callbacks (an error at the first callback, else the
  domain). It turns on `+`, `-`, `*`, `/` and turns off `%` and the bitwise operators (`UNSATURATED`), and what
  `sequential` turns off besides (`SATURATING_OFF`). `checked_*` forms keep core's checked arithmetic and validate;
  `Step` (the `step` overlay) stops at the domain's ends.
- `counter` is `sequential` without `+`, `-`, and `Neg`, and it turns on the counter API (`COUNTER`: `FIRST`, `next`,
  `saturating_next`, `checked_next`; overlay-only flags no `with` names), in an overlay list beside the others; circular
  arithmetic in the resolved result rejects it (`[counter, sequential]` is sequential with the counter API). `FIRST` is
  the least value of the validation's `Within` form at each pointer width, built without validation; a validation
  without a form (callbacks) is an error. `next` is `self + 1` with checked arithmetic whatever the overlay's,
  validated, and fails as an operator does with and without `checked`; it skips validation only when the domain is one
  interval up to the type's maximum at every width (`successor_closed`, a sound over-approximation with exhaustive
  `u8`/`i8` tests). `saturating_next` returns `self` and `checked_next` returns `None` where `next` fails; neither
  panics on a failure nor changes its signature with `checked` (ADR 0021). All three are const by `konst_value`, which
  makes the validating helpers const too.
- The domain's extremes (ADR 0023; no flag): `DOMAIN.min()` and `DOMAIN.max()` of the published domain, the smallest and
  largest valid value, on every integral and float wrapper (`nominal` and bitflag value types included) where they are
  found, and `DOMAIN.text()` (`ValidationCfg::domain_text()`) beside them where a domain is written, in every mode;
  there are no inherent `MIN`, `MAX`, or `DOMAIN` constants and no facet `Bounded` trait. They are built without
  validation like `FIRST` (integers from the `Within` form per pointer width, the raw type's extremes without a domain;
  floats from `ResolvedFloatDomain::extremes`: the next representable value at an exclusive bound, infinities at open
  ends and without a domain, `+0.0` over `-0.0`, never NaN), as one `facet::base::DomainConsts` that `with_extremes` is
  written from. Where they cannot be found (callbacks, no form, a float lens or `mul`, NaN only) all three are `None`,
  and nothing is an error: a consumer unwraps in a constant (`const { Port::DOMAIN.min().unwrap() }`) and fails there.
  `text()` never stands without `min()` and `max()`.
- `limit` is `int` without operators (`ADDITIVE_MATH` beside the restricted math), `Neg`, `core_*`, and the fallible
  conversions (`FALLIBLE_CONVERSIONS`: `TryFrom`, every `try_into_*`). It keeps linear ordering, the lossless
  conversions, and comparison with its primitive (its `OverlaySpec::primitive` is `Rel`). Like `point` it selects no
  arithmetic.
- One root configuration builds every operator's slots (ADR 0020): its `produce` and its overlay's arithmetic apply to
  every right-hand side (the wrapper, its own primitive, every friend holding the slot's capability). Each right-hand
  type gets a concrete `{Op}<Rhs>`, and where the output is `Self` and the `assign` flag is on a concrete
  `{Op}Assign<Rhs>`, both forwarding to its `{Op}Rhs` impl; never a blanket impl over a parameter, so a caller's own
  `{Op}<Other>` compiles beside them, also on a generic wrapper (ADR 0020). A right-hand type with an output or an
  arithmetic of its own (`point ± offset` beside a generated `point - point`, `Current * Voltage = Power`) is the
  caller's hand-written impl, which builds through `make`/`try_make`; there is no per-right-hand-side configuration. An
  assignment exists only beside its operator (`math_*`), and `without = assign` removes every one (ADR 0020); an
  explicit `with = assign` needs a `Self` output, a level that may panic, and an operator to stand beside. An assignment
  is `const` exactly when its operator is.
- `produce = callback(_) -> Type` calls the callback once on the operation's raw result (`fn(Raw) -> Type`), computed
  with the slot's arithmetic but never validated as `Self`: a point's difference is not a position, so only the target
  validates. Under `checked` it fails only where there is no result. `produce = P`, the wrapper's own primitive, outputs
  that raw result without a callback (a different primitive is an error); no overlay defaults to it. A non-`Self` output
  disables incompatible assignment operators.
- The `checked` overlay (ADR 0008) sets the internal `PanicAt::Nothing`: generated code may then panic on nothing. It
  selects no arithmetic and combines with any overlay in either order; bitflag's `integral = [..]` takes no overlay, so
  it has no checked form. Under it: operators output `Result<T, Option<Raw>>` (`error = Name`: `Result<T, Name>`)
  through the private `_or_err(Option<Raw>)` (`Some(raw)` invalid, `None` no result); `Maker::compute` checks every
  failure (`sequential` and `int` overflow, division by zero, `MIN / -1`), so the type's generated API cannot panic.
  Every operation result is validated (no closure proofs, no `_proven`, no `_or_panic` on validated types), except a
  `saturating` one, which is never invalid (above). A function never changes its signature with `checked`: one that
  would have to panic is omitted (`translate` returns `None`: `of` over every friend, leaving `try_of`, which every type
  has; `map`, assignments, validated `core_*` and `float_math` forwards, `ilog*` where division is checked), and
  `Sum`/`Product` are impls on the `Result`. A `Within` friend's `make` cannot fail (a `via` friend's included), so `of`
  stays for them: the protocol then declares a `Within` trait whose `make` builds through `_within`, while `Make` has
  `try_make` alone. Explicit assignments, `proven`/`prove`, and `float_math` are errors.
- Typekin's validation runs in every build; rustc's own checks stay rustc's: overflow and shifts past the bit width
  follow Cargo's `overflow-checks`, and `/ 0`, `MIN / -1`, and text index errors panic in every build with rustc's or
  `String`'s message. No key changes who checks (ADR 0009); the `checked` overlay reports every failure as `Err`.
- `storage = default | enum | narrow | niche | pattern` (wrapper-wide; integral, its entry points, bitflag's nested
  `integral = [..]`; floats take only `default`) chooses how a private field is stored. Omitted, it is automatic: an
  integral domain excluding zero selects `NonZero` storage (there is no `with = non_zero`), and an integral whose value
  field it owns (`Cfg::owns_value`) and whose validated domain has one hull at every pointer width, of at most 256
  values and narrower than the raw type, is stored `deny`, never on bitflag value types. `default` keeps the primitive
  (or `NonZero` for a domain without zero), never enum. `enum` asks for enum storage (also under `deny`, up to 256
  values). `narrow` (changes `size_of`) stores the narrowest primitive of the same signedness holding the hull, under
  `unsafe_code = allow` for a hull of at most 256 values an enum over it (so `Option` keeps the size); it is rejected on
  bitflag values. `niche` (ADR
  0034) stores a domain that admits 0 and excludes a value at every pointer width in `NonZero` with an excluded value
  moved onto 0 (`!raw` for unsigned `MAX` or signed `-1`, `raw ^ MIN` for signed `MIN`, else
  `raw.wrapping_sub(e)`, per pointer width where that differs); reads decode and writes encode only in
  `StoragePlan`. `pattern` (U6) stores `core::pat::pattern_type!(raw is lo..=hi)` over the hull (same at every
  width, any size); it needs `with = nightly`, `unsafe_code = allow`, and the caller's
  `#![feature(pattern_types)]`, typekin writes its `Copy`/`Clone` and `==` by hand (no structural `PartialEq`),
  and bitflag values reject it. Rewritten storage (enum, narrow, niche, pattern) requires a private field and
  `raw()` still exposes the primitive; it also rejects `AsRef<raw>` (an explicit `with = as_ref` beside it,
  automatic enum storage included, is an error naming `storage = default`); `NonZero` storage has `AsRef<raw>`
  only under `unsafe_code = allow` (U7; requesting it under `deny` is an error). `without = non_zero` suppresses
  the `NonZero` choice, not the declared domain's validation.
- The annotated integral or float item's documentation gets generated paragraphs after its own doc comments
  (`Maker::type_docs`, ADR 0012): `# Domain` on every validated type (`ValidationCfg::summary`: the accepted domain as
  written, the callbacks, `refine`'s published domain, and whether failing operations panic or, under `checked`, nothing
  does) and `# Layout` where the stored bits are not the raw type's or reads assume a hull (`StoragePlan::layout_doc`:
  what is stored, the valid bit patterns, that other bits are undefined behavior which rustc's `improper_ctypes` lints
  do not flag, and the key that keeps the primitive). Change them with the storage or validation they describe.
- Floats accept only the `int`, `point`, and `checked` overlays and reject integer-only flags (`bit_access`, `core_bits`
  … `core_strict`, `core_ascii`, bitwise operators, binary/octal/hex formatting, `non_zero`, `proven`,
  `max_proof_budget`; `storage` other than `default`). `point` dispatches on its field's type. Float-only flags
  (`core_float`, `float_math`, `sum`, `product`) are rejected on integers; `fmt_exp_lower`/`fmt_exp_upper` are opt-in
  for integers. Float `Sum`/`Product` fold from the first item, as `core` computes them, and yield `+0.0`/`1.0` for no
  items (`core`'s empty sum is `-0.0`, which a domain admitting `+0.0` but not `-0.0` would reject).
- Float-to-integer `try_into_*` use the `as` round trip alone when the target's `MAX` is exact in the float and add
  `r < 2^bits` otherwise (per pointer width for `usize`/`isize`); `as` alone would saturate or round. Integer-to-float
  conversions are `into_*` where every value is exact and otherwise `try_into_*` with the round trip plus `t < 2^bits`,
  because `MAX` can round up and saturate back. Bounds are emitted as exact decimal literals (`f32::INFINITY` for
  `2^128`).
- Lossless conversions (`into_*`, `From`, the lossless `try_into_*`) are decided per pointer width against every value
  the wrapper can hold: the raw type's range, or with a private value field the bounds of the API domain's `Within` form
  (`Maker::held`; `refine` does not narrow them). A visible field or a domain without a form keeps the raw type's
  conversions. The trait impls sit on the primitive (`From<W> for u8`, `TryFrom<W> for u8`; ADR 0018), and core's
  blanket impls give the wrapper `Into` and `TryInto`; there is no ingress `TryFrom<u8> for W` (`try_make` is that API).
- The integer forwards come in groups, one table each (ADR 0018): `core_bits` (bit queries and operations, `BITS`),
  `core_bytes` (byte order), and `core_math` (`abs`, `pow`, `div_euclid`, `midpoint`, …) are on by default;
  `core_wrapping`, `core_saturating`, `core_overflowing`, and `core_strict` are opt-in; the restricted overlays turn
  them all off (`SATURATING_OFF`). The operators' checked forms follow the operators and `checked_all`, not a group.
  `bit_access` (unsigned only) has the parts `byte{i}`, `word{i}`, `dword{i}`, `qword{i}` and no halves, and its impl is
  emitted only when it has a part.
- `with = core_ascii` (opt-in, `u8` only; an error elsewhere) forwards `u8`'s stable ASCII methods from the `CORE_ASCII`
  rows; the case conversions return a validated `Self`.
- Signed integers and floats get `Neg` by default except under `point`; integer `Neg` follows the overlay's arithmetic
  (primitive, wrapping, or checked). Unsigned integers and bitflag value types (the complement of a set of flags is
  `Not`) have none.
- `Neg` and `abs` skip validation only when the resolved domain proves the result valid: symmetric atoms for `Neg`, and
  additionally non-negative intervals and positive predicates for `abs`, with no callbacks and the generated
  `_or_panic`. The proof is structural per atom and must stay conservative.
- Bitflag takes a non-generic enum with unit variants, at least one; its numeric representation is the required
  `repr = Type`, and a `#[repr(..)]` on the enum is an error (typekin writes it). The enum always derives `Clone` and
  `Copy`, and the value type always has its integral impls; the value type, its errors, and its parse error take the
  enum's visibility. A variant named like a constant the value type gets (`BITS` with an inline `core_bits`) is an
  error.
- Bitflag's nested integral configuration uses only the default overlay and rejects non-`Self` output and nonzero
  storage. Its declared domain must include zero. Masks, queries, and iterators read raw bits (`KNOWN`, the variants'
  union) and never build `all()`; `from_bits` rejects unknown bits and `from_bits_truncate` clears them before
  validating. With validation, a `const _` per variant evaluates its constant, so `cargo check` rejects a flag the
  nested validation excludes.
- A bitflag value type is a set, not a number: its nested configuration clears `+`, `-`, `*`, `/`, `%` (their
  assignments follow) and the conversions to `f32` and `f64` beside `Neg` (`bitflag::parse_integral`); the bitwise
  operators and shifts stay. Of the `core_*` groups it keeps only `core_bits`; the others, `core_ascii` included, are
  errors in `integral = [..]`. Its methods have one name each, the `bitflags` crate's where it has one (ADR 0028); add
  no alias.
- Bitflag text uses an allocation-free retain grammar: names separated by ` | ` and hexadecimal unknown bits round-trip
  subject to nested validation. `Display` and the flag iterators follow the `bitflags` rule: a flag is named while the
  value holds all of it and the bits not named yet some of it, so a zero flag never is.

### Keep wrappers zero-cost

- Annotated integral, float, and text tuple structs have exactly one field: a primitive integer, `f32`/`f64`, and an
  unqualified `String`, `Box<str>`, `Arc<str>`, or `&'static str`, respectively. Generic integral and float declarations
  require a private value field and gain private zero-sized marker fields in generated code. Preserve their generic
  identity, bounds, variance, drop checking, and `Send`/`Sync` behavior without imposing extra marker bounds on
  generated `Copy` or `Clone`.
- Every wrapper is `#[repr(transparent)]`, and an item's own `#[repr]` is an error (ADR 0019). Generated wrappers must
  add no runtime state.
- `unsafe_code = allow | deny` (wrapper-wide) decides whether generated code uses `unsafe` where no safe form gives the
  same code: U1 `assert_unchecked` of the hull on reads of private fields, U2 `NonZero::new_unchecked` after validation,
  U3 `unchecked_add/sub/mul` for proven operations (U4 is a rejected form, ADR 0011), U5 enum storage built by a range
  test and `transmute` (narrow storage's enum by a cast and `transmute` after validation), U6 pattern-type storage
  written and read by `transmute` after validation (`storage = pattern`), U7 `AsRef<raw>` on `NonZero` storage by a
  pointer cast (to be replaced by `From<&NonZero<T>> for &T` once `rust-version` reaches 1.101), U8 the `unsafe` builder
  `vouched()` in the type's `IntKin`/`FloatKin`/`TextKin` constant, so targets trust the type's published domain (ADR
  0026). Each form keeps a `debug_assert!` of its assumption (U8: the verified forms). U1, rewritten storage, U3, and
  `proven` with every check a proof removes need a value field the wrapper owns (`Cfg::owns_value`: private, hidden,
  declared by typekin, so not a user-declared bitflag value type): a visible field can hold any raw value, so there
  every operation validates its result. The default comes from the declaring crate's manifest: typekin reads
  `[lints.rust] unsafe_code` of its `Cargo.toml` (`CARGO_MANIFEST_DIR`), following `[lints] workspace = true` to the
  workspace root's `[workspace.lints.rust]`; any level but `allow` makes `deny` the default for every typekin type in
  the crate, `allow` or no entry keeps `allow`, and the per-type key overrides it (`Cfg::generates_unsafe`;
  `StoragePlan::unchecked`). The default is not a Cargo feature: feature unification would change other crates' types.
  The kill switch is the environment variable `TYPEKIN_NO_UNSAFE`, set by whoever builds (CI, a certification build, or
  the workspace's own `.cargo/config.toml` `[env]`, which Cargo applies only to the build at hand, never to dependents),
  so a published crate cannot impose it; it is not a Cargo feature, since unification would let any crate impose it.
  `build.rs` prints `cargo:rerun-if-env-changed=TYPEKIN_NO_UNSAFE`, accepts only unset or `1` (any other value fails the
  build with a clear message), and sets a `cfg` the macro reads at its own compile time, so changing the variable
  rebuilds `typekin-macro` and re-expands every dependent. Never read the variable during expansion (untracked on
  stable; `proc_macro::tracked_env` is nightly-only); `RUSTFLAGS --cfg` does not reach proc macros under `--target`. Set
  to `1`, every typekin type of every crate in that build, dependencies included, expands as `deny`, overriding the key
  and the manifest (precedence: the variable, then the per-type key, then the manifest, then `allow`); it changes no
  mode. A per-type `allow` under it is overridden, not an error (a deliberate exception to targeted diagnostics: a
  switch that broke dependencies' builds would be unusable); requests that exist only with `unsafe`
  (`storage = pattern`, an explicit `with = as_ref` on `NonZero` storage) stay errors as under `deny`, naming
  `TYPEKIN_NO_UNSAFE` when it is the cause. Its cost covers dependencies too: narrow storage loses its enum (`Option`
  may grow), types stop vouching (targets validate at run time), and unchecked reads and arithmetic become checked.
  Development and certification builds then differ, so CI runs the tests with it set. `typekin-facet` has no `unsafe`, and
  `typekin-proof` only declares `vouched()`. A crate-root `#![forbid(unsafe_code)]` is invisible to the macro, so such a
  crate uses the manifest table or the per-type key; changing `[lints]` changes rustc's arguments, so the crate
  re-expands. The bitflag root forwards it to its value type, and on `text`, `packed`, and floats it decides only U8.
  `deny` publishes an unvouched domain instead of U8 and restores fully safe output (`NonZeroX::new`/`get()`, no
  unchecked arithmetic, no read assumption, enum storage by a `match`, narrow storage as the plain narrow primitive
  without its enum, no pattern storage (an error), no `AsRef<raw>` on `NonZero` storage); validated construction rejects
  `NonZeroX::new`'s `None` with the invalid values. Every generated `unsafe` block and impl goes through
  `zz_lib::unsafe_block` or `zz_lib::unsafe_impl`, which write the keyword and braces at the annotated type's name, so
  rustc's `unsafe_code` lint reports it there and a `#![forbid(unsafe_code)]` consumer sets the lint in its manifest or
  `unsafe_code = deny` on that type; never emit `unsafe` another way, and never `allow(unsafe_code)`. An unsound proof
  or a wrong storage hull is undefined behavior under `allow`: the prover and the facts the forms assume are verified
  once in `src/ztests/unit/t_domain_prover.rs` (ADR 0005); keep those sweeps, their reference evaluator, the Miri tests,
  and the operator sweep (`test_proof_sweep.rs`) passing. The `STORAGE` assembly case pins why U5 exists
  (`STORAGE_MATCH_OPERATIONS`).
- Continue using `#[inline(always)]` on small generated forwarding and conversion paths where the existing generators
  do. `#[track_caller]` and `#[must_use]` follow one rule (`zz_lib::FnAttrs`), never a per-function choice:
  `#[track_caller]` on every generated function and trait method whose body can panic (validation that panics, rustc's
  own checks, the `NonZero` zero test; transitively over generated callers, a proof's `debug_assert!` excluded), except
  `Sum`/`Product`, which only `core` calls, so the location would name `core`; and `#[must_use]` on every inherent
  function that returns a value whose type is not itself `#[must_use]` (`Result`, `impl Iterator`).
- Generated code is clippy-clean in the consumer's crate. A lint that a deliberate generated shape triggers
  (`__name @ _` bindings, explicit bound comparisons, `let ... else` in `const fn`, the caller's generics repeated as
  written) is a `zz_lib::ScopeLint` allowed on the type's lint scope; a generated item outside that scope (manual
  `Copy`/`Clone`, the literal macro's arms and anchor) carries the allows it needs itself. `cargo clippy --all-targets`
  over the `e2e` fixtures is the check; each `_exp.rs` expansion carries a header from `just expand` allowing the lints
  clippy exempts macro output from.
- Use `::core` in generated code where possible, also for prelude names and `derive` (`zz_lib::derive_attr`), which
  callers can shadow (`fx_shadowed_prelude.rs`). Text chooses `::std` by default and `::alloc` with `std = false`; the
  latter must remain usable in a `no_std` consumer with `extern crate alloc` and an unqualified `String` in scope.
- Avoid hidden allocation, copying, and dynamic dispatch. Text may allocate when its underlying `String` operation
  requires it, and its ingress from a `&str` or a `String` validates before it builds the owner, so a rejected input
  allocates nothing; caller callbacks and Serde backends are outside generated-code allocation guarantees.

### Constness is a caller-visible choice

- `integral`, `float`, `bitflag`, and `text` default to `konst = stable`, on every toolchain; typekin has no Cargo
  feature that changes it. Callers can explicitly choose `none`, `read`, `stable`, or `nightly`, and nothing else: there
  are no per-group flags (ADR 0010). Internally each generated item belongs to a constness group (`Konsts`, named
  `konst_*` in comments), and its `KonstRow` says whether `stable` enables it; `nightly` enables every group, `none`
  none. `konst` also picks between the two facet modes (`nightly` is the nightly mode; ADR 0041), never whether the
  facet is used.
- `read` (ADR 0010) is `stable` except that nothing calling code the user wrote is `const`, so a callback need not be a
  `const fn`: with `valid` callbacks (text: or `parsed`), `try_make`, `is_valid`, `next` and its relatives, the forwards
  whose result may fail validation (`fails`), the validating helpers, and a text's literal macro lose `const`
  (`Konst::read_skips`; integral `Cfg::konst_validating`), while `raw()`, the read forwards, `precedes`, `make_clamped`,
  and `message()` keep it. Without callbacks it equals `stable`. A `Within` target under `read` cannot prove a source
  through its own validation, so callbacks make the proof fail. `packed` rejects it (every accessor validates through
  the fields), and so does a bitflag root beside nested callbacks (its flags are constants validated by them).
- Integral and bitflag `stable` enable stable validation and value operations; `nightly` enables const trait
  implementations and nightly-only integer operations. Text `stable` enables read-only accessors (and a `&'static str`
  text's `try_make` by `konst_try_make`), while `nightly` enables supported owned operations; an owner turns off what it
  cannot make `const` (`TextOwner::allows`).
- Bitflag forwards its `konst` to its generated integral value.
- `math = core | std` selects float domain functions and the `float_math` API: `std` calls inherent methods;
  `with = nightly` selects `::core::fNN::math` instead (no_std, `core_float_math`; `MathProvider::Nightly`, which no
  `math` names) and turns `float_math` on, and `math` beside it is an error. `rust-version` is 1.97, the oldest stable
  that compiles the default integral output; float constness (rounding family and `mul_add` const, `sqrt` and friends
  not) follows it.
- `with = nightly` (ADR 0010) permits every nightly-only item that is no constness; `konst = nightly` stays separate.
  `funnel_shl`/`funnel_shr` (`core_bits`) exist only under it (`Gate::Nightly`). The `step` overlay (a modifier like
  `checked`; it needs `with = nightly`) emits unstable `Step` (the overlay-only flag `range`, even with `konst = none`),
  and nothing else does. `Cfg::settle_step` rejects it beside a circular overlay, callbacks, or `checked` where a step
  can fail, and on floats; `Maker::plan_step` where the accepted domain is not one interval at every pointer width. Over
  a domain, `forward_checked` validates (`None` past it), `forward_overflowing` clamps to the hull with the flag set
  (`Step`'s fold invariant), and `forward` fails as the overlay's arithmetic does (`saturating` clamps). It also selects
  `::core::fNN::math` for floats and permits `storage = pattern`.
- Typekin never drops `const` because of what validation calls: only `konst` decides (`read` by whether there are
  callbacks, never by what they do), and rustc reports a non-const call. The validating helper `_or_panic` is `const`
  iff a const item consumes it (`konst = nightly`, `next`, or bitflag's named values); unvalidated helpers stay `const`,
  and so do unvalidated `make` and `try_make`, which call `_or_panic` directly rather than through the `Make` friend.
  Keep stable use independent of nightly-only const support.
- Names state what happens: `_or_panic` panics, `_make` returns `Option`, `try_make` returns `Result`. `checked_op`
  (`checked_add`, …) is the fallible form of every operation, as in core, and validates its result. Paths that skip
  validation carry a warning word (`_proven`, `_within`), never `trusted`.

### Three expansion modes; facet traits are the default

- Every integral, float, text, bitflag, and packed declaration expands in one of three modes (ADR 0041), wrapper-wide
  (bitflag: on the root, forwarded to the value type; a packed core embeds it), selected without a new key:
  - **facet, stable const** (the default): implements the traits of `typekin-facet` at `::typekin::facet`, or at
    `external_path = PATH`, and forwards to them only where that costs no stable constness: every function `const` on stable
    in the inline expansion stays inherent and inline (its `Placement` stays `Inline`);
  - **facet, nightly** (`konst = nightly` beside the facet crate; `typekin`'s `facet_nightly`): everything through
    `const` facet traits (`konst_facet`);
  - **inline** (`without = external`): the inline expansion, naming no `typekin-facet` item; `external_path` beside it is an error.
- `with = nightly` (nightly-only items) is independent of the modes. No Cargo feature changes a declaration's mode:
  feature unification would let another crate change it (`TYPEKIN_NO_UNSAFE`, not a feature, changes `unsafe_code`,
  never a mode). A `typekin-macro` feature mirroring `typekin/facet` may only improve the diagnostic when the facet crate is
  missing.
- Every mode depends on `typekin-proof` (compile time only: associated constants and `const fn`s, nothing in the
  binary), so every mode publishes domains and supports every proof: closure proofs, `Within`, `Rescale`, `typekin`
  friends, packed wrapper fields. Generated code names `::typekin::proof` (`{external_path}::proof` with `external_path`), so types
  of different modes prove each other. Inline mode means no facet forwards, operator dispatch, facet friend protocol,
  or `Typekin` trait; their inline versions stay, and the mode needs only `typekin-macro` and `typekin-proof`
  (`typekin` with `default-features = false`).
- Placement is decided once per row, slot, and counter (`Maker::forward_placement`, `slot_plan`, `counter_placement`,
  and the `facet_forwards`/`facet_counter`/`facet_map`/`facet_conversions` predicates in `integral/cfg.rs`), by mode: the default
  moves only what is non-const anyway or has no inline form worth keeping, the nightly mode everything, inline mode
  nothing. The paragraphs below describe what moves where it moves ("in a facet mode").
- `typekin::prelude` re-exports the facet prelude (with `facet`) and the three `Kin` traits; examples and docs lead with
  `use typekin::prelude::*;`. Import `typekin::facet::Typekin` explicitly when needed: exporting it in the prelude would
  make the consuming trait method `raw(self)` win over an owned text's borrowing `raw(&self)`.
- The base trait `Typekin` (`Raw`, `Error`, the `FAILURE_*` message constants, `try_construct`, `raw`) mirrors
  `try_make` and `raw`; `Construct` exists only where `make` does. Impls write their bodies from the storage (the shared
  `try_make_body` and `make_body`), never by calling the public functions. `make`, `of`, `try_make`, and `raw` stay
  inherent `const fn`s.
- Everything the facet crate needs from a type is a public, documented trait item: never `#[doc(hidden)]` or a name that
  pretends to be internal.
- `konst_facet` (nightly-only, on in the nightly mode) emits `const impl`; the facet crate declares `const trait`s under its
  `nightly` feature (`facet_nightly` on `typekin`). Stable rejects `const trait` even where a `cfg` removes it, so the
  facet holds each trait in `zz_gen_stable.rs` and `zz_gen_nightly.rs` and loads one. A group the facet crate provides is
  as `const` as its impls.
- In a facet mode, a moved function's inherent form is not emitted; its facet trait (`TryMap`, `Map`, `CoreBits` and
  the other wrapper row traits of `facet::rows::ROW_TRAITS`, `TryIntoPrim`, `Counter`) is implemented instead, with an
  empty impl unless a body depends on the domain (a closed row, a lossless target, a `successor_closed` counter
  overrides with its inline body). The facet crate builds only through `try_construct` and panics only through
  `facet::fail(Self::FAILURE_*)`, so what it cannot express stays inline: the forwards and counter under `checked`
  (`Cfg::facet_forwards`, `facet_counter`).
- In a facet mode, the friend protocol is the facet crate's (`Seal`, `TryMake`, `Make`, `Math`, `Bit`, `Rel`, `Within`,
  `Rescale`), each `<W, Token>` with the item's `Token`, a `pub` zero-sized type in its `const _` scope that nothing
  outside can name (a bitflag root has its own, `FlagToken`): the expansion declares no protocol trait, implements the
  facet's for each friend (empty `TryMake`/`Make` unless construction differs: a `typekin` friend's implied checks, a
  text friend's `make` message), and `of`/`try_of` bound on `facet::Make`/`facet::TryMake` (integral, float, bitflag values,
  text).
- In a facet mode, operators dispatch through the facet crate: the wrapper implements `Aspects` (`Arith`: `Primitive`,
  `Wrapping`, `Sequential`, `Saturating`, `Float`; `Level`: `Panics` or `Reports` with `Reported`; `Produce`:
  `Validated`, `RawResult`, or a generated `Producer`) and `Saturation`, and each slot is an empty `{Op}Slot<R, Token>`
  marker, whose one facet impl of `{Op}Rhs<R, Token>` holds the body; `Unary<Token>` and `Shift<Token>` take the unary
  operators and shifts. A slot whose body the domain decides (`_proven`, `check_free`, U3) overrides `{Op}Rhs` with the
  inline body, once per declared friend type, never over a parameter (it would overlap the facet crate's impl, E0119); a
  domain-decided unary or shift keeps its inline impl. A saturating clamp into a validated `Self` is such a proof. A
  `checked` type with a named error also overrides its binary slots to build that error directly. A `saturating` type
  under `checked` keeps its operators inline. The `core::ops` impls and their assignments stay generated; checked
  methods on facet slots come from the prelude. `asm_case_facet_ops.rs` pins their cost.
- In a facet mode, every `PartialOrd` impl that is not derived (each `Rel` friend's, the primitive's on the left, a
  same type that does not derive) keeps only `partial_cmp`, which forwards in one call to the facet crate's `Compare<Token>`
  (ADR 0038), with core's default `lt`, `le`, `gt`, and `ge`; a float's write all five on AArch64 and ARM
  (`impls::explicit_float_order`). Under `without = external` those impls write all five everywhere.
- The proof engines are not part of the facet crate: every mode calls them in `typekin-proof`, and no expansion carries
  their text.
- A row trait (`facet::rows::ROW_TRAITS`) has a gate and a provider: a wrapper implements a gated trait only where its gate
  holds (`CoreFloatUnordered` without `Ord`, `FloatMathStd` under `math = std`), and float math needs the facet crate's
  `std` feature on stable (`facet_std`) or its `nightly` module, which reads `::core::fNN::math`.
- Text of every owner implements `Text` (its field as `as_str`; no facet feature), and a `String` text also
  `TextString` (its field as `as_string`) and `TextEdit` from the facet crate's `alloc` feature (`facet_alloc`);
  `try_construct` is `try_make`'s body, so the edits validate as the inline ones do (appends through
  `try_construct_appended`, overridden where the inline appends check only what they append). `konst_facet` is off for
  owners whose reads or destructor are not `const` (`Box<str>`, `Arc<str>`).
- A bitflag enum implements `FlagEnum` (its `name`, `items`, `from_name`, and `raw`, moved from its inherent functions,
  and its Serde failure messages) and its value type `FlagSet`, with the text grammar and iterators in `facet::flags`. The
  variant constants, the root's `core::ops` impls, and the literal macro stay generated; the root's friend protocol is
  the facet crate's, under its own token. The value type has no float conversions, so it keeps its own `try_into_*` and
  implements no `TryIntoPrim` (`Cfg::facet_conversions`).
- A packed record's integral core implements `Typekin` (`Cfg::embed_facet` forwards `external` into an embedded integral, as for
  bitflag); everything packed-specific stays generated.
- With `serde`, the Serde impls of a facet-mode type forward to `facet::serde` (the facet crate's `serde` feature,
  `facet_serde`, which the consumer enables beside its own `serde`); a text's `Deserialize` stays generated.

## Implementation conventions

- Reuse the shared parsers and emitters before adding macro-specific copies. Keep type-specific grammar in its type
  module.
- Parse with `syn`, emit with `quote`, and attach errors to the most relevant input span through the existing
  `MkErr`/runner machinery.
- Reject duplicate and unknown configuration explicitly. Preserve accepted syntax unless making an intentional breaking
  change, which needs no compatibility of any kind (see "Documentation and change discipline").
- Generated functions that forward to a `core` function (text: a `String` method) come in groups, and only a group has a
  flag (`core_bits` and the other integer groups, `core_float`, `float_math`, `core_ascii`, `checked_all`; text: the
  owner decides): there is no per-function removal (ADR 0022). A trait flag holds its inherent functions (`into`: `From`
  on the primitive and `into_*`; `try_into`: `TryFrom` and every `try_into_*`), and `of`, `try_of`, `make`, `try_make`,
  `_or_panic`, the layout assertions, and `#[repr(transparent)]` have no flag (ADR 0022). Generated code never calls
  these public functions; it uses the raw value or field, so turning a group off still compiles. Constants (`BITS`) stay
  with their family flag.
- `friend` accepts one declaration or a bracketed list. A declaration uses `conversion(SourceType)` or typed
  `_(SourceType)` (optionally followed by `via Type` for numeric targets with `Within`, `Rescale`, or `typekin`),
  optionally followed by `-> Capability` or a bracketed capability list. Integral defaults an omitted capability to
  `Math` and also accepts `self(PrimitiveType)`; bitflag's root defaults to no capabilities. A bare `_` is not a friend
  declaration. A friend that grants no capability, and a friend declared twice (at the second declaration), are errors
  in every family but standalone `friends`.
- Typed `_` uses implicit conversion in integral and bitflag protocols. Text requires a callback for `Make` (`typekin`
  friends convert through `into_inner` instead); standalone `friends` requires an explicit conversion when expanded. Do
  not restore the obsolete `conv`/`cap` argument grammar.
- Overlay bodies are optional when empty. Standalone `tree` uses a safe, empty, non-generic, non-auto root trait without
  supertraits as a seal. Embedded `tree = NODE | [NODE | without = FLAGS, ...]` generates a private seal and re-exports
  its nodes; branches are traits, leaves are zero-sized, and omitted visibility inherits from the parent. Node names
  must be unique and branches must have children. Leaves derive the marker traits (`clone` … `ord`) and top-level
  branches require them; `without` removes them, and removing a trait another one needs is an error. Nodes accept doc
  comments only.
- Tree associated types: branches declare `type N[: BOUNDS]`, leaves bind `type N = T;` for every name their ancestors
  declare. Undeclared names leaves bind are inferred on their parent, bounded by the deepest common node of the bound
  leaves (unbounded when a value is not a tree leaf); a name is declared once per path. `type N = A <-> B` is pure
  sugar: `type N: Branch<N = Self>` plus both leaves. Embedded trees emit their items with the re-anchored declared
  visibility (E0446 on bindings) and re-anchor binding paths unless hiding already did.
- Keep emitted names and ordering deterministic. Use the existing primitive metadata and naming helpers rather than
  duplicating type tables.
- Names are types, not strings. Strongly prefer an enum for a family of names that logic compares, matches, stores, or
  looks up: function names (`FnName`), flags (`IntegralFlag`, `TextFlag`, `BitFlag`, each implementing `Flag`),
  constness groups (`Konsts`), capabilities (`Capability`), overlays (`OverlayKind`), attribute keys (`Key`), primitive
  types (`N`, `F`), and operators. Its text lives in one row table and nowhere else: `Named::TABLE` rows of
  `(variant, text)` with the default `name()` and `of()` (`zz_lib::Named`; callers import the trait), `FlagRow` rows for
  a flag enum (name and default), `KonstRow` rows for `Konsts` (its stable bit). Each table keeps one compile-time
  assertion that row `i` holds variant `i`, so a new name is a variant plus its row. Convert user input with `of()` (a
  single-word value: `parse_choice`) once at the parse boundary and work with the enum afterwards; never compare an
  `Ident`'s `to_string()` or a `&str` against a literal in logic. A lone name used in one or two places is a
  module-level `const`, not an enum. Text stays inline only for diagnostics, docs, `Debug` output, tokens inside
  `quote!`, an identifier emitted at a single place, Rust syntax checks (`self`, `super`, `crate`, `Self`), and data
  tables that are themselves the single boundary table (zz_lit's keyword lists).
- Every concept has one owner: a table row, an enum with one name table, or one emitter (ADR 0001). Emitters iterate the
  tables; never add a per-site list or order array beside one. To add
  - a flag: a variant and its `FlagRow` (overlay-only where only overlays decide it, with its say in each `OverlaySpec`
    row), plus the category lists it belongs to (`RESTRICTED_OPERATORS`, `INT_ONLY_FLAGS`, …);
  - a constness group: a `Konsts` variant and its `KonstRow`;
  - a wrapper-wide key: a `Key` row, a `WrapperWide` field with its `parse_attr` arm, and a `REJECTIONS` row for each
    site that does not use it or does not let it be chosen there (a rejection is reported at the key);
  - an operator: an `OpSpec` row in `OPS`, its `IntegralFlag::of_op` arm, and its flag and `Konsts` variants;
  - an integral or float forward: a `CoreFwd` row, not a new `quote!` block;
  - an overlay: a `OverlayKind` variant with its name and `OverlaySpec` rows;
  - a storage kind: a `Base` arm of `StoragePlan`, the only path that reads or writes the value field;
  - a constructor: a call of `Maker::construction` (`Validation::construct`) with its `Check` and `OnInvalid`, not a
    hand-written check.
- Generated names come from the family's names table (`zz_names`; key enums `IntegralName`, `BitflagName`, `TextName`,
  `FriendsName`): an emitter that spells a generated public name, or one a user can choose, writes
  `let seal = names.get(IntegralName::SealTrait);` rather than `format_ident!`. The table keeps the defaults and their
  spans, and no logic compares a generated name; decisions use the key, except `zz_names::check_beside`, which
  `Envelope::export` (and `friends`' `seal`) runs: a name a user chose (`error = Name`, `value_name`, `seal`) that names
  the type, another item beside it, or another chosen name, or that starts with `__`, is an error at the key. A name
  generated code introduces inside the hidden module has no prefix (ADR 0001): bindings (`value`, no `@ _`), generic
  parameters (`T`, `'de`), the `const _` scopes' traits and tokens (`Make`, `Seal`, `{Op}Rhs`, `Token`), module-level
  helpers (`{Type}Storage`, `{Type}Items`), and the carrier's items. One equal to an identifier written in the attribute
  or the item keeps the `__` spelling (`zz_quote`, as it writes each name). Names a caller's code can meet keep `__`:
  the hidden module, `__TYPEKIN`, `__{Type}Literal`, and the literal macro's export and arms (whose bindings stay
  `__value @ _`). `Self` names the type wherever the scope allows, and primitives are written `::core::primitive::u8`
  (the `ToTokens` of `N`, `F`, `Num`), never bare, except inside `#[repr(..)]`.
- Every macro emits the annotated item first; every generated module, type, trait, impl, function, macro, constant, and
  re-export follows it. In the hidden expansion, the private module comes first and the item is its first item.
- Follow the family-local entry-point shape: parse configuration and item, validate them, and emit the item and
  generated code through existing machinery. Integral may rewrite storage and append marker fields.
- An emitter is a `&self` method that returns one generated trait or impl group, with its flag check as an early return.
  The orchestrators (integral's `ekran` with its sections `ekran_declarations`, `ekran_items`, and `ekran_impls`; text's
  and bitflag's `ekran`) are section lists: after the annotated item come declarations, protocol traits, inherent items,
  and trait impls. Inside a section the order follows the tables: rows in table order (`OPS`, the forward rows), each
  row's slots in slot order (same type, then friends or the raw amount), and each slot's forms in form order (regular,
  then assignment). That order is deterministic but not part of the public output; only "the annotated item comes first"
  is promised. Keep logic functions under about 100 lines; only data tables and single straight `quote!` impls
  (`ekran_iter`) are longer.
- Every generated operation passes through five stages, each with one owner (ADR 0020): the operation is a row
  (`OpSpec`, `CoreFwd`) or an ingress constructor; its right-hand side is a `Slot` of the wrapper's `Slots` (`RhsKind`,
  arithmetic, `produce`), built once from the root; `Maker::compute(row)` alone writes the computation (overlay
  arithmetic, `checked`, `Step`, a forward's call, a fold) and says whether it can fail or panic (`Body`); construction
  goes through `Maker::construction`, and a computed result through `Maker::constructor`, whose `Constructor` names why
  the value is valid (validated and panicking, reporting, unvalidated, proven, or built directly); and
  `integral::cfg::translate(fails, panic_at, fixed_output)` alone decides whether a form exists and whether a failure is
  passed on or panics. Where a body lives is a `Placement` (`Inline`, `FacetDefault`, `FacetOverride`), decided once
  per operator slot by `Maker::slot_plan` (a `SlotPlan` with its `SlotProofs`, memoized per `Maker`), per forward row by
  `Maker::forward_placement`, and for the counter by `Maker::counter_placement`; the inline impls, the facet crate's markers
  and overrides, and the checked forms read it. Do not branch on `checked` (`panic_at`) or a proof in an emitter; read
  the slot plan, the `Body`, the `Constructor`, and the `Translation`.
- Match local style. Explicit `return` is intentional (`needless_return = "allow"`). rustfmt uses an 80-column limit,
  vertical imports and parameters, and `ClosingNextLine` braces.
- Share genuinely common grammar and emission rules. Do not force integral ranges and text literal membership through
  the same parser.
- No new code hierarchy level shall be added unless the user approves. For a new family of generators, a new nested
  module at the root level is allowed (`src/text/`, `src/integral/`, `src/foo/`, …); for anything else, creating any
  nested module (a directory, a module file under another module, a `mod` declared from a non-root module, or a
  `#[path]` module) requires the user's approval. The approved levels are `src/integral/`, `src/text/`, `src/domain/`,
  `src/zmachinery/` with its `facet/` and that one's `render/`, and `src/ztests/`, which holds the tests: `unit/` of
  `t_*.rs` files, and `e2e/` with its `machinery/` directory of helper modules (tests and fixtures stay directly in
  `src/ztests/e2e`). Inline test modules inside `test_*.rs` files and inline `mod name { … }` blocks that `fx_*.rs`
  files use as scopes for declarations under test (privacy, paths, `scope = …`) are not levels of the tree.
- A `mod.rs` holds only module declarations (with their attributes) and comments. A directory's own code lives in a
  child named for what it holds (`integral/maker.rs`, `domain/syntax.rs`, `facet/base.rs`), never in `mod.rs` and never in
  a child named after its parent. A crate root is `lib.rs` or `main.rs` (`src/ztests/e2e/main.rs`). Children drop their
  parent's prefix (`integral/cfg.rs`); a part split off a file at the root is named after it with a suffix.
- `zz_` marks shared machinery, never a macro entry point; the `zz_*` files live in `src/zmachinery/`. Shared machinery
  (`zz_*` files, `src/domain/`, and `src/zmachinery/facet/` apart from the test-only `render/`) never imports a family
  module; a `zz_*` file that serves one family ends with that family's name (`zz_methods_bitflag`) and imports only that
  family. A module that serves one family with a directory lives in that directory.

## Tests and verification

All workspace crates use the same test layout. Declare unit tests under `#[cfg(test)] mod ztests;` in the crate root,
with `src/ztests/mod.rs` declaring `mod unit;` and `src/ztests/unit/mod.rs` registering the `t_*.rs` files. Integration
tests live under `src/ztests/e2e/` as a separate Cargo test target. Do not add test files beside production modules.

Test behavior at the layer where it is observable:

- `src/ztests/e2e` is the default home for every test. A behavior a downstream crate can observe is tested there, as a
  consumer sees it, even when a parser or emitter test could reach it more directly: accepted configuration, defaults
  and flag resolution, construction, ownership, validation and domain membership, generated traits, methods, and their
  absence, constness, layout and storage, allocation, boundaries, and generated operations. Assert that a trait, method,
  or associated function is absent with `assert_not_impl!`, `assert_no_method!`, or `assert_no_associated_fn!`
  (`src/ztests/e2e/machinery/absent.rs`) in the fast modules; a violation fails to compile.
- `src/ztests/unit` holds only what the public surface cannot show: typekin's own diagnostics (a typekin rejection fails
  the consumer's build, and fixture crates are reserved for rustc's rejections), crate-private functions and data with
  no consumer-visible effect (closure-proof evaluation and its soundness sweeps, domain normalization, float query
  analysis), token details without a consumer-visible effect (attribute placement, item order, `#[inline]`), and pointer
  widths other than the host's. Before adding a test there, confirm that no consumer-side assertion can observe the
  behavior.
- Only what needs a separate crate goes into a fixture crate (`src/ztests/e2e/machinery/fixture.rs`): rejections only
  rustc reports (privacy, name resolution, bounds on private protocols, borrow checking, constant evaluation),
  crate-level attributes such as `#![no_std]`, other crates, toolchains, or targets. Add a case to an existing fixture
  before adding a fixture; compile-pass and rejection cases never share one.
- Test each behavior at one layer. Do not repeat in a fixture crate what a `src/ztests/unit` test or a fast-module
  assertion already covers.
- Tests never include or depend on `examples/`; examples are not tests. Declare test-specific types in `src/ztests/e2e`
  instead.
- Keep fixtures and tests in separate files. A `test_<name>.rs` holds only tests and their imports; everything they
  share lives in `fx_<name>.rs`: typekin declarations, helper types, functions, traits, constants, statics, and
  fixture-crate `Fixture`/`Case`/`Rejection` definitions. Fixture items are `pub(crate)` (or `pub` where the declaration
  under test needs it); validated value fields stay private, and a test that needs defining-module access gets a helper
  function in the fixture file. Items used by a single test stay in its body. The test file imports them with
  `use crate::fx_<name>::*;`.
- Machinery and fixtures are unconditional: they compile in every build. Gate one only when compiling it needs something
  the environment does not otherwise provide (a pointer width, a target, a binary required at compile time).
- Gate tests on modules, never on a `#[test]` function. `src/ztests/e2e/main.rs` declares the fast test modules
  unconditionally and the slow ones (fixture crates, assembly, other targets) under `#[cfg(feature = "default")]`, so
  `--no-default-features` runs the fast set and a plain `cargo test` runs everything. Every inline test module in a
  `test_*.rs` file carries `#[cfg(test)]`. A test needing an extra condition moves into an inline module that adds it
  (`mod pointer_width_64`). Apart from those `cfg`s, its crate-level `#![…]` attributes, and `extern crate alloc` (for
  `text(std = false)`), `src/ztests/e2e/main.rs` only declares modules and re-exports the machinery.
- Every test lives in an inline module of its `test_*.rs` file, even a module with a single test; no test function sits
  at the file's top level. Group tests with modules rather than separator comments: a section that would get a `// ----`
  heading is a module named after that heading. Prefer few modules; do not split a group that has no distinct subject.
- A test never passes by skipping. A missing toolchain, target, or tool fails the test.
- Assembly fixtures may share one crate per target and opt-level, one module per case. What they check runs through
  `#[inline(always)]` paths, which other cases in the same crate cannot inline differently: `alwaysinline` ignores
  caller count and cost, so how widely an `#[inline(always)]` helper is shared does not matter, and inline items are
  copied into every codegen unit that uses them, so how the crate is split does not block inlining. A non-inline callee
  shared across cases (core's `Option::expect` behind the facet crate's `fail`) can still be specialized differently batched
  than alone; it changes both probes of a raw/wrapped pair alike, which `xscript/asm_layout.py` reports as known.
  LLVM can still merge identical probes of different cases into an alias or a jump, so each case declares its own types
  and gives its probes distinct bodies; merging is not disabled with compiler flags. Panic locations, anonymous
  constants, and local labels are numbered across the whole crate, so the comparison normalizes labels and relocations.
  Effects within one case, such as instruction selection changing below opt-level 2 or the extra `#[inline(always)]`
  layer of checked float conversions, look the same batched or not. The exception is LLVM's machine outliner, on by
  default for AArch64 at opt-level z: it moves instruction sequences repeated anywhere in the crate into shared
  functions, and probes with distinct IR can still compile to the same instructions, so that combination builds one
  crate per case.
- Keep assembly fixtures separate from the compile-pass and rejection fixture crates, and do not change them for
  unrelated work.
- Changes to `absent.rs` or `fixture.rs` need a negative control showing the assertion fails when the asserted behavior
  is present.
- User-facing API changes: update a compact source example and its checked-in expansion when applicable (expansions only
  once the user confirms further development is done; see `examples/`).
- Bugs should get a regression test that fails for the old behavior.
- Keep unrelated behavior in separate tests. A test's name and scope should identify the single behavior that can make
  it fail. This is not a single-assertion rule: use every assertion useful to verify the smallest helpful unit of
  behavior.
- Do not use table-driven tests. Every case must be an individually named `#[test]`, even when cases share setup or
  assertions. Helper functions are allowed; loops over a table of test cases are not.
- Boundary tests matter: signed/unsigned conversion limits, ranges, invalid operation results, duplicate configuration,
  generic marker identity, ownership of non-`Copy` friends, and invariant-preserving text mutation.

### Test conventions

- Give each test a concise, behavior-focused name. Do not encode its complete input or generated case number in the
  name.
- Bind meaningful inputs to local variables rather than inlining them in the operation under test. Use the same variable
  in assertion debug messages.
- Format multiline fixture strings as ordinary Rust strings, without `\` line continuations. Lay out structured fixture
  content as it would appear in source code.
- Extract a fallible operation's result before asserting on it. For example, parser tests should use
  `let this = syn::parse_str::<Cfg>(it);` followed by `assert!(this.is_err(), "{it}");` or
  `assert!(this.is_ok(), "{it}");`; do not invoke the fallible operation directly inside `assert!`.
- Do not use `expect(input)` solely to assert success. Assert that the extracted result is `Ok`; if its value is needed
  afterward, assert first and then unwrap it.
- When checking an error, obtain it with `unwrap_err()` and assert its relevant properties. Do not pattern-match a
  `Result` solely to extract its error.

Use these commands from the repository root:

```sh
cargo +nightly fmt -- --check
cargo +nightly clippy --locked --workspace --all-targets -- -D warnings
cargo +nightly test --locked --no-default-features
cargo +nightly test --locked
cargo +stable run --locked --example my_text
cargo +1.97 check --locked -p typekin-proof
```

The `e2e` target requires nightly. `--no-default-features` runs the unit tests and the fast `e2e` modules; a plain
`cargo test` adds the fixture crates, the host assembly comparisons (opt-level z included), and the other targets. A
fixture crate holds many cases, one module each, and is checked once (`check`), or built once (`compile`) for errors
only monomorphization reports, such as a generic target's `Within` proof of a friend that names its parameters; a
rejection must report its expected error inside its own case module, and every error there must match it; errors are
read from Cargo's JSON diagnostics by primary span, and an error outside every case (another file, a dependency) fails
every rejection of the fixture. Fixture crates and their target directories live in `target/typekin-fixtures/`, or under
`TYPEKIN_FIXTURE_ROOT` to isolate an independent run; each starts from the workspace's `Cargo.lock`, uses offline Cargo,
and requires cached dependencies, and some use stable. Nested nightly commands use `TYPEKIN_NIGHTLY` (default
`nightly`). The 32-bit pointer-width fixtures require the nightly `wasm32-unknown-unknown` target; they fail rather than
skip when the target is missing. The Miri fixture (`src/ztests/e2e/test_miri.rs`, `fixture::miri`) runs
`cargo miri test --release` over the `unsafe` forms and requires the nightly `miri` component. Assembly cases
(`asm_case_*.rs`) are the modules of one fixture crate per target and opt-level (AArch64 at opt-level z: one per case),
built once per test run; each test compares its own case's probes symbol by symbol. Host checks run that crate and
require `nm` and `objdump`; the cross checks compile it as an object for `aarch64-unknown-linux-gnu`,
`armv7-unknown-linux-gnueabihf`, and `i686-unknown-linux-gnu` (nightly targets) and read it with
`llvm-nm`/`llvm-objdump`. `just init` installs `expandem`, the `rust-version` toolchain, and the latest and the pinned
nightly (`baseline` in the `justfile`) with the four targets, `llvm-tools`, and `miri`, and fails when `nm` or `objdump`
is missing. Opt-levels 1, 2, 3, and s must match the raw code and level 0 must differ; below level 2 checked float
conversions compare against the same check behind one `#[inline(always)]` layer, which changes instruction selection by
itself, and a packed record's `make`, whose values-struct argument schedules the same instructions differently from
plain arguments, compares instruction counts (`assert_not_longer`). Opt-level z has its own `opt_level_z` modules: size
optimizations such as the AArch64 machine outliner move sequences repeated anywhere in a crate, hand-written code
included, into shared functions, which typekin's erasure promise does not cover.

Run a relevant example as a smoke test for the changed macro. On stable, `my_u32_non_const` exercises `konst = none`,
while `my_u32_stable_const`, `my_tcp`, `my_text`, `my_flag`, `my_f64`, `my_unit`, `my_f32_point`, `my_packed`,
`my_within`, and `my_facet_yes` exercise the default mode, and `my_facet_no` the inline mode (`without = external`); the
nightly-mode example (`konst = nightly`) runs on nightly. Nightly const settings and other unstable features require the
corresponding feature gates.

`just test`, `just test-fast`, `just test-nextest`, `just test-baseline` (every command on the pinned nightly),
`just test-fixtures`, `just test-asm`, `just test-miri`, `just check-fmt`, `just build`, `just clippy`, `just msrv`,
`just compat-mixed`, and `just compat-latest-deps` rewrite nothing; `just expand-one` and `just asm-probe` write only
under `target/typekin-scratch/`. `just fmt` and `just markdown` format the root, `adr/`, and `arena/` `*.md` files,
including README: do not run them unless that README change is explicitly requested. `just fmt-rust`, `just fix`, and
`just expand` format Rust sources only. The root `justfile` does not export `RUSTFLAGS`; `xscript/facet_gen.sh`, the
snippet tools, and fixture builds strip the caller's rustc flags anyway, so nightly-only flags never reach their stable
commands.

## Documentation and change discipline

- Documentation should be practical, concise, and code-first. Do not write advertising copy.
- Explain catches and deliberate omissions, especially panic-on-invalid operations, overflow following
  `overflow-checks`, the `unsafe_code` default and what `deny` restores, `typekin` friends' trust in their source, const
  toolchain requirements, and unavailable mutable text APIs.
- Keep configuration examples explicit and compilable.
- Public generated-API changes require coordinated updates to implementation, parser and consumer tests, and source
  examples and expansions as applicable (expansions only once the user confirms further development is done). Modify
  `README.md` only when the user explicitly asks to change that README.
- Before 1.0.0, typekin offers no backward compatibility, not even between minor releases: assume the crates have no
  users. Any release may rename or remove syntax, generated items, traits, and messages, or change behavior. Add no code
  or machinery that detects, diagnoses, or explains such a break, and produce or keep no diagnostic that hints at what
  changed (former syntax is unknown syntax, not "renamed to …" or "no longer supported"). Migrate cleanly: no
  compatibility aliases or parallel legacy syntax; remove obsolete parsing and generated paths once callers and tests
  have moved.
- An ADR references only what is or will be checked into git: this repository's files and commits (`commit:path` for a
  removed file) and public URLs. Never a gitignored path such as `arena/` or `target/`, a local path such as `/tmp`, an
  agent session or transcript (even one in git history), or a commit of another local repository. A script or data an
  ADR rests on is committed with it, under `xscript/` or beside the ADR (`adr/pg_case_study/`).
- ADRs are not set in stone. When an ADR prevents better code on any dimension (length, safety, performance, …), suggest
  changing that ADR to the user as an alternative. Never bypass an ADR's decision without the user's explicit
  permission, and never change an ADR without the user's explicit permission.
