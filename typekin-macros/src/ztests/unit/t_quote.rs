//! Generated bindings written with their final names (`zz_quote`, ADR
//! 0001): every expansion agrees with the one typekin made when it wrote
//! every binding reserved and released them afterwards, in a pass over the
//! finished implementation (the oracle, `unreserve`, kept here as it ran,
//! but given `zz_quote::NEVER_RELEASED` and reading `!=` as no macro's
//! `!`), so the list holds every name typekin's own code writes bare.

#[cfg(test)]
mod oracle {
    use std::collections::BTreeSet;

    use proc_macro2::{
        Delimiter,
        Group,
        Ident,
        Spacing,
        TokenStream,
        TokenTree,
    };

    use crate::zmachinery::zz_quote::{
        NEVER_RELEASED,
        reserved,
    };

    /// The released form of `output`, an expansion written with every
    /// binding reserved: its implementation, between the annotated item and
    /// the end of the hidden module, released by [`unreserve`] with the
    /// names re-exported beside it taken, unless the module imports the
    /// caller's names.
    pub(crate) fn released(output: TokenStream) -> TokenStream {
        let tokens = output.into_iter().collect::<Vec<_>>();
        let Some(at) = tokens.windows(3).position(|it| {
            return is_ident(it.first(), "mod")
                && matches!(&it[2], TokenTree::Group(group) if group.delimiter() == Delimiter::Brace);
        })
        else {
            return tokens.into_iter().collect();
        };
        let TokenTree::Ident(module) = &tokens[at + 1]
        else {
            return tokens.into_iter().collect();
        };
        let TokenTree::Group(group) = &tokens[at + 2]
        else {
            unreachable!("matched above");
        };
        let body = group.stream().into_iter().collect::<Vec<_>>();
        let end = item_end(&body);
        let rest = body[end..].iter().cloned().collect::<TokenStream>();
        let imports_module = is_punct(body.get(end), '#')
            && is_ident(body.get(end + 2), "use")
            && is_ident(body.get(end + 3), "super");
        let rest = match imports_module {
            true => rest,
            false => unreserve(rest, &exports(&tokens[at + 3..], module)),
        };
        let mut released = body[..end].iter().cloned().collect::<TokenStream>();
        released.extend(rest);
        let mut copy = Group::new(Delimiter::Brace, released);
        copy.set_span(group.span());
        let mut result = tokens[..at + 2].to_vec();
        result.push(TokenTree::Group(copy));
        result.extend(tokens[at + 3..].iter().cloned());
        return result.into_iter().collect();
    }

    /// The end of the annotated item at the start of the module's body:
    /// the `;` of a struct, the body of an enum.
    fn item_end(body: &[TokenTree]) -> usize {
        let keyword = body
            .iter()
            .position(|it| {
                is_ident(Some(it), "struct") || is_ident(Some(it), "enum")
            })
            .expect("the module starts with the annotated item");
        let enumeration = is_ident(body.get(keyword), "enum");
        return keyword
            + body[keyword..]
                .iter()
                .position(|it| {
                    return match enumeration {
                        true => matches!(it, TokenTree::Group(group) if group.delimiter() == Delimiter::Brace),
                        false => is_punct(Some(it), ';'),
                    };
                })
                .expect("the annotated item ends")
            + 1;
    }

    /// The names `use #module::#name;` re-exports in `tokens`.
    fn exports(
        tokens: &[TokenTree],
        module: &Ident,
    ) -> BTreeSet<String> {
        return tokens
            .windows(5)
            .filter(|it| {
                return is_ident(it.first(), "use")
                    && matches!(&it[1], TokenTree::Ident(it) if it == module)
                    && is_punct(it.get(4), ';');
            })
            .filter_map(|it| match &it[3] {
                TokenTree::Ident(name) => Some(name.to_string()),
                _ => None,
            })
            .collect();
    }

    // -------------------------------------------------------------------------
    // The release pass as typekin ran it after emission.

    /// Generated code that meets no caller name with its reserved names
    /// released: each binding `__name` becomes `name` and drops the `@ _`
    /// that forces it to bind, where `name` is a keyword-free identifier no
    /// other token names (`taken`, the items beside the generated code,
    /// included) and that `NEVER_RELEASED` does not list. Blocks holding
    /// the glob import and `macro_rules!` bodies, which expand where the
    /// caller's names are, keep theirs. A `__name` that also stands after
    /// `.`, `::`, `'`, or an item keyword, or before `::` or a macro's `!`,
    /// names an item and stays.
    fn unreserve(
        tokens: TokenStream,
        taken: &BTreeSet<String>,
    ) -> TokenStream {
        let mut taken = taken.clone();
        taken.extend(NEVER_RELEASED.map(str::to_owned));
        let mut bindings = Bindings {
            taken,
            pinned: BTreeSet::new(),
        };
        bindings.scan(tokens.clone());
        return bindings.release(tokens);
    }

