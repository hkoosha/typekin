//! Typekin's copy of `quote!` (`src/zmachinery/quote.rs`) against the
//! `quote` source `Cargo.lock` selects: every copied item, each
//! `macro_rules!` rule by rule and each runtime helper, reads as upstream
//! does once upstream is rewritten as [`REWRITES`] says, but for typekin's
//! edits between `// typekin: begin` and `// typekin: end`, and for the
//! upstream items and rules the copy leaves out ([`LEFT_OUT`]). Whitespace
//! and comments do not count: both sides are compared as tokens.

/// The rewrites the copy makes of upstream's source text, in order: its
/// paths into `zmachinery::quote`, crate-private visibility, `std` for `alloc`,
/// the `quote` crate for its own traits, the diagnostic attribute without
/// quote's build-script `cfg`, and the lint a local `macro_rules!` meets.
const REWRITES: [(&str, &str); 8] = [
    ("$crate::__private::", "$crate::"),
    ("$crate::", "$crate::zmachinery::quote::"),
    ("pub ", "pub(crate) "),
    ("alloc::", "std::"),
    ("use crate::ToTokens;", "use quote::ToTokens;"),
    (
        "#[cfg_attr(\n    not(no_diagnostic_namespace),\n    \
         diagnostic::on_unimplemented(",
        "#[diagnostic::on_unimplemented(",
    ),
    ("iterable\"\n    )\n)]", "iterable\"\n)]"),
    (
        "        while true {",
        "        #[allow(while_true)]\n        while true {",
    ),
];

