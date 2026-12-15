#[cfg(test)]
mod tests {
    use std::path::{
        Path,
        PathBuf,
    };
    use std::process::Command;

    use proc_macro2::{
        Delimiter,
        Group,
        TokenStream,
        TokenTree,
    };
    use quote::ToTokens as _;

    use crate::zmachinery::rt::render::engines::engines;
    use crate::zmachinery::rt::render::num::num;
    use crate::zmachinery::rt::render::traits::{
        Variant,
        traits,
    };
    use crate::zmachinery::rt::rows::ROW_TRAITS;
    use crate::zmachinery::zz_forward::{
        CoreFwd,
        Gate,
        INT_TABLES,
        Table,
    };
    use crate::zmachinery::zz_lib::Named as _;

    /// The checked-in generated module `name` of `typekin-rt`.
    fn runtime_file(name: &str) -> PathBuf {
        return PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("typekin-rt")
            .join("src")
            .join(name);
    }

    /// `tokens` parsed as a file (`///` and `#[doc]` alike), then one token
    /// per word without trailing commas: neither formatting nor a token's
    /// spacing counts, nor the commas and arm braces rustfmt adds or
    /// removes.
    fn normalized(tokens: TokenStream) -> String {
        let file = syn::parse2::<syn::File>(tokens);
        assert!(file.is_ok(), "the code does not parse");
        let mut words = Vec::new();
        leaves(file.unwrap().to_token_stream(), &mut words);
        // `>` closes generics: no comparison follows a comma.
        let closes = |it: Option<&String>| {
            return it.is_some_and(|it| {
                matches!(it.as_str(), ")" | "]" | "}" | ">")
            });
        };
        let kept = words
            .iter()
            .enumerate()
            .filter(|(index, word)| {
                *word != "," || !closes(words.get(index + 1))
            })
            .map(|(_, word)| word.as_str())
            .collect::<Vec<_>>();
        return kept.join(" ");
    }

    /// The body of a match arm's block as rustfmt may write it unbraced: an
    /// expression without a statement, or one `return` statement, which
    /// rustfmt writes `=> return value,` where it fits and braces with a
    /// semicolon where it does not.
    fn arm_body(group: &Group) -> Option<TokenStream> {
        if group.delimiter() != Delimiter::Brace {
            return None;
        }
        let trees = group.stream().into_iter().collect::<Vec<_>>();
        let semicolon = |it: &TokenTree| {
            return matches!(it, TokenTree::Punct(punct) if punct.as_char() == ';');
        };
        let statements = trees.iter().filter(|it| semicolon(it)).count();
        if statements == 0 {
            return Some(group.stream());
        }
        let returns = matches!(
            trees.first(),
            Some(TokenTree::Ident(it)) if it == "return"
        );
        if statements == 1 && returns && trees.last().is_some_and(semicolon) {
            return Some(trees[..trees.len() - 1].iter().cloned().collect());
        }
        return None;
    }

    /// Pushes `tokens`' words. rustfmt braces a match arm's body by its
    /// width, so a block after `=>` that `arm_body` unbraces counts as its
    /// body followed by the arm's comma.
    fn leaves(
        tokens: TokenStream,
        words: &mut Vec<String>,
    ) {
        for tree in tokens {
            match tree {
                TokenTree::Group(group) => {
                    let arm = words.ends_with(&[
                        "=".into(),
                        ">".into(),
                    ]);
                    if let Some(body) = arm.then(|| arm_body(&group)).flatten()
                    {
                        leaves(body, words);
                        words.push(",".into());
                        continue;
                    }
                    let (open, close) = match group.delimiter() {
                        Delimiter::Parenthesis => ("(", ")"),
                        Delimiter::Brace => ("{", "}"),
                        Delimiter::Bracket => ("[", "]"),
                        Delimiter::None => ("", ""),
                    };
                    words.push(open.to_string());
                    leaves(group.stream(), words);
                    words.push(close.to_string());
                }
                // An arm's comma after a flattened block is already there.
                TokenTree::Punct(punct)
                    if punct.as_char() == ','
                        && words.last().is_some_and(|it| it == ",") => {}
                TokenTree::Punct(punct) => words.push(punct.as_char().into()),
                // A string by its value: `///` is `"…"`, a doc comment inside
                // `quote!` a raw `r"…"`.
                TokenTree::Literal(literal) => {
                    let text = literal.to_string();
                    words.push(match syn::parse_str::<syn::LitStr>(&text) {
                        Ok(string) => format!("{:?}", string.value()),
                        Err(_) => text,
                    });
                }
                TokenTree::Ident(ident) => words.push(ident.to_string()),
            }
        }
    }

