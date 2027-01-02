//! Reads a domain, such as `domain = (1..12 | 87..) & !{10} & !mul(3)`.
//!
//! A domain is the set of valid values of a type. This file only reads what you
//! wrote. It doesn't know yet whether the type is a `u8` or an `f64`. `int` and
//! `float` find out what the domain means for it.
//!
//! # In plain words
//!
//! - `_`: every value, the same as no `domain`. It stands alone.
//! - `1..12`, `87..`, `..=100`: ranges, as in Rust.
//! - `{10}`, `{1, 3, 7}`: exactly these values.
//! - `mul(3)`: the multiples of 3.
//! - `is_power_of_two`, `is_nan`: the values for which this method returns
//!   `true`.
//! - `abs in ..=1000`: the values whose `abs()` is in `..=1000`.
//!   `abs !in ..=1000` are the ones where it is not. After `in` comes a set as
//!   above, but without methods: `count_ones in {1}`,
//!   `rem_euclid(16) in {3, 5}`, `abs in (..5 | 10..)`.
//! - `ilog2 in 3..=5`: the values from 8 to 63, for unsigned types only. Zero
//!   has no `ilog2`. So it is not in `ilog2 in …`, but always in `ilog2 !in …`.
//!   This also holds if the set has a `!`, as in `ilog2 in (..5 & !{3})`.
//!
//! Sets are combined like a `HashSet` in Rust:
//!
//! - `!a`: every value of the type that is not in `a`.
//! - `a & b`: the values that are in both.
//! - `a | b`: the values that are in one of them.
//!
//! So `(1..12 | 87..) & !{10} & !mul(3)` is 1 to 11, and everything from 87,
//! but not 10 and no multiple of 3.
//!
//! `&` comes before `|`, as in Rust: `..5 | 10.. & ..20` is
//! `..5 | (10.. & ..20)`. If something could be read in two ways, it is an
//! error that asks for parentheses. `abs in ..5 | 10..` could be
//! `abs in (..5 | 10..)` or `(abs in ..5) | 10..`.
//!
//! `!` belongs to the set right after it, so `!1..5` and `!{0} & 5..` need no
//! parentheses. `!abs in ..3` is an error, because it looks like the opposite
//! of `abs`. Write `abs !in ..3`. `abs in !..3` is an error too, because it
//! would only be a second way to write that. In parentheses, `!` is allowed:
//! `abs in (..10 & !{3})`.
//!
//! The numbers are literals, `u32::MAX` and `u32::MIN`, or constants of floats
//! such as `f64::INFINITY` and `f64::consts::PI`. Nothing is calculated:
//! `1..10 - 2` is an error. A number alone is not a set, so write `{5}`.
//!
//! You can also call your own functions: `1.. & self::is_prime(_)`. Typekin
//! can't look into them. So they can only make the whole domain smaller, which
//! means that they are only allowed next to the outermost `&`. The set is
//! always checked first, then the functions in the order you wrote them.
//!
//! For floats, ranges, `{…}` and `mul(…)` never contain NaN. So their opposite
//! always does: `!{0.5}` contains NaN. To say "positive", write
//! `0.0.. & !{0.0}`. The generated code is just `> 0.0`.
//!
//! # Grammar
//!
//! This is EBNF over Rust tokens. If it differs from the text above, the
//! grammar is right. The parser below follows it rule by rule.
//!
//! ```text
//! domain        = "_" | union | condition , { "&" , condition } ;
//! condition     = unary | function ;
//! function      = path , "(" , "_" , ")" ;
//! path          = [ "::" ] , PATH_IDENT , { "::" , PATH_IDENT } ;
//!
//! union         = { closed_inter , "|" } , inter ;
//! inter         = { closed , "&" } , unary ;
//! closed_inter  = closed , { "&" , closed } ;
//! unary         = closed | image ;
//! closed        = "!" , closed | primary ;
//! primary       = range | roster | multiples | predicate
//!               | "(" , union , ")" ;
//! image         = lens , [ "!" ] , "in" , value_primary ;
//!
//! value_union   = value_inter , { "|" , value_inter } ;
//! value_inter   = value_unary , { "&" , value_unary } ;
//! value_unary   = "!" , value_unary | value_primary ;
//! value_primary = range | roster | multiples | "(" , value_union , ")" ;
//!
//! range         = [ constant ] , ".." , [ constant ]
//!               | [ constant ] , "..=" , constant ;
//! roster        = "{" , constants , "}" ;
//! multiples     = "mul" , "(" , constant , ")" ;
//! lens          = name , [ "(" , [ constants ] , ")" ] ;
//! constants     = constant , { "," , constant } , [ "," ] ;
//! predicate     = lens ;
//! name          = IDENT - ( "mul" | "MIN" | "MAX" ) ;
//! constant      = [ "-" ] , ( INTEGER | FLOAT | int_bound | float_const ) ;
//! int_bound     = INT_TYPE , "::" , ( "MIN" | "MAX" ) ;
//! float_const   = FLOAT_TYPE , "::" , IDENT - "NAN"
//!               | [ ( "core" | "std" ) , "::" ] , FLOAT_TYPE , "::" ,
//!                 "consts" , "::" , IDENT ;
//! ```
//!
//! - `function` is one of yours. Its path has at least one `::`, so it can't be
//!   mixed up with a name of typekin. PATH_IDENT includes `crate`, `self`,
//!   `super` and `Self`.
//! - `image` is a method whose result is tested. The method is called a lens
//!   here, because the value is seen through it.
//! - A `closed` part doesn't end in an image. Only such a part may come before
//!   `|` or `&`, because they could belong to the image as well. And only such
//!   a part may come after `!`.
//! - INTEGER and FLOAT are Rust literals. If an INTEGER has a suffix, it must
//!   be the type of the value.
//! - Whether a `name` exists is checked later, once the type is known.

