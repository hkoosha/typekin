//! `quote!`, `quote_into!` and `quote_spanned!`, which write generated
//! names with their final spelling.
//!
//! Why typekin has its own copy: expansions are read, in `cargo expand` and
//! in the checked-in examples, and `value` reads better than `__value @ _`.
//! This is for the reader only: the reserved spelling is as correct. The
//! `quote` crate writes a template's identifiers as they stand, while the
//! choice between the two spellings depends on the names the caller wrote
//! and on the tokens around the identifier, which only the macro's own rules
//! see. A pass over the finished tokens would walk every expansion again,
//! and could not tell a generated name from a caller's, once interpolated.
//! `with = human_readable` relies on the same rules ([`Readable`]). Without
//! either feature, the `quote` crate would do.
//!
//! Typekin's templates and names tables write every name they generate
//! `__name`: bindings, with `@ _` in refutable patterns, generic
//! parameters and lifetimes (`__T`, `'__de`), and items (`__Seal`,
//! `__{Type}Storage`). Inside the hidden module, which no caller name
//! reaches (`zmachinery::hide`), an expansion releases them: each is written
//! `name`, a binding drops its `@ _`, unless `name` is taken. The decision is
//! made as each name is written ([`released`]: by [`push_binding`],
//! [`push_forced`], [`binding`], [`generated`] and the names tables, and the
//! lifetime and identifier rules of `quote!`), under the setting the expansion
//! installs ([`Emission`]); nothing reads the generated tokens again. A
//! capitalized name and a lifetime are released wherever they stand, a
//! binding's `__lowercase` name only where a binding stands. A name is taken by
//! the caller's identifiers, the item, its carrier, and the names exported
//! beside it (`zmachinery::hide::Envelope::emission`), by a keyword, and by
//! what typekin's own code writes bare where a released binding would meet it,
//! which [`NEVER_RELEASED`] lists. Some names keep their `__` wherever they
//! stand ([`generated_name`], [`kept_spanned`]): the handle, the literal
//! macro's items, and the text literal proof exported beside the type.
//!
//! Origin: the `macro_rules!` of `quote` 1.0.47 ([`UPSTREAM`]; its
//! `src/lib.rs`, from `__quote` on) and the runtime helpers they call (its
//! `src/runtime.rs`), by David Tolnay, dual-licensed under the MIT license
//! or the Apache License, Version 2.0; this copy is used under the MIT
//! license, whose notice follows. Typekin's changes stand between
//! `// typekin: begin` and `// typekin: end`; outside them, the copy reads
//! as upstream does but for the path, visibility, and lint rewrites and the
//! items left out that the `e2e` test `test_vendored_quote` lists, which
//! compares the copy with the `quote` source `Cargo.lock` selects and fails
//! when they part or when the version moves. Its public traits (`ToTokens`,
//! `TokenStreamExt`) and `format_ident!` come from the `quote` dependency.
//!
//! > Permission is hereby granted, free of charge, to any person obtaining a
//! > copy of this software and associated documentation files (the
//! > "Software"), to deal in the Software without restriction, including
//! > without limitation the rights to use, copy, modify, merge, publish,
//! > distribute, sublicense, and/or sell copies of the Software, and to
//! > permit persons to whom the Software is furnished to do so, subject to
//! > the following conditions:
//! >
//! > The above copyright notice and this permission notice shall be included
//! > in all copies or substantial portions of the Software.
//! >
//! > THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
//! > OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
//! > MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
//! > IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
//! > CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
//! > TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
//! > SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

// typekin: begin
use core::iter;
use core::ops::BitOr;
use std::cell::RefCell;
use std::collections::{
    BTreeSet,
    HashMap,
};
use std::rc::Rc;

use proc_macro2::{
    Group,
    Ident,
    Punct,
    Spacing,
    TokenTree,
};
pub(crate) use quote::ToTokens;
use quote::TokenStreamExt;

use crate::zmachinery::carrier::HANDLE;

/// The `quote` release this copy follows; `Cargo.lock` must select it
/// (`test_vendored_quote`).
#[expect(dead_code, reason = "read by the e2e test `test_vendored_quote`")]
const UPSTREAM: &str = "1.0.47";

// =============================================================================
// Bindings

/// The names typekin's own code writes bare: fields of the types it
/// generates (the bitflag iterators' `index`, `remaining`, `source`; text
/// errors' `length`, `character`, and `offset`; the message buffer's
/// `bytes`; the packed proofs' interval bounds `lo` and `hi`) and of the
/// published forms (`modulus`, `pieces`, `residue`, `negative`,
/// `magnitude`), so a binding of the name stays reserved wherever it stands.
/// The unit test `t_quote` checks the list against every fixture's
/// expansion.
pub(crate) const NEVER_RELEASED: [&str; 14] = [
    "bytes",
    "character",
    "hi",
    "index",
    "length",
    "lo",
    "magnitude",
    "modulus",
    "negative",
    "offset",
    "pieces",
    "remaining",
    "residue",
    "source",
];

thread_local! {
    /// The names released bindings must not take, while bindings are
    /// released; `None` while they stay reserved.
    static SETTING: RefCell<Option<Rc<BTreeSet<String>>>> =
        const { RefCell::new(None) };

    /// `human_readable` also covers helpers, type parameters and names
    /// outside the released scopes. Caller tokens are interpolated, not
    /// passed through this setting.
    static READABLE: RefCell<Option<BTreeSet<String>>> =
        const { RefCell::new(None) };

    /// Whether a released name is an identifier and no keyword, by name.
    static IDENTS: RefCell<HashMap<String, bool>> =
        RefCell::new(HashMap::new());
}

/// The naming policy for one whole declaration, including any embedded
/// generators. Independent of whether a pattern needs its `@ _` guard.
#[must_use]
pub(crate) struct Readable(Option<BTreeSet<String>>);

impl Readable {
    pub(crate) fn enter(taken: BTreeSet<String>) -> Self {
        return Self(READABLE.replace(Some(taken)));
    }
}

impl Drop for Readable {
    fn drop(&mut self) {
        READABLE.set(self.0.take());
    }
}

/// An identifier generated by typekin, never one supplied by the caller,
/// written where no binding stands: a capitalized `__Name` is released as
/// the current emission decides ([`released`]).
pub(crate) fn generated(text: &str) -> Ident {
    return generated_spanned(text, Span::call_site());
}

pub(crate) fn generated_spanned(
    text: &str,
    span: Span,
) -> Ident {
    return ident_maybe_raw(text, span);
}

/// A generated name that keeps its `__` wherever it stands, since code
/// outside the hidden module names it; only `with = human_readable` drops
/// it.
pub(crate) fn kept_spanned(
    text: &str,
    span: Span,
) -> Ident {
    return readable_ident(text, span)
        .unwrap_or_else(|| Ident::new(text, span));
}

/// A generated lifetime (`__de`), released as a binding is.
pub(crate) fn lifetime(text: &str) -> syn::Lifetime {
    return syn::Lifetime {
        apostrophe: Span::call_site(),
        ident: binding(text),
    };
}

/// Prefer `T` over `__T`, but not in `struct W<T>` or when a caller
/// named `T` in the attribute. Keep the same spelling at every use. The
/// handle keeps its spelling: other expansions name it.
fn readable_ident(
    text: &str,
    span: Span,
) -> Option<Ident> {
    if text == HANDLE {
        return None;
    }
    let name = text.strip_prefix("__")?.trim_start_matches('_');
    return READABLE.with_borrow(|taken| {
        let taken = taken.as_ref()?;
        if !taken.contains(name) && valid_ident(name) {
            return Some(Ident::new(name, span));
        }
        let mut alternative = format!("_{name}");
        while taken.contains(&alternative) {
            alternative.push('_');
        }
        return Some(Ident::new(&alternative, span));
    });
}