    /// What [`unreserve`] learns from the tokens: the identifiers that
    /// stand where a binding would meet them, and the reserved ones that
    /// name items.
    struct Bindings {
        taken: BTreeSet<String>,
        pinned: BTreeSet<String>,
    }

    /// Keywords after which an identifier names an item.
    const ITEM_KEYWORDS: [&str; 9] = [
        "fn",
        "const",
        "static",
        "mod",
        "type",
        "struct",
        "enum",
        "union",
        "trait",
    ];

    impl Bindings {
        fn scan(
            &mut self,
            tokens: TokenStream,
        ) {
            let tokens = tokens.into_iter().collect::<Vec<_>>();
            for (index, token) in tokens.iter().enumerate() {
                match token {
                    TokenTree::Group(_) if is_macro_body(&tokens, index) => {}
                    TokenTree::Group(group) => self.scan(group.stream()),
                    TokenTree::Ident(ident) => {
                        let text = ident.to_string();
                        if !is_bare(&tokens, index) {
                            if reserved(&text).is_some() {
                                self.pinned.insert(text);
                            }
                            continue;
                        }
                        self.taken.insert(text);
                    }
                    TokenTree::Punct(_) | TokenTree::Literal(_) => {}
                }
            }
        }

        /// The name `text` is released as, if any.
        fn released(
            &self,
            text: &str,
        ) -> Option<Ident> {
            let name = reserved(text)?;
            if self.pinned.contains(text) || self.taken.contains(name) {
                return None;
            }
            return syn::parse_str::<Ident>(name).ok();
        }

        fn release(
            &self,
            tokens: TokenStream,
        ) -> TokenStream {
            let tokens = tokens.into_iter().collect::<Vec<_>>();
            let mut result = Vec::with_capacity(tokens.len());
            let mut index = 0;
            while index < tokens.len() {
                let token = &tokens[index];
                index += 1;
                match token {
                    TokenTree::Group(group)
                        if !is_macro_body(&tokens, index - 1)
                            && !holds_glob(group) =>
                    {
                        let mut released = Group::new(
                            group.delimiter(),
                            self.release(group.stream()),
                        );
                        released.set_span(group.span());
                        result.push(TokenTree::Group(released));
                    }
                    TokenTree::Ident(ident) => {
                        let Some(mut name) = self.released(&ident.to_string())
                        else {
                            result.push(token.clone());
                            continue;
                        };
                        name.set_span(ident.span());
                        result.push(TokenTree::Ident(name));
                        if forced(&tokens, index) {
                            index += 2;
                        }
                    }
                    other => result.push(other.clone()),
                }
            }
            return result.into_iter().collect();
        }
    }

    fn is_punct(
        token: Option<&TokenTree>,
        char: char,
    ) -> bool {
        return matches!(token, Some(TokenTree::Punct(it)) if it.as_char() == char);
    }

    fn is_ident(
        token: Option<&TokenTree>,
        text: &str,
    ) -> bool {
        return matches!(token, Some(TokenTree::Ident(it)) if it == text);
    }

    /// `tokens[index]` and the one after it are `::`.
    fn is_path_separator(
        tokens: &[TokenTree],
        index: usize,
    ) -> bool {
        let joint = matches!(
            tokens.get(index),
            Some(TokenTree::Punct(it))
                if it.as_char() == ':' && it.spacing() == Spacing::Joint
        );
        return joint && is_punct(tokens.get(index + 1), ':');
    }

    /// `tokens[index]`, an identifier, stands where a binding would meet
    /// it: not a member (`.`, `::` before), a lifetime or label (`'`), an
    /// item's name, a path's head (`::` after), or a macro (a `!` after
    /// that is no `!=`).
    fn is_bare(
        tokens: &[TokenTree],
        index: usize,
    ) -> bool {
        let before = index.checked_sub(1).and_then(|it| tokens.get(it));
        let member = is_punct(before, '.')
            || is_punct(before, '\'')
            || index
                .checked_sub(2)
                .is_some_and(|it| is_path_separator(tokens, it))
            || ITEM_KEYWORDS.iter().any(|it| is_ident(before, it));
        let bang = matches!(
            tokens.get(index + 1),
            Some(TokenTree::Punct(it))
                if it.as_char() == '!' && it.spacing() == Spacing::Alone
        );
        let head = is_path_separator(tokens, index + 1) || bang;
        return !member && !head;
    }

