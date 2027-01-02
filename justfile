set shell := ["bash", "-e", "-u", "-o", "pipefail", "-c"]

# The reproducible baseline: the dated nightly the assembly, Miri, and
# fixture-crate results were last verified on. Nested Cargo and rustup
# commands of the tests read it from `TYPEKIN_NIGHTLY`; `just test` uses the
# latest nightly unless `TYPEKIN_NIGHTLY` names another, and `test-baseline`
# pins this one. Moving it is a deliberate baseline update.
baseline := "nightly-2027-01-01"
nightly := env("TYPEKIN_NIGHTLY", "nightly")
targets := "wasm32-unknown-unknown aarch64-unknown-linux-gnu armv7-unknown-linux-gnueabihf i686-unknown-linux-gnu"
dir-examples := "typekin-example/examples"
# Every line goes to the top of each `_exp.rs` file.
expand-header := """
  // Expanded by `just expand`: generated code as source, which lints
  // typekin's macro output is exempt from would otherwise reach.
  #![allow(clippy::all, unused, non_shorthand_field_patterns)]
"""
# Many `e2e` tests wait for one fixture crate and hold their thread meanwhile, so
# a thread per core leaves cores idle while other crates could build.
test-threads := env("RUST_TEST_THREADS", "512")
time := '' # = 'time'
export RUST_BACKTRACE := 'full'
# export RUSTFLAGS := '-Zmacro-backtrace'

[group("z")]
[private]
@z-def:
  just -l

[group("ungroup")]
init:
  cargo install expandem
  xscript/compat/msrv.sh --install
  for toolchain in nightly {{ baseline }}; do \
    rustup toolchain install "$toolchain" --profile minimal \
      --component rustfmt,clippy,llvm-tools,miri,rust-src; \
    for target in {{ targets }}; do \
      rustup "+$toolchain" target add "$target"; done; done
  for tool in nm objdump; do \
    command -v "$tool" >/dev/null || \
    { echo "missing host tool: $tool (binutils)" >&2; exit 1; }; done

[group("ungroup")]
words-export:
  xscript/words/words_export.sh

[group("ungroup")]
words-import:
  xscript/words/words_import.sh

# ==============================================================================

