"""A scratch crate that depends on the workspace's `typekin` as a downstream
crate does, for the snippet tools `expand_one.py` and `asm_probe.py`.

The crate lives under `target/typekin-scratch/<name>/` with its own target
directory, so repeated runs reuse the built dependencies. It starts from the
workspace's `Cargo.lock`, builds offline, and runs cargo without the
caller's `RUSTFLAGS` (the `justfile` exports `-Zmacro-backtrace`, which a
`+stable` run rejects and which can change the code under inspection).
"""

import argparse
import os
import shutil
import subprocess
from collections.abc import Iterable
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCRATCH = ROOT / "target" / "typekin-scratch"

# The crate attributes the `e2e` target uses, so any snippet that compiles
# there compiles here.
HEADER = """\
#![allow(unused, dead_code, improper_ctypes_definitions)]
#![feature(adt_const_params)]
#![feature(const_clone)]
#![feature(const_cmp)]
#![feature(const_convert)]
#![feature(const_default)]
#![feature(const_destruct)]
#![feature(const_ops)]
#![feature(const_trait_impl)]
#![feature(const_unsigned_bigint_helpers)]
#![feature(derive_const)]
#![feature(pattern_types)]
#![feature(step_trait)]
extern crate alloc;
"""


def nightly() -> str:
    """The `+toolchain` of nightly commands (`TYPEKIN_NIGHTLY`)."""
    return "+" + os.environ.get("TYPEKIN_NIGHTLY", "nightly")


def add_features_option(parser: argparse.ArgumentParser) -> None:
    """Adds `--features`, a comma list for the `features` of `write`."""
    parser.add_argument(
        "--features",
        type=lambda text: [it for it in text.split(",") if it],
        default=[],
        help="typekin features of the snippet's crate, e.g. unsafe,nightly",
    )


def environment() -> dict[str, str]:
    """The environment without the caller's rustc flags."""
    env = dict(os.environ)
    for key in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS"):
        env.pop(key, None)
    return env


def write(
    name: str,
    source: str,
    serde: bool = False,
    profile: str = "",
    features: Iterable[str] = (),
) -> Path:
    """Writes the crate `name` with `src/main.rs` holding `source` after the
    header and an empty `main` unless the source declares one. `features` are
    typekin's, beside `facet_std`. Files are rewritten only when they change,
    so cargo reuses its results."""
    directory = SCRATCH / name
    dependencies = 'serde = { version = "1", default-features = false, features = ["alloc", "derive"] }\n'
    enabled = ["facet_std", *(["facet_serde"] if serde else []), *features]
    listed = ", ".join(f'"{it}"' for it in enabled)
    manifest = f"""[package]
name = "{name}"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
typekin = {{ path = "{ROOT / 'typekin'}", features = [{listed}] }}
{dependencies if serde else ''}
{profile}"""
    body = HEADER + "\n" + source
    if "fn main" not in source:
        body += "\nfn main() {}\n"
    _write_if_changed(directory / "Cargo.toml", manifest)
    _write_if_changed(directory / "src" / "main.rs", body)
    lock = directory / "Cargo.lock"
    if not lock.exists():
        shutil.copyfile(ROOT / "Cargo.lock", lock)
    return directory


def cargo(
    directory: Path,
    *arguments: str,
    capture: bool = True,
    env: dict[str, str] | None = None,
) -> subprocess.CompletedProcess:
    """`cargo +nightly ARGUMENTS` on the crate in `directory`, offline."""
    command = [
        "cargo",
        nightly(),
        arguments[0],
        "--offline",
        "--quiet",
        "--manifest-path",
        str(directory / "Cargo.toml"),
        *arguments[1:],
    ]
    return subprocess.run(
        command,
        capture_output=capture,
        text=True,
        env=env or environment(),
    )


def _write_if_changed(
    path: Path,
    content: str,
) -> None:
    if path.exists() and path.read_text() == content:
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content)