use std::collections::BTreeMap;

use proc_macro2::{
    Delimiter,
    Ident,
    Span,
    TokenStream,
    TokenTree,
};
use quote::{
    ToTokens,
    quote,
};
use syn::buffer::Cursor;
use syn::parse::{
    Parse,
    ParseStream,
    Parser as _,
};
use syn::{
    LitFloat,
    LitInt,
    Path,
    Token,
    token,
};

use crate::machinery::hide::as_written;
use crate::machinery::lib::Named as _;
use crate::machinery::runner::MkErr;
use crate::machinery::values::{
    F,
    FnName,
    Int,
    N,
};

/// The end of an integer type, as in `u32::MAX`.
pub(crate) const MIN: &str = "MIN";
pub(crate) const MAX: &str = "MAX";
/// The name in `mul(3)`.
const MUL: &str = "mul";
/// How deep parentheses can be nested. Everything here is recursive, so without
/// a limit the compiler could run out of stack.
const MAX_NESTING: usize = 64;

// =============================================================================
// Syntax

/// A domain as you wrote it.
#[derive(Clone)]
pub(crate) struct Domain {
    pub(crate) root: Node,
    pub(crate) span: Span,
    /// The text, for the documentation of the type.
    text: String,
}

/// A domain is a tree: sets that are combined by `|`, `&` and `!`, with atoms
/// at the ends.
#[derive(Clone)]
#[allow(clippy::large_enum_variant)]
pub(crate) enum Node {
    Or(Vec<Node>),
    And(Vec<Node>),
    Not(Box<Node>),
    Atom(Atom),
}

/// The smallest part of a domain: one test, such as `1..12`. With a lens, the
/// result of a method is tested instead of the value.
#[derive(Clone)]
pub(crate) struct Atom {
    pub(crate) lens: Option<Lens>,
    pub(crate) test: Test,
    span: Span,
}

/// The method in `abs in 1..5`, or in `is_nan`.
#[derive(Clone)]
pub(crate) struct Lens {
    pub(crate) name: Ident,
    /// The method, if typekin knows it. Otherwise, this becomes an error later.
    pub(crate) function: Option<FnName>,
    pub(crate) args: Vec<Const>,
}

impl Atom {
    /// The error for a range without values, such as `5..5`.
    pub(crate) fn empty_range(&self) -> syn::Error {
        let Test::Range { hi: Some(hi), .. } = &self.test
        else {
            unreachable!("an empty range has an upper bound");
        };
        return self.span.errorful(format!(
            "this range is empty; its upper bound {} is not above its lower \
            bound",
            hi.text()
        ));
    }
}

impl Lens {
    /// The error for a method that returns a number, but has no `in`.
    /// `example` is a range for this type.
    pub(crate) fn needs_in(
        &self,
        example: &str,
    ) -> syn::Error {
        let name = &self.name;
        let args = self.args.iter().map(Const::text).collect::<Vec<_>>();
        let args = match args.is_empty() {
            true => String::new(),
            false => format!("({})", args.join(", ")),
        };
        return name.errorful(format!(
            "{name} needs `in` and a set of its results; for example \
            {name}{args} in {example}"
        ));
    }

    /// Stops the build if the number of arguments is wrong.
    pub(crate) fn check_arity(
        &self,
        expected: usize,
    ) -> syn::Result<()> {
        if self.args.len() == expected {
            return Ok(());
        }
        let name = &self.name;
        return name.fail(match expected {
            0 => format!("{name} takes no arguments"),
            1 => format!("{name} takes 1 argument"),
            _ => format!("{name} takes {expected} arguments"),
        });
    }
}

/// What a value must be.
#[derive(Clone)]
pub(crate) enum Test {
    /// In a range.
    Range {
        lo: Option<Const>,
        hi: Option<Const>,
        inclusive: bool,
    },
    /// Equal to one number, as in `{5}`, or not (`negated`).
    Point { value: Const, negated: bool },
    /// A multiple of a number, as in `mul(3)`, or not (`negated`).
    Divisible { divisor: Const, negated: bool },
    /// The method itself returns `true`, as in `is_nan`.
    Predicate,
}

/// A number in a domain.
#[derive(Clone)]
pub(crate) struct Const {
    pub(crate) tokens: TokenStream,
    pub(crate) span: Span,
    pub(crate) kind: ConstKind,
}

impl Const {
    /// The number as you wrote it, such as `-5` or `u8::MAX`.
    pub(crate) fn text(&self) -> String {
        let mut text = String::new();
        spell(self.tokens.clone(), &mut text);
        return text;
    }
}

/// What kind of number it is.
#[derive(Clone)]
pub(crate) enum ConstKind {
    /// A literal such as `5` or `5u8`.
    Int { value: Int, suffix: String },
    /// `u8::MAX` or `u8::MIN`.
    Bound { ty: N, max: bool, negated: bool },
    /// A literal such as `0.5`. The digits are kept as text, because `f32` and
    /// `f64` round them differently.
    Float {
        digits: String,
        suffix: String,
        negated: bool,
    },
    /// A constant such as `f64::INFINITY`, or `f64::consts::PI` (`consts`).
    FloatPath {
        ty: F,
        name: String,
        consts: bool,
        negated: bool,
    },
}