/// How generated bindings are written while it lives: installed by an
/// expansion before it emits, restored on drop, so expansions and the
/// regions that must stay reserved nest.
#[must_use]
pub(crate) struct Emission {
    previous: Option<Rc<BTreeSet<String>>>,
}

impl Emission {
    /// Bindings are released, except where their names are in `taken`.
    pub(crate) fn release(taken: BTreeSet<String>) -> Self {
        return Self {
            previous: SETTING.replace(Some(Rc::new(taken))),
        };
    }

    /// Every binding stays reserved: code beside the caller's names, and
    /// code outside the implementation (the module around it, the
    /// re-exports, a `macro_rules!` body, which expands elsewhere).
    pub(crate) fn reserve() -> Self {
        return Self {
            previous: SETTING.replace(None),
        };
    }
}

impl Drop for Emission {
    fn drop(&mut self) {
        SETTING.set(self.previous.take());
    }
}

/// `text` without its `__`, where it is a name typekin generates: a letter
/// follows, and it is neither the handle nor one of the literal macro's
/// `__typekin`/`__TYPEKIN` items, which keep their `__` wherever they
/// stand.
pub(crate) fn generated_name(text: &str) -> Option<&str> {
    let name = text.strip_prefix("__")?;
    if !name.starts_with(|it: char| it.is_ascii_alphabetic())
        || name.starts_with("typekin")
        || name.starts_with("TYPEKIN")
    {
        return None;
    }
    return Some(name);
}

/// `text` without its `__`, where it is a generated binding's name: a
/// generated name ([`generated_name`]) a lower-case letter starts.
pub(crate) fn reserved(text: &str) -> Option<&str> {
    return generated_name(text)
        .filter(|it| it.starts_with(|it: char| it.is_ascii_lowercase()));
}

/// The name `text` is written as in the current emission, where it is a
/// released generated name: `text` without its `__`.
pub(crate) fn released(text: &str) -> Option<&str> {
    let name = generated_name(text)?;
    #[cfg(test)]
    match MODE.get() {
        Mode::Emission => {}
        Mode::Reserve => return None,
        Mode::Release => return Some(name),
    }
    let taken = SETTING.with_borrow(|it| {
        return it.as_ref().map(|taken| taken.contains(name));
    })?;
    if taken || NEVER_RELEASED.contains(&name) {
        return None;
    }
    return valid_ident(name).then_some(name);
}

fn valid_ident(name: &str) -> bool {
    return IDENTS.with_borrow_mut(|idents| {
        if let Some(&ident) = idents.get(name) {
            return ident;
        }
        let ident = syn::parse_str::<Ident>(name).is_ok();
        idents.insert(name.to_owned(), ident);
        return ident;
    });
}

/// How typekin's own tests let [`released`] decide: as the emission
/// says, or for every binding alike, whatever the emission.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Mode {
    Emission,
    /// Every binding stays reserved: the expansion as it was before
    /// release, for the oracle.
    Reserve,
    /// Every binding is released: a broken release, for the oracle's
    /// negative control.
    Release,
}

#[cfg(test)]
thread_local! {
    static MODE: std::cell::Cell<Mode> =
        const { std::cell::Cell::new(Mode::Emission) };
}

/// Runs `run` with [`released`] deciding by `mode`.
#[cfg(test)]
pub(crate) fn with_mode<T>(
    mode: Mode,
    run: impl FnOnce() -> T,
) -> T {
    let previous = MODE.replace(mode);
    let result = run();
    MODE.set(previous);
    return result;
}

/// A generated binding named `text`, as the current emission writes it,
/// where a binding stands.
pub(crate) fn binding(text: &str) -> Ident {
    return binding_spanned(text, Span::call_site());
}

fn binding_spanned(
    text: &str,
    span: Span,
) -> Ident {
    if let Some(name) = released(text) {
        return Ident::new(name, span);
    }
    return ident_maybe_raw(text, span);
}

/// Pushes the identifier `text` where a binding stands: a generated binding
/// as the current emission writes it ([`released`]), anything else as
/// written.
pub(crate) fn push_binding(
    tokens: &mut TokenStream,
    span: Span,
    text: &str,
) {
    tokens.append(binding_spanned(text, span));
}

/// Pushes the identifier `text` where no binding stands (after `.`, `..`,
/// `::`, or an item keyword; before `::` or a macro's `!`): as written.
pub(crate) fn push_name(
    tokens: &mut TokenStream,
    span: Span,
    text: &str,
) {
    tokens.append(ident_maybe_raw(text, span));
}

/// Pushes `text @ _`, or the released binding alone.
pub(crate) fn push_forced(
    tokens: &mut TokenStream,
    span: Span,
    text: &str,
) {
    if let Some(name) = released(text) {
        tokens.append(Ident::new(name, span));
        return;
    }
    tokens.append(ident_maybe_raw(text, span));
    push_at_spanned(tokens, span);
    push_underscore_spanned(tokens, span);
}

/// `push_name` for an identifier, at the call site or at `span`.
macro_rules! name {
    ($tokens:ident $ident:ident) => {
        $crate::zmachinery::quote::push_name(
            &mut $tokens,
            $crate::zmachinery::quote::Span::call_site(),
            $crate::zmachinery::quote::stringify!($ident),
        );
    };
    ($tokens:ident $ident:ident $span:ident) => {
        $crate::zmachinery::quote::push_name(
            &mut $tokens,
            $span,
            $crate::zmachinery::quote::stringify!($ident),
        );
    };
}

/// An identifier after `$before`: [`push_name`] after `.`, `..`, `::`, or
/// an item keyword, else [`push_binding`]; at the call site or at `span`.
macro_rules! after {
    ($tokens:ident . $ident:ident $($span:ident)?) => {
        $crate::zmachinery::quote::name!($tokens $ident $($span)?);
    };
    ($tokens:ident .. $ident:ident $($span:ident)?) => {
        $crate::zmachinery::quote::name!($tokens $ident $($span)?);
    };
    ($tokens:ident :: $ident:ident $($span:ident)?) => {
        $crate::zmachinery::quote::name!($tokens $ident $($span)?);
    };
    ($tokens:ident fn $ident:ident $($span:ident)?) => {
        $crate::zmachinery::quote::name!($tokens $ident $($span)?);
    };
    ($tokens:ident const $ident:ident $($span:ident)?) => {
        $crate::zmachinery::quote::name!($tokens $ident $($span)?);
    };
    ($tokens:ident static $ident:ident $($span:ident)?) => {
        $crate::zmachinery::quote::name!($tokens $ident $($span)?);
    };
    ($tokens:ident mod $ident:ident $($span:ident)?) => {
        $crate::zmachinery::quote::name!($tokens $ident $($span)?);
    };
    ($tokens:ident type $ident:ident $($span:ident)?) => {
        $crate::zmachinery::quote::name!($tokens $ident $($span)?);
    };
    ($tokens:ident struct $ident:ident $($span:ident)?) => {
        $crate::zmachinery::quote::name!($tokens $ident $($span)?);
    };
    ($tokens:ident enum $ident:ident $($span:ident)?) => {
        $crate::zmachinery::quote::name!($tokens $ident $($span)?);
    };
    ($tokens:ident union $ident:ident $($span:ident)?) => {
        $crate::zmachinery::quote::name!($tokens $ident $($span)?);
    };
    ($tokens:ident trait $ident:ident $($span:ident)?) => {
        $crate::zmachinery::quote::name!($tokens $ident $($span)?);
    };
    ($tokens:ident $before:tt $ident:ident) => {
        $crate::zmachinery::quote::push_binding(
            &mut $tokens,
            $crate::zmachinery::quote::Span::call_site(),
            $crate::zmachinery::quote::stringify!($ident),
        );
    };
    ($tokens:ident $before:tt $ident:ident $span:ident) => {
        $crate::zmachinery::quote::push_binding(
            &mut $tokens,
            $span,
            $crate::zmachinery::quote::stringify!($ident),
        );
    };
}

