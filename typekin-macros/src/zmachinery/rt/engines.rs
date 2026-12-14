//! The runtime's proof engines (ADR 0038, phase 5): the `Within` subset
//! check (`domain/within_const.rs`) and the `Rescale` arithmetic
//! (`integral/rescale_const.rs`) as `typekin::rt::within` and
//! `typekin::rt::rescale`. Typekin compiles each file and emits the parts a
//! target calls (`Part`), every item private, into an inline target
//! (`inline`); the runtime holds each file whole, once, its public items
//! renamed (`runtime`), and an `rt` target imports those of its parts under
//! the names the generated code uses (`imports`).

use std::cell::RefCell;
use std::collections::{
    BTreeMap,
    BTreeSet,
};

use proc_macro2::{
    Delimiter,
    Group,
    Ident,
    Spacing,
    TokenStream,
    TokenTree,
};
use quote::format_ident;

use crate::zmachinery::rt::base::Rt;
use crate::zmachinery::zz_quote::{
    Readable,
    generated,
    generated_spanned,
    quote,
    released,
    reserved,
};

/// The rule above a part's heading (`// {heading}`) in an engine's source.
const RULE: &str = "// \
    -----------------------------------------------------------------------------";

/// A part of an engine's source, the lines from its heading to the next:
/// a target emits only the parts it calls, after the lines above the first
/// heading, which every part uses.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Part {
    /// `within`: the message text, beside which a target emits the
    /// panicking helpers (`domain::within::emit_messages`).
    Messages,
    /// `within`: the least member of a form outside `min..=max`.
    Outside,
    /// `within`: the subset check, which takes the `Outside` step first.
    Subset,
    /// `within`: the closure of an 8-bit operation by enumeration.
    Closure,
    /// `rescale`: the hull of a published form.
    Hull,
    /// `rescale`: the linear map.
    Map,
}

impl Part {
    /// The part this one calls.
    fn needs(self) -> Option<Self> {
        return match self {
            Self::Subset => Some(Self::Outside),
            _ => None,
        };
    }
}

/// One part of an engine: its heading in the source and its public items.
struct Section {
    part: Part,
    heading: &'static str,
    /// The public items, by their emitted names: what an `rt` target that
    /// calls the part imports.
    public: &'static [&'static str],
}

/// One engine: its source and how its names read in the runtime.
pub(crate) struct Engine {
    /// The runtime module.
    pub(crate) module: &'static str,
    /// The module's doc.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) doc: &'static str,
    /// The file typekin compiles and emits.
    pub(crate) source: &'static str,
    /// The prefixes the runtime drops from the file's names, in order.
    prefixes: &'static [&'static str],
    /// Names no prefix rule gives: `(emitted, runtime)`.
    exact: &'static [(&'static str, &'static str)],
    /// The public items above the first heading, by their emitted names.
    public: &'static [&'static str],
    /// The parts, in source order.
    sections: &'static [Section],
}

pub(crate) const WITHIN: Engine = Engine {
    module: "within",
    doc: "The subset check of `Within` proofs: whether every member of a \
        source's form lies in a target's raw range and form, decided during \
        const evaluation, and the closure of an 8-bit operation over a \
        validation table by enumeration. Values are sign and magnitude, \
        `(negative, magnitude)`; a form is a modulus and its pieces, sorted \
        by `(residue, lo)`.",
    source: include_str!("../../domain/within_const.rs"),
    prefixes: &[
        "__typekin_within_",
        "__TypekinWithin",
    ],
    exact: &[("__TypekinWithin", "Verdict")],
    public: &[
        "__TypekinWithinValue",
        "__TypekinWithinPiece",
        "__TypekinWithinForm",
        "__TypekinWithinPair",
    ],
    sections: &[
        Section {
            part: Part::Messages,
            heading: "Messages",
            public: &[
                "__typekin_within_refute",
                "__typekin_within_explain",
                "__typekin_within_refute_pair",
            ],
        },
        Section {
            part: Part::Outside,
            heading: "Outside the range",
            public: &[],
        },
        Section {
            part: Part::Subset,
            heading: "Subset check",
            public: &[
                "__TypekinWithin",
                "__typekin_within_subset",
            ],
        },
        Section {
            part: Part::Closure,
            heading: "Closure by enumeration",
            public: &[
                "__TypekinWithinOp",
                "__TypekinWithinPolicy",
                "__TypekinWithinOperand",
                "__typekin_within_closed",
            ],
        },
    ],
};