/// Where a set is: in the domain itself, or after `in`, where no methods are
/// allowed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Scope {
    Domain,
    Values,
}

/// `|` and `&`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SetOp {
    Union,
    Inter,
}

impl SetOp {
    /// Whether `|` or `&` comes next, but not `||` or `&&`.
    fn peek(input: ParseStream) -> Option<Self> {
        return if input.peek(Token![|]) && !input.peek(Token![||]) {
            Some(Self::Union)
        }
        else if input.peek(Token![&]) && !input.peek(Token![&&]) {
            Some(Self::Inter)
        }
        else {
            None
        };
    }

    fn parse(
        self,
        input: ParseStream,
    ) -> syn::Result<()> {
        match self {
            Self::Union => {
                input.parse::<Token![|]>()?;
            }
            Self::Inter => {
                input.parse::<Token![&]>()?;
            }
        }
        return Ok(());
    }

    /// The operator as text.
    fn symbol(self) -> &'static str {
        return match self {
            Self::Union => "|",
            Self::Inter => "&",
        };
    }
}

impl Parse for Domain {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let span = input.span();
        let begin = input.cursor();
        let root = parse_set(input, Scope::Domain, SetOp::Union, 0)?;
        if !input.is_empty() && !input.peek(Token![,]) {
            return Err(stray(input));
        }
        let text = spelled(begin, input.cursor());
        return Ok(Self { root, span, text });
    }
}

/// Everything after `domain =`: a set and your own functions. Both are empty
/// for `_`.
pub(crate) struct Condition {
    pub(crate) set: Option<Domain>,
    /// Your functions, in the order you wrote them.
    pub(crate) functions: Vec<Function>,
}

/// One of your functions, as in `self::is_even(_)`.
#[derive(Clone)]
pub(crate) struct Function {
    pub(crate) path: Path,
    /// The path as you wrote it. `path` itself may be changed, because the
    /// generated code is in another module.
    pub(crate) written: String,
}

impl Function {
    pub(crate) fn new(path: Path) -> Self {
        let written = as_written(&path);
        return Self { path, written };
    }

    /// The name without the path, such as `is_even`.
    pub(crate) fn name(&self) -> &Ident {
        return &self.path.segments.last().expect("a path has a name").ident;
    }
}

impl Parse for Condition {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if parse_every(input)? {
            return Ok(Self {
                set: None,
                functions: Vec::new(),
            });
        }
        let span = input.span();
        let begin = input.cursor();
        let mut functions = Vec::new();
        let mut sets = Vec::<Domain>::new();
        // A set such as `(1..5 | 7..)` only needs its parentheses because of
        // the function next to it. This is the text without them.
        let mut inner = None;
        loop {
            if starts_function(input) {
                functions.push(parse_function(input)?);
            }
            else {
                let (span, begin) = (input.span(), input.cursor());
                let root = parse_unary(input, Scope::Domain, 0)?;
                let text = spelled(begin, input.cursor());
                inner = match begin.token_tree() {
                    Some((TokenTree::Group(group), end))
                        if group.delimiter() == Delimiter::Parenthesis
                            && end == input.cursor() =>
                    {
                        let mut text = String::new();
                        spell(group.stream(), &mut text);
                        Some(text)
                    }
                    _ => None,
                };
                sets.push(Domain { root, span, text });
            }
            match SetOp::peek(input) {
                Some(SetOp::Inter) => SetOp::Inter.parse(input)?,
                Some(SetOp::Union) => {
                    if let Some(function) = functions.first() {
                        return Err(misplaced(function));
                    }
                    SetOp::Union.parse(input)?;
                    let first = intersection(sets).expect("a set before `|`");
                    let rest = parse_set(input, Scope::Domain, SetOp::Union, 0);
                    sets = vec![
                        Domain {
                            root: Node::Or(vec![
                                first.root,
                                rest?,
                            ]),
                            span,
                            text: spelled(begin, input.cursor()),
                        },
                    ];
                    break;
                }
                None => break,
            }
        }
        if !input.is_empty() && !input.peek(Token![,]) {
            return Err(stray(input));
        }
        if let ([set], Some(inner), false) =
            (&mut sets[..], inner, functions.is_empty())
        {
            set.text = inner;
        }
        return Ok(Self {
            set: intersection(sets),
            functions,
        });
    }
}

/// How a type without a domain writes that.
pub(crate) const EVERY: &str = "_";

/// Reads `_`. `false` if something else is there.
pub(crate) fn parse_every(input: ParseStream) -> syn::Result<bool> {
    if !input.peek(Token![_]) {
        return Ok(false);
    }
    let every = input.parse::<Token![_]>()?;
    if !input.is_empty() && !input.peek(Token![,]) {
        return every.span.fail(
            "`_` is every value and stands alone; remove it to restrict the \
            type",
        );
    }
    return Ok(true);
}

/// Combines sets with `&`. `None` if there are none.
fn intersection(mut sets: Vec<Domain>) -> Option<Domain> {
    if sets.len() < 2 {
        return sets.pop();
    }
    let texts = sets.iter().map(Domain::text).collect::<Vec<_>>();
    let text = texts.join(" & ");
    let span = sets[0].span;
    let root = Node::And(sets.into_iter().map(|it| it.root).collect());
    return Some(Domain { root, span, text });
}