    /// `tokens[index]` and the one after it are the `@ _` that forces a
    /// binding.
    fn forced(
        tokens: &[TokenTree],
        index: usize,
    ) -> bool {
        return is_punct(tokens.get(index), '@')
            && is_ident(tokens.get(index + 1), "_");
    }

    /// `tokens[index]` is the body of `macro_rules! name { .. }`.
    fn is_macro_body(
        tokens: &[TokenTree],
        index: usize,
    ) -> bool {
        return index >= 3
            && is_ident(tokens.get(index - 3), "macro_rules")
            && is_punct(tokens.get(index - 2), '!');
    }

    /// A block holding the glob import.
    fn holds_glob(group: &Group) -> bool {
        if group.delimiter() != Delimiter::Brace {
            return false;
        }
        let tokens = group.stream().into_iter().collect::<Vec<_>>();
        return tokens.windows(5).any(|it| {
            return is_ident(it.first(), "use")
                && is_ident(it.get(1), "super")
                && is_punct(it.get(2), ':')
                && is_punct(it.get(3), ':')
                && is_punct(it.get(4), '*');
        });
    }
}

#[cfg(test)]
mod expand {
    use proc_macro2::TokenStream;
    use syn::parse::{
        ParseStream,
        Parser as _,
    };
    use syn::{
        ItemEnum,
        ItemStruct,
    };

    use super::oracle;
    use crate::integral::profile::ProfileKind;
    use crate::zmachinery::zz_hide::{
        HideCfg,
        Hideable,
        reparse,
    };
    use crate::zmachinery::zz_lib::Named as _;
    use crate::zmachinery::zz_quote::{
        Mode,
        with_mode,
    };
    use crate::{
        bitflag,
        integral,
        packed,
        text,
    };

    /// `#[typekin::{family}(attr)] item` expanded as the attribute macro
    /// expands it: parsed, parsed again for the hidden module, expanded.
    pub(crate) fn expansion(
        family: &str,
        attr: TokenStream,
        item: TokenStream,
    ) -> syn::Result<TokenStream> {
        return match family {
            "integral" => hideable(
                attr,
                item,
                syn::parse2::<integral::cfg::Cfg>,
                |cfg, item: ItemStruct| {
                    return integral::maker::ekran(Box::new(cfg), item);
                },
            ),
            "float" => hideable(
                attr,
                item,
                |attr| integral::cfg::Cfg::parse_float.parse2(attr),
                |cfg, item: ItemStruct| {
                    return integral::maker::ekran(Box::new(cfg), item);
                },
            ),
            "bitflag" => hideable(
                attr,
                item,
                syn::parse2::<bitflag::Cfg>,
                |cfg, item: ItemEnum| bitflag::ekran(Box::new(cfg), item),
            ),
            "packed" => hideable(
                attr,
                item,
                syn::parse2::<packed::Cfg>,
                |cfg, item: packed::PackedItem| {
                    return packed::ekran(Box::new(cfg), item);
                },
            ),
            "text" => hideable(
                attr,
                item,
                syn::parse2::<text::cfg::Cfg>,
                text::maker::ekran,
            ),
            profile => {
                let profile = ProfileKind::of(profile)
                    .unwrap_or_else(|| panic!("no family {profile}"));
                let kind = crate::profile_kind(profile, &item)?;
                hideable(
                    attr,
                    item,
                    move |attr| {
                        let parser = |input: ParseStream| {
                            return integral::cfg::Cfg::parse_kind_with_profile(
                                input,
                                profile,
                                kind,
                            );
                        };
                        return parser.parse2(attr);
                    },
                    |cfg, item: ItemStruct| {
                        return integral::maker::ekran(Box::new(cfg), item);
                    },
                )
            }
        };
    }

    /// As `lib.rs`'s `expand_hideable` expands.
    fn hideable<C, I>(
        attr: TokenStream,
        item: TokenStream,
        parse_attr: impl Fn(TokenStream) -> syn::Result<C>,
        ekran: impl Fn(C, I) -> syn::Result<TokenStream>,
    ) -> syn::Result<TokenStream>
    where
        C: HideCfg,
        I: Hideable,
    {
        let cfg = parse_attr(attr.clone())?;
        let parsed = syn::parse2::<I>(item.clone())?;
        let (cfg, item) = match cfg.hide_in().module_for(parsed.ident()) {
            None => (cfg, parsed),
            Some(_) => reparse(attr, item, &parse_attr)?,
        };
        return ekran(cfg, item);
    }