pub(crate) const RESCALE: Engine = Engine {
    module: "rescale",
    doc: "The arithmetic of `Rescale` friends: the hull of a source's \
        published form, and the linear map of a source value onto a target's \
        hull. Values are two's-complement bits in a `u128`.",
    source: include_str!("../../integral/rescale_const.rs"),
    prefixes: &[
        "__typekin_rescale_",
        "__TypekinRescale",
    ],
    exact: &[("__typekin_rescale", "map")],
    public: &[],
    sections: &[
        Section {
            part: Part::Hull,
            heading: "Hull",
            public: &[
                "__TypekinRescaleHull",
                "__TypekinRescalePiece",
                "__typekin_rescale_hull",
            ],
        },
        Section {
            part: Part::Map,
            heading: "Map",
            public: &[
                "__TypekinRescaleRound",
                "__typekin_rescale",
            ],
        },
    ],
};

impl Engine {
    /// Every public item, by its emitted name.
    fn public(&self) -> impl Iterator<Item = &'static str> {
        let sections = self.sections.iter().flat_map(|it| it.public);
        return self.public.iter().chain(sections).copied();
    }

    /// `name` as the runtime calls it, for a public item; `None` for
    /// anything else, which keeps its name: a private helper's prefix keeps
    /// it apart from the locals of the same word.
    pub(crate) fn runtime(
        &self,
        name: &str,
    ) -> Option<String> {
        if !self.public().any(|it| it == name) {
            return None;
        }
        if let Some((_, it)) = self.exact.iter().find(|(it, _)| *it == name) {
            return Some((*it).to_owned());
        }
        return self
            .prefixes
            .iter()
            .find_map(|it| name.strip_prefix(it))
            .filter(|it| !it.is_empty())
            .map(str::to_owned);
    }

    /// `text` with every public item's name as the runtime calls it, the
    /// longest names first, since one may start another.
    #[cfg(test)]
    pub(crate) fn doc_text(
        &self,
        text: &str,
    ) -> String {
        let mut names = self.public().collect::<Vec<_>>();
        names.sort_by_key(|it| std::cmp::Reverse(it.len()));
        let mut result = text.to_owned();
        for name in names {
            let runtime = self.runtime(name).expect("a public item");
            result = result.replace(name, &runtime);
        }
        return result;
    }

    /// The sections `parts` calls, with the parts they call in turn.
    fn called(
        &self,
        parts: &[Part],
    ) -> impl Iterator<Item = &Section> {
        return self.sections.iter().filter(|section| {
            return parts.iter().any(|&part| {
                return part == section.part
                    || part.needs() == Some(section.part);
            });
        });
    }

    /// The source lines above the first heading, then those of each called
    /// section.
    fn text(
        &self,
        parts: &[Part],
    ) -> String {
        let called = self.called(parts).collect::<Vec<_>>();
        let mut result = String::new();
        let mut keep = true;
        let mut lines = self.source.lines();
        while let Some(line) = lines.next() {
            if line == RULE {
                let heading = lines
                    .next()
                    .and_then(|it| it.strip_prefix("// "))
                    .expect("a heading follows the rule");
                keep = called.iter().any(|it| it.heading == heading);
                continue;
            }
            if keep {
                result.push_str(line);
                result.push('\n');
            }
        }
        return result;
    }

    /// The items of `parts` for an inline target's scope, every item
    /// private, its bindings written as the setting in force writes them
    /// (`zz_quote::released`). The source's `pub(crate)` serves typekin's
    /// own use. The private source of each choice of parts is lexed and
    /// stripped once per thread and kept as text (`PRIVATE`), and so is
    /// each release of its bindings: a token stream is only valid in the
    /// macro call that made it.
    pub(crate) fn inline(
        &self,
        parts: &[Part],
    ) -> TokenStream {
        return PRIVATE.with_borrow_mut(|cache| {
            let key = (self.module, parts.to_vec());
            let Private {
                text,
                bindings,
                met,
                releases,
            } = cache.entry(key).or_insert_with(|| {
                let source =
                    self.text(parts).parse().expect("the engine is valid Rust");
                let source = private(source);
                let (mut bindings, mut met) =
                    (BTreeSet::new(), BTreeSet::new());
                names_of(source.clone(), &mut bindings, &mut met);
                return Private {
                    text: source.to_string(),
                    bindings,
                    met,
                    releases: BTreeMap::new(),
                };
            });
            // Readable item names also depend on the caller's names, not
            // just on the binding set used as the release cache key.
            if Readable::active() {
                return release(
                    text.parse().expect("the engine is valid Rust"),
                );
            }
            let names = bindings
                .iter()
                .filter(|it| {
                    return reserved(it)
                        .is_some_and(|name| !met.contains(name))
                        && released(it).is_some();
                })
                .cloned()
                .collect::<Vec<_>>();
            let text = match names.is_empty() {
                true => &*text,
                false => releases.entry(names).or_insert_with(|| {
                    let source =
                        text.parse().expect("the engine is valid Rust");
                    return release(source).to_string();
                }),
            };
            return text.parse().expect("the engine is valid Rust");
        });
    }

    /// The public items of `parts` under the names the generated code uses,
    /// for an `rt` target's scope in place of the inline copy.
    pub(crate) fn imports(
        &self,
        rt: &Rt,
        parts: &[Part],
    ) -> TokenStream {
        let module = rt.item(self.module);
        let called = self.called(parts).flat_map(|it| it.public);
        let items = self.public.iter().chain(called).map(|emitted| {
            let runtime = self.runtime(emitted).expect("a public item");
            let (runtime, emitted) =
                (format_ident!("{runtime}"), generated(emitted));
            return quote! { #runtime as #emitted };
        });
        return quote! {
            #[allow(unused_imports)]
            use #module::{#(#items),*};
        };
    }
}