/// Whether one of your functions comes next: a path with `::` and parentheses,
/// or anything that starts with `self`, `super`, `crate` or `Self`.
pub(crate) fn starts_function(input: ParseStream) -> bool {
    if input.peek(Token![self])
        || input.peek(Token![super])
        || input.peek(Token![crate])
        || input.peek(Token![Self])
    {
        return true;
    }
    let fork = input.fork();
    return fork.call(Path::parse_mod_style).is_ok_and(|it| {
        return it.leading_colon.is_some() || it.segments.len() > 1;
    }) && fork.peek(token::Paren);
}

/// Reads `self::is_even(_)`.
pub(crate) fn parse_function(input: ParseStream) -> syn::Result<Function> {
    let function = Function::new(input.call(Path::parse_mod_style)?);
    let shape = format!(
        "a function takes the value and nothing else: `{}(_)`",
        function.written
    );
    if !input.peek(token::Paren) {
        return function.path.fail(shape);
    }
    let content;
    let parentheses = syn::parenthesized!(content in input);
    if content.parse::<Token![_]>().is_err() || !content.is_empty() {
        return parentheses.span.join().fail(shape);
    }
    return Ok(function);
}

/// The error for a function that is not next to the outermost `&`.
fn misplaced(function: &Function) -> syn::Error {
    let name = &function.written;
    return function.path.errorful(format!(
        "typekin cannot see what `{name}` admits, so a function only narrows \
        the whole domain: write `(..) & {name}(_)`"
    ));
}

/// The tokens from `begin` to `end`.
fn tokens_between(
    begin: Cursor,
    end: Cursor,
) -> TokenStream {
    let mut tokens = TokenStream::new();
    let mut cursor = begin;
    while cursor != end {
        let Some((token, next)) = cursor.token_tree()
        else {
            break;
        };
        tokens.extend([token]);
        cursor = next;
    }
    return tokens;
}

/// The same as text.
fn spelled(
    begin: Cursor,
    end: Cursor,
) -> String {
    let mut text = String::new();
    spell(tokens_between(begin, end), &mut text);
    return text;
}

impl Domain {
    /// The domain as you wrote it.
    pub(crate) fn text(&self) -> &str {
        return &self.text;
    }

    /// The text for a place next to `&`. It gets parentheses if it would mean
    /// something else there.
    pub(crate) fn operand(&self) -> String {
        fn image(node: &Node) -> bool {
            return match node {
                Node::Or(items) | Node::And(items) => items.iter().any(image),
                Node::Not(inner) => image(inner),
                Node::Atom(atom) => {
                    atom.lens.is_some() && !matches!(atom.test, Test::Predicate)
                }
            };
        }
        return match matches!(self.root, Node::Or(_)) || image(&self.root) {
            true => format!("({})", self.text),
            false => self.text.clone(),
        };
    }

    /// The domain without NaN, for `normalized_float`. That changes nothing if
    /// NaN is not valid anyway.
    pub(crate) fn without_nan(
        domain: Option<Self>,
        span: Span,
    ) -> Self {
        let name = Ident::new("is_nan", span);
        let not_nan = Node::Not(Box::new(Node::Atom(Atom {
            lens: Some(Lens {
                function: FnName::of(&name.to_string()),
                name,
                args: Vec::new(),
            }),
            test: Test::Predicate,
            span,
        })));
        return match domain {
            None => Self {
                root: not_nan,
                span,
                text: "!is_nan".to_string(),
            },
            Some(it) if !it.admits_nan_untyped() => it,
            Some(it) => Self {
                root: Node::And(vec![
                    it.root,
                    not_nan,
                ]),
                span: it.span,
                text: format!("({}) & !is_nan", it.text),
            },
        };
    }
}

/// Writes tokens with the usual spaces, such as `(1..12 | 87..) & !{10}`, `{1,
/// 3}` and `abs in ..=1000`.
fn spell(
    tokens: TokenStream,
    text: &mut String,
) {
    let mut tokens = tokens.into_iter().peekable();
    while let Some(token) = tokens.next() {
        match token {
            TokenTree::Group(group) => {
                let (open, close) = match group.delimiter() {
                    Delimiter::Parenthesis => ("(", ")"),
                    Delimiter::Brace => ("{", "}"),
                    Delimiter::Bracket => ("[", "]"),
                    Delimiter::None => ("", ""),
                };
                text.push_str(open);
                spell(group.stream(), text);
                text.push_str(close);
            }
            TokenTree::Punct(punct) => match punct.as_char() {
                '|' => text.push_str(" | "),
                '&' => text.push_str(" & "),
                ',' if tokens.peek().is_some() => text.push_str(", "),
                // `in` is the grammar's only keyword.
                '!' if matches!(
                    tokens.peek(),
                    Some(TokenTree::Ident(it)) if it == "in"
                ) =>
                {
                    tokens.next();
                    text.push_str(" !in ");
                }
                other => text.push(other),
            },
            TokenTree::Ident(ident) if ident == "in" => text.push_str(" in "),
            other => text.push_str(&other.to_string()),
        }
    }
}

/// The error if something is left over after a set.
fn stray(input: ParseStream) -> syn::Error {
    let span = input.span();
    let message = if input.peek(Token![+])
        || input.peek(Token![-])
        || input.peek(Token![*])
        || input.peek(Token![/])
    {
        "domains have no arithmetic; combine sets with |, &, and !"
    }
    else {
        "expected | or & between domain sets"
    };
    return syn::Error::new(span, message);
}

