#!/usr/bin/env python3
"""Expands one Rust snippet that uses typekin, as a downstream crate sees it,
and prints rustc's expansion or a summary of what typekin generated.

The snippet is compiled in a scratch crate (`target/typekin-scratch/`) that
depends on the workspace's `typekin` with the `e2e` target's crate
attributes; rustc's `-Zunpretty=expanded` expands every macro. A warm run
takes about a second.

    just expand-one 'some_file.rs'
    just expand-one --summary - <<'EOF'
    #[typekin::integral(domain = 1..=100)]
    pub struct Percent(u8);
    EOF
    python3 xscript/expand_one.py --source '#[typekin::text(len = 1..=8)] pub struct Tag(String);'

`--features nightly` enables that feature of typekin. A type of the snippet uses
`unsafe` with `overlay = unsafe`, or every type with
`TYPEKIN_UNSAFE=always_required` in the environment.

`--summary` lists, per generated module, the inherent items of each type
(the type's API and handle, the carrier's helpers), the remaining
`use super::*` imports, and every `__`-prefixed identifier with its count,
then the items at the call site. It reads rustc's pretty-printed output with
a small lexer, so it is a reading aid, not a parser of record.
"""

import argparse
import collections
import re
import sys
from pathlib import Path

import scratch_crate


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("file", nargs="?", help="a .rs snippet, or - for stdin")
    source.add_argument("--source", help="the snippet itself")
    parser.add_argument("--summary", action="store_true", help="print a summary")
    parser.add_argument("--serde", action="store_true", help="add `serde` and `facet_serde`")
    scratch_crate.add_features_option(parser)
    parser.add_argument("--name", default="expand_one", help="scratch crate name")
    arguments = parser.parse_args()

    if arguments.source is not None:
        snippet = arguments.source
    elif arguments.file == "-":
        snippet = sys.stdin.read()
    else:
        snippet = Path(arguments.file).read_text()

    directory = scratch_crate.write(
        arguments.name,
        snippet,
        serde=arguments.serde,
        features=arguments.features,
    )
    result = scratch_crate.cargo(
        directory,
        "rustc",
        "--profile=check",
        "--",
        "-Zunpretty=expanded",
    )
    if result.returncode != 0:
        sys.stderr.write(result.stderr)
        return result.returncode
    expanded = result.stdout
    if arguments.summary:
        print(summarize(expanded))
    else:
        print(expanded)
    return 0


TOKEN = re.compile(
    r"""
    (?P<string>b?r(?P<hashes>\#*)".*?"(?P=hashes))     # raw strings
  | (?P<quoted>b?"(?:\\.|[^"\\])*")                    # strings
  | (?P<char>b?'(?:\\.|[^'\\])')                       # char literals
  | (?P<lifetime>'[A-Za-z_][A-Za-z0-9_]*)              # lifetimes
  | (?P<ident>(?:r\#)?[A-Za-z_][A-Za-z0-9_]*)
  | (?P<punct>::|[{}()\[\];<>,=*!#])
  | (?P<other>\S)
    """,
    re.VERBOSE | re.DOTALL,
)


def tokens(text: str) -> list[str]:
    """Identifiers and punctuation; literals collapse to a placeholder."""
    result = []
    for match in TOKEN.finditer(text):
        kind = match.lastgroup
        if kind in ("string", "quoted", "char"):
            result.append('""')
        elif kind == "hashes":
            result.append('""')
        else:
            result.append(match.group(0))
    return result


