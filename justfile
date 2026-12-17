set shell := ["bash", "-e", "-u", "-o", "pipefail", "-c"]

targets := "wasm32-unknown-unknown aarch64-unknown-linux-gnu armv7-unknown-linux-gnueabihf i686-unknown-linux-gnu"
macros := "typekin-macros"
# The reproducible baseline: the dated nightly the assembly, Miri, and
# fixture-crate results were last verified on. Nested Cargo and rustup
# commands of the tests read it from `TYPEKIN_NIGHTLY`; `just test` uses the
# latest nightly unless `TYPEKIN_NIGHTLY` names another, and `test-baseline`
# pins this one. Moving it is a deliberate baseline update.
baseline := "nightly-2026-12-14"
nightly := env("TYPEKIN_NIGHTLY", "nightly")
export RUST_BACKTRACE := 'full'
# export RUSTFLAGS := '-Zmacro-backtrace'

[group("z")]
[private]
@z-def:
  just -l

markdown:
  rumdl fmt --deny-config-warnings --no-cache *.md
  rumdl fmt --deny-config-warnings --no-cache adr/*.md &>/dev/null
  just arena || true

arena:
  mkdir -p arena
  find arena -name '*.md' -exec pandoc --standalone \
    --from=markdown-smart-fancy_lists \
    --to=markdown-smart-fancy_lists-simple_tables-pipe_tables-multiline_tables \
    --columns=120 --lua-filter=.pandoc-arena.lua --output={} {} \;

# Maintenance: rewrites the Markdown (README included) and the Rust sources.
fmt: markdown fmt-rust

# Maintenance: rewrites the Rust sources only.
fmt-rust:
  cargo +nightly fmt

# The checks below rewrite nothing: they report what `fmt` would change.
check-fmt:
  cargo +nightly fmt -- --check

# `cargo test`, whose process-local caches build each shared fixture crate
# once per run (ADR 0039). `test-nextest` runs the same under nextest.
test *what:
  time cargo +{{ nightly }} fmt -- --check
  time cargo +{{ nightly }} clippy --locked --workspace --all-targets -- -D warnings
  time TYPEKIN_NIGHTLY={{ nightly }} cargo +{{ nightly }} test --locked {{ what }}

test-nextest *what:
  time cargo +{{ nightly }} fmt -- --check
  time cargo +{{ nightly }} clippy --locked --workspace --all-targets -- -D warnings
  time TYPEKIN_NIGHTLY={{ nightly }} cargo +{{ nightly }} nextest run --locked {{ what }}

# The full suite on the pinned nightly, outer and nested commands alike.
test-baseline *what:
  TYPEKIN_NIGHTLY={{ baseline }} just test {{ what }}

# Downstream consumers on exactly the declared `rust-version`, inline and
# with each stable runtime feature set (`xscript/msrv/check.sh`).
msrv:
  xscript/msrv/check.sh

# A consumer whose graph mixes ordinary `rt` declarations with a library
# that enables `rt_nightly` (`xscript/compat/mixed.sh`).
compat-mixed:
  xscript/compat/mixed.sh {{ nightly }}

# The workspace re-resolved to the newest compatible dependencies, in a
# disposable copy; needs the network (`xscript/compat/latest_deps.sh`).
compat-latest-deps:
  xscript/compat/latest_deps.sh {{ nightly }}

test-fast:
  just test --no-default-features

# The slow `e2e` modules by kind, each alone (ADR 0039): the fixture crates
# (compile-fail and compile-pass cases, `no_std`, other pointer widths, the
# vendored `quote`), the assembly comparisons (host and cross targets), and
# Miri with the operator sweep. Run the matching one right after a change
# that can move what it checks, rather than waiting for `just test`.
test-fixtures *what:
  TYPEKIN_NIGHTLY={{ nightly }} cargo +{{ nightly }} test --locked --test e2e -- test_compile_fail:: test_compile_pass:: test_no_std:: test_pointer_width_compile:: test_vendored_quote:: {{ what }}

test-asm *what:
  TYPEKIN_NIGHTLY={{ nightly }} cargo +{{ nightly }} test --locked --test e2e -- _asm:: {{ what }}

test-miri *what:
  TYPEKIN_NIGHTLY={{ nightly }} cargo +{{ nightly }} test --locked --test e2e -- test_miri:: test_proof_sweep:: {{ what }}

# Expands one snippet as a downstream crate sees it, in about a second warm:
# `just expand-one file.rs`, `just expand-one --summary -` (stdin), or
# `--source '…'` (`xscript/expand_one/expand.py`). Writes only under target/.
[positional-arguments]
expand-one *args:
  python3 xscript/expand_one/expand.py "$@"

# Compares a snippet's `raw_*`/`wrapped_*` probe pairs in assembly per target
# and opt-level, compiled as objects (`xscript/asm_probe/probe.py`).
[positional-arguments]
asm-probe *args:
  python3 xscript/asm_probe/probe.py "$@"

clean:
  cargo clean

build:
  cargo build --locked

clippy:
  cargo clippy --frozen

clippy-all:
  cargo clippy --frozen --all-targets

# Maintenance: applies clippy's fixes, then formats the Rust sources.
fix:
  cargo clippy --frozen --fix
  cargo +nightly fmt

fix-all:
  cargo clippy --frozen --fix --all-targets
  cargo +nightly fmt

# Provisions every lane: the latest and the pinned nightly with the cross
# targets, LLVM tools, and Miri, the `rust-version` toolchain, and
# `expandem`; then checks the host binutils the assembly tests read.
init:
  cargo install expandem
  msrv="$(sed -n 's/^rust-version = "\(.*\)"$/\1/p' Cargo.toml)"; \
    rustup toolchain install "$msrv" --profile minimal
  for toolchain in nightly {{ baseline }}; do \
    rustup toolchain install "$toolchain" --profile minimal \
      --component rustfmt,clippy,llvm-tools,miri,rust-src; \
    for target in {{ targets }}; do \
      rustup "+$toolchain" target add "$target"; done; done
  for tool in nm objdump; do \
    command -v "$tool" >/dev/null || { echo "missing host tool: $tool (binutils)" >&2; exit 1; }; done

# Maintenance: regenerates typekin-rt's generated modules from
# typekin-macros' tables in a disposable copy, validates the whole set there,
# then publishes the changed files; a failure leaves them untouched
# (`xscript/rt_gen.sh`). The freshness test alone only compares.
rt-gen:
  xscript/rt_gen.sh

words-export:
  xscript/words_export.sh

words-import:
  xscript/words_import.sh

# Maintenance: regenerates the checked-in `_exp.rs` expansions, then formats
# the Rust sources (not the Markdown).
expand it='': (z-expand it) fmt-rust

[group("z")]
z-expand it:
  just z-expand-files "$(mktemp -d)" "$(just z-expand-get-paths '{{ it }}')"

# Each expansion is the generated code as source, outside the macro, so the
# lints the macro's output is exempt from would apply to it: a header allows
# them (the `e2e` fixtures are where clippy checks generated code).
[group("z")]
z-expand-files out sources:
  expandem --fix --out-dir '{{ out }}' {{ sources }} 'typekin::**'
  for file in '{{ out }}/{{ macros }}/examples/'*'.rs'; do \
    name="$(basename "$file")"; \
    { printf '%s\n' \
        '// Expanded by `just expand`: generated code as source, which lints' \
        '// typekin'"'"'s macro output is exempt from would otherwise reach.' \
        '#![allow(clippy::all, unused, non_shorthand_field_patterns)]'; \
      cat "$file"; } > "{{ macros }}/examples/${name%.rs}_exp.rs"; \
    rm "$file"; done

[group("z")]
z-expand-get-paths it:
  if [[ -z '{{ it }}' ]]; then \
      sources=''; for file in '{{ macros }}/examples/'*'.rs'; do \
        case "$file" in *_exp.rs) ;; *) sources="$sources --file $file" ;; esac done; \
  else \
      sources=''; for file in '{{ macros }}/examples/'*'{{ it }}'*'.rs' ; do \
        case "$file" in *_exp.rs) ;; *) sources="$sources --file $file" ;; esac done; fi; \
  printf '%s' "$sources"

new it:
  file="$(printf '%s' '{{ it }}' | tr '-' '_')"; \
  printf 'fn main(){}\n' > "{{ macros }}/examples/my_$file.rs"; \
  printf 'fn main(){}\n' > "{{ macros }}/examples/my_${file}_exp.rs"
