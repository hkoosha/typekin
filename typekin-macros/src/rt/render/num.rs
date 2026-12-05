//! Renders the runtime's primitive layer, `typekin::rt::num` (ADR 0051): the
//! primitives as traits, so that runtime code generic over a wrapper's raw
//! type calls the functions typekin forwards. One method per row of the
//! forward tables (`CORE_INT`, `CORE_FLOAT`, `CORE_ASCII`), core's checked
//! operators, the primitives' constants, and the `try_into_*` conversions,
//! whose bodies are the integral wrappers' own (`integral::cast`).

use proc_macro2::TokenStream;
use quote::{
    format_ident,
    quote,
};

use crate::integral::cast;
use crate::rt::render::traits::{
    HEADER,
    Variant,
    doc,
};
use crate::rt::rows::{
    Extras,
    Provider,
    ROW_TRAITS,
    RowTrait,
};
use crate::zz_forward::{
    Arg,
    CORE_FLOAT_CONSTS,
    CoreFwd,
    Plain,
    Recv,
    Ret,
    RetEl,
};
use crate::zz_lib::Named as _;
use crate::zz_values::{
    F,
    N,
    Num,
    OPS,
    Op,
    OpKind,
    pointer_width_cfg,
};

impl RowTrait {
    /// The associated types this trait's rows use that no supertrait
    /// declares.
    pub(crate) fn assoc_types(
        &self,
        variant: Variant,
    ) -> Vec<Assoc> {
        let mut used = Vec::new();
        for row in self.rows(variant.nightly()) {
            for assoc in row_assocs(row) {
                if !used.contains(&assoc) {
                    used.push(assoc);
                }
            }
        }
        let mut above = self.supertrait();
        while let Some(it) = above {
            used.retain(|assoc| !it.assoc_types(variant).contains(assoc));
            above = it.supertrait();
        }
        used.sort_by_key(|it| *it as u8);
        return used;
    }

    /// The primitive trait of this trait's chain that declares `assoc`.
    pub(crate) fn assoc_owner(
        &'static self,
        assoc: Assoc,
        variant: Variant,
    ) -> &'static str {
        let mut it = Some(self);
        while let Some(trait_) = it {
            if trait_.assoc_types(variant).contains(&assoc) {
                return trait_.name;
            }
            it = trait_.supertrait();
        }
        unreachable!("an associated type a row names is declared")
    }
}

/// An associated type of the primitive layer: a type a row names that
/// differs per primitive.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Assoc {
    /// The unsigned integer of the same width; a float's bits.
    Unsigned,
    /// The signed integer of the same width.
    Signed,
    /// `[u8; size_of::<Self>()]`.
    Bytes,
}

impl Assoc {
    pub(crate) fn of(plain: Plain) -> Option<Self> {
        return match plain {
            Plain::Unsigned => Some(Self::Unsigned),
            Plain::Signed => Some(Self::Signed),
            Plain::Bytes => Some(Self::Bytes),
            _ => None,
        };
    }

    pub(crate) fn ident(self) -> proc_macro2::Ident {
        let name = match self {
            Self::Unsigned => "Unsigned",
            Self::Signed => "Signed",
            Self::Bytes => "Bytes",
        };
        return format_ident!("{name}");
    }