/// Append a row directly to the group's stream. Use the same token walk
/// as `quote!`, but borrow the destination once instead of building and
/// extending by an intermediate stream for each row.
macro_rules! quote_into {
    ($out:expr => $($tt:tt)*) => {{
        let mut _s: &mut $crate::zmachinery::quote::TokenStream = $out;
        $crate::zmachinery::quote::quote_each_token!{_s $($tt)*}
    }};
}

// typekin: end

// =============================================================================
// Macros: `quote` 1.0.47 `src/lib.rs`

macro_rules! quote {
    () => {
        $crate::zmachinery::quote::TokenStream::new()
    };

    // Special case rule for a single tt, for performance.
    ($tt:tt) => {{
        let mut _s = $crate::zmachinery::quote::TokenStream::new();
        $crate::zmachinery::quote::quote_token!{$tt _s}
        _s
    }};

    // Special case rules for two tts, for performance.
    (# $var:ident) => {{
        let mut _s = $crate::zmachinery::quote::TokenStream::new();
        $crate::zmachinery::quote::ToTokens::to_tokens(&$var, &mut _s);
        _s
    }};
    // typekin: begin
    // The rule for two tokens is left out: an identifier needs its
    // neighbours to tell a binding from an item's name.
    // typekin: end

    // Rule for any other number of tokens.
    ($($tt:tt)*) => {{
        let mut _s = $crate::zmachinery::quote::TokenStream::new();
        $crate::zmachinery::quote::quote_each_token!{_s $($tt)*}
        _s
    }};
}

macro_rules! quote_spanned {
    ($span:expr=> $($tt:tt)*) => {{
        // typekin: begin
        let _span: $crate::zmachinery::quote::Span = $span;
        // typekin: end
        $crate::zmachinery::quote::quote_spanned_with_expanded_span!{_span $($tt)*}
    }};
}

// We want to ensure that `get_span` only gets called for the actual user
// invocation and not for recursive calls from groups, which will call this

// inner macro instead.
macro_rules! quote_spanned_with_expanded_span {
    ($span:ident) => {
        $crate::zmachinery::quote::TokenStream::new()
    };

    // Special case rule for a single tt, for performance.
    ($span:ident $tt:tt) => {
        let mut _s = $crate::zmachinery::quote::TokenStream::new();
        $crate::zmachinery::quote::quote_token_spanned!{$tt _s $span}
        _s
    };

    // Special case rules for two tts, for performance.
    ($span:ident # $var:ident) => {
        let mut _s = $crate::zmachinery::quote::TokenStream::new();
        $crate::zmachinery::quote::ToTokens::to_tokens(&$var, &mut _s);
        _s
    };
    // typekin: begin
    // The rule for two tokens is left out, as in `quote!`.
    // typekin: end

    // Rule for any other number of tokens.
    ($span:ident $($tt:tt)*) => {
        let mut _s = $crate::zmachinery::quote::TokenStream::new();
        $crate::zmachinery::quote::quote_each_token_spanned!{_s $span $($tt)*}
        _s
    };
}

// Extract the names of all #metavariables and pass them to the $call macro.
//

// in:   pounded_var_names!(then!(...) a #b c #( #d )* #e)
// out:  then!(... b);
//       then!(... d);
//       then!(... e);
macro_rules! pounded_var_names {
    ($call:ident! $extra:tt $($tts:tt)*) => {
        $crate::zmachinery::quote::pounded_var_names_with_context!{$call! $extra
            (@ $($tts)*)
            ($($tts)* @)
        }
    };
}

macro_rules! pounded_var_names_with_context {
    ($call:ident! $extra:tt ($($b1:tt)*) ($($curr:tt)*)) => {
        $(
            $crate::zmachinery::quote::pounded_var_with_context!{$call! $extra $b1 $curr}
        )*
    };
}

macro_rules! pounded_var_with_context {
    ($call:ident! $extra:tt $b1:tt ( $($inner:tt)* )) => {
        $crate::zmachinery::quote::pounded_var_names!{$call! $extra $($inner)*}
    };

    ($call:ident! $extra:tt $b1:tt [ $($inner:tt)* ]) => {
        $crate::zmachinery::quote::pounded_var_names!{$call! $extra $($inner)*}
    };

    ($call:ident! $extra:tt $b1:tt { $($inner:tt)* }) => {
        $crate::zmachinery::quote::pounded_var_names!{$call! $extra $($inner)*}
    };

    ($call:ident!($($extra:tt)*) # $var:ident) => {
        $crate::zmachinery::quote::$call!($($extra)* $var);
    };

    ($call:ident! $extra:tt $b1:tt $curr:tt) => {};
}

macro_rules! quote_bind_into_iter {
    ($has_iter:ident $var:ident) => {
        // `mut` may be unused if $var occurs multiple times in the list.
        #[allow(unused_mut)]
        let (mut $var, i) = $var.quote_into_iter();
        let $has_iter = $has_iter | i;
    };
}

macro_rules! quote_bind_next_or_break {
    ($var:ident) => {
        let $var = match $var.next() {
            Some(_x) => $crate::zmachinery::quote::RepInterp(_x),
            None => break,
        };
    };
}