def summarize(expanded: str) -> str:
    stream = tokens(expanded)
    modules: dict[str, dict] = collections.OrderedDict()
    call_site: list[str] = []
    stack: list[tuple[str, str | None]] = []  # (kind, name) per open brace
    index = 0

    def module() -> str | None:
        for kind, name in reversed(stack):
            if kind == "mod":
                return name
        return None

    def record(name: str) -> dict:
        return modules.setdefault(
            name,
            {
                "inherent": collections.OrderedDict(),
                "globs": 0,
                "reserved": collections.Counter(),
            },
        )

    while index < len(stream):
        token = stream[index]
        current = module()
        if current is not None and token.startswith("__") and token not in ('""',):
            record(current)["reserved"][token] += 1
        if token == "mod" and index + 2 < len(stream) and stream[index + 2] == "{":
            name = stream[index + 1]
            if not stack:
                call_site.append(f"mod {name}")
            stack.append(("mod", name))
            record(name)
            index += 3
            continue
        if token == "use" and not stack:
            end = stream.index(";", index)
            call_site.append(" ".join(stream[index:end]).replace(" :: ", "::"))
            index = end + 1
            continue
        if token == "use" and stream[index + 1 : index + 5] == ["super", "::", "*", ";"]:
            if current is not None:
                record(current)["globs"] += 1
        if token == "impl":
            header, end = _header(stream, index + 1)
            if end is not None:
                self_type = _inherent_self(header)
                if self_type is not None and current is not None:
                    items = record(current)["inherent"].setdefault(self_type, [])
                    items.extend(_items(stream, end + 1))
                stack.append(("impl", None))
                index = end + 1
                continue
        if token == "{":
            stack.append(("block", None))
        elif token == "}":
            if stack:
                stack.pop()
        elif not stack and token in ("struct", "enum", "trait", "fn", "const", "static", "type", "macro_rules"):
            call_site.append(f"{token} {stream[index + 1] if index + 1 < len(stream) else ''}")
        index += 1

    lines = []
    for name, data in modules.items():
        lines.append(f"module {name}")
        lines.append(f"  use super::* imports: {data['globs']}")
        for self_type, items in data["inherent"].items():
            unique = list(dict.fromkeys(items))
            lines.append(f"  inherent {self_type}: {', '.join(unique) or '-'}")
        reserved = ", ".join(f"{k} x{v}" for k, v in sorted(data["reserved"].items()))
        lines.append(f"  __ identifiers: {reserved or '-'}")
    lines.append("call site:")
    lines.extend(f"  {it}" for it in call_site if not it.startswith(("fn main", "use ::std", "use std")))
    return "\n".join(lines)


def _header(
    stream: list[str],
    start: int,
) -> tuple[list[str], int | None]:
    """The tokens of an impl header up to its `{`, and that brace's index."""
    depth = 0
    for index in range(start, len(stream)):
        token = stream[index]
        if token == "<":
            depth += 1
        elif token == ">":
            depth -= 1
        elif token == "{" and depth <= 0:
            return stream[start:index], index
        elif token == ";":
            return stream[start:index], None
    return stream[start:], None


def _inherent_self(header: list[str]) -> str | None:
    """The self type's name of an inherent impl header, else `None`."""
    rest = header
    if rest and rest[0] == "<":
        depth = 0
        for position, token in enumerate(rest):
            if token == "<":
                depth += 1
            elif token == ">":
                depth -= 1
                if depth == 0:
                    rest = rest[position + 1 :]
                    break
    depth = 0
    for end, token in enumerate(rest):
        if token == "<":
            depth += 1
        elif token == ">":
            depth -= 1
        elif token == "for" and depth == 0:
            return None
        elif token == "where" and depth == 0:
            rest = rest[:end]
            break
    return _last_before_generics(rest)


def _last_before_generics(rest: list[str]) -> str | None:
    last = None
    for token in rest:
        if token == "<":
            return last
        if re.fullmatch(r"[A-Za-z_]\w*", token):
            last = token
    return last


def _items(
    stream: list[str],
    start: int,
) -> list[str]:
    """The names of the `fn`, `const`, and `type` items of the impl body
    opened just before `start`."""
    names = []
    depth = 0
    index = start
    while index < len(stream):
        token = stream[index]
        if token in ("{", "(", "["):
            depth += 1
        elif token in ("}", ")", "]"):
            if depth == 0:
                break
            depth -= 1
        elif depth == 0 and token in ("fn", "const", "type") and index + 1 < len(stream):
            following = stream[index + 1]
            if following == "fn":
                following = stream[index + 2]
            if re.fullmatch(r"(?:r#)?[A-Za-z_]\w*", following):
                names.append(following)
        index += 1
    return names


if __name__ == "__main__":
    sys.exit(main())
