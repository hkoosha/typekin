//! Generated names written with their final spelling (`zmachinery::quote`):
//! every expansion agrees with the one typekin made when it wrote
//! every generated name reserved and released them afterwards, in a pass
//! over the finished hidden module (the oracle, `unreserve`, kept here as it
//! ran for bindings, but given `zmachinery::quote::NEVER_RELEASED` and reading
//! `!=` as no macro's `!`, and extended to items, generic parameters, and
//! lifetimes), so the list holds every name typekin's own code writes bare.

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

    use crate::zmachinery::quote::{
        NEVER_RELEASED,
        generated_name,
        reserved,
    };

    /// The released form of `output`, an expansion of `attr` and `item`
    /// written with every generated name reserved: the hidden module's
    /// body released by [`unreserve`] with the names re-exported beside it
    /// and the identifiers of `item` as written taken, and for the names
    /// but bindings, those of `attr` too.
    pub(crate) fn released(
        output: TokenStream,
        attr: &TokenStream,
        item: &TokenStream,
    ) -> TokenStream {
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
        let exports = exports(&tokens[at + 3..], module);
        let mut taken = exports
            .iter()
            .filter(|it| !it.starts_with(|it: char| it.is_ascii_lowercase()))
            .cloned()
            .collect::<BTreeSet<_>>();
        identifiers(item.clone(), &mut taken);
        let mut written = BTreeSet::new();
        identifiers(attr.clone(), &mut written);
        identifiers(item.clone(), &mut written);
        let released = unreserve(group.stream(), &taken, &written, &exports);
        let mut copy = Group::new(Delimiter::Brace, released);
        copy.set_span(group.span());
        let mut result = tokens[..at + 2].to_vec();
        result.push(TokenTree::Group(copy));
        result.extend(tokens[at + 3..].iter().cloned());
        return result.into_iter().collect();
    }

    /// Every identifier of `tokens`, at every depth.
    fn identifiers(
        tokens: TokenStream,
        found: &mut BTreeSet<String>,
    ) {
        for token in tokens {
            match token {
                TokenTree::Group(group) => identifiers(group.stream(), found),
                TokenTree::Ident(ident) => {
                    found.insert(ident.to_string());
                }
                TokenTree::Punct(_) | TokenTree::Literal(_) => {}
            }
        }
    }

    /// The names `use #module::#name;` re-exports in `tokens`.
    fn exports(
        tokens: &[TokenTree],
        module: &Ident,
    ) -> BTreeSet<String> {
        return tokens
            .windows(6)
            .filter(|it| {
                return is_ident(it.first(), "use")
                    && matches!(&it[1], TokenTree::Ident(it) if it == module)
                    && is_path_separator(it, 2)
                    && is_punct(it.get(5), ';');
            })
            .filter_map(|it| match &it[4] {
                TokenTree::Ident(name) => Some(name.to_string()),
                _ => None,
            })
            .collect();
    }

    /// The literal macro's names in the module's `tokens`: its
    /// `macro_rules!`, and the alias it is re-exported as.
    fn macros(tokens: &[TokenTree]) -> BTreeSet<String> {
        let named = |it: &[TokenTree]| {
            let alias = matches!(&it[0], TokenTree::Ident(it) if it.to_string().starts_with("__typekin"))
                && is_ident(it.get(1), "as");
            let definition =
                is_ident(it.first(), "macro_rules") && is_punct(it.get(1), '!');
            return match (&it[2], alias || definition) {
                (TokenTree::Ident(name), true) => Some(name.to_string()),
                _ => None,
            };
        };
        return tokens.windows(3).filter_map(named).collect();
    }

    // -------------------------------------------------------------------------
    // The release pass as typekin ran it after emission.

    /// Generated code that meets no caller name with its reserved names
    /// released. Each binding `__name` becomes `name` and drops the `@ _`
    /// that forces it to bind, where `name` is a keyword-free identifier no
    /// other token names (`taken`, the items beside the generated code,
    /// included; the literal macro's names, a lower-case export, its
    /// `macro_rules!` and its alias, live in the macro namespace, which no
    /// binding meets) and that `NEVER_RELEASED` does not list.
    /// `macro_rules!` bodies, which expand where the caller's names are,
    /// keep theirs. A `__name` that also stands after `.`, `::`, `'`,
    /// or an item keyword, or before `::` or a macro's `!`, names an item
    /// and stays. A caller's path anchored at the module's parent
    /// (`super::name`) takes `name`: the expansion takes every identifier
    /// the caller wrote.
    ///
    /// Every other generated name (`__Seal`, `__T`, `'__de`) becomes `name`
    /// wherever it stands, unless the caller wrote it, it is exported beside
    /// the type, or `name` is a keyword or is written in the attribute or the
    /// item, or stands in the module anywhere but after `.` or `::` (the
    /// head of a path anchored at the parent included).
    fn unreserve(
        tokens: TokenStream,
        taken: &BTreeSet<String>,
        written: &BTreeSet<String>,
        exports: &BTreeSet<String>,
    ) -> TokenStream {
        let mut taken = taken.clone();
        taken.extend(NEVER_RELEASED.map(str::to_owned));
        let mut names = written.clone();
        names.extend(written.iter().filter_map(|it| {
            return generated_name(it).map(str::to_owned);
        }));
        let mut kept = exports.clone();
        kept.extend(written.iter().cloned());
        let mut bindings = Bindings {
            taken,
            pinned: BTreeSet::new(),
            names,
            kept,
        };
        bindings.scan(tokens.clone());
        let tokens = tokens.into_iter().collect::<Vec<_>>();
        for name in macros(&tokens) {
            if !written.contains(&name) {
                bindings.taken.remove(&name);
            }
        }
        let tokens = tokens.into_iter().collect::<TokenStream>();
        return bindings.release(tokens);
    }

    /// What [`unreserve`] learns from the tokens: the identifiers that
    /// stand where a binding would meet them, the reserved ones that name
    /// items, and the identifiers that stand where an item, a generic
    /// parameter, or a lifetime would meet them.
    struct Bindings {
        taken: BTreeSet<String>,
        pinned: BTreeSet<String>,
        names: BTreeSet<String>,
        kept: BTreeSet<String>,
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
                        let member = is_member(&tokens, index);
                        let anchored = is_anchored(&tokens, index);
                        if generated_name(&text).is_none()
                            && (!member || anchored)
                        {
                            self.names.insert(text.clone());
                        }
                        if !is_bare(&tokens, index) {
                            if reserved(&text).is_some() {
                                self.pinned.insert(text);
                            }
                            else if anchored {
                                self.taken.insert(text);
                            }
                            continue;
                        }
                        self.taken.insert(text);
                    }
                    TokenTree::Punct(_) | TokenTree::Literal(_) => {}
                }
            }
        }

        /// The name `text` is released as, if any: as a binding unless it
        /// is a `lifetime`, else as any other generated name.
        fn released(
            &self,
            text: &str,
            lifetime: bool,
        ) -> Option<Ident> {
            if !lifetime && let Some(name) = reserved(text) {
                if self.pinned.contains(text) || self.taken.contains(name) {
                    return None;
                }
                return syn::parse_str::<Ident>(name).ok();
            }
            let name = generated_name(text)?;
            if self.kept.contains(text) || self.names.contains(name) {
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
                        if !is_macro_body(&tokens, index - 1) =>
                    {
                        let mut released = Group::new(
                            group.delimiter(),
                            self.release(group.stream()),
                        );
                        released.set_span(group.span());
                        result.push(TokenTree::Group(released));
                    }
                    TokenTree::Ident(ident) => {
                        let lifetime =
                            index >= 2 && is_punct(tokens.get(index - 2), '\'');
                        let text = ident.to_string();
                        let Some(mut name) = self.released(&text, lifetime)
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

    /// `tokens[index]` follows `.` or `::`: a member, which no generated
    /// name meets.
    fn is_member(
        tokens: &[TokenTree],
        index: usize,
    ) -> bool {
        let before = index.checked_sub(1).and_then(|it| tokens.get(it));
        return is_punct(before, '.')
            || index
                .checked_sub(2)
                .is_some_and(|it| is_path_separator(tokens, it));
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

    /// `tokens[index]` follows `super ::`: the head of a caller's anchored
    /// path.
    fn is_anchored(
        tokens: &[TokenTree],
        index: usize,
    ) -> bool {
        return index.checked_sub(3).is_some_and(|it| {
            return is_ident(tokens.get(it), "super")
                && is_path_separator(tokens, it + 1);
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
    use crate::typ::numeric::overlay::{
        OverlayKind,
        overlay_kind,
    };
    use crate::typ::{
        bitflag,
        numeric,
        packed,
        text,
    };
    use crate::zmachinery::hide::{
        HideCfg,
        Hideable,
        reparse,
    };
    use crate::zmachinery::lib::Named as _;
    use crate::zmachinery::quote::{
        Mode,
        with_mode,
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
                syn::parse2::<numeric::cfg::Cfg>,
                |cfg, item: ItemStruct| {
                    return numeric::maker::ekran(Box::new(cfg), item);
                },
            ),
            "ieee_float" => hideable(
                attr,
                item,
                |attr| numeric::cfg::Cfg::parse_ieee_float.parse2(attr),
                |cfg, item: ItemStruct| {
                    return numeric::maker::ekran(Box::new(cfg), item);
                },
            ),
            "bitflag" => hideable(
                attr,
                item,
                syn::parse2::<bitflag::cfg::Cfg>,
                |cfg, item: ItemEnum| {
                    bitflag::maker::ekran(Box::new(cfg), item)
                },
            ),
            "packed" => hideable(
                attr,
                item,
                syn::parse2::<packed::maker::Cfg>,
                |cfg, item: packed::maker::PackedItem| {
                    return packed::maker::ekran(Box::new(cfg), item);
                },
            ),
            "text" => hideable(
                attr,
                item,
                syn::parse2::<text::cfg::Cfg>,
                text::maker::ekran,
            ),
            overlay => {
                let overlay = OverlayKind::of(overlay)
                    .unwrap_or_else(|| panic!("no family {overlay}"));
                let kind = overlay_kind(overlay, &item)?;
                hideable(
                    attr,
                    item,
                    move |attr| {
                        let parser = |input: ParseStream| {
                            return numeric::cfg::Cfg::parse_kind_with_overlay(
                                input,
                                overlay,
                                kind,
                            );
                        };
                        return parser.parse2(attr);
                    },
                    |cfg, item: ItemStruct| {
                        return numeric::maker::ekran(Box::new(cfg), item);
                    },
                )
            }
        };
    }

    /// As `zmachinery::hide::expand_hideable` expands.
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
            .map(|it| oracle::released(it, attr, item)),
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
    use std::path::{
        Path,
        PathBuf,
    };
    use std::sync::OnceLock;
    use std::sync::atomic::{
        AtomicUsize,
        Ordering,
    };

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
    use crate::zmachinery::quote::{
        Emission,
        Mode,
        quote,
        released,
        with_mode,
    };

    /// The attribute macros that hide their item.
    const FAMILIES: [&str; 14] = [
        "integral",
        "ieee_float",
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

    /// The Rust sources under `root`.
    fn sources(root: &Path) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        let mut pending = vec![root.to_path_buf()];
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
        return paths;
    }

    /// Every typekin-attributed item in the source at `path`.
    fn fixtures(
        root: &Path,
        path: &Path,
    ) -> Vec<Fixture> {
        let source = std::fs::read_to_string(path).expect("a source");
        if !source.contains("#[typekin::") {
            return Vec::new();
        }
        let mut file = syn::parse_file(&source)
            .unwrap_or_else(|it| panic!("{}: {it}", path.display()));
        let name = path.strip_prefix(root).expect("under e2e");
        let name = name.display().to_string();
        let mut collect = Collect {
            file: &name,
            found: Vec::new(),
        };
        collect.visit_file_mut(&mut file);
        return collect.found;
    }

    /// How many items were compared, how many files held one, and the
    /// items whose expansions differ.
    #[derive(Default)]
    struct Compared {
        items: usize,
        files: usize,
        failures: Vec<String>,
    }

    impl Compared {
        fn add(
            &mut self,
            fixture: &Fixture,
        ) {
            self.items += 1;
            let (written, oracle) =
                both(&fixture.family, &fixture.attr, &fixture.item);
            if written != oracle {
                let difference = difference(&written, &oracle);
                self.failures
                    .push(format!("{}\n{difference}", fixture.name));
            }
        }

        fn merge(
            mut self,
            other: Self,
        ) -> Self {
            self.items += other.items;
            self.files += other.files;
            self.failures.extend(other.failures);
            return self;
        }
    }

    /// A source whose items several threads compare: each takes the next one.
    struct Shared {
        path: PathBuf,
        next: AtomicUsize,
        /// How many items the source holds, once a thread has read it.
        items: OnceLock<usize>,
    }

    impl Shared {
        fn new(path: PathBuf) -> Self {
            return Self {
                path,
                next: AtomicUsize::new(0),
                items: OnceLock::new(),
            };
        }

        /// Whether every item is taken.
        fn exhausted(&self) -> bool {
            let next = self.next.load(Ordering::Relaxed);
            return self.items.get().is_some_and(|it| *it <= next);
        }
    }

    /// Compares the items of every source under `root`, spread over the
    /// machine's threads by item. Tokens cannot leave their thread, so each
    /// thread reads the sources it takes items from.
    fn compare(root: &Path) -> Compared {
        let sources = sources(root)
            .into_iter()
            .map(Shared::new)
            .collect::<Vec<_>>();
        let threads =
            std::thread::available_parallelism().map_or(1, |it| it.get());
        let work = |worker: usize| {
            let mut compared = Compared::default();
            // Each thread starts at another source, so few read the same one.
            let start = worker * sources.len() / threads;
            let (before, after) = sources.split_at(start);
            for source in after.iter().chain(before) {
                if source.exhausted() {
                    continue;
                }
                let found = fixtures(root, &source.path);
                source.items.get_or_init(|| found.len());
                loop {
                    let index = source.next.fetch_add(1, Ordering::Relaxed);
                    let Some(fixture) = found.get(index)
                    else {
                        break;
                    };
                    compared.files += usize::from(index == 0);
                    compared.add(fixture);
                }
            }
            return compared;
        };
        let mut compared = std::thread::scope(|scope| {
            let workers = (0..threads)
                .map(|worker| scope.spawn(move || work(worker)))
                .collect::<Vec<_>>();
            return workers
                .into_iter()
                .map(|it| it.join().expect("a worker"))
                .fold(Compared::default(), Compared::merge);
        });
        compared.failures.sort();
        return compared;
    }

    #[test]
    fn broken_release_fails_the_oracle() {
        let attr = "domain = self::value(_)".parse::<TokenStream>().unwrap();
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
        assert_agrees(
            "integral",
            "domain = self::value(_)",
            "struct Level(u8);",
        );
    }

    #[test]
    fn callback_named_like_a_binding_keeps_it_reserved() {
        assert_agrees("integral", "domain = self::raw(_)", "struct Level(u8);");
    }

    #[test]
    fn friend_type_releases_beside_its_anchored_path() {
        assert_agrees(
            "integral",
            "domain = 1..=100, friend = [Make for Source, Math for u8]",
            "struct Level(u8);",
        );
    }

    #[test]
    fn literal_macro_arms_keep_their_bindings_reserved() {
        assert_agrees("integral", "domain = 1..=100", "pub struct Level(u8);");
    }

    /// The literal macro lives in the macro namespace, so a binding of its
    /// name is released beside it.
    #[test]
    fn binding_named_like_the_literal_macro_is_released() {
        assert_agrees("integral", "domain = 1..=100", "struct Value(u32);");
        let attr = "domain = 1..=100".parse::<TokenStream>().unwrap();
        let item = "struct Value(u32);".parse::<TokenStream>().unwrap();
        let expansion = expansion("integral", attr, item).unwrap().to_string();

        assert!(expansion.contains("macro_rules ! value"), "{expansion}");
        assert!(expansion.contains("make (value)"), "{expansion}");
        assert!(!expansion.contains("make (__value)"), "{expansion}");
    }

    /// `__T` stays beside `struct W<T>`, and only there.
    #[test]
    fn generic_parameter_named_like_a_generated_one_keeps_it_reserved() {
        let attr = "without = external, domain = 1..=100"
            .parse::<TokenStream>()
            .unwrap();
        let expand = |item: &str| {
            let item = item.parse::<TokenStream>().unwrap();
            let expansion = expansion("integral", attr.clone(), item);
            return expansion.unwrap().to_string();
        };
        let generic = expand("struct W<T>(u32);");
        let plain = expand("struct W(u32);");

        assert!(generic.contains("fn checked_add < __T >"), "{generic}");
        assert!(!generic.contains("fn checked_add < T >"), "{generic}");
        assert!(plain.contains("fn checked_add < T >"), "{plain}");
        assert!(!plain.contains("< __T >"), "{plain}");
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
    fn bitflag_friend_releases_beside_its_anchored_path() {
        assert_agrees(
            "bitflag",
            "repr = u8, friend = Make for Source",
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
    fn doc_link_releases_beside_the_doc_only_import() {
        assert_agrees(
            "integral",
            "domain = 1..=100",
            "/// Above [`Floor`].\nstruct Level(u8);",
        );
    }

    /// Only stable text literal macros need a handle.
    fn assert_readable(tokens: TokenStream) {
        for token in tokens {
            match token {
                TokenTree::Group(group) => assert_readable(group.stream()),
                TokenTree::Ident(name) => assert!(
                    name == "__TYPEKIN" || !name.to_string().starts_with("__"),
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
    fn readable_names_cover_inline_proof_calls() {
        let attr = quote! {
            with = human_readable, without = external, domain = 1..=1000,
            friend = [Within for Percent, Rescale for Level],
        };
        let input = quote! { struct Score(u16); };
        let result = expansion("integral", attr, input);
        assert_readable(result.unwrap());
    }

    #[test]
    fn readable_names_cover_facet_imports_and_tokens() {
        let attr = quote! {
            with = [human_readable, external], domain = 1..=1000,
            friend = Within for Percent,
        };
        let input = quote! { struct Score(u16); };
        let result = expansion("integral", attr, input);
        assert_readable(result.unwrap());
    }

    #[test]
    fn readable_names_cover_bitflag_iterators_and_nested_core() {
        let attr = quote! { with = human_readable, without = external, repr = u8, serde = auto };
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
            with = human_readable, domain = self::__accept(_), message = "__message",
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
    fn taken_keyword_and_literal_macro_names_stay_reserved() {
        let taken = std::collections::BTreeSet::from(["Make".to_owned()]);
        let _release = Emission::release(taken);

        assert_eq!(released("__match"), None);
        assert_eq!(released("__Self"), None);
        assert_eq!(released("__value"), Some("value"));
        assert_eq!(released("__Seal"), Some("Seal"));
        assert_eq!(released("__Make"), None);
        assert_eq!(released("__TYPEKIN"), None);
        assert_eq!(released("__TYPEKIN_LIT_0A"), None);
        assert_eq!(released("__typekin_level_0a"), None);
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

    mod slow {
        use super::*;

        /// `__Make` stays where the attribute names a caller's `Make`, which
        /// the module's code meets anchored, as `__Math` does beside the
        /// capability `Math`; traits the attribute does not name drop their
        /// `__`.
        #[test]
        fn caller_item_named_like_a_generated_trait_keeps_it_reserved() {
            let attr =
                "without = external, domain = 1..=100, friend = Math for Make";
            let item = "struct Level(u8);";
            assert_agrees("integral", attr, item);
            let expansion = expansion(
                "integral",
                attr.parse().unwrap(),
                item.parse().unwrap(),
            );
            let expansion = expansion.unwrap().to_string();

            assert!(expansion.contains("trait __Make : Seal"), "{expansion}");
            assert!(
                expansion.contains("impl __Make for super :: Make"),
                "{expansion}",
            );
            assert!(!expansion.contains("trait Make"), "{expansion}");
            assert!(expansion.contains("trait Rel : Seal"), "{expansion}");
        }

        #[test]
        fn every_fixture_item_expands_as_the_release_pass_had_it() {
            let root =
                Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ztests/e2e");
            let Compared {
                items,
                files,
                failures,
            } = compare(&root);
            assert!(items > 1000, "{items} items");
            assert!(files > 50, "{files} files");
            assert!(
                failures.is_empty(),
                "{} of {items} items differ:\n{}",
                failures.len(),
                failures.join("\n\n"),
            );
        }
    }
}