    /// The expansion as written, and as the oracle has it: written with
    /// every binding reserved, then released by the pass; each as text, or
    /// the error.
    pub(crate) fn both(
        family: &str,
        attr: &TokenStream,
        item: &TokenStream,
    ) -> (String, String) {
        let text = |it: syn::Result<TokenStream>| {
            return match it {
                Ok(tokens) => tokens.to_string(),
                Err(error) => format!("error: {error}"),
            };
        };
        let written = text(expansion(family, attr.clone(), item.clone()));
        let oracle = text(
            with_mode(Mode::Reserve, || {
                return expansion(family, attr.clone(), item.clone());
            })
            .map(oracle::released),
        );
        return (written, oracle);
    }

    /// Where `written` and `oracle` part, with some context.
    pub(crate) fn difference(
        written: &str,
        oracle: &str,
    ) -> String {
        let at = written
            .bytes()
            .zip(oracle.bytes())
            .position(|(a, b)| a != b)
            .unwrap_or(written.len().min(oracle.len()));
        let from = at.saturating_sub(120);
        let window = |text: &str| {
            let end = (at + 120).min(text.len());
            return text.get(from..end).unwrap_or("").to_owned();
        };
        return format!(
            "written: …{}…\n oracle: …{}…",
            window(written),
            window(oracle),
        );
    }

    /// `#[typekin::{family}(attr)] item` expands as the oracle has it.
    pub(crate) fn assert_agrees(
        family: &str,
        attr: &str,
        item: &str,
    ) {
        let attr = attr.parse::<TokenStream>().expect("attribute tokens");
        let item = item.parse::<TokenStream>().expect("item tokens");
        let (written, oracle) = both(family, &attr, &item);
        assert!(
            written == oracle,
            "{family}({attr}): {}",
            difference(&written, &oracle),
        );
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use proc_macro2::{
        TokenStream,
        TokenTree,
    };
    use quote::ToTokens as _;
    use syn::visit_mut::VisitMut;

    use super::expand::{
        assert_agrees,
        both,
        difference,
        expansion,
    };
    use crate::zmachinery::zz_quote::{
        Emission,
        Mode,
        quote,
        released,
        with_mode,
    };

    /// The attribute macros that hide their item.
    const FAMILIES: [&str; 14] = [
        "integral",
        "float",
        "circular",
        "delta",
        "sequential",
        "wrapping",
        "point",
        "nominal",
        "counter",
        "limit",
        "saturating",
        "bitflag",
        "packed",
        "text",
    ];

    /// A typekin-attributed item of a fixture file: where it is, its
    /// family, and the attribute's and item's tokens as the macro gets
    /// them.
    struct Fixture {
        name: String,
        family: String,
        attr: TokenStream,
        item: TokenStream,
    }

    struct Collect<'a> {
        file: &'a str,
        found: Vec<Fixture>,
    }

