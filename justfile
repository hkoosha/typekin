set shell := ["bash", "-e", "-u", "-o", "pipefail", "-c"]

targets := "wasm32-unknown-unknown aarch64-unknown-linux-gnu armv7-unknown-linux-gnueabihf i686-unknown-linux-gnu"
macros := "typekin-macros"
export RUST_BACKTRACE := 'full'
export RUSTFLAGS := '-Zmacro-backtrace'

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

fmt: markdown
  cargo fmt

test *what: fmt
  time cargo +nightly fmt -- --check
  time cargo +nightly clippy --locked --lib -- -D warnings
  runner="$(if cargo nextest --version &>/dev/null; then echo 'nextest run'; else echo 'test'; fi)"; \
  time cargo +nightly --frozen $runner {{ what }}

test-fast:
  just test --no-default-features

clean:
  cargo clean

build: fmt
  cargo build

clippy: fmt
  cargo clippy --frozen

clippy-all: fmt
  cargo clippy --frozen --all-targets

fix: fmt
  cargo clippy --frozen --fix
  cargo fmt

fix-all: fmt
  cargo clippy --frozen --fix --all-targets
  cargo fmt

init:
  cargo install expandem
  for target in {{ targets }}; do \
    rustup +nightly target add "$target"; done
  rustup +nightly component add llvm-tools

# Rewrites typekin-rt's generated modules from typekin-macros' tables. The
# runtime is a dev-dependency of the test that writes them, so they must
# compile before it runs: they are emptied first.
rt-gen:
  for file in typekin-rt/src/zz_gen_*.rs; do : > "$file"; done
  TYPEKIN_RT_BLESS=1 cargo +nightly test --locked -p typekin-macros --lib ztests::unit::t_rt_gen

words-export:
  xscript/words_export.sh

words-import:
  xscript/words_import.sh

expand: z-expand fmt z-check-expansions

[group("z")]
z-expand:
  just z-expand-files "$(mktemp -d)" "$(just z-expand-get-paths)"

[group("z")]
z-expand-files out sources:
  expandem --fix --out-dir '{{ out }}' {{ sources }} 'typekin::**'
  for file in '{{ out }}/{{ macros }}/examples/'*'.rs'; do \
    name="$(basename "$file")"; \
    mv "$file" "{{ macros }}/examples/${name%.rs}_exp.rs"; done

[group("z")]
z-expand-get-paths:
  sources=''; for file in '{{ macros }}/examples/'*'.rs'; do \
    case "$file" in *_exp.rs) ;; *) sources="$sources --file $file" ;; esac done; \
  printf '%s' "$sources"

# Fails with the names of the examples whose checked-in `_exp.rs` differs
# from a fresh expansion. Writes nothing in the tree and formats no
# Markdown; slow, so run it before a release.
z-check-expansions:
  out="$(mktemp -d)"; \
  expandem --fix --out-dir "$out" $(just z-expand-get-paths) 'typekin::**' > /dev/null; \
  stale=''; \
  for file in "$out/{{ macros }}/examples/"*.rs; do \
    name="$(basename "$file" .rs)"; \
    rustfmt +nightly --edition 2024 --config-path rustfmt.toml "$file"; \
    if ! diff -q "$file" "{{ macros }}/examples/${name}_exp.rs" > /dev/null; then \
      stale="$stale ${name}_exp.rs"; fi; done; \
  rm -rf "$out"; \
  if [ -n "$stale" ]; then echo "stale expansions:$stale" >&2; exit 1; fi

new it:
  file="$(printf '%s' '{{ it }}' | tr '-' '_')"; \
  printf 'fn main(){}\n' > "{{ macros }}/examples/my_$file.rs"; \
  printf 'fn main(){}\n' > "{{ macros }}/examples/my_${file}_exp.rs"; \
  printf \
    '[[example]]\nname = "my_%s"\npath = "examples/my_%s.rs"\n[[example]]\nname = "my_%s_exp"\npath = "examples/my_%s_exp.rs"\n' \
    "$file" "$file" "$file" "$file" \
    >> '{{ macros }}/Cargo.toml'