/// Whether something like `abs in` or `rem_euclid(16) !in` comes next.
fn starts_image(input: ParseStream) -> bool {
    let fork = input.fork();
    let Ok(name) = fork.parse::<Ident>()
    else {
        return false;
    };
    if name == MUL || fork.peek(Token![::]) {
        return false;
    }
    if fork.peek(token::Paren) && fork.parse::<TokenTree>().is_err() {
        return false;
    }
    return fork.peek(Token![in])
        || (fork.peek(Token![!]) && fork.peek2(Token![in]));
}

/// Puts the method into every test of the set after `in`: `abs in (..5 | 10..)`
/// is the same as `(abs in ..5) | (abs in 10..)`.
fn with_lens(
    node: Node,
    lens: &Lens,
) -> Node {
    return match node {
        Node::Or(items) => {
            Node::Or(items.into_iter().map(|it| with_lens(it, lens)).collect())
        }
        Node::And(items) => {
            Node::And(items.into_iter().map(|it| with_lens(it, lens)).collect())
        }
        Node::Not(inner) => Node::Not(Box::new(with_lens(*inner, lens))),
        Node::Atom(atom) => Node::Atom(Atom {
            lens: Some(lens.clone()),
            ..atom
        }),
    };
}

/// Reads sets combined by `|`, or by `&`, depending on `op`. `depth` counts the
/// parentheses around them.
fn parse_set(
    input: ParseStream,
    scope: Scope,
    op: SetOp,
    depth: usize,
) -> syn::Result<Node> {
    let mut items = Vec::new();
    loop {
        items.push(match op {
            SetOp::Union => parse_set(input, scope, SetOp::Inter, depth)?,
            SetOp::Inter => parse_unary(input, scope, depth)?,
        });
        if SetOp::peek(input) != Some(op) {
            break;
        }
        op.parse(input)?;
    }
    return Ok(match (items.len(), op) {
        (1, _) => items.pop().unwrap(),
        (_, SetOp::Union) => Node::Or(items),
        (_, SetOp::Inter) => Node::And(items),
    });
}

/// Reads one set.
fn parse_unary(
    input: ParseStream,
    scope: Scope,
    depth: usize,
) -> syn::Result<Node> {
    if scope == Scope::Domain && starts_image(input) {
        return parse_image(input, depth);
    }
    return parse_closed(input, scope, depth);
}

/// Reads one set, with any number of `!` in front. Two of them cancel each
/// other out.
fn parse_closed(
    input: ParseStream,
    scope: Scope,
    depth: usize,
) -> syn::Result<Node> {
    let mut complemented = false;
    while input.peek(Token![!]) {
        let begin = input.cursor();
        input.parse::<Token![!]>()?;
        if scope == Scope::Domain && starts_image(input) {
            let fork = input.fork();
            let image = parse_image_parts(&fork, depth)?;
            let flipped = Image {
                excluded: !image.excluded,
                ..image
            };
            return Err(syn::Error::new_spanned(
                tokens_between(begin, fork.cursor()),
                format!(
                    "a leading `!` reads as complementing `{}`; write `{}`",
                    flipped.lens,
                    flipped.text()
                ),
            ));
        }
        complemented = !complemented;
    }
    let node = parse_primary(input, scope, depth)?;
    return Ok(match complemented {
        true => complement(node),
        false => node,
    });
}

/// Something like `abs in 1..5`, and its parts as text for error messages.
struct Image {
    node: Node,
    /// Such as `rem_euclid(16)`.
    lens: String,
    /// Whether it says `!in`. `node` already includes that.
    excluded: bool,
    /// Such as `{3, 5}`.
    values: String,
}

impl Image {
    fn keyword(&self) -> &'static str {
        return match self.excluded {
            true => "!in",
            false => "in",
        };
    }

    /// Such as `rem_euclid(16) !in {3, 5}`.
    fn text(&self) -> String {
        return format!("{} {} {}", self.lens, self.keyword(), self.values);
    }
}

/// Reads something like `abs in 1..5`.
fn parse_image_parts(
    input: ParseStream,
    depth: usize,
) -> syn::Result<Image> {
    let begin = input.cursor();
    let name = input.parse::<Ident>()?;
    let lens = parse_lens(input, name)?;
    let lens_text = spelled(begin, input.cursor());
    let mut excluded = input.peek(Token![!]);
    if excluded {
        input.parse::<Token![!]>()?;
    }
    input.parse::<Token![in]>()?;
    let after_in = input.cursor();
    while input.peek(Token![!]) {
        input.parse::<Token![!]>()?;
        excluded = !excluded;
    }
    let values_begin = input.cursor();
    let values = parse_primary(input, Scope::Values, depth)?;
    let values_text = spelled(values_begin, input.cursor());
    let complements = has_complement(&values);
    let mut node = with_lens(values, &lens);
    if complements && lens.function == Some(FnName::Ilog2) {
        node = without_zero(node, lens.name.span());
    }
    let image = Image {
        node: match excluded {
            true => complement(node),
            false => node,
        },
        lens: lens_text,
        excluded,
        values: values_text,
    };
    // `abs in !..3` would be a second way to write `abs !in ..3`. For `ilog2`
    // it would mean something else, but only for zero, which is easy to miss.
    if after_in != values_begin {
        return Err(syn::Error::new_spanned(
            tokens_between(after_in, input.cursor()),
            format!(
                "a `!` right after `in` is not allowed; write `{}`",
                image.text()
            ),
        ));
    }
    return Ok(image);
}

