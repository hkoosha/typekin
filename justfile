set shell := ["bash", "-e", "-u", "-o", "pipefail", "-c"]

# The reproducible baseline: the dated nightly the assembly, Miri, and
# fixture-crate results were last verified on. Nested Cargo and rustup
# commands of the tests read it from `TYPEKIN_NIGHTLY`; `just test` uses the
# latest nightly unless `TYPEKIN_NIGHTLY` names another, and `test-baseline`
# pins this one. Moving it is a deliberate baseline update.
baseline := "nightly-2026-12-14"
nightly := env("TYPEKIN_NIGHTLY", "nightly")
targets := "wasm32-unknown-unknown aarch64-unknown-linux-gnu armv7-unknown-linux-gnueabihf i686-unknown-linux-gnu"
dir-examples := "typekin-example/examples"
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
  xscript/msrv.sh --install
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
  find arena -name '*.md' -exec pandoc --standalone \
    --from=markdown-smart-fancy_lists \
    --to=markdown-smart-fancy_lists-simple_tables-pipe_tables-multiline_tables \
    --columns=120 --lua-filter=.pandoc-arena.lua --output={} {} || true

[group("fmt")]
fmt-rust:
  cargo +nightly fmt

[group("fmt")]
fmt: fmt-arena fmt-markdown fmt-rust

# ==============================================================================
# Every test, unfiltered: `test-fast` and `test-slow` split the same run by name,
# so together they cover it.
[group("test")]
test *what:
  {{ time }} cargo +{{ nightly }} fmt -- --check
  {{ time }} cargo +{{ nightly }} clippy --locked --workspace --all-targets -- -D warnings
  {{ time }} TYPEKIN_NIGHTLY={{ nightly }} RUST_TEST_THREADS={{ test-threads }} cargo +{{ nightly }} test --locked {{ what }}

[group("test")]
test-nextest *what:
  {{ time }} cargo +{{ nightly }} fmt -- --check
  {{ time }} cargo +{{ nightly }} clippy --locked --workspace --all-targets -- -D warnings
  {{ time }} TYPEKIN_NIGHTLY={{ nightly }} cargo +{{ nightly }} nextest run --locked {{ what }}

[group("test")]
test-baseline *what:
  TYPEKIN_NIGHTLY={{ baseline }} just test {{ what }}

# The tests that finish within 30 ms alone, and the others. A module whose name
# ends in `slow` marks its tests as slow; every other test counts as fast.
[group("test")]
test-fast: (test "-- --skip slow::")

[group("test")]
test-slow: (test "-- slow::")

# The slow `e2e` modules by kind, each alone (ADR 0039): the fixture crates
# (compile-fail and compile-pass cases, `no_std`, other pointer widths, the
# vendored `quote`), the assembly comparisons (host and cross targets), and
# Miri with the operator sweep. Run the matching one right after a change
# that can move what it checks, rather than waiting for `just test`.
[group("test")]
test-fixtures *what:
  TYPEKIN_NIGHTLY={{ nightly }} RUST_TEST_THREADS={{ test-threads }} cargo +{{ nightly }} test --locked --test e2e -- test_compile_fail_slow:: test_compile_pass_slow:: test_hot_slow:: test_no_std_slow:: test_pointer_width_compile_slow:: test_vendored_quote_slow:: {{ what }}

[group("test")]
test-asm *what:
  TYPEKIN_NIGHTLY={{ nightly }} RUST_TEST_THREADS={{ test-threads }} cargo +{{ nightly }} test --locked --test e2e -- _asm_slow:: {{ what }}

[group("test")]
test-miri *what:
  TYPEKIN_NIGHTLY={{ nightly }} cargo +{{ nightly }} test --locked --test e2e -- test_miri_slow:: test_proof_sweep_slow:: {{ what }}

[group("test")]
msrv:
  xscript/msrv.sh

# Compares a snippet's `raw_*`/`wrapped_*` probe pairs in assembly per target
# and opt-level, compiled as objects (`xscript/asm_probe.py`).
[group("test")]
asm-probe *args:
  python3 xscript/asm_probe.py "$@"


# ==============================================================================

[group("check")]
clippy:
  cargo clippy --frozen

[group("check")]
clippy-all:
  cargo clippy --frozen --all-targets

[group("check")]
check-fmt:
  cargo +nightly fmt -- --check

# ==============================================================================

[group("ungroup")]
compat-mixed:
  xscript/compat/mixed.sh {{ nightly }}

[group("build")]
compat-latest-deps:
  xscript/compat/latest_deps.sh {{ nightly }}

[group("build")]
expand-one *args:
  python3 xscript/expand_one.py "$@"

[group("build")]
expand: z-expand fmt-rust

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
  xscript/facet_gen.sh

# ==============================================================================

[group("z")]
z-expand:
  just z-expand-files "$(mktemp -d)"

# rustfmt can leave expandem's trailing blanks in long match expressions.
[group("z")]
z-expand-files out:
  sources=''; for file in '{{ dir-examples }}/'*'.rs'; do \
    case "$file" in *_exp.rs) ;; *) sources="$sources --file $file" ;; esac done; \
  {{ time }} expandem --daemon --fix --out-dir '{{ out }}' $sources 'typekin::**'
  for file in '{{ out }}/{{ dir-examples }}/'*'.rs'; do \
    name="$(basename "$file")"; \
    { printf '%s\n' \
        '// Expanded by `just expand`: generated code as source, which lints' \
        '// typekin'"'"'s macro output is exempt from would otherwise reach.' \
        '#![allow(clippy::all, unused, non_shorthand_field_patterns)]'; \
      sed -E 's/[[:blank:]]+$//' "$file"; } > "{{ dir-examples }}/${name%.rs}_exp.rs"; \
    rm "$file"; done

[group("z")]
z-new it:
  file="$(printf '%s' '{{ it }}' | tr '-' '_')"; \
  printf 'fn main(){}\n' > "{{ dir-examples }}/my_$file.rs"; \
  printf 'fn main(){}\n' > "{{ dir-examples }}/my_${file}_exp.rs"