/// Upstream items the copy leaves out, by [`key`], and upstream rules, by
/// macro and pattern: typekin's own edits replace them, or typekin never
/// calls them.
const LEFT_OUT: [(&str, &str); 58] = [
    // `src/lib.rs`: the documentation wrapper of `quote!`.
    ("macro __quote", ""),
    // The rules for two tokens: an identifier needs its neighbours.
    ("macro quote", "($tt1 : tt $tt2 : tt)"),
    (
        "macro quote_spanned_with_expanded_span",
        "($span : ident $tt1 : tt $tt2 : tt)",
    ),
    // A `Span` only, without `get_span`.
    ("macro quote_spanned", "($span : expr => $($tt : tt) *)"),
    // Identifiers go through `push_binding`.
    ("macro quote_token", "($ident : ident $tokens : ident)"),
    (
        "macro quote_token_spanned",
        "($ident : ident $tokens : ident $span : ident)",
    ),
    // Punctuation typekin never writes alone; `parse` writes it alike.
    ("macro quote_token", "(@ $tokens : ident)"),
    ("macro quote_token", "(^= $tokens : ident)"),
    ("macro quote_token", "(/ $tokens : ident)"),
    ("macro quote_token", "(/= $tokens : ident)"),
    ("macro quote_token", "(... $tokens : ident)"),
    ("macro quote_token", "(*= $tokens : ident)"),
    ("macro quote_token", "(<- $tokens : ident)"),
    ("macro quote_token", "(%= $tokens : ident)"),
    ("macro quote_token", "(<<= $tokens : ident)"),
    ("macro quote_token", "(>>= $tokens : ident)"),
    ("macro quote_token", "(-= $tokens : ident)"),
    // Spanned tokens typekin never writes.
    (
        "macro quote_token_spanned",
        "(# $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(, $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(. $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(+ $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(+= $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(& $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(&& $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(&= $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(^ $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(^= $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(/ $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(/= $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(.. $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(... $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(..= $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(== $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(>= $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(<= $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(*= $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(!= $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(| $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(|= $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(|| $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(? $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(-> $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(<- $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(% $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(%= $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(=> $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(<< $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(<<= $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(>> $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(>>= $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(* $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(- $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "(-= $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "($lifetime : lifetime $tokens : ident $span : ident)",
    ),
    (
        "macro quote_token_spanned",
        "($other : tt $tokens : ident $span : ident)",
    ),
    // `src/runtime.rs`: its imports (the copy's are typekin's own), the
    // re-exports and helpers of `format_ident!` (from the `quote`
    // dependency), `DelimSpan` spans, the spanned helpers typekin never
    // calls, and the identifier helpers `push_binding` replaces.
    ("use", ""),
    ("fn get_span", ""),
    ("mod get_span", ""),
];

/// Upstream runtime items the copy leaves out, by [`key`] prefix.
const LEFT_OUT_PREFIXES: [&str; 13] = [
    "pub (crate) use std :: format",
    "pub (crate) use core :: option :: Option",
    "fn parse_spanned",
    "fn respan_token_tree",
    "fn push_ident",
    "fn push_ident_spanned",
    "fn push_lifetime_spanned",
    "fn mk_ident",
    "struct IdentFragmentAdapter",
    "impl < T : IdentFragment",
    "impl < T : IdentFragment + fmt ::",
    // `push_punct!` and its calls: typekin defines only the helpers its
    // rules call.
    "macro push_punct",
    "push_punct !",
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::{
        Path,
        PathBuf,
    };
    use std::process::Command;

    use proc_macro2::{
        Delimiter,
        TokenStream,
        TokenTree,
    };

    use super::{
        LEFT_OUT,
        LEFT_OUT_PREFIXES,
        REWRITES,
    };

    const COPY: &str = "src/zmachinery/quote.rs";

    fn manifest_dir() -> &'static Path {
        return Path::new(env!("CARGO_MANIFEST_DIR"));
    }

    /// The `quote` version `Cargo.lock` selects.
    fn locked_version() -> String {
        let lock = manifest_dir().join("../Cargo.lock");
        let lock = std::fs::read_to_string(&lock)
            .unwrap_or_else(|it| panic!("{}: {it}", lock.display()));
        let versions = lock
            .split("[[package]]")
            .filter(|it| it.contains("\nname = \"quote\"\n"))
            .map(|it| {
                let at = it.find("\nversion = \"").expect("a version") + 12;
                let end = it[at..].find('"').expect("a quoted version");
                return it[at..at + end].to_owned();
            })
            .collect::<Vec<_>>();
        assert_eq!(versions.len(), 1, "quote in Cargo.lock: {versions:?}");
        return versions[0].clone();
    }

    /// The `src` directory of `quote` `version`, as `cargo metadata` has
    /// it.
    fn upstream_src(version: &str) -> PathBuf {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let output = Command::new(cargo)
            .args([
                "metadata",
                "--offline",
                "--format-version",
                "1",
            ])
            .current_dir(manifest_dir())
            .output()
            .expect("cargo metadata runs");
        assert!(
            output.status.success(),
            "cargo metadata: {}",
            String::from_utf8_lossy(&output.stderr),
        );
        let metadata = String::from_utf8(output.stdout).expect("UTF-8");
        let package = format!("{{\"name\":\"quote\",\"version\":\"{version}\"");
        let at = metadata.find(&package).unwrap_or_else(|| {
            panic!("no package quote {version} in metadata")
        });
        let key = "\"manifest_path\":\"";
        let start =
            at + metadata[at..].find(key).expect("a manifest path") + key.len();
        let end = start + metadata[start..].find('"').expect("a quoted path");
        let manifest = PathBuf::from(&metadata[start..end]);
        assert!(manifest.is_file(), "{}", manifest.display());
        return manifest
            .parent()
            .expect("the package directory")
            .join("src");
    }

    /// The copy with typekin's edits taken out.
    fn copy() -> String {
        let source = std::fs::read_to_string(manifest_dir().join(COPY))
            .expect("the copy");
        let mut kept = String::new();
        let mut edit = false;
        for line in source.lines() {
            match line.trim() {
                "// typekin: begin" => {
                    assert!(!edit, "nested `typekin: begin`");
                    edit = true;
                }
                "// typekin: end" => {
                    assert!(edit, "`typekin: end` without a begin");
                    edit = false;
                }
                _ if !edit => {
                    kept.push_str(line);
                    kept.push('\n');
                }
                _ => {}
            }
        }
        assert!(!edit, "`typekin: begin` without an end");
        return kept;
    }

    /// The version the copy records.
    fn recorded_version() -> String {
        let source = std::fs::read_to_string(manifest_dir().join(COPY))
            .expect("the copy");
        let line = source
            .lines()
            .find(|it| it.starts_with("const UPSTREAM: &str = "))
            .expect("the copy records its upstream version");
        return line
            .trim_start_matches("const UPSTREAM: &str = \"")
            .trim_end_matches("\";")
            .to_owned();
    }

    /// `source` rewritten as the copy rewrites upstream.
    fn rewritten(source: &str) -> String {
        let mut result = source.to_owned();
        for (from, to) in REWRITES {
            // `$crate::` would match its own rewrite.
            if from == "$crate::" {
                result =
                    result.replace(from, "\u{0}").replace('\u{0}', to).replace(
                        "$crate::zmachinery::quote::zmachinery::quote::",
                        to,
                    );
                continue;
            }
            assert!(result.contains(from), "rewrite {from:?} applies");
            result = result.replace(from, to);
        }
        return result;
    }

    /// `tokens` without documentation and `#[macro_export]` attributes.
    fn normalized(tokens: TokenStream) -> Vec<TokenTree> {
        let tokens = tokens.into_iter().collect::<Vec<_>>();
        let mut result = Vec::new();
        let mut index = 0;
        while index < tokens.len() {
            if let TokenTree::Punct(pound) = &tokens[index]
                && pound.as_char() == '#'
            {
                let inner = matches!(&tokens.get(index + 1), Some(TokenTree::Punct(it)) if it.as_char() == '!');
                let at = index + 1 + usize::from(inner);
                if let Some(TokenTree::Group(group)) = tokens.get(at)
                    && group.delimiter() == Delimiter::Bracket
                {
                    let text = group.stream().to_string();
                    if text.starts_with("doc") || text == "macro_export" {
                        index = at + 1;
                        continue;
                    }
                }
            }
            result.push(match &tokens[index] {
                TokenTree::Group(group) => {
                    let stream =
                        normalized(group.stream()).into_iter().collect();
                    TokenTree::Group(proc_macro2::Group::new(
                        group.delimiter(),
                        stream,
                    ))
                }
                other => other.clone(),
            });
            index += 1;
        }
        return result;
    }

    /// An item's key: `macro name`, `fn name`, `struct name`, `mod name`,
    /// `trait name`, `type name`, `use`, or its tokens up to its body.
    fn key(item: &[TokenTree]) -> String {
        let words = item
            .iter()
            .filter_map(|it| match it {
                TokenTree::Ident(ident) => Some(ident.to_string()),
                _ => None,
            })
            .collect::<Vec<_>>();
        let named = |keyword: &str| {
            let at = words.iter().position(|it| it == keyword)?;
            return words.get(at + 1).map(|it| format!("{keyword} {it}"));
        };
        if words.first().is_some_and(|it| it == "macro_rules") {
            return format!("macro {}", words[1]);
        }
        if words.iter().any(|it| it == "use") && words[0] != "impl" {
            let text =
                item.iter().cloned().collect::<TokenStream>().to_string();
            return match text.starts_with("use") {
                true => "use".to_owned(),
                false => text,
            };
        }
        for keyword in [
            "fn",
            "struct",
            "mod",
            "trait",
            "type",
        ] {
            if words.first().is_some_and(|it| it == keyword || it == "pub")
                && let Some(key) = named(keyword)
            {
                return key;
            }
        }
        let body = item
            .iter()
            .position(|it| matches!(it, TokenTree::Group(group) if group.delimiter() == Delimiter::Brace))
            .unwrap_or(item.len());
        return item[..body]
            .iter()
            .cloned()
            .collect::<TokenStream>()
            .to_string();
    }

    /// The items of `tokens`, by [`key`], in order: an item ends at a
    /// top-level `;` or after a top-level `{ .. }` not followed by `;`.
    fn items(tokens: Vec<TokenTree>) -> Vec<(String, Vec<TokenTree>)> {
        let mut result = Vec::new();
        let mut current = Vec::new();
        let mut index = 0;
        while index < tokens.len() {
            let token = tokens[index].clone();
            index += 1;
            let ends = match &token {
                TokenTree::Punct(it) => it.as_char() == ';',
                TokenTree::Group(group) => {
                    group.delimiter() == Delimiter::Brace
                        && !matches!(tokens.get(index), Some(TokenTree::Punct(it)) if it.as_char() == ';')
                        && !current.iter().any(|it| matches!(it, TokenTree::Punct(p) if p.as_char() == '='))
                }
                _ => false,
            };
            current.push(token);
            if ends {
                let item = std::mem::take(&mut current);
                result.push((key(&item), item));
            }
        }
        assert!(current.is_empty(), "a trailing item: {current:?}");
        return result;
    }

    /// The rules of a `macro_rules!` item, by pattern, in order.
    fn rules(item: &[TokenTree]) -> Vec<(String, String)> {
        let Some(TokenTree::Group(body)) = item.last()
        else {
            panic!("a macro body");
        };
        let tokens = body.stream().into_iter().collect::<Vec<_>>();
        return tokens
            .split(|it| matches!(it, TokenTree::Punct(p) if p.as_char() == ';'))
            .filter(|it| !it.is_empty())
            .map(|rule| {
                let pattern = squeezed(&rule[0].to_string());
                let rest = rule[1..].iter().cloned().collect::<TokenStream>();
                return (pattern, squeezed(&rest.to_string()));
            })
            .collect();
    }

    /// Upstream's items: those of `src/lib.rs` from `__quote` on, with
    /// `quote!` out of its `#[cfg(not(doc))]` wrapper, then those of
    /// `src/runtime.rs`; each rewritten.
    fn upstream(src: &Path) -> Vec<(String, Vec<TokenTree>)> {
        let lib = std::fs::read_to_string(src.join("lib.rs")).expect("lib.rs");
        let lib = &lib[lib.find("macro_rules! __quote").expect("__quote")..];
        let wrapped = "#[cfg(not(doc))]\n__quote![\n";
        let at = lib.find(wrapped).expect("the quote! wrapper") + wrapped.len();
        let end = at + lib[at..].find("\n];\n").expect("its end");
        let quote = lib[at..end].replace("\n    ", "\n");
        let rest = &lib[end + 4..];
        let doc_start = lib.find("#[cfg(doc)]").expect("the doc wrapper");
        let source = format!(
            "{}\n{quote}\n{rest}\n{}",
            &lib[..doc_start],
            std::fs::read_to_string(src.join("runtime.rs")).expect("runtime"),
        );
        let tokens = rewritten(&source)
            .parse::<TokenStream>()
            .expect("upstream lexes");
        return items(normalized(tokens));
    }

    /// Token text without spacing and without trailing commas, which
    /// formatting decides.
    fn squeezed(text: &str) -> String {
        return text
            .replace(' ', "")
            .replace(",)", ")")
            .replace(",]", "]")
            .replace(",}", "}");
    }

    /// An item's text, squeezed; a module's items in order of their text,
    /// as formatting sorts imports.
    fn text(
        key: &str,
        item: &[TokenTree],
    ) -> String {
        let whole = item.iter().cloned().collect::<TokenStream>().to_string();
        if !key.starts_with("mod ") {
            return squeezed(&whole);
        }
        let Some(TokenTree::Group(body)) = item.last()
        else {
            return squeezed(&whole);
        };
        let mut inner = items(normalized(body.stream()))
            .iter()
            .map(|(key, item)| text(key, item))
            .collect::<Vec<_>>();
        inner.sort();
        return format!("{key} {{{}}}", inner.join(""));
    }

    /// Whether `pattern` is a rule of `item` the copy leaves out.
    fn rule_left_out(
        item: &str,
        pattern: &str,
    ) -> bool {
        return LEFT_OUT
            .iter()
            .any(|(it, rule)| *it == item && squeezed(rule) == pattern);
    }

    fn left_out(key: &str) -> bool {
        return LEFT_OUT
            .iter()
            .any(|(it, rule)| it == &key && rule.is_empty())
            || LEFT_OUT_PREFIXES.iter().any(|it| key.starts_with(it));
    }

    #[test]
    fn copied_quote_matches_the_locked_upstream() {
        let version = locked_version();
        assert_eq!(
            recorded_version(),
            version,
            "zmachinery/quote.rs follows another quote than Cargo.lock selects: \
             refresh the copy",
        );
        let upstream = upstream(&upstream_src(&version))
            .into_iter()
            .collect::<BTreeMap<_, _>>();
        let copy = copy().parse::<TokenStream>().expect("the copy lexes");
        let copy = items(normalized(copy));
        let mut failures = Vec::new();
        for (key, item) in &copy {
            let Some(theirs) = upstream.get(key)
            else {
                failures.push(format!("{key}: not in upstream"));
                continue;
            };
            if !key.starts_with("macro ") {
                let (ours, theirs) = (text(key, item), text(key, theirs));
                if ours != theirs {
                    failures.push(format!(
                        "{key}:\n copy: {ours}\n upstream: {theirs}"
                    ));
                }
                continue;
            }
            let theirs = rules(theirs)
                .into_iter()
                .filter(|(pattern, _)| !rule_left_out(key, pattern))
                .collect::<Vec<_>>();
            let ours = rules(item)
                .into_iter()
                .filter(|(pattern, _)| !rule_left_out(key, pattern))
                .collect::<Vec<_>>();
            if ours != theirs {
                let at = ours.iter().zip(&theirs).position(|(a, b)| a != b);
                let (copy, upstream) = match at {
                    Some(at) => {
                        (format!("{:?}", ours[at]), format!("{:?}", theirs[at]))
                    }
                    None => (
                        format!("{} rules", ours.len()),
                        format!("{} rules", theirs.len()),
                    ),
                };
                failures.push(format!(
                    "{key}:\n copy: {copy}\n upstream: {upstream}"
                ));
            }
        }
        let copied =
            copy.iter().map(|(key, _)| key.as_str()).collect::<Vec<_>>();
        for key in upstream.keys() {
            if !copied.contains(&key.as_str()) && !left_out(key) {
                failures.push(format!(
                    "{key}: in upstream, not copied, not listed"
                ));
            }
        }
        for (item, rule) in LEFT_OUT {
            let listed = match upstream.get(item) {
                None => false,
                Some(theirs) => {
                    rule.is_empty()
                        || rules(theirs)
                            .iter()
                            .any(|(it, _)| *it == squeezed(rule))
                }
            };
            if !listed {
                failures
                    .push(format!("{item} {rule}: listed, not in upstream"));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