/// Whether there is a `!` somewhere in the set.
fn has_complement(node: &Node) -> bool {
    return match node {
        Node::Or(items) | Node::And(items) => items.iter().any(has_complement),
        Node::Not(_) => true,
        Node::Atom(atom) => matches!(
            atom.test,
            Test::Point { negated: true, .. }
                | Test::Divisible { negated: true, .. }
        ),
    };
}

/// Only the values of the set from 1. Zero has no `ilog2`, so a `!` in the set
/// after `in` must not let it in.
fn without_zero(
    node: Node,
    span: Span,
) -> Node {
    let one = Const {
        tokens: quote! { 1 },
        span,
        kind: ConstKind::Int {
            value: Int::NonNegative(1),
            suffix: String::new(),
        },
    };
    return Node::And(vec![
        node,
        Node::Atom(Atom {
            lens: None,
            test: Test::Range {
                lo: Some(one),
                hi: None,
                inclusive: false,
            },
            span,
        }),
    ]);
}

/// The same and checks that no `|` or `&` comes after it. It would not be
/// clear what they belong to.
fn parse_image(
    input: ParseStream,
    depth: usize,
) -> syn::Result<Node> {
    let begin = input.cursor();
    let image = parse_image_parts(input, depth)?;
    let Some(op) = SetOp::peek(input)
    else {
        return Ok(image.node);
    };
    let mut tokens = tokens_between(begin, input.cursor());
    if let Some((punct, _)) = input.cursor().punct() {
        tokens.extend([TokenTree::Punct(punct)]);
    }
    let op = op.symbol();
    let text = image.text();
    let (lens, keyword, values) = (&image.lens, image.keyword(), &image.values);
    return Err(syn::Error::new_spanned(
        tokens,
        format!(
            "ambiguous `{op}` after `{text}`; write `{lens} {keyword} \
            ({values} {op} …)` to extend the function's results, or \
            `({text}) {op} …` to combine sets",
        ),
    ));
}

/// The opposite of a set. `!{1, 2}` becomes `!{1} & !{2}`, because each of
/// these tests has a simple opposite. Everything else is put into a `Not`.
fn complement(node: Node) -> Node {
    return match node {
        Node::Atom(mut atom) => match &mut atom.test {
            Test::Point { negated, .. } | Test::Divisible { negated, .. } => {
                *negated = !*negated;
                Node::Atom(atom)
            }
            Test::Range { .. } | Test::Predicate => {
                Node::Not(Box::new(Node::Atom(atom)))
            }
        },
        Node::Not(inner) => *inner,
        Node::Or(items) if items.iter().all(flips) => {
            Node::And(items.into_iter().map(complement).collect())
        }
        Node::And(items) if items.iter().all(flips) => {
            Node::Or(items.into_iter().map(complement).collect())
        }
        other => Node::Not(Box::new(other)),
    };
}

/// Whether every test in the set has a simple opposite.
fn flips(node: &Node) -> bool {
    return match node {
        Node::Atom(atom) => {
            matches!(atom.test, Test::Point { .. } | Test::Divisible { .. })
        }
        Node::Not(_) => true,
        Node::Or(items) | Node::And(items) => items.iter().all(flips),
    };
}

/// Reads a set without `!`: a range, `{…}`, `mul(…)`, a method, or something in
/// parentheses.
fn parse_primary(
    input: ParseStream,
    scope: Scope,
    depth: usize,
) -> syn::Result<Node> {
    let span = input.span();
    if starts_function(input) {
        return Err(misplaced(&parse_function(input)?));
    }
    if starts_range(input) {
        return parse_range(input);
    }
    if input.peek(token::Paren) {
        if is_parenthesized_constant(input) {
            return span.fail("constants take no parentheses; write 1..5");
        }
        if depth == MAX_NESTING {
            return span.fail(format!(
                "parentheses nest deeper than {MAX_NESTING} levels; flatten \
                the domain"
            ));
        }
        let content;
        syn::parenthesized!(content in input);
        let node = parse_set(&content, scope, SetOp::Union, depth + 1)?;
        if !content.is_empty() {
            return Err(stray(&content));
        }
        return Ok(node);
    }
    if input.peek(token::Brace) {
        return parse_roster(input);
    }
    if input.peek(syn::Ident) {
        let name = input.parse::<Ident>()?;
        if name == MUL {
            return parse_multiples(input, name);
        }
        let lens = parse_lens(input, name)?;
        if scope == Scope::Values {
            return lens.name.fail(
                "after `in` come the function's results: a range, {…}, \
                mul(…), or (…)",
            );
        }
        return Ok(Node::Atom(Atom {
            lens: Some(lens),
            test: Test::Predicate,
            span,
        }));
    }
    return span.fail(match scope {
        Scope::Domain => "expected a range, {…}, mul(…), a function, or (…)",
        Scope::Values => "expected a range, {…}, mul(…), or (…)",
    });
}

/// Whether this is only a number in parentheses, such as `(1)`. That gets its
/// own error message.
fn is_parenthesized_constant(input: ParseStream) -> bool {
    let Ok(TokenTree::Group(group)) = input.fork().parse::<TokenTree>()
    else {
        return false;
    };
    let lone_constant = |content: ParseStream| -> syn::Result<()> {
        if !starts_const(content) {
            return content.span().fail("not a constant");
        }
        content.parse::<Const>()?;
        return Ok(());
    };
    return lone_constant.parse2(group.stream()).is_ok();
}