thread_local! {
    /// Each engine's `inline` source by module and parts.
    static PRIVATE: RefCell<BTreeMap<(&'static str, Vec<Part>), Private>> =
        const { RefCell::new(BTreeMap::new()) };
}

/// An engine's private source for a choice of parts, as text.
struct Private {
    text: String,
    /// The generated bindings it names (`zz_quote::reserved`).
    bindings: BTreeSet<String>,
    /// The names a released binding would meet in it, which its bindings
    /// keep reserved.
    met: BTreeSet<String>,
    /// The source with the bindings of each key released, as text.
    releases: BTreeMap<Vec<String>, String>,
}

/// Adds the generated bindings `tokens` names to `bindings`, and to `met`
/// the names a released binding would meet there: its identifiers where a
/// binding stands, and, without their `__`, the reserved ones where none
/// does (after `.`, `::`, `'`, or an item keyword; before `::` or a
/// macro's `!`).
fn names_of(
    tokens: TokenStream,
    bindings: &mut BTreeSet<String>,
    met: &mut BTreeSet<String>,
) {
    let tokens = tokens.into_iter().collect::<Vec<_>>();
    for (index, tree) in tokens.iter().enumerate() {
        match tree {
            TokenTree::Group(group) => names_of(group.stream(), bindings, met),
            TokenTree::Ident(ident) => {
                let text = ident.to_string();
                match (reserved(&text), stands_bare(&tokens, index)) {
                    (Some(_), true) => bindings.insert(text),
                    (Some(name), false) => met.insert(name.to_owned()),
                    (None, true) => met.insert(text),
                    (None, false) => false,
                };
            }
            TokenTree::Punct(_) | TokenTree::Literal(_) => {}
        }
    }
}

/// Whether `tokens[index]`, an identifier, stands where a binding would.
fn stands_bare(
    tokens: &[TokenTree],
    index: usize,
) -> bool {
    let punct = |at: Option<usize>, char: char| {
        return matches!(
            at.and_then(|it| tokens.get(it)),
            Some(TokenTree::Punct(it)) if it.as_char() == char
        );
    };
    let separator = |at: Option<usize>| {
        let joint = matches!(
            at.and_then(|it| tokens.get(it)),
            Some(TokenTree::Punct(it))
                if it.as_char() == ':' && it.spacing() == Spacing::Joint
        );
        return joint && punct(at.map(|it| it + 1), ':');
    };
    let before = index.checked_sub(1);
    let keyword = matches!(
        before.and_then(|it| tokens.get(it)),
        Some(TokenTree::Ident(it)) if [
            "fn",
            "const",
            "static",
            "mod",
            "type",
            "struct",
            "enum",
            "union",
            "trait",
        ]
        .iter()
        .any(|keyword| it == keyword)
    );
    let member = punct(before, '.')
        || punct(before, '\'')
        || separator(index.checked_sub(2))
        || keyword;
    let bang = matches!(
        tokens.get(index + 1),
        Some(TokenTree::Punct(it))
            if it.as_char() == '!' && it.spacing() == Spacing::Alone
    );
    let head = separator(Some(index + 1)) || bang;
    return !member && !head;
}

/// `tokens` with each binding the setting in force releases written
/// without its `__` and without the `@ _` that forces it.
fn release(tokens: TokenStream) -> TokenStream {
    let tokens = tokens.into_iter().collect::<Vec<_>>();
    let mut result = Vec::with_capacity(tokens.len());
    let mut index = 0;
    while let Some(tree) = tokens.get(index) {
        index += 1;
        match tree {
            TokenTree::Group(group) => {
                let mut copy =
                    Group::new(group.delimiter(), release(group.stream()));
                copy.set_span(group.span());
                result.push(TokenTree::Group(copy));
            }
            TokenTree::Ident(ident) => {
                let text = ident.to_string();
                let Some(name) = released(&text)
                else {
                    result.push(TokenTree::Ident(generated_spanned(
                        &text,
                        ident.span(),
                    )));
                    continue;
                };
                result.push(TokenTree::Ident(Ident::new(name, ident.span())));
                let forced = matches!(
                    tokens.get(index),
                    Some(TokenTree::Punct(it)) if it.as_char() == '@'
                ) && matches!(
                    tokens.get(index + 1),
                    Some(TokenTree::Ident(it)) if it == "_"
                );
                if forced {
                    index += 2;
                }
            }
            other => result.push(other.clone()),
        }
    }
    return result.into_iter().collect();
}

/// Whether `group`, after `previous`, completes a `pub(crate)`.
pub(crate) fn crate_visibility(
    previous: Option<&TokenTree>,
    group: &Group,
) -> bool {
    return group.delimiter() == Delimiter::Parenthesis
        && group.stream().to_string() == "crate"
        && matches!(previous, Some(TokenTree::Ident(it)) if it == "pub");
}

/// `tokens` with every `pub(crate)` removed, at every depth.
fn private(tokens: TokenStream) -> TokenStream {
    let mut result = Vec::new();
    for tree in tokens {
        let TokenTree::Group(group) = tree
        else {
            result.push(tree);
            continue;
        };
        if crate_visibility(result.last(), &group) {
            result.pop();
            continue;
        }
        let mut copy = Group::new(group.delimiter(), private(group.stream()));
        copy.set_span(group.span());
        result.push(TokenTree::Group(copy));
    }
    return result.into_iter().collect();
}