    impl Collect<'_> {
        fn take(
            &mut self,
            ident: &syn::Ident,
            attrs: &mut Vec<syn::Attribute>,
            item: impl FnOnce(&[syn::Attribute]) -> TokenStream,
        ) {
            let Some(index) = attrs.iter().position(|it| {
                let path = it.path();
                return path.segments.len() == 2
                    && path.segments[0].ident == "typekin"
                    && FAMILIES
                        .iter()
                        .any(|family| path.segments[1].ident == family);
            })
            else {
                return;
            };
            let attr = attrs.remove(index);
            let family = attr.path().segments[1].ident.to_string();
            let tokens = match &attr.meta {
                syn::Meta::List(list) => list.tokens.clone(),
                _ => TokenStream::new(),
            };
            let item = item(attrs);
            attrs.insert(index, attr);
            self.found.push(Fixture {
                name: format!("{}: {ident}", self.file),
                family,
                attr: tokens,
                item,
            });
        }
    }

    impl VisitMut for Collect<'_> {
        fn visit_item_struct_mut(
            &mut self,
            item: &mut syn::ItemStruct,
        ) {
            let mut copy = item.clone();
            self.take(&item.ident, &mut copy.attrs, |attrs| {
                let mut it = item.clone();
                it.attrs = attrs.to_vec();
                return it.to_token_stream();
            });
        }

        fn visit_item_enum_mut(
            &mut self,
            item: &mut syn::ItemEnum,
        ) {
            let mut copy = item.clone();
            self.take(&item.ident, &mut copy.attrs, |attrs| {
                let mut it = item.clone();
                it.attrs = attrs.to_vec();
                return it.to_token_stream();
            });
        }
    }

    /// Every typekin-attributed item in the `e2e` sources, and how many
    /// files hold one.
    fn fixtures() -> (Vec<Fixture>, usize) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ztests/e2e");
        let mut paths = Vec::new();
        let mut pending = vec![root.clone()];
        while let Some(dir) = pending.pop() {
            for entry in std::fs::read_dir(&dir).expect("the e2e sources") {
                let path = entry.expect("an e2e source").path();
                if path.is_dir() {
                    pending.push(path);
                }
                else if path.extension().is_some_and(|it| it == "rs") {
                    paths.push(path);
                }
            }
        }
        paths.sort();
        let mut found = Vec::new();
        let mut files = 0;
        for path in paths {
            let source = std::fs::read_to_string(&path).expect("a source");
            if !source.contains("#[typekin::") {
                continue;
            }
            let mut file = syn::parse_file(&source)
                .unwrap_or_else(|it| panic!("{}: {it}", path.display()));
            let name = path.strip_prefix(&root).expect("under e2e");
            let name = name.display().to_string();
            let mut collect = Collect {
                file: &name,
                found: Vec::new(),
            };
            collect.visit_file_mut(&mut file);
            files += usize::from(!collect.found.is_empty());
            found.extend(collect.found);
        }
        return (found, files);
    }

    #[test]
    fn every_fixture_item_expands_as_the_release_pass_had_it() {
        let (fixtures, files) = fixtures();
        assert!(fixtures.len() > 1000, "{} items", fixtures.len());
        assert!(files > 50, "{files} files");
        let failures = fixtures
            .iter()
            .filter_map(|it| {
                let (written, oracle) = both(&it.family, &it.attr, &it.item);
                return (written != oracle).then(|| {
                    return format!(
                        "{}\n{}",
                        it.name,
                        difference(&written, &oracle)
                    );
                });
            })
            .collect::<Vec<_>>();
        assert!(
            failures.is_empty(),
            "{} of {} items differ:\n{}",
            failures.len(),
            fixtures.len(),
            failures.join("\n\n"),
        );
    }

    #[test]
    fn broken_release_fails_the_oracle() {
        let attr = "valid = value".parse::<TokenStream>().unwrap();
        let item = "struct Level(u8);".parse::<TokenStream>().unwrap();
        let broken = with_mode(Mode::Release, || {
            return expansion("integral", attr.clone(), item.clone());
        });
        let (written, oracle) = both("integral", &attr, &item);

        assert_eq!(written, oracle);
        assert_ne!(broken.unwrap().to_string(), oracle);
    }

    #[test]
    fn caller_name_equal_to_a_binding_keeps_it_reserved() {
        assert_agrees("integral", "valid = value", "struct Level(u8);");
    }

    #[test]
    fn callback_named_like_a_binding_keeps_it_reserved() {
        assert_agrees("integral", "valid = raw", "struct Level(u8);");
    }

    #[test]
    fn block_friend_type_keeps_the_whole_scope_reserved() {
        assert_agrees(
            "integral",
            "domain = 1..=100, friend = [_(Source) -> Make, _(u8) -> Math]",
            "struct Level(u8);",
        );
    }

    #[test]
    fn literal_macro_arms_keep_their_bindings_reserved() {
        assert_agrees("integral", "domain = 1..=100", "pub struct Level(u8);");
    }

    #[test]
    fn type_named_like_a_binding_keeps_it_reserved() {
        assert_agrees("integral", "domain = 1..=100", "struct Value(u32);");
    }

    #[test]
    fn bitflag_value_core_releases_with_the_enum() {
        assert_agrees(
            "bitflag",
            "repr = u8",
            "enum Perm { Read = 1, Write = 2 }",
        );
    }

    #[test]
    fn bitflag_friend_keeps_the_whole_scope_reserved() {
        assert_agrees(
            "bitflag",
            "repr = u8, friend = _(Source) -> Make",
            "enum Perm { Read = 1, Write = 2 }",
        );
    }

    #[test]
    fn packed_core_releases_with_the_record() {
        assert_agrees(
            "packed",
            "repr = u16",
            "struct Rgb { #[bits(0..5)] r: u8, #[bits(5..11)] g: u8 }",
        );
    }

    #[test]
    fn module_import_keeps_every_binding_reserved() {
        assert_agrees(
            "integral",
            "domain = 1..=100",
            "/// Above [`Floor`].\nstruct Level(u8);",
        );
    }

    fn assert_readable(tokens: TokenStream) {
        for token in tokens {
            match token {
                TokenTree::Group(group) => assert_readable(group.stream()),
                TokenTree::Ident(name) => assert!(
                    !name.to_string().starts_with("__"),
                    "reserved identifier {name}",
                ),
                _ => {}
            }
        }
    }

    #[test]
    fn readable_names_cover_generics_storage_and_literal_macros() {
        let attr = quote! { with = [human_readable, serde], domain = 1..=12 };
        let item = quote! { pub struct Month<T, const N: usize>(u8); };
        let result = expansion("integral", attr, item);
        assert_readable(result.unwrap());
    }

    #[test]
    fn readable_names_cover_inline_proof_engines() {
        let attr = quote! {
            with = human_readable, domain = 1..=1000,
            friend = [_(Percent) -> Within, _(Level) -> Rescale],
        };
        let input = quote! { struct Score(u16); };
        let result = expansion("integral", attr, input);
        assert_readable(result.unwrap());
    }

    #[test]
    fn readable_names_cover_runtime_imports_and_tokens() {
        let attr = quote! {
            with = [human_readable, rt], domain = 1..=1000,
            friend = _(Percent) -> Within,
        };
        let input = quote! { struct Score(u16); };
        let result = expansion("integral", attr, input);
        assert_readable(result.unwrap());
    }

    #[test]
    fn readable_names_cover_bitflag_iterators_and_nested_core() {
        let attr = quote! { with = human_readable, repr = u8, serde = auto };
        let input = quote! { enum Mode { Read = 1, Write = 2 } };
        let result = expansion("bitflag", attr, input);
        assert_readable(result.unwrap());
    }

    #[test]
    fn readable_names_cover_packed_field_checks() {
        let attr = quote! { with = human_readable, repr = u16 };
        let input = quote! { struct Header { #[bits(0..4)] tag: Digit } };
        let result = expansion("packed", attr, input);
        assert_readable(result.unwrap());
    }

    #[test]
    fn readable_names_cover_text_proofs_and_embedded_trees() {
        let attr = quote! {
            with = [human_readable, serde],
            len = 1..=12, tree = Kind { Short, Long },
        };
        let input = quote! { pub struct Label(String); };
        let result = expansion("text", attr, input);
        assert_readable(result.unwrap());
    }

    #[test]
    fn readable_names_preserve_caller_tokens() {
        let attr = quote! {
            with = human_readable, valid = __accept, message = "__message",
        };
        let item = quote! { struct Number<__Marker>(u8); };
        let result = expansion("integral", attr, item);
        let text = result.unwrap().to_string();
        assert!(text.contains("__accept"));
        assert!(text.contains("__Marker"));
        assert!(text.contains("\"__message\""));
        assert!(!text.contains("__Seal"));
    }

    #[test]
    fn readable_names_do_not_escape_the_declaration() {
        let item = quote! { struct Level(u8); };
        let enabled = quote! { with = human_readable };
        let disabled = quote! { without = human_readable };
        let before = expansion("integral", quote! {}, item.clone());
        let readable = expansion("integral", enabled, item.clone());
        let after = expansion("integral", disabled, item);
        assert_readable(readable.unwrap());
        let original = before.unwrap().to_string();
        assert!(original.contains("mod __level"));
        assert_eq!(original, after.unwrap().to_string());
    }

    #[test]
    fn binding_named_like_a_keyword_stays_reserved() {
        let taken = std::collections::BTreeSet::new();
        let _release = Emission::release(taken);

        assert_eq!(released("__match"), None);
        assert_eq!(released("__value"), Some("value"));
    }

    #[test]
    fn forced_binding_drops_its_wildcard_when_released() {
        let taken = std::collections::BTreeSet::new();
        let released = {
            let _release = Emission::release(taken);
            quote! { Some(__value @ _) => __value }
        };
        let reserved = {
            let _reserve = Emission::reserve();
            quote! { Some(__value @ _) => __value }
        };

        assert_eq!(released.to_string(), "Some (value) => value");
        assert_eq!(reserved.to_string(), "Some (__value @ _) => __value");
    }
}
