//! The runtime's proof engines (ADR 0038, phase 5): the `Within` subset
//! check (`domain/within_const.rs`) and the `Rescale` arithmetic
//! (`integral/rescale_const.rs`) as `typekin::rt::within` and
//! `typekin::rt::rescale`. Typekin compiles each file and emits it, every
//! item private, into an inline target (`inline`); the runtime holds it
//! once, its public items renamed (`runtime`), and an `rt` target imports
//! those under the names the generated code uses (`imports`).

use proc_macro2::{
    Delimiter,
    Group,
    TokenStream,
    TokenTree,
};
use quote::{
    format_ident,
    quote,
};

use crate::zmachinery::rt::base::Rt;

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
    /// The public items, by their emitted names: what an `rt` target
    /// imports.
    public: &'static [&'static str],
}

pub(crate) const WITHIN: Engine = Engine {
    module: "within",
    doc: "The subset check of `Within` proofs: whether every member of a \
        source's form lies in a target's raw range and form, decided during \
        const evaluation. Values are sign and magnitude, `(negative, \
        magnitude)`; a form is a modulus and its pieces, sorted by \
        `(residue, lo)`.",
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
        "__TypekinWithin",
        "__typekin_within_subset",
        "__typekin_within_refute",
        "__typekin_within_explain",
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
    public: &[
        "__TypekinRescaleHull",
        "__TypekinRescaleRound",
        "__TypekinRescalePiece",
        "__typekin_rescale_hull",
        "__typekin_rescale",
    ],
};

impl Engine {
    /// `name` as the runtime calls it, for a public item; `None` for
    /// anything else, which keeps its name: a private helper's prefix keeps
    /// it apart from the locals of the same word.
    pub(crate) fn runtime(
        &self,
        name: &str,
    ) -> Option<String> {
        if !self.public.contains(&name) {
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
        let mut names = self.public.to_vec();
        names.sort_by_key(|it| std::cmp::Reverse(it.len()));
        let mut result = text.to_owned();
        for name in names {
            let runtime = self.runtime(name).expect("a public item");
            result = result.replace(name, &runtime);
        }
        return result;
    }

    /// The engine's items for an inline target's scope: its source, every
    /// item private. The source's `pub(crate)` serves typekin's own use.
    pub(crate) fn inline(&self) -> TokenStream {
        let source = self.source.parse().expect("the engine is valid Rust");
        return private(source);
    }

    /// The engine's public items under the names the generated code uses,
    /// for an `rt` target's scope in place of the inline copy.
    pub(crate) fn imports(
        &self,
        rt: &Rt,
    ) -> TokenStream {
        let module = rt.item(self.module);
        let items = self.public.iter().map(|emitted| {
            let runtime = self.runtime(emitted).expect("a public item");
            let (runtime, emitted) =
                (format_ident!("{runtime}"), format_ident!("{emitted}"));
            return quote! { #runtime as #emitted };
        });
        return quote! {
            #[allow(unused_imports)]
            use #module::{#(#items),*};
        };
    }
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
