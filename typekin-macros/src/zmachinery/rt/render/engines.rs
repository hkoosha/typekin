//! Renders the runtime's proof engines (`rt::engines`) into
//! `typekin-rt/src/zz_gen_engines.rs`: each engine's file as a public
//! module, its names renamed for the runtime (`Engine::runtime`), its
//! public items `pub` and the rest private, and the comments on its items
//! as docs.

use proc_macro2::{
    Group,
    Ident,
    TokenStream,
    TokenTree,
};
use quote::format_ident;

use crate::domain::within::emit_messages;
use crate::zmachinery::rt::engines::{
    Engine,
    RESCALE,
    WITHIN,
    crate_visibility,
};
use crate::zmachinery::rt::render::traits::{
    HEADER,
    doc,
};
use crate::zmachinery::zz_quote::quote;

/// Whether a line, trimmed, starts an item, or (`variant`) an enum's
/// variant: the comment block above it documents it.
fn starts_item(
    line: &str,
    variant: bool,
) -> bool {
    const ITEMS: [&str; 9] = [
        "pub ",
        "pub(crate) ",
        "const fn ",
        "const ",
        "fn ",
        "enum ",
        "struct ",
        "impl ",
        "#[",
    ];
    if ITEMS.iter().any(|it| line.starts_with(it)) {
        return true;
    }
    return variant && line.starts_with(|it: char| it.is_ascii_uppercase());
}

/// `engine`'s source without its leading comment block (the file's own
/// header), and with the `//` comments above items and enum variants as
/// `///` docs, naming items as the runtime does. Comments inside function
/// bodies stay comments.
fn documented(engine: &Engine) -> String {
    let lines = engine.source.lines().skip_while(|it| it.starts_with("//"));
    let mut result = Vec::new();
    let mut block: Vec<&str> = Vec::new();
    let mut in_enum = false;
    for line in lines {
        let trimmed = line.trim_start();
        if trimmed.starts_with("//") {
            block.push(line);
            continue;
        }
        let docs = starts_item(trimmed, in_enum);
        for comment in block.drain(..) {
            result.push(match docs {
                true => engine.doc_text(&comment.replacen("//", "///", 1)),
                false => comment.to_owned(),
            });
        }
        if trimmed.starts_with("pub(crate) enum ") {
            in_enum = true;
        }
        if line == "}" {
            in_enum = false;
        }
        result.push(line.to_owned());
    }
    return result.join("\n");
}

/// The name of the item a visibility at `trees[index]` introduces: the
/// first identifier after its keywords.
fn item_name(
    trees: &[TokenTree],
    index: usize,
) -> Option<String> {
    const KEYWORDS: [&str; 5] = [
        "const",
        "fn",
        "type",
        "struct",
        "enum",
    ];
    return trees[index..].iter().find_map(|tree| {
        return match tree {
            TokenTree::Ident(it)
                if !KEYWORDS.contains(&it.to_string().as_str()) =>
            {
                Some(it.to_string())
            }
            _ => None,
        };
    });
}

/// `tokens` with every public engine item renamed and made `pub`; the
/// other `pub(crate)` items become private.
fn renamed(
    engine: &Engine,
    tokens: TokenStream,
) -> TokenStream {
    let trees = tokens.into_iter().collect::<Vec<_>>();
    let mut result = Vec::new();
    for (index, tree) in trees.iter().enumerate() {
        match tree {
            TokenTree::Ident(ident) => {
                let name = ident.to_string();
                result.push(TokenTree::Ident(match engine.runtime(&name) {
                    Some(it) => Ident::new(&it, ident.span()),
                    None => ident.clone(),
                }));
            }
            TokenTree::Group(group) => {
                if crate_visibility(result.last(), group) {
                    let public = item_name(&trees, index + 1)
                        .is_some_and(|it| engine.runtime(&it).is_some());
                    if !public {
                        result.pop();
                    }
                    continue;
                }
                let stream = renamed(engine, group.stream());
                let mut copy = Group::new(group.delimiter(), stream);
                copy.set_span(group.span());
                result.push(TokenTree::Group(copy));
            }
            other => result.push(other.clone()),
        }
    }
    return result.into_iter().collect();
}

/// `tokens`, items written for a generated scope, with each top-level
/// `const fn` public.
fn public(tokens: TokenStream) -> TokenStream {
    let mut result = TokenStream::new();
    let mut trees = tokens.into_iter().peekable();
    while let Some(tree) = trees.next() {
        let starts_fn = matches!(&tree, TokenTree::Ident(it) if it == "const")
            && matches!(trees.peek(), Some(TokenTree::Ident(it)) if it == "fn");
        if starts_fn {
            result.extend(quote! { pub });
        }
        result.extend([tree]);
    }
    return result;
}

/// One engine as a public module.
fn module(
    engine: &Engine,
    extra: TokenStream,
) -> TokenStream {
    let source = documented(engine)
        .parse::<TokenStream>()
        .expect("the engine is valid Rust");
    let items = renamed(engine, quote! { #source #extra });
    let name = format_ident!("{}", engine.module);
    let doc = doc(engine.doc);
    return quote! {
        #doc
        #[allow(
            clippy::redundant_pattern,
            reason = "the engine is the code typekin emits inline, its \
                refutable bindings forced (`name @ _`) as code that may \
                meet a caller's names"
        )]
        pub mod #name {
            #items
        }
    };
}

/// `zz_gen_engines.rs`: the `Within` check with its message helpers, and the
/// `Rescale` arithmetic.
pub(crate) fn engines() -> TokenStream {
    let within = module(&WITHIN, public(emit_messages()));
    let rescale = module(&RESCALE, TokenStream::new());
    return quote! {
        #![doc = #HEADER]

        #within

        #rescale
    };
}