/// Reads `{1, 3}`.
fn parse_roster(input: ParseStream) -> syn::Result<Node> {
    let span = input.span();
    let content;
    syn::braced!(content in input);
    let mut items = Vec::new();
    while !content.is_empty() {
        let value = content.parse::<Const>()?;
        if content.peek(Token![..]) {
            return content.span().fail(
                "{…} lists single values; write ranges outside braces: \
                {1} | 3..5",
            );
        }
        items.push(Node::Atom(Atom {
            lens: None,
            span: value.span,
            test: Test::Point {
                value,
                negated: false,
            },
        }));
        if content.is_empty() {
            break;
        }
        content.parse::<Token![,]>()?;
    }
    return match items.len() {
        0 => span.fail("write at least one value: {1}"),
        1 => Ok(items.pop().unwrap()),
        _ => Ok(Node::Or(items)),
    };
}

/// Reads the `(3)` of `mul(3)`.
fn parse_multiples(
    input: ParseStream,
    name: Ident,
) -> syn::Result<Node> {
    if !input.peek(token::Paren) {
        return name.span().fail("write mul(3) for the multiples of 3");
    }
    let content;
    syn::parenthesized!(content in input);
    let divisor = content.parse::<Const>()?;
    if !content.is_empty() {
        return content.span().fail("mul takes one constant: mul(3)");
    }
    return Ok(Node::Atom(Atom {
        lens: None,
        test: Test::Divisible {
            divisor,
            negated: false,
        },
        span: name.span(),
    }));
}

/// Reads the arguments of a method, if there are any.
fn parse_lens(
    input: ParseStream,
    name: Ident,
) -> syn::Result<Lens> {
    if name == MIN || name == MAX {
        return Err(bare_bound_error(&name));
    }
    let mut args = Vec::new();
    if input.peek(token::Paren) {
        let content;
        syn::parenthesized!(content in input);
        if content.peek(Token![_]) {
            return name.fail(format!(
                "`{name}` is no function of typekin's; name your own by a \
                path: `self::{name}(_)`"
            ));
        }
        args.extend(content.parse_terminated(Const::parse, Token![,])?);
    }
    let function = FnName::of(&name.to_string());
    return Ok(Lens {
        name,
        function,
        args,
    });
}

/// Whether a number comes next.
fn starts_const(input: ParseStream) -> bool {
    return input.peek(LitInt)
        || input.peek(LitFloat)
        || input.peek(Token![-])
        || input.peek(Token![::])
        || (input.peek(syn::Ident) && input.peek2(Token![::]));
}

/// Whether a range comes next.
fn starts_range(input: ParseStream) -> bool {
    return input.peek(Token![..]) || starts_const(input);
}

/// Reads a range such as `1..12` or `..=100`.
fn parse_range(input: ParseStream) -> syn::Result<Node> {
    let span = input.span();
    let lo = match input.peek(Token![..]) {
        true => None,
        false => Some(input.parse::<Const>()?),
    };
    if let Some(lo) = &lo
        && !input.peek(Token![..])
    {
        return lo.span.fail("a value alone is not a set; write it as {…}");
    }
    let inclusive = if input.peek(Token![..=]) {
        input.parse::<Token![..=]>()?;
        true
    }
    else {
        input.parse::<Token![..]>()?;
        false
    };
    let hi = starts_const(input)
        .then(|| input.parse::<Const>())
        .transpose()?;
    if inclusive && hi.is_none() {
        return input.span().fail("..= needs an upper bound");
    }
    return Ok(Node::Atom(Atom {
        lens: None,
        test: Test::Range { lo, hi, inclusive },
        span,
    }));
}

impl Parse for Const {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let span = input.span();
        if input.peek(token::Paren) {
            return span.fail("constants take no parentheses; write 1..5");
        }

        let negated = input.peek(Token![-]);
        let minus = negated.then(|| input.parse::<Token![-]>()).transpose()?;

        let (kind, tokens) = if input.peek(LitInt) {
            parse_int_literal(input, negated)?
        }
        else if input.peek(LitFloat) {
            parse_float_literal(input, negated)?
        }
        else if input.peek(Token![::])
            || (input.peek(syn::Ident) && input.peek2(Token![::]))
        {
            parse_const_path(input, negated, span)?
        }
        else if input.peek(syn::Ident) {
            let name = input.parse::<Ident>()?;
            return match name == MIN || name == MAX {
                true => Err(bare_bound_error(&name)),
                false => name.span().fail("need a constant"),
            };
        }
        else {
            return span.fail("need a constant");
        };

        reject_arithmetic(input)?;

        let tokens = quote! { #minus #tokens };
        return Ok(Self { tokens, span, kind });
    }
}

/// Reads `5` or `5u8`.
fn parse_int_literal(
    input: ParseStream,
    negated: bool,
) -> syn::Result<(ConstKind, TokenStream)> {
    let literal = input.parse::<LitInt>()?;
    let digits = literal
        .base10_digits()
        .parse::<u128>()
        .map_err(|_| literal.errorful("integer constant out of range"))?;
    let value = match negated {
        true => Int::NonNegative(digits).negate(),
        false => Int::NonNegative(digits),
    };
    let kind = ConstKind::Int {
        value,
        suffix: literal.suffix().to_owned(),
    };
    return Ok((kind, literal.to_token_stream()));
}

/// Reads `0.5`.
fn parse_float_literal(
    input: ParseStream,
    negated: bool,
) -> syn::Result<(ConstKind, TokenStream)> {
    let literal = input.parse::<LitFloat>()?;
    let kind = ConstKind::Float {
        digits: literal.base10_digits().to_owned(),
        suffix: literal.suffix().to_owned(),
        negated,
    };
    return Ok((kind, literal.to_token_stream()));
}