    /// The type it is for `prim`.
    fn value(
        self,
        prim: Num,
    ) -> TokenStream {
        let it = match (self, prim) {
            (Self::Unsigned, Num::Int(int)) => int.unsigned().name(),
            (Self::Unsigned, Num::Float(F::F032)) => N::U032.name(),
            (Self::Unsigned, Num::Float(F::F064)) => N::U064.name(),
            (Self::Signed, Num::Int(int)) => int.signed().name(),
            (Self::Signed, Num::Float(_)) => {
                unreachable!("no float row names a signed type")
            }
            (Self::Bytes, _) => {
                let prim = format_ident!("{}", prim.name());
                return quote! { [u8; ::core::mem::size_of::<#prim>()] };
            }
        };
        let it = format_ident!("{it}");
        return quote! { #it };
    }
}

/// The associated types `row` names.
fn row_assocs(row: &CoreFwd) -> Vec<Assoc> {
    let args = row.args.iter().filter_map(|it| match it {
        Arg::Plain(_, plain) => Assoc::of(*plain),
        Arg::Wrapped(_) | Arg::Ref(_) => None,
    });
    let ret = match row.ret {
        Ret::Raw(plain) => Assoc::of(plain),
        Ret::Wrap | Ret::Opt | Ret::Pair(..) => None,
    };
    return args.chain(ret).collect();
}

/// A plain type as the trait names it.
pub(crate) fn plain(it: Plain) -> TokenStream {
    return match it {
        Plain::Bool => quote! { bool },
        Plain::U32 => quote! { u32 },
        Plain::I32 => quote! { i32 },
        Plain::OptionU32 => quote! { ::core::option::Option<u32> },
        Plain::Bytes => quote! { Self::Bytes },
        Plain::Unsigned => quote! { Self::Unsigned },
        Plain::Signed => quote! { Self::Signed },
        Plain::Category => quote! { ::core::num::FpCategory },
        Plain::Ordering => quote! { ::core::cmp::Ordering },
        Plain::AsciiEscape => quote! { ::core::ascii::EscapeDefault },
    };
}

fn ret_el(it: RetEl) -> TokenStream {
    return match it {
        RetEl::Wrap(_) => quote! { Self },
        RetEl::Bool(_) => quote! { bool },
    };
}

/// A method: its signature, and the arguments its impl passes on.
struct Method {
    name: proc_macro2::Ident,
    receiver: Option<TokenStream>,
    params: Vec<(proc_macro2::Ident, TokenStream)>,
    ret: TokenStream,
    /// The impl's body; `None`: the primitive's function of the same name.
    body: Option<TokenStream>,
}

impl Method {
    fn of_row(row: &CoreFwd) -> Self {
        let receiver = match row.recv {
            Recv::Value => Some(quote! { self }),
            Recv::Ref => Some(quote! { &self }),
            Recv::Assoc => None,
        };
        let params = row
            .args
            .iter()
            .map(|it| {
                return match it {
                    Arg::Wrapped(name) => {
                        (format_ident!("{name}"), quote! { Self })
                    }
                    Arg::Ref(name) => {
                        (format_ident!("{name}"), quote! { &Self })
                    }
                    Arg::Plain(name, it) => {
                        (format_ident!("{name}"), plain(*it))
                    }
                };
            })
            .collect();
        let ret = match row.ret {
            Ret::Raw(it) => plain(it),
            Ret::Wrap => quote! { Self },
            Ret::Opt => quote! { ::core::option::Option<Self> },
            Ret::Pair(first, second) => {
                let (first, second) = (ret_el(first), ret_el(second));
                quote! { (#first, #second) }
            }
        };
        return Self {
            name: format_ident!("{}", row.name.name()),
            receiver,
            params,
            ret,
            body: None,
        };
    }

    /// Core's checked form of an operator: arithmetic, shifts, and
    /// negation have one.
    fn checked_operator(op: Op) -> Option<Self> {
        let spec = op.spec();
        let params = match spec.kind {
            OpKind::Arith => vec![(format_ident!("rhs"), quote! { Self })],
            OpKind::Shift => vec![(format_ident!("rhs"), quote! { u32 })],
            OpKind::Unary if op == Op::Neg => vec![],
            OpKind::Unary | OpKind::Bitwise => return None,
        };
        return Some(Self {
            name: format_ident!("{}", spec.checked.name()),
            receiver: Some(quote! { self }),
            params,
            ret: quote! { ::core::option::Option<Self> },
            body: None,
        });
    }

    /// `is_zero`, which runtime code compares with instead of needing
    /// `PartialEq` on the primitive.
    fn is_zero() -> Self {
        return Self {
            name: format_ident!("is_zero"),
            receiver: Some(quote! { self }),
            params: Vec::new(),
            ret: quote! { bool },
            body: Some(quote! { return self == 0; }),
        };
    }

    /// `bit_and`, `bit_or`, `bit_xor`, and `bit_not`: the bitwise
    /// operators of `OPS` as methods, for runtime code (`FlagSet`) generic
    /// over the raw type, where `const` operator traits are unstable.
    fn bitwise(op: Op) -> Option<Self> {
        let spec = op.spec();
        let binary = match (spec.kind, op) {
            (OpKind::Bitwise, _) => true,
            (OpKind::Unary, Op::Not) => false,
            (OpKind::Arith | OpKind::Shift | OpKind::Unary, _) => return None,
        };
        let token = spec.token();
        let name =
            format_ident!("bit_{}", spec.method.trim_start_matches("bit"));
        let (params, body) = match binary {
            true => (
                vec![(format_ident!("rhs"), quote! { Self })],
                quote! { return self #token rhs; },
            ),
            false => (Vec::new(), quote! { return #token self; }),
        };
        return Some(Self {
            name,
            receiver: Some(quote! { self }),
            params,
            ret: quote! { Self },
            body: Some(body),
        });
    }

    /// `from_hex_bits`: the bits of hexadecimal digits, as the unsigned
    /// type of the width reads them (`bitflag` text).
    fn from_hex_bits() -> Self {
        return Self {
            name: format_ident!("from_hex_bits"),
            receiver: None,
            params: vec![(format_ident!("text"), quote! { &str })],
            ret: quote! { ::core::option::Option<Self> },
            body: Some(quote! {
                return match <Self as Int>::Unsigned::from_str_radix(text, 16) {
                    ::core::result::Result::Ok(it) => {
                        ::core::option::Option::Some(it as Self)
                    }
                    ::core::result::Result::Err(_) => ::core::option::Option::None,
                };
            }),
        };
    }

    /// `unsigned_bits`: the bits as the unsigned type of the width, widened
    /// to `u128`, which `bitflag` text writes in hexadecimal.
    fn unsigned_bits() -> Self {
        return Self {
            name: format_ident!("unsigned_bits"),
            receiver: Some(quote! { self }),
            params: Vec::new(),
            ret: quote! { u128 },
            body: Some(quote! {
                #[allow(
                    clippy::unnecessary_cast,
                    reason = "`u128` is its own unsigned type"
                )]
                let bits = self as <Self as Int>::Unsigned as u128;
                return bits;
            }),
        };
    }

    fn signature(&self) -> TokenStream {
        let name = &self.name;
        let receiver = self.receiver.iter();
        let params = self.params.iter().map(|(name, ty)| quote! { #name: #ty });
        let ret = &self.ret;
        return quote! {
            fn #name(#(#receiver,)* #(#params),*) -> #ret
        };
    }

    /// The impl for `prim`: the primitive's function of the same name. A
    /// method is called on a reference to `self`, so that method lookup
    /// finds the primitive's own function before this trait's, whether it
    /// takes `self` or `&self` (the ASCII queries, `total_cmp`). `math`:
    /// the free function of `::core::fNN::math` instead.
    fn forward(
        &self,
        prim: Num,
        math: bool,
    ) -> TokenStream {
        let signature = self.signature();
        let prim = format_ident!("{}", prim.name());
        let name = &self.name;
        let args = self.params.iter().map(|(name, _)| name);
        let call = match (self.receiver.is_some(), math) {
            (true, true) => {
                quote! { ::core::#prim::math::#name(self, #(#args),*) }
            }
            (true, false) => quote! { (&self).#name(#(#args),*) },
            (false, _) => quote! { <#prim>::#name(#(#args),*) },
        };
        let body = match &self.body {
            Some(body) => body.clone(),
            None => quote! { return #call; },
        };
        return quote! {
            #[inline(always)]
            #signature {
                #body
            }
        };
    }
}

/// `trait.extras`' methods.
fn extra_methods(extras: Extras) -> Vec<Method> {
    return match extras {
        Extras::Int => OPS
            .iter()
            .filter_map(|it| Method::checked_operator(it.op))
            .chain([Method::is_zero()])
            .chain(OPS.iter().filter_map(|it| Method::bitwise(it.op)))
            .chain([
                Method::from_hex_bits(),
                Method::unsigned_bits(),
            ])
            .collect(),
        Extras::None | Extras::Float => Vec::new(),
    };
}

/// A constant of the primitive layer.
struct Const {
    name: proc_macro2::Ident,
    ty: TokenStream,
    /// Its value for every primitive; `None`: the primitive's own constant
    /// of the same name.
    literal: Option<TokenStream>,
}

impl Const {
    fn own(
        name: &str,
        ty: TokenStream,
    ) -> Self {
        return Self {
            name: format_ident!("{name}"),
            ty,
            literal: None,
        };
    }

    fn declaration(&self) -> TokenStream {
        let Self { name, ty, .. } = self;
        return quote! { const #name: #ty; };
    }

    fn definition(
        &self,
        prim: Num,
    ) -> TokenStream {
        let Self { name, ty, .. } = self;
        let prim = format_ident!("{}", prim.name());
        let value = match &self.literal {
            Some(literal) => literal.clone(),
            None => quote! { <#prim>::#name },
        };
        return quote! { const #name: #ty = #value; };
    }
}

/// `trait.extras`' constants.
fn extra_consts(extras: Extras) -> Vec<Const> {
    let literal = |name: &str, value: TokenStream| {
        return Const {
            literal: Some(value),
            ..Const::own(name, quote! { Self })
        };
    };
    return match extras {
        Extras::None => Vec::new(),
        Extras::Int => vec![
            Const::own("BITS", quote! { u32 }),
            Const::own("MIN", quote! { Self }),
            Const::own("MAX", quote! { Self }),
            literal("ZERO", quote! { 0 }),
            literal("ONE", quote! { 1 }),
        ],
        Extras::Float => CORE_FLOAT_CONSTS
            .iter()
            .map(|(name, ty)| {
                let ty = format_ident!("{ty}");
                return Const::own(name, quote! { #ty });
            })
            .collect(),
    };
}

/// One trait and its impls.
fn prim_trait(
    it: &RowTrait,
    variant: Variant,
) -> TokenStream {
    let name = format_ident!("{}", it.name);
    let doc = doc(it.doc);
    let konst = match it.konst {
        true => variant.konst(),
        false => TokenStream::new(),
    };
    let std = it
        .needs_std(variant.nightly())
        .then(|| quote! { #[cfg(feature = "std")] });
    let math = it.provider == Provider::Math && variant.nightly();
    let supertrait = match it.supertrait {
        Some(supertrait) => {
            let supertrait = format_ident!("{supertrait}");
            match it.konst {
                true => variant.bound(quote! { #supertrait }),
                false => quote! { #supertrait },
            }
        }
        None => quote! { ::core::marker::Copy },
    };
    let assocs = it.assoc_types(variant);
    let assoc_decls = assocs.iter().map(|it| {
        let ident = it.ident();
        return quote! { type #ident; };
    });
    let methods = it
        .rows(variant.nightly())
        .map(Method::of_row)
        .chain(extra_methods(it.extras))
        .collect::<Vec<_>>();
    let consts = extra_consts(it.extras);
    let const_decls = consts.iter().map(Const::declaration);
    let decls = methods.iter().map(|it| {
        let signature = it.signature();
        return quote! { #signature; };
    });
    let impls = it.prims.items().into_iter().map(|prim| {
        let ty = format_ident!("{}", prim.name());
        let assoc_values = assocs.iter().map(|it| {
            let ident = it.ident();
            let value = it.value(prim);
            return quote! { type #ident = #value; };
        });
        let consts = consts.iter().map(|it| it.definition(prim));
        let forwards = methods.iter().map(|it| it.forward(prim, math));
        return quote! {
            #std
            #konst impl #name for #ty {
                #(#assoc_values)*
                #(#consts)*
                #(#forwards)*
            }
        };
    });
    return quote! {
        #doc
        #std
        pub #konst trait #name: #supertrait {
            #(#assoc_decls)*
            #(#const_decls)*
            #(#decls)*
        }

        #(#impls)*
    };
}

/// `TryIntoPrim`: every primitive as every other, `Ok` only where the value
/// survives exactly, with the integral wrappers' bodies.
fn try_into_prim(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let method = |target: Num| {
        let name = format_ident!("try_into_{}", target.name());
        let target = format_ident!("{}", target.name());
        return quote! {
            fn #name(self) -> ::core::result::Result<#target, ()>
        };
    };
    let decls = Num::items().map(|target| {
        let signature = method(target);
        return quote! { #signature; };
    });
    let impls = Num::items().map(|source| {
        let ty = format_ident!("{}", source.name());
        let forwards = Num::items().flat_map(|target| {
            let signature = method(target);
            let lossless = |width| source.can_safe_cast_to(target, width);
            let exact = pointer_width_cfg(lossless).map(|cfg| {
                let target = format_ident!("{}", target.name());
                (
                    cfg,
                    quote! { return ::core::result::Result::Ok(r as #target); },
                )
            });
            let lossy = pointer_width_cfg(|width| !lossless(width))
                .map(|cfg| cast::lossy_bodies(source, target, cfg, lossless))
                .unwrap_or_default();
            return exact.into_iter().chain(lossy).map(move |(cfg, body)| {
                return quote! {
                    #cfg
                    #[inline(always)]
                    #[allow(clippy::unnecessary_cast)]
                    #signature {
                        let r = self;
                        #body
                    }
                };
            });
        });
        return quote! {
            #konst impl TryIntoPrim for #ty {
                #(#forwards)*
            }
        };
    });
    let doc = doc("A primitive as every other: `Ok` only where the value \
        converts exactly, as the wrappers' `try_into_*` do.");
    return quote! {
        #doc
        #[allow(
            clippy::result_unit_err,
            reason = "the wrappers' `try_into_*` reject with `()` as well"
        )]
        pub #konst trait TryIntoPrim: ::core::marker::Copy {
            #(#decls)*
        }

        #(#impls)*
    };
}

/// `zz_gen_num_stable.rs` or `zz_gen_num_nightly.rs`: the primitive layer.
pub(crate) fn num(variant: Variant) -> TokenStream {
    let traits = ROW_TRAITS.iter().map(|it| prim_trait(it, variant));
    let try_into = try_into_prim(variant);
    let nightly_only = match variant {
        Variant::Stable => TokenStream::new(),
        Variant::Nightly => quote! {
            #![allow(
                clippy::incompatible_msrv,
                reason = "this module needs nightly, whose functions it calls"
            )]
        },
    };
    return quote! {
        #![doc = #HEADER]
        #![allow(
            clippy::needless_borrow,
            reason = "`(&self).name(..)` finds the primitive's own function, \
                whether it takes `self` or `&self`; `self.name(..)` would find \
                this layer's method before an inherent `&self` one"
        )]
        #nightly_only

        #(#traits)*

        #try_into
    };
}