    /// Renders `generated` into `directory` as `name`, formatted, doc
    /// attributes as `///`. Never a checked-in file: `xscript/rt_gen.sh`
    /// validates the staged set before it publishes any of it.
    fn stage(
        directory: &Path,
        name: &str,
        generated: &TokenStream,
    ) {
        let created = std::fs::create_dir_all(directory);
        assert!(created.is_ok(), "cannot create {}", directory.display());
        let path = directory.join(name);
        let written = std::fs::write(&path, generated.to_string());
        assert!(written.is_ok(), "cannot write {}", path.display());
        let toolchain = std::env::var("TYPEKIN_NIGHTLY")
            .unwrap_or_else(|_| "nightly".to_string());
        let status = Command::new("rustfmt")
            .arg(format!("+{toolchain}"))
            .args([
                "--edition",
                "2024",
                "--config",
                "normalize_doc_attributes=true",
            ])
            .arg(&path)
            .status();
        assert!(
            status.is_ok_and(|it| it.success()),
            "rustfmt failed on {}",
            path.display()
        );
    }

    /// The checked-in module `name` holds `generated`, read and compared,
    /// never written. With `TYPEKIN_RT_STAGE` set (by `just rt-gen`), the
    /// module is rendered into that directory instead and nothing is
    /// compared.
    fn assert_current(
        name: &str,
        generated: TokenStream,
    ) {
        if let Some(directory) = std::env::var_os("TYPEKIN_RT_STAGE") {
            stage(Path::new(&directory), name, &generated);
            return;
        }
        let path = runtime_file(name);
        let checked_in = std::fs::read_to_string(&path);
        assert!(checked_in.is_ok(), "cannot read {}", path.display());
        let checked_in = checked_in.unwrap().parse::<TokenStream>();
        assert!(checked_in.is_ok(), "{} does not lex", path.display());
        let checked_in = normalized(checked_in.unwrap());
        let generated = normalized(generated);
        let same = checked_in
            .chars()
            .zip(generated.chars())
            .take_while(|(left, right)| left == right)
            .count();
        assert!(
            checked_in == generated,
            "{} is stale; run `just rt-gen`; it holds `{}`, the generator \
            writes `{}`",
            path.display(),
            checked_in.chars().skip(same).take(60).collect::<String>(),
            generated.chars().skip(same).take(60).collect::<String>(),
        );
    }

    #[test]
    fn runtime_stable_traits_are_current() {
        assert_current("zz_gen_stable.rs", traits(Variant::Stable));
    }

    #[test]
    fn runtime_nightly_traits_are_current() {
        assert_current("zz_gen_nightly.rs", traits(Variant::Nightly));
    }

    #[test]
    fn runtime_stable_primitives_are_current() {
        assert_current("zz_gen_num_stable.rs", num(Variant::Stable));
    }

    #[test]
    fn runtime_nightly_primitives_are_current() {
        assert_current("zz_gen_num_nightly.rs", num(Variant::Nightly));
    }

    #[test]
    fn runtime_engines_are_current() {
        assert_current("zz_gen_engines.rs", engines());
    }

    /// Every row of `table` is a method of exactly one row trait in the
    /// nightly module, and in the stable one unless only nightly has its
    /// function.
    fn assert_one_trait_per_row(table: Table) {
        let holding = |row: &CoreFwd, nightly: bool| {
            return ROW_TRAITS
                .iter()
                .filter(|it| it.includes(table, row, nightly))
                .count();
        };
        for row in table.rows() {
            let name = row.name.name();
            let stable = match row.when.gate {
                Gate::Nightly => 0,
                _ => 1,
            };
            assert_eq!(holding(row, true), 1, "{name}");
            assert_eq!(holding(row, false), stable, "{name}");
        }
    }

    #[test]
    fn every_integer_forward_has_one_primitive_trait() {
        for table in INT_TABLES {
            assert_one_trait_per_row(table);
        }
    }

    #[test]
    fn every_float_forward_has_one_primitive_trait() {
        assert_one_trait_per_row(Table::CoreFloat);
    }

    #[test]
    fn every_ascii_forward_has_one_primitive_trait() {
        assert_one_trait_per_row(Table::CoreAscii);
    }

    #[test]
    fn every_float_math_forward_has_one_primitive_trait() {
        assert_one_trait_per_row(Table::FloatMath);
    }
}