/// Reads `u32::MAX` or `f64::consts::PI`.
fn parse_const_path(
    input: ParseStream,
    negated: bool,
    span: Span,
) -> syn::Result<(ConstKind, TokenStream)> {
    let path = input.parse::<Path>()?;
    let kind = classify_const_path(&path, negated)?;
    // Always `core`, because a crate without the standard library has no `std`.
    let tokens = match &kind {
        ConstKind::FloatPath {
            ty, name, consts, ..
        } => {
            let ty = Ident::new(ty.name(), span);
            let name = Ident::new(name, span);
            match consts {
                true => quote! { ::core::#ty::consts::#name },
                false => quote! { ::core::primitive::#ty::#name },
            }
        }
        _ => path.to_token_stream(),
    };
    return Ok((kind, tokens));
}

/// Which constant this path is.
fn classify_const_path(
    path: &Path,
    negated: bool,
) -> syn::Result<ConstKind> {
    let names = path
        .segments
        .iter()
        .map(|it| it.ident.to_string())
        .collect::<Vec<_>>();
    let names = names.iter().map(String::as_str).collect::<Vec<_>>();
    let invalid = "need a constant such as u32::MAX or a literal";
    return match names.as_slice() {
        [
            ty,
            bound,
        ] if N::of(ty).is_some() && path.leading_colon.is_none() => {
            let max = match *bound {
                MAX => true,
                MIN => false,
                _ => return path.fail(invalid),
            };
            Ok(ConstKind::Bound {
                ty: N::of(ty).unwrap(),
                max,
                negated,
            })
        }
        [
            ty,
            name,
        ] if F::of(ty).is_some() && path.leading_colon.is_none() => {
            if *name == "NAN" {
                return path
                    .fail("NaN never compares equal; use is_nan or !is_nan");
            }
            Ok(ConstKind::FloatPath {
                ty: F::of(ty).unwrap(),
                name: (*name).to_owned(),
                consts: false,
                negated,
            })
        }
        [
            ty,
            "consts",
            name,
        ]
        | [
            "core" | "std",
            ty,
            "consts",
            name,
        ] if F::of(ty).is_some() => Ok(ConstKind::FloatPath {
            ty: F::of(ty).unwrap(),
            name: (*name).to_owned(),
            consts: true,
            negated,
        }),
        _ => path.fail(invalid),
    };
}

/// Stops the build for something like `10 - 2`.
fn reject_arithmetic(input: ParseStream) -> syn::Result<()> {
    if input.peek(Token![+])
        || input.peek(Token![*])
        || input.peek(Token![/])
        || (input.peek(Token![-]) && !input.peek(Token![->]))
    {
        return input
            .span()
            .fail("need a constant; arithmetic is not supported");
    }
    return Ok(());
}

/// The error for `MAX` without a type.
fn bare_bound_error(name: &Ident) -> syn::Error {
    return name.span().errorful(format!(
        "need a constant; write u32::{name} with the operand's type"
    ));
}

// =============================================================================
// Used by both `int` and `float`

/// What is tested: the value itself, or the result of a method. Tests of the
/// same thing can be merged.
#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum OperandKey {
    Subject,
    /// The method and its arguments.
    Lens(FnName, Vec<String>),
}

impl OperandKey {
    pub(crate) fn of(
        function: FnName,
        args: &[Const],
    ) -> Self {
        return Self::Lens(
            function,
            args.iter().map(|it| it.tokens.to_string()).collect(),
        );
    }
}

/// `||` (`or`) or `&&`, if some answers are not known (`None`). `false &&
/// unknown` is `false`, but `true && unknown` is unknown.
pub(crate) fn kleene(
    verdicts: impl Iterator<Item = Option<bool>>,
    or: bool,
) -> Option<bool> {
    let mut result = Some(!or);
    for it in verdicts {
        match it {
            Some(it) if it == or => return Some(or),
            Some(_) => {}
            None => result = None,
        }
    }
    return result;
}

/// Items in groups. The first part is the order: an item without a group, or
/// the place of a group.
type Grouped<K, T> = (Vec<Result<K, T>>, BTreeMap<K, Vec<T>>);

/// Puts items with the same key into one group. Everything stays in the order
/// in which it first appeared.
pub(crate) fn group_in_order<T, K: Ord + Clone>(
    items: Vec<T>,
    key: impl Fn(&T) -> Option<&K>,
) -> Grouped<K, T> {
    let mut groups = BTreeMap::<K, Vec<T>>::new();
    let mut order = Vec::<Result<K, T>>::new();
    for item in items {
        let Some(group) = key(&item).cloned()
        else {
            order.push(Err(item));
            continue;
        };
        if !groups.contains_key(&group) {
            order.push(Ok(group.clone()));
        }
        groups.entry(group).or_default().push(item);
    }
    return (order, groups);
}

/// Makes one item out of many: `empty` if there are none, and `list` if there
/// are several.
pub(crate) fn collapse<T>(
    mut items: Vec<T>,
    empty: T,
    list: fn(Vec<T>) -> T,
) -> T {
    return match items.len() {
        0 => empty,
        1 => items.pop().unwrap(),
        _ => list(items),
    };
}

/// The names of methods, for error messages.
pub(crate) fn listing(functions: &[FnName]) -> String {
    return functions
        .iter()
        .map(|it| it.name())
        .collect::<Vec<_>>()
        .join(", ");
}