// The obvious way to write this macro is as a tt muncher. This implementation
// does something more complex for two reasons.
//
//   - With a tt muncher it's easy to hit Rust's built-in recursion_limit, which
//     this implementation avoids because it isn't tail recursive.
//
//   - Compile times for a tt muncher are quadratic relative to the length of
//     the input. This implementation is linear, so it will be faster
//     (potentially much faster) for big inputs. However, the constant factors
//     of this implementation are higher than that of a tt muncher, so it is
//     somewhat slower than a tt muncher if there are many invocations with
//     short inputs.
//
// An invocation like this:
//
//     quote_each_token!(_s a b c d e f g h i j);
//
// expands to this:
//
//     quote_tokens_with_context!(_s
//         (@  @  @  @   @   @   a   b   c   d   e   f   g  h  i  j)
//         (@  @  @  @   @   a   b   c   d   e   f   g   h  i  j  @)
//         (@  @  @  @   a   b   c   d   e   f   g   h   i  j  @  @)
//         (@  @  @ (a) (b) (c) (d) (e) (f) (g) (h) (i) (j) @  @  @)
//         (@  @  a  b   c   d   e   f   g   h   i   j   @  @  @  @)
//         (@  a  b  c   d   e   f   g   h   i   j   @   @  @  @  @)
//         (a  b  c  d   e   f   g   h   i   j   @   @   @  @  @  @)
//     );
//
// which gets transposed and expanded to this:
//
//     quote_token_with_context!(_s @ @ @  @  @ @ a);
//     quote_token_with_context!(_s @ @ @  @  @ a b);
//     quote_token_with_context!(_s @ @ @  @  a b c);
//     quote_token_with_context!(_s @ @ @ (a) b c d);
//     quote_token_with_context!(_s @ @ a (b) c d e);
//     quote_token_with_context!(_s @ a b (c) d e f);
//     quote_token_with_context!(_s a b c (d) e f g);
//     quote_token_with_context!(_s b c d (e) f g h);
//     quote_token_with_context!(_s c d e (f) g h i);
//     quote_token_with_context!(_s d e f (g) h i j);
//     quote_token_with_context!(_s e f g (h) i j @);
//     quote_token_with_context!(_s f g h (i) j @ @);
//     quote_token_with_context!(_s g h i (j) @ @ @);
//     quote_token_with_context!(_s h i j  @  @ @ @);
//     quote_token_with_context!(_s i j @  @  @ @ @);
//     quote_token_with_context!(_s j @ @  @  @ @ @);
//
// Without having used muncher-style recursion, we get one invocation of
// quote_token_with_context for each original tt, with three tts of context on
// either side. This is enough for the longest possible interpolation form (a
// repetition with separator, as in `# (#var) , *`) to be fully represented with
// the first or last tt in the middle.
//
// The middle tt (surrounded by parentheses) is the tt being processed.
//
//   - When it is a `#`, quote_token_with_context can do an interpolation. The
//     interpolation kind will depend on the three subsequent tts.
//
//   - When it is within a later part of an interpolation, it can be ignored
//     because the interpolation has already been done.
//
//   - When it is not part of an interpolation it can be pushed as a single
//     token into the output.
//
//   - When the middle token is an unparenthesized `@`, that call is one of the
//     first 3 or last 3 calls of quote_token_with_context and does not
//     correspond to one of the original input tokens, so turns into nothing.
macro_rules! quote_each_token {
    ($tokens:ident $($tts:tt)*) => {
        $crate::zmachinery::quote::quote_tokens_with_context!{$tokens
            (@ @ @ @ @ @ $($tts)*)
            (@ @ @ @ @ $($tts)* @)
            (@ @ @ @ $($tts)* @ @)
            (@ @ @ $(($tts))* @ @ @)
            (@ @ $($tts)* @ @ @ @)
            (@ $($tts)* @ @ @ @ @)
            ($($tts)* @ @ @ @ @ @)
        }
    };
}

// See the explanation on quote_each_token.
macro_rules! quote_each_token_spanned {
    ($tokens:ident $span:ident $($tts:tt)*) => {
        $crate::zmachinery::quote::quote_tokens_with_context_spanned!{$tokens $span
            (@ @ @ @ @ @ $($tts)*)
            (@ @ @ @ @ $($tts)* @)
            (@ @ @ @ $($tts)* @ @)
            (@ @ @ $(($tts))* @ @ @)
            (@ @ $($tts)* @ @ @ @)
            (@ $($tts)* @ @ @ @ @)
            ($($tts)* @ @ @ @ @ @)
        }
    };
}

// See the explanation on quote_each_token.
macro_rules! quote_tokens_with_context {
    ($tokens:ident
        ($($b3:tt)*) ($($b2:tt)*) ($($b1:tt)*)
        ($($curr:tt)*)
        ($($a1:tt)*) ($($a2:tt)*) ($($a3:tt)*)
    ) => {
        $(
            $crate::zmachinery::quote::quote_token_with_context!{$tokens $b3 $b2 $b1 $curr $a1 $a2 $a3}
        )*
    };
}

// See the explanation on quote_each_token.
macro_rules! quote_tokens_with_context_spanned {
    ($tokens:ident $span:ident
        ($($b3:tt)*) ($($b2:tt)*) ($($b1:tt)*)
        ($($curr:tt)*)
        ($($a1:tt)*) ($($a2:tt)*) ($($a3:tt)*)
    ) => {
        $(
            $crate::zmachinery::quote::quote_token_with_context_spanned!{$tokens $span $b3 $b2 $b1 $curr $a1 $a2 $a3}
        )*
    };
}