[group("fmt")]
fmt-markdown:
  rumdl fmt --deny-config-warnings --no-cache *.md
  rumdl fmt --deny-config-warnings --no-cache adr/*.md adr/rejected/*.md &>/dev/null

[group("fmt")]
fmt-arena:
  mkdir -p arena
  cd arena && fd -e md -x pandoc --standalone \
    --from=markdown-smart-fancy_lists \
    --to=markdown-smart-fancy_lists-simple_tables-pipe_tables-multiline_tables \
    --columns=120 --lua-filter=../.pandoc-arena.lua --output={} {} || true

[group("fmt")]
fmt-rust:
  cargo +nightly fmt

[group("fmt")]
fmt: fmt-arena fmt-markdown fmt-rust

# ==============================================================================
# The tests run in two lanes, because a Cargo feature counts for a whole build:
# 1. No features. This is the only lane of `just test-fast`.
# 2. `nightly`. It runs with the slow tests, and leaves out those marked slow:
#    most of them build fixture crates, which choose their own features.
# In both, each type decides with its overlay whether it uses `unsafe`.
no-policy := "TYPEKIN_UNSAFE='' TYPEKIN_TEST_FLAGS=''"

# Everything: `test-fast` and `test-slow`, which includes the doctests. With
# arguments, such as `just test -- some_module::`, only the tests they select.
[group("test")]
test *what:
  just {{ if what == "" { "test-fast test-slow" } else { "test-only " + what } }}

# The tests that `what` selects, in both lanes. No doctests.
[private]
test-only *what: check-fmt (test-lane "" what) (test-lane "nightly" (if what =~ '(^|\s)--(\s|$)' { what } else { what + " --" }) "--skip slow::")

# One lane, such as `just test-lane nightly -- some_module::`.
[group("test")]
test-lane features *what:
  {{ time }} {{ no-policy }} cargo +{{ nightly }} clippy --locked --workspace --all-targets --features '{{ features }}' -- -D warnings
  {{ time }} {{ no-policy }} TYPEKIN_NIGHTLY={{ nightly }} RUST_TEST_THREADS={{ test-threads }} cargo +{{ nightly }} test --locked --features '{{ features }}' {{ what }}

[group("test")]
test-nextest *what: check-fmt (nextest-lane "" "" what) (nextest-lane "nightly" "-E 'not test(slow::)'" what)

[private]
nextest-lane features filter *what:
  {{ no-policy }} cargo +{{ nightly }} clippy --locked --workspace --all-targets --features '{{ features }}' -- -D warnings
  {{ no-policy }} TYPEKIN_NIGHTLY={{ nightly }} cargo +{{ nightly }} nextest run --locked --features '{{ features }}' {{ filter }} {{ what }}

[group("test")]
test-baseline *what:
  TYPEKIN_NIGHTLY={{ baseline }} just test {{ what }}

# The tests that finish within 30 ms alone, without the `nightly` feature. A
# module whose name ends in `slow` marks its tests as slow.
[group("test")]
test-fast: check-fmt (test-lane "" "-- --skip slow::")

# Everything else: the tests marked slow, the `nightly` lane, and the doctests,
# which a plain `cargo test` leaves out.
[group("test")]
test-slow: check-fmt (test-lane "" "-- slow::") (test-lane "nightly" "-- --skip slow::") test-doc

# The doctests, in both lanes and on stable.
[group("test")]
test-doc:
  {{ no-policy }} cargo +{{ nightly }} test --locked --workspace --doc
  {{ no-policy }} cargo +{{ nightly }} test --locked --workspace --doc --features nightly
  {{ no-policy }} cargo +stable test --locked --workspace --doc

# The slow `e2e` modules by kind, each alone (ADR 0039): the fixture crates
# (compile-fail and compile-pass cases, `no_std`, other pointer widths), the
# assembly comparisons (host and cross targets), and Miri with the operator
# sweep. Run the matching one right after a change that can move what it
# checks, rather than waiting for `just test`.
[group("test")]
test-fixtures *what:
  TYPEKIN_NIGHTLY={{ nightly }} RUST_TEST_THREADS={{ test-threads }} cargo +{{ nightly }} test --locked --test e2e -- test_compile_fail_slow:: test_compile_pass_slow:: test_hot_slow:: test_no_std_slow:: test_pointer_width_compile_slow:: {{ what }}

[group("test")]
test-asm *what:
  TYPEKIN_NIGHTLY={{ nightly }} RUST_TEST_THREADS={{ test-threads }} cargo +{{ nightly }} test --locked --test e2e -- _asm_slow:: {{ what }}

[group("test")]
test-miri *what:
  TYPEKIN_NIGHTLY={{ nightly }} cargo +{{ nightly }} test --locked --test e2e -- test_miri_slow:: test_proof_sweep_slow:: {{ what }}

[group("test")]
msrv:
  xscript/compat/msrv.sh

# Compares a snippet's `raw_*`/`wrapped_*` probe pairs in assembly per target
# and opt-level, compiled as objects (`xscript/snippets/asm_probe.py`).
[group("test")]
[positional-arguments]
asm-probe *args:
  python3 xscript/snippets/asm_probe.py "$@"


# ==============================================================================

[group("check")]
clippy:
  cargo clippy --frozen

[group("check")]
clippy-all:
  cargo clippy --frozen --all-targets

[group("check")]
check-fmt:
  cargo +{{ nightly }} fmt -- --check

# ==============================================================================

[group("ungroup")]
compat-mixed:
  xscript/compat/mixed.sh {{ nightly }}

[group("build")]
compat-latest-deps:
  xscript/compat/latest_deps.sh {{ nightly }}

# The examples with `required-features` in `typekin-example/Cargo.toml` are
# expanded again with that feature.
[group("build")]
expand:
  expandem --daemon --timed --fix -g '{{ dir-examples }}/**:_exp' 'typekin::**'
  expandem --daemon --timed --fix -r typekin-example/nightly \
    -g '{{ dir-examples }}/my_facet_nightly.rs:_exp' -g '{{ dir-examples }}/my_storage.rs:_exp' \
    -g '{{ dir-examples }}/my_u32.rs:_exp' 'typekin::**'
  @for file in '{{ dir-examples }}/'*_exp.rs; do \
    { printf '%s' {{ quote(expand-header) }}; cat "$file"; } > "$file.tmp"; \
    mv "$file.tmp" "$file"; done

[group("build")]
clean:
  cargo clean

[group("build")]
build:
  cargo build --locked

[group("build")]
fix:
  cargo clippy --frozen --fix
  cargo +nightly fmt

[group("build")]
fix-all:
  cargo clippy --frozen --fix --all-targets
  cargo +nightly fmt

[group("build")]
facet-gen:
  xscript/codegen/facet_gen.sh