// See the explanation on quote_each_token.
macro_rules! quote_token_with_context {
    // Unparenthesized `@` indicates this call does not correspond to one of the
    // original input tokens. Ignore it.
    ($tokens:ident $b3:tt $b2:tt $b1:tt @ $a1:tt $a2:tt $a3:tt) => {};

    // A repetition with no separator.
    ($tokens:ident $b3:tt $b2:tt $b1:tt (#) ( $($inner:tt)* ) * $a3:tt) => {{
        use $crate::zmachinery::quote::ext::*;
        let has_iter = $crate::zmachinery::quote::HasIterator::<false>;
        $crate::zmachinery::quote::pounded_var_names!{quote_bind_into_iter!(has_iter) () $($inner)*}
        <_ as $crate::zmachinery::quote::CheckHasIterator<true>>::check(has_iter);
        // This is `while true` instead of `loop` because if there are no
        // iterators used inside of this repetition then the body would not
        // contain any `break`, so the compiler would emit unreachable code
        // warnings on anything below the loop. We use has_iter to detect and
        // fail to compile when there are no iterators, so here we just work
        // around the unneeded extra warning.
        #[allow(while_true)]
        while true {
            $crate::zmachinery::quote::pounded_var_names!{quote_bind_next_or_break!() () $($inner)*}
            $crate::zmachinery::quote::quote_each_token!{$tokens $($inner)*}
        }
    }};
    // ... and one step later.
    ($tokens:ident $b3:tt $b2:tt # (( $($inner:tt)* )) * $a2:tt $a3:tt) => {};
    // ... and one step later.
    ($tokens:ident $b3:tt # ( $($inner:tt)* ) (*) $a1:tt $a2:tt $a3:tt) => {};

    // A repetition with separator.
    ($tokens:ident $b3:tt $b2:tt $b1:tt (#) ( $($inner:tt)* ) $sep:tt *) => {{
        use $crate::zmachinery::quote::ext::*;
        let mut _first = true;
        let has_iter = $crate::zmachinery::quote::HasIterator::<false>;
        $crate::zmachinery::quote::pounded_var_names!{quote_bind_into_iter!(has_iter) () $($inner)*}
        <_ as $crate::zmachinery::quote::CheckHasIterator<true>>::check(has_iter);
        #[allow(while_true)]
        while true {
            $crate::zmachinery::quote::pounded_var_names!{quote_bind_next_or_break!() () $($inner)*}
            if !_first {
                $crate::zmachinery::quote::quote_token!{$sep $tokens}
            }
            _first = false;
            $crate::zmachinery::quote::quote_each_token!{$tokens $($inner)*}
        }
    }};
    // ... and one step later.
    ($tokens:ident $b3:tt $b2:tt # (( $($inner:tt)* )) $sep:tt * $a3:tt) => {};
    // ... and one step later.
    ($tokens:ident $b3:tt # ( $($inner:tt)* ) ($sep:tt) * $a2:tt $a3:tt) => {};
    // (A special case for `#(var)**`, where the first `*` is treated as the
    // repetition symbol and the second `*` is treated as an ordinary token.)
    ($tokens:ident # ( $($inner:tt)* ) * (*) $a1:tt $a2:tt $a3:tt) => {
        // https://github.com/dtolnay/quote/issues/130
        $crate::zmachinery::quote::quote_token!{* $tokens}
    };
    // ... and one step later.
    ($tokens:ident # ( $($inner:tt)* ) $sep:tt (*) $a1:tt $a2:tt $a3:tt) => {};

    // A non-repetition interpolation.
    ($tokens:ident $b3:tt $b2:tt $b1:tt (#) $var:ident $a2:tt $a3:tt) => {
        $crate::zmachinery::quote::ToTokens::to_tokens(&$var, &mut $tokens);
    };
    // ... and one step later.
    ($tokens:ident $b3:tt $b2:tt # ($var:ident) $a1:tt $a2:tt $a3:tt) => {};

    // typekin: begin
    // An interpolation followed by `@ _`: the `@ _` as written.
    ($tokens:ident $b3:tt # $b1:ident (@) _ $a2:tt $a3:tt) => {
        $crate::zmachinery::quote::push_at_spanned(
            &mut $tokens,
            $crate::zmachinery::quote::Span::call_site(),
        );
    };
    ($tokens:ident # $b2:ident @ (_) $a1:tt $a2:tt $a3:tt) => {
        $crate::zmachinery::quote::push_underscore(&mut $tokens);
    };
    // An identifier followed by `@ _`: a binding forced to bind, written
    // whole or released (`push_forced`); then its `@ _`, written with it.
    ($tokens:ident $b3:tt $b2:tt $b1:tt ($ident:ident) @ _ $a3:tt) => {
        $crate::zmachinery::quote::push_forced(
            &mut $tokens,
            $crate::zmachinery::quote::Span::call_site(),
            $crate::zmachinery::quote::stringify!($ident),
        );
    };
    ($tokens:ident $b3:tt $b2:tt $b1:ident (@) _ $a2:tt $a3:tt) => {};
    ($tokens:ident $b3:tt $b2:ident @ (_) $a1:tt $a2:tt $a3:tt) => {};
    // An identifier where no binding stands (`push_name`): after `.`, `..`,
    // `::`, or an item keyword, or before `::` or a macro's `!`.
    ($tokens:ident $b3:tt $b2:tt $b1:tt ($ident:ident) :: $a2:tt $a3:tt) => {
        $crate::zmachinery::quote::name!($tokens $ident);
    };
    ($tokens:ident $b3:tt $b2:tt $b1:tt ($ident:ident) ! $a2:tt $a3:tt) => {
        $crate::zmachinery::quote::name!($tokens $ident);
    };
    (
        $tokens:ident $b3:tt $b2:tt
        $b1:tt ($ident:ident) $a1:tt $a2:tt $a3:tt
    ) => {
        $crate::zmachinery::quote::after!($tokens $b1 $ident);
    };
    // typekin: end

    // An ordinary token, not part of any interpolation.
    ($tokens:ident $b3:tt $b2:tt $b1:tt ($curr:tt) $a1:tt $a2:tt $a3:tt) => {
        $crate::zmachinery::quote::quote_token!{$curr $tokens}
    };
}

// See the explanation on quote_each_token, and on the individual rules of
// quote_token_with_context.
macro_rules! quote_token_with_context_spanned {
    ($tokens:ident $span:ident $b3:tt $b2:tt $b1:tt @ $a1:tt $a2:tt $a3:tt) => {};

    ($tokens:ident $span:ident $b3:tt $b2:tt $b1:tt (#) ( $($inner:tt)* ) * $a3:tt) => {{
        use $crate::zmachinery::quote::ext::*;
        let has_iter = $crate::zmachinery::quote::HasIterator::<false>;
        $crate::zmachinery::quote::pounded_var_names!{quote_bind_into_iter!(has_iter) () $($inner)*}
        <_ as $crate::zmachinery::quote::CheckHasIterator<true>>::check(has_iter);
        #[allow(while_true)]
        while true {
            $crate::zmachinery::quote::pounded_var_names!{quote_bind_next_or_break!() () $($inner)*}
            $crate::zmachinery::quote::quote_each_token_spanned!{$tokens $span $($inner)*}
        }
    }};
    ($tokens:ident $span:ident $b3:tt $b2:tt # (( $($inner:tt)* )) * $a2:tt $a3:tt) => {};
    ($tokens:ident $span:ident $b3:tt # ( $($inner:tt)* ) (*) $a1:tt $a2:tt $a3:tt) => {};

    ($tokens:ident $span:ident $b3:tt $b2:tt $b1:tt (#) ( $($inner:tt)* ) $sep:tt *) => {{
        use $crate::zmachinery::quote::ext::*;
        let mut _first = true;
        let has_iter = $crate::zmachinery::quote::HasIterator::<false>;
        $crate::zmachinery::quote::pounded_var_names!{quote_bind_into_iter!(has_iter) () $($inner)*}
        <_ as $crate::zmachinery::quote::CheckHasIterator<true>>::check(has_iter);
        #[allow(while_true)]
        while true {
            $crate::zmachinery::quote::pounded_var_names!{quote_bind_next_or_break!() () $($inner)*}
            if !_first {
                $crate::zmachinery::quote::quote_token_spanned!{$sep $tokens $span}
            }
            _first = false;
            $crate::zmachinery::quote::quote_each_token_spanned!{$tokens $span $($inner)*}
        }
    }};
    ($tokens:ident $span:ident $b3:tt $b2:tt # (( $($inner:tt)* )) $sep:tt * $a3:tt) => {};
    ($tokens:ident $span:ident $b3:tt # ( $($inner:tt)* ) ($sep:tt) * $a2:tt $a3:tt) => {};
    ($tokens:ident $span:ident # ( $($inner:tt)* ) * (*) $a1:tt $a2:tt $a3:tt) => {
        // https://github.com/dtolnay/quote/issues/130
        $crate::zmachinery::quote::quote_token_spanned!{* $tokens $span}
    };
    ($tokens:ident $span:ident # ( $($inner:tt)* ) $sep:tt (*) $a1:tt $a2:tt $a3:tt) => {};

    ($tokens:ident $span:ident $b3:tt $b2:tt $b1:tt (#) $var:ident $a2:tt $a3:tt) => {
        $crate::zmachinery::quote::ToTokens::to_tokens(&$var, &mut $tokens);
    };
    ($tokens:ident $span:ident $b3:tt $b2:tt # ($var:ident) $a1:tt $a2:tt $a3:tt) => {};

    // typekin: begin
    (
        $tokens:ident $span:ident
        $b3:tt # $b1:ident (@) _ $a2:tt $a3:tt
    ) => {
        $crate::zmachinery::quote::push_at_spanned(&mut $tokens, $span);
    };
    (
        $tokens:ident $span:ident
        # $b2:ident @ (_) $a1:tt $a2:tt $a3:tt
    ) => {
        $crate::zmachinery::quote::push_underscore_spanned(
            &mut $tokens,
            $span,
        );
    };
    (
        $tokens:ident $span:ident
        $b3:tt $b2:tt $b1:tt ($ident:ident) @ _ $a3:tt
    ) => {
        $crate::zmachinery::quote::push_forced(
            &mut $tokens,
            $span,
            $crate::zmachinery::quote::stringify!($ident),
        );
    };
    (
        $tokens:ident $span:ident
        $b3:tt $b2:tt $b1:ident (@) _ $a2:tt $a3:tt
    ) => {};
    (
        $tokens:ident $span:ident
        $b3:tt $b2:ident @ (_) $a1:tt $a2:tt $a3:tt
    ) => {};
    (
        $tokens:ident $span:ident
        $b3:tt $b2:tt $b1:tt ($ident:ident) :: $a2:tt $a3:tt
    ) => {
        $crate::zmachinery::quote::name!($tokens $ident $span);
    };
    (
        $tokens:ident $span:ident
        $b3:tt $b2:tt $b1:tt ($ident:ident) ! $a2:tt $a3:tt
    ) => {
        $crate::zmachinery::quote::name!($tokens $ident $span);
    };
    (
        $tokens:ident $span:ident
        $b3:tt $b2:tt $b1:tt ($ident:ident) $a1:tt $a2:tt $a3:tt
    ) => {
        $crate::zmachinery::quote::after!($tokens $b1 $ident $span);
    };
    // typekin: end

    ($tokens:ident $span:ident $b3:tt $b2:tt $b1:tt ($curr:tt) $a1:tt $a2:tt $a3:tt) => {
        $crate::zmachinery::quote::quote_token_spanned!{$curr $tokens $span}
    };
}

// These rules are ordered by approximate token frequency, at least for the
// first 10 or so, to improve compile times. Having `ident` first is by far the
// most important because it's typically 2-3x more common than the next most
// common token.
//
// Separately, we put the token being matched in the very front so that failing
// rules may fail to match as quickly as possible.

macro_rules! quote_token {
    // typekin: begin
    ($ident:ident $tokens:ident) => {
        $crate::zmachinery::quote::push_binding(
            &mut $tokens,
            $crate::zmachinery::quote::Span::call_site(),
            $crate::zmachinery::quote::stringify!($ident),
        );
    };
    // typekin: end

    (:: $tokens:ident) => {
        $crate::zmachinery::quote::push_colon2(&mut $tokens);
    };

    (( $($inner:tt)* ) $tokens:ident) => {
        $crate::zmachinery::quote::push_group(
            &mut $tokens,
            $crate::zmachinery::quote::Delimiter::Parenthesis,
            $crate::zmachinery::quote::quote!($($inner)*),
        );
    };

    ([ $($inner:tt)* ] $tokens:ident) => {
        $crate::zmachinery::quote::push_group(
            &mut $tokens,
            $crate::zmachinery::quote::Delimiter::Bracket,
            $crate::zmachinery::quote::quote!($($inner)*),
        );
    };

    ({ $($inner:tt)* } $tokens:ident) => {
        $crate::zmachinery::quote::push_group(
            &mut $tokens,
            $crate::zmachinery::quote::Delimiter::Brace,
            $crate::zmachinery::quote::quote!($($inner)*),
        );
    };

    (# $tokens:ident) => {
        $crate::zmachinery::quote::push_pound(&mut $tokens);
    };

    (, $tokens:ident) => {
        $crate::zmachinery::quote::push_comma(&mut $tokens);
    };

    (. $tokens:ident) => {
        $crate::zmachinery::quote::push_dot(&mut $tokens);
    };

    (; $tokens:ident) => {
        $crate::zmachinery::quote::push_semi(&mut $tokens);
    };

    (: $tokens:ident) => {
        $crate::zmachinery::quote::push_colon(&mut $tokens);
    };

    (+ $tokens:ident) => {
        $crate::zmachinery::quote::push_add(&mut $tokens);
    };

    (+= $tokens:ident) => {
        $crate::zmachinery::quote::push_add_eq(&mut $tokens);
    };

    (& $tokens:ident) => {
        $crate::zmachinery::quote::push_and(&mut $tokens);
    };

    (&& $tokens:ident) => {
        $crate::zmachinery::quote::push_and_and(&mut $tokens);
    };

    (&= $tokens:ident) => {
        $crate::zmachinery::quote::push_and_eq(&mut $tokens);
    };

    (! $tokens:ident) => {
        $crate::zmachinery::quote::push_bang(&mut $tokens);
    };

    (^ $tokens:ident) => {
        $crate::zmachinery::quote::push_caret(&mut $tokens);
    };

    (.. $tokens:ident) => {
        $crate::zmachinery::quote::push_dot2(&mut $tokens);
    };

    (..= $tokens:ident) => {
        $crate::zmachinery::quote::push_dot_dot_eq(&mut $tokens);
    };

    (= $tokens:ident) => {
        $crate::zmachinery::quote::push_eq(&mut $tokens);
    };

    (== $tokens:ident) => {
        $crate::zmachinery::quote::push_eq_eq(&mut $tokens);
    };

    (>= $tokens:ident) => {
        $crate::zmachinery::quote::push_ge(&mut $tokens);
    };

    (> $tokens:ident) => {
        $crate::zmachinery::quote::push_gt(&mut $tokens);
    };

    (<= $tokens:ident) => {
        $crate::zmachinery::quote::push_le(&mut $tokens);
    };

    (< $tokens:ident) => {
        $crate::zmachinery::quote::push_lt(&mut $tokens);
    };

    (!= $tokens:ident) => {
        $crate::zmachinery::quote::push_ne(&mut $tokens);
    };

    (| $tokens:ident) => {
        $crate::zmachinery::quote::push_or(&mut $tokens);
    };

    (|= $tokens:ident) => {
        $crate::zmachinery::quote::push_or_eq(&mut $tokens);
    };

    (|| $tokens:ident) => {
        $crate::zmachinery::quote::push_or_or(&mut $tokens);
    };

    (? $tokens:ident) => {
        $crate::zmachinery::quote::push_question(&mut $tokens);
    };

    (-> $tokens:ident) => {
        $crate::zmachinery::quote::push_rarrow(&mut $tokens);
    };

    (% $tokens:ident) => {
        $crate::zmachinery::quote::push_rem(&mut $tokens);
    };

    (=> $tokens:ident) => {
        $crate::zmachinery::quote::push_fat_arrow(&mut $tokens);
    };

    (<< $tokens:ident) => {
        $crate::zmachinery::quote::push_shl(&mut $tokens);
    };

    (>> $tokens:ident) => {
        $crate::zmachinery::quote::push_shr(&mut $tokens);
    };

    (* $tokens:ident) => {
        $crate::zmachinery::quote::push_star(&mut $tokens);
    };

    (- $tokens:ident) => {
        $crate::zmachinery::quote::push_sub(&mut $tokens);
    };

    ($lifetime:lifetime $tokens:ident) => {
        $crate::zmachinery::quote::push_lifetime(
            &mut $tokens,
            $crate::zmachinery::quote::stringify!($lifetime),
        );
    };

    (_ $tokens:ident) => {
        $crate::zmachinery::quote::push_underscore(&mut $tokens);
    };

    ($other:tt $tokens:ident) => {
        $crate::zmachinery::quote::parse(
            &mut $tokens,
            $crate::zmachinery::quote::stringify!($other),
        );
    };
}

// See the comment above `quote_token!` about the rule ordering.

macro_rules! quote_token_spanned {
    // typekin: begin
    ($ident:ident $tokens:ident $span:ident) => {
        $crate::zmachinery::quote::push_binding(
            &mut $tokens,
            $span,
            $crate::zmachinery::quote::stringify!($ident),
        );
    };
    // typekin: end

    (:: $tokens:ident $span:ident) => {
        $crate::zmachinery::quote::push_colon2_spanned(&mut $tokens, $span);
    };

    (( $($inner:tt)* ) $tokens:ident $span:ident) => {
        $crate::zmachinery::quote::push_group_spanned(
            &mut $tokens,
            $span,
            $crate::zmachinery::quote::Delimiter::Parenthesis,
            {
                $crate::zmachinery::quote::quote_spanned_with_expanded_span!{$span $($inner)*}
            },
        );
    };

    ([ $($inner:tt)* ] $tokens:ident $span:ident) => {
        $crate::zmachinery::quote::push_group_spanned(
            &mut $tokens,
            $span,
            $crate::zmachinery::quote::Delimiter::Bracket,
            {
                $crate::zmachinery::quote::quote_spanned_with_expanded_span!{$span $($inner)*}
            },
        );
    };

    ({ $($inner:tt)* } $tokens:ident $span:ident) => {
        $crate::zmachinery::quote::push_group_spanned(
            &mut $tokens,
            $span,
            $crate::zmachinery::quote::Delimiter::Brace,
            {
                $crate::zmachinery::quote::quote_spanned_with_expanded_span!{$span $($inner)*}
            },
        );
    };

    (; $tokens:ident $span:ident) => {
        $crate::zmachinery::quote::push_semi_spanned(&mut $tokens, $span);
    };

    (: $tokens:ident $span:ident) => {
        $crate::zmachinery::quote::push_colon_spanned(&mut $tokens, $span);
    };

    (@ $tokens:ident $span:ident) => {
        $crate::zmachinery::quote::push_at_spanned(&mut $tokens, $span);
    };

    (! $tokens:ident $span:ident) => {
        $crate::zmachinery::quote::push_bang_spanned(&mut $tokens, $span);
    };

    (= $tokens:ident $span:ident) => {
        $crate::zmachinery::quote::push_eq_spanned(&mut $tokens, $span);
    };

    (> $tokens:ident $span:ident) => {
        $crate::zmachinery::quote::push_gt_spanned(&mut $tokens, $span);
    };

    (< $tokens:ident $span:ident) => {
        $crate::zmachinery::quote::push_lt_spanned(&mut $tokens, $span);
    };

    (_ $tokens:ident $span:ident) => {
        $crate::zmachinery::quote::push_underscore_spanned(&mut $tokens, $span);
    };
}

// =============================================================================
// Runtime: `quote` 1.0.47 `src/runtime.rs`

pub(crate) use core::stringify;

pub(crate) type Delimiter = proc_macro2::Delimiter;
pub(crate) type Span = proc_macro2::Span;
pub(crate) type TokenStream = proc_macro2::TokenStream;
pub(crate) struct HasIterator<const B: bool>;

impl BitOr<HasIterator<false>> for HasIterator<false> {
    type Output = HasIterator<false>;
    fn bitor(
        self,
        _rhs: HasIterator<false>,
    ) -> HasIterator<false> {
        HasIterator::<false>
    }
}

impl BitOr<HasIterator<false>> for HasIterator<true> {
    type Output = HasIterator<true>;
    fn bitor(
        self,
        _rhs: HasIterator<false>,
    ) -> HasIterator<true> {
        HasIterator::<true>
    }
}

impl BitOr<HasIterator<true>> for HasIterator<false> {
    type Output = HasIterator<true>;
    fn bitor(
        self,
        _rhs: HasIterator<true>,
    ) -> HasIterator<true> {
        HasIterator::<true>
    }
}

impl BitOr<HasIterator<true>> for HasIterator<true> {
    type Output = HasIterator<true>;
    fn bitor(
        self,
        _rhs: HasIterator<true>,
    ) -> HasIterator<true> {
        HasIterator::<true>
    }
}

#[diagnostic::on_unimplemented(
    message = "repetition contains no interpolated value that is an iterator",
    label = "none of the values interpolated inside this repetition are iterable"
)]
pub(crate) trait CheckHasIterator<const B: bool>: Sized {
    fn check(self) {}
}

impl CheckHasIterator<true> for HasIterator<true> {}

/// Extension traits used by the implementation of `quote!`. These are defined
/// in separate traits, rather than as a single trait due to ambiguity issues.
///
/// These traits expose a `quote_into_iter` method which should allow calling
/// whichever impl happens to be applicable. Calling that method repeatedly on
/// the returned value should be idempotent.
pub(crate) mod ext {
    use core::slice;
    use std::collections::btree_set::{
        self,
        BTreeSet,
    };
    use std::vec::Vec;

    use quote::ToTokens;

    use super::{
        HasIterator,
        RepInterp,
    };

    /// Extension trait providing the `quote_into_iter` method on iterators.
    pub(crate) trait RepIteratorExt: Iterator + Sized {
        fn quote_into_iter(self) -> (Self, HasIterator<true>) {
            (self, HasIterator::<true>)
        }
    }

    impl<T: Iterator> RepIteratorExt for T {}

    /// Extension trait providing the `quote_into_iter` method for
    /// non-iterable types. These types interpolate the same value in each
    /// iteration of the repetition.
    pub(crate) trait RepToTokensExt {
        /// Pretend to be an iterator for the purposes of `quote_into_iter`.
        /// This allows repeated calls to `quote_into_iter` to continue
        /// correctly returning HasIterator<false>.
        fn next(&self) -> Option<&Self> {
            Some(self)
        }

        fn quote_into_iter(&self) -> (&Self, HasIterator<false>) {
            (self, HasIterator::<false>)
        }
    }

    impl<T: ToTokens + ?Sized> RepToTokensExt for T {}

    /// Extension trait providing the `quote_into_iter` method for types that
    /// can be referenced as an iterator.
    pub(crate) trait RepAsIteratorExt<'q> {
        type Iter: Iterator;

        fn quote_into_iter(&'q self) -> (Self::Iter, HasIterator<true>);
    }

    impl<'q, T: RepAsIteratorExt<'q> + ?Sized> RepAsIteratorExt<'q> for &T {
        type Iter = T::Iter;

        fn quote_into_iter(&'q self) -> (Self::Iter, HasIterator<true>) {
            <T as RepAsIteratorExt>::quote_into_iter(*self)
        }
    }

    impl<'q, T: RepAsIteratorExt<'q> + ?Sized> RepAsIteratorExt<'q> for &mut T {
        type Iter = T::Iter;

        fn quote_into_iter(&'q self) -> (Self::Iter, HasIterator<true>) {
            <T as RepAsIteratorExt>::quote_into_iter(*self)
        }
    }

    impl<'q, T: 'q> RepAsIteratorExt<'q> for [T] {
        type Iter = slice::Iter<'q, T>;

        fn quote_into_iter(&'q self) -> (Self::Iter, HasIterator<true>) {
            (self.iter(), HasIterator::<true>)
        }
    }

    impl<'q, T: 'q, const N: usize> RepAsIteratorExt<'q> for [T; N] {
        type Iter = slice::Iter<'q, T>;

        fn quote_into_iter(&'q self) -> (Self::Iter, HasIterator<true>) {
            (self.iter(), HasIterator::<true>)
        }
    }

    impl<'q, T: 'q> RepAsIteratorExt<'q> for Vec<T> {
        type Iter = slice::Iter<'q, T>;

        fn quote_into_iter(&'q self) -> (Self::Iter, HasIterator<true>) {
            (self.iter(), HasIterator::<true>)
        }
    }

    impl<'q, T: 'q> RepAsIteratorExt<'q> for BTreeSet<T> {
        type Iter = btree_set::Iter<'q, T>;

        fn quote_into_iter(&'q self) -> (Self::Iter, HasIterator<true>) {
            (self.iter(), HasIterator::<true>)
        }
    }

    impl<'q, T: RepAsIteratorExt<'q>> RepAsIteratorExt<'q> for RepInterp<T> {
        type Iter = T::Iter;

        fn quote_into_iter(&'q self) -> (Self::Iter, HasIterator<true>) {
            self.0.quote_into_iter()
        }
    }
}

// Helper type used within interpolations to allow for repeated binding names.
// Implements the relevant traits, and exports a dummy `next()` method.
#[derive(Copy, Clone)]
pub(crate) struct RepInterp<T>(pub(crate) T);

impl<T> RepInterp<T> {
    // This method is intended to look like `Iterator::next`, and is called when
    // a name is bound multiple times, as the previous binding will shadow the
    // original `Iterator` object. This allows us to avoid advancing the
    // iterator multiple times per iteration.
    pub(crate) fn next(self) -> Option<T> {
        Some(self.0)
    }
}

impl<T: Iterator> Iterator for RepInterp<T> {
    type Item = T::Item;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

impl<T: ToTokens> ToTokens for RepInterp<T> {
    fn to_tokens(
        &self,
        tokens: &mut TokenStream,
    ) {
        self.0.to_tokens(tokens);
    }
}

pub(crate) fn push_group(
    tokens: &mut TokenStream,
    delimiter: Delimiter,
    inner: TokenStream,
) {
    tokens.append(Group::new(delimiter, inner));
}
pub(crate) fn push_group_spanned(
    tokens: &mut TokenStream,
    span: Span,
    delimiter: Delimiter,
    inner: TokenStream,
) {
    let mut g = Group::new(delimiter, inner);
    g.set_span(span);
    tokens.append(g);
}
pub(crate) fn parse(
    tokens: &mut TokenStream,
    s: &str,
) {
    let s: TokenStream = s.parse().expect("invalid token stream");
    tokens.extend(iter::once(s));
}

pub(crate) fn push_lifetime(
    tokens: &mut TokenStream,
    lifetime: &str,
) {
    tokens.append(TokenTree::Punct(Punct::new('\'', Spacing::Joint)));
    // typekin: begin
    if let Some(name) = released(&lifetime[1..]) {
        tokens.append(Ident::new(name, Span::call_site()));
        return;
    }
    // typekin: end
    tokens.append(TokenTree::Ident(ident_maybe_raw(
        &lifetime[1..],
        Span::call_site(),
    )));
}

// typekin: begin
// Upstream's `push_punct!` defines each punctuation's plain and spanned
// helper together; typekin defines only those its rules call.
macro_rules! push_punct {
    ($name:ident $char1:tt) => {
        pub(crate) fn $name(tokens: &mut TokenStream) {
            tokens.append(Punct::new($char1, Spacing::Alone));
        }
    };
    ($name:ident $char1:tt $char2:tt) => {
        pub(crate) fn $name(tokens: &mut TokenStream) {
            tokens.append(Punct::new($char1, Spacing::Joint));
            tokens.append(Punct::new($char2, Spacing::Alone));
        }
    };
    ($name:ident $char1:tt $char2:tt $char3:tt) => {
        pub(crate) fn $name(tokens: &mut TokenStream) {
            tokens.append(Punct::new($char1, Spacing::Joint));
            tokens.append(Punct::new($char2, Spacing::Joint));
            tokens.append(Punct::new($char3, Spacing::Alone));
        }
    };
}

macro_rules! push_punct_spanned {
    ($spanned:ident $char1:tt) => {
        pub(crate) fn $spanned(
            tokens: &mut TokenStream,
            span: Span,
        ) {
            let mut punct = Punct::new($char1, Spacing::Alone);
            punct.set_span(span);
            tokens.append(punct);
        }
    };
    ($spanned:ident $char1:tt $char2:tt) => {
        pub(crate) fn $spanned(
            tokens: &mut TokenStream,
            span: Span,
        ) {
            let mut punct = Punct::new($char1, Spacing::Joint);
            punct.set_span(span);
            tokens.append(punct);
            let mut punct = Punct::new($char2, Spacing::Alone);
            punct.set_span(span);
            tokens.append(punct);
        }
    };
}

push_punct!(push_add '+');
push_punct!(push_add_eq '+' '=');
push_punct!(push_and '&');
push_punct!(push_and_and '&' '&');
push_punct!(push_and_eq '&' '=');
push_punct_spanned!(push_at_spanned '@');
push_punct!(push_bang '!');
push_punct_spanned!(push_bang_spanned '!');
push_punct!(push_caret '^');
push_punct!(push_colon ':');
push_punct_spanned!(push_colon_spanned ':');
push_punct!(push_colon2 ':' ':');
push_punct_spanned!(push_colon2_spanned ':' ':');
push_punct!(push_comma ',');
push_punct!(push_dot '.');
push_punct!(push_dot2 '.' '.');
push_punct!(push_dot_dot_eq '.' '.' '=');
push_punct!(push_eq '=');
push_punct_spanned!(push_eq_spanned '=');
push_punct!(push_eq_eq '=' '=');
push_punct!(push_ge '>' '=');
push_punct!(push_gt '>');
push_punct_spanned!(push_gt_spanned '>');
push_punct!(push_le '<' '=');
push_punct!(push_lt '<');
push_punct_spanned!(push_lt_spanned '<');
push_punct!(push_ne '!' '=');
push_punct!(push_or '|');
push_punct!(push_or_eq '|' '=');
push_punct!(push_or_or '|' '|');
push_punct!(push_pound '#');
push_punct!(push_question '?');
push_punct!(push_rarrow '-' '>');
push_punct!(push_rem '%');
push_punct!(push_fat_arrow '=' '>');
push_punct!(push_semi ';');
push_punct_spanned!(push_semi_spanned ';');
push_punct!(push_shl '<' '<');
push_punct!(push_shr '>' '>');
push_punct!(push_star '*');
push_punct!(push_sub '-');
// typekin: end

pub(crate) fn push_underscore(tokens: &mut TokenStream) {
    push_underscore_spanned(tokens, Span::call_site());
}
pub(crate) fn push_underscore_spanned(
    tokens: &mut TokenStream,
    span: Span,
) {
    tokens.append(Ident::new("_", span));
}

fn ident_maybe_raw(
    id: &str,
    span: Span,
) -> Ident {
    // typekin: begin
    // Where no binding stands, a binding's `__lowercase` name stays.
    if reserved(id).is_none()
        && let Some(name) = released(id)
    {
        return Ident::new(name, span);
    }
    if let Some(ident) = readable_ident(id, span) {
        return ident;
    }
    // typekin: end
    if let Some(id) = id.strip_prefix("r#") {
        Ident::new_raw(id, span)
    }
    else {
        Ident::new(id, span)
    }
}

// typekin: begin
pub(crate) use after;
pub(crate) use name;
pub(crate) use pounded_var_names;
pub(crate) use pounded_var_names_with_context;
pub(crate) use pounded_var_with_context;
pub(crate) use quote;
pub(crate) use quote_bind_into_iter;
pub(crate) use quote_bind_next_or_break;
pub(crate) use quote_each_token;
pub(crate) use quote_each_token_spanned;
pub(crate) use quote_into;
pub(crate) use quote_spanned;
pub(crate) use quote_spanned_with_expanded_span;
pub(crate) use quote_token;
pub(crate) use quote_token_spanned;
pub(crate) use quote_token_with_context;
pub(crate) use quote_token_with_context_spanned;
pub(crate) use quote_tokens_with_context;
pub(crate) use quote_tokens_with_context_spanned;
// typekin: end
