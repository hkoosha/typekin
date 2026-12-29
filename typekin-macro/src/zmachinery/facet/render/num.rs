//! Writes the module `typekin::facet::num`: traits for primitives.
//!
//! The facet crate has methods for all of your types, so it doesn't know the
//! primitive. With the trait `Int`, it can still call `raw.count_ones()`. There
//! is one method for each row in the tables of `forward.rs`, and a few more.
//!
//! It also writes the trait `TryIntoPrim` with `try_into_u8` and so on. Its
//! code is the same that types without the facet crate get (`numeric::cast`).

use proc_macro2::TokenStream;
use quote::format_ident;
use testable::testable;

use crate::typ::numeric::cast;
use crate::zmachinery::facet::render::traits::{
    HEADER,
    Variant,
    doc,
};
use crate::zmachinery::facet::rows::{
    Extras,
    Provider,
    ROW_TRAITS,
    RowTrait,
};
use crate::zmachinery::forward::{
    Arg,
    CoreFwd,
    Plain,
    Ret,
};
use crate::zmachinery::lib::Named as _;
use crate::zmachinery::quote::quote;
use crate::zmachinery::values::{
    Num,
    OPS,
    Op,
    OpKind,
    OpSpec,
    pointer_width_cfg,
};

impl RowTrait {
    /// The associated types that this trait needs, without those of the traits
    /// above it.
    pub(crate) fn assoc_types(&self) -> Vec<Assoc> {
        let mut used = Vec::new();
        for row in self.rows() {
            for assoc in row_assocs(row) {
                if !used.contains(&assoc) {
                    used.push(assoc);
                }
            }
        }
        let mut above = self.supertrait();
        while let Some(it) = above {
            used.retain(|assoc| !it.assoc_types().contains(assoc));
            above = it.supertrait();
        }
        used.sort_by_key(|it| *it as u8);
        return used;
    }

    /// The trait that declares this associated type. It can be one above this
    /// trait.
    #[testable]
    fn assoc_owner(
        &'static self,
        assoc: Assoc,
    ) -> &'static str {
        let mut it = Some(self);
        while let Some(trait_) = it {
            if trait_.assoc_types().contains(&assoc) {
                return trait_.name;
            }
            it = trait_.supertrait();
        }
        unreachable!("an associated type a row names is declared")
    }
}

/// A type that is different for each primitive. In the trait, it is an
/// associated type.
#[derive(Clone, Copy, Eq, PartialEq)]
#[testable]
enum Assoc {
    /// The unsigned type of the same size. For a float, that is the type of its
    /// bits.
    Unsigned,
    /// The signed type of the same size.
    Signed,
    /// `[u8; N]`, with the size of the primitive.
    Bytes,
}

impl Assoc {
    /// The associated type for this type. `None` if it is the same for all
    /// primitives.
    #[testable]
    fn of(plain: Plain) -> Option<Self> {
        return match plain {
            Plain::Unsigned => Some(Self::Unsigned),
            Plain::Signed => Some(Self::Signed),
            Plain::Bytes => Some(Self::Bytes),
            _ => None,
        };
    }

    /// Its name.
    #[testable]
    fn ident(self) -> proc_macro2::Ident {
        let name = match self {
            Self::Unsigned => "Unsigned",
            Self::Signed => "Signed",
            Self::Bytes => "Bytes",
        };
        return format_ident!("{name}");
    }

    /// The type that it stands for.
    fn plain(self) -> Plain {
        return match self {
            Self::Unsigned => Plain::Unsigned,
            Self::Signed => Plain::Signed,
            Self::Bytes => Plain::Bytes,
        };
    }
}

/// The associated types that a method needs.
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

/// A type as the trait writes it: `u32`, or `Self::Unsigned`.
#[testable]
fn plain(it: Plain) -> TokenStream {
    if let Some(fixed) = it.fixed() {
        return fixed;
    }
    let assoc = Assoc::of(it).expect("a type that follows the primitive");
    let ident = assoc.ident();
    return quote! { Self::#ident };
}

/// A method of a trait.
struct Method {
    name: proc_macro2::Ident,
    receiver: Option<TokenStream>,
    params: Vec<(proc_macro2::Ident, TokenStream)>,
    ret: TokenStream,
    /// Its code. `None` if it calls the method of the primitive with the same
    /// name.
    body: Option<TokenStream>,
}

impl Method {
    /// A method from the tables.
    fn of_row(row: &CoreFwd) -> Self {
        return Self {
            name: format_ident!("{}", row.name.name()),
            receiver: row.recv.receiver(),
            params: row.params(plain),
            ret: row.ret.output(plain),
            body: None,
        };
    }

    /// A method such as `checked_add`. `None` if the primitive has none, as for
    /// `&`.
    fn checked_operator(op: Op) -> Option<Self> {
        let spec = op.spec();
        let params = match spec.kind {
            OpKind::Arith => vec![(format_ident!("__rhs"), quote! { Self })],
            OpKind::Shift => vec![
                (format_ident!("__rhs"), quote! { ::core::primitive::u32 }),
            ],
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

    /// Whether the number is 0. The code of the facet crate can't write `== 0`,
    /// because it doesn't know the primitive.
    fn is_zero() -> Self {
        return Self {
            name: format_ident!("is_zero"),
            receiver: Some(quote! { self }),
            params: Vec::new(),
            ret: quote! { ::core::primitive::bool },
            body: Some(quote! { return self == 0; }),
        };
    }

    /// A method such as `bit_and`. The code of the facet crate can't write `&`,
    /// because it doesn't know the primitive.
    fn bitwise(op: Op) -> Option<Self> {
        let spec = op.spec();
        let binary = match (spec.kind, op) {
            (OpKind::Bitwise, _) => true,
            (OpKind::Unary, Op::Not) => false,
            (OpKind::Arith | OpKind::Shift | OpKind::Unary, _) => return None,
        };
        let token = spec.token();
        let name = bit_method(spec);
        let (params, body) = match binary {
            true => (
                vec![(format_ident!("__rhs"), quote! { Self })],
                quote! { return self #token __rhs; },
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

    /// Reads a hexadecimal number, for bitflags as text. An `i8` can be
    /// negative, so the bits are read as a `u8`.
    fn from_hex_bits() -> Self {
        return Self {
            name: format_ident!("from_hex_bits"),
            receiver: None,
            params: vec![
                (format_ident!("__text"), quote! { &::core::primitive::str }),
            ],
            ret: quote! { ::core::option::Option<Self> },
            body: Some(quote! {
                return match <Self as Int>::Unsigned::from_str_radix(__text, 16) {
                    ::core::result::Result::Ok(__it) => {
                        ::core::option::Option::Some(__it as Self)
                    }
                    ::core::result::Result::Err(_) => ::core::option::Option::None,
                };
            }),
        };
    }

    /// The bits as a `u128`, for writing them as a hexadecimal number.
    fn unsigned_bits() -> Self {
        return Self {
            name: format_ident!("unsigned_bits"),
            receiver: Some(quote! { self }),
            params: Vec::new(),
            ret: quote! { ::core::primitive::u128 },
            body: Some(quote! {
                #[allow(
                    clippy::unnecessary_cast,
                    reason = "`u128` is its own unsigned type"
                )]
                let __bits = self as <Self as Int>::Unsigned as ::core::primitive::u128;
                return __bits;
            }),
        };
    }

    /// The method without its code.
    fn signature(&self) -> TokenStream {
        let name = &self.name;
        let receiver = self.receiver.iter();
        let params = self.params.iter().map(|(name, ty)| quote! { #name: #ty });
        let ret = &self.ret;
        return quote! {
            fn #name(#(#receiver,)* #(#params),*) -> #ret
        };
    }

    /// The method for this primitive. With `math`, it calls the function in
    /// `core::f64::math`.
    ///
    /// It writes `(&self).count_ones()` and not `self.count_ones()`. Rust then
    /// always finds the method of the primitive first, even if that one takes
    /// `&self`. Otherwise the method could call itself forever.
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

/// The name of the method for a bit operator: `bit_and` for `&`.
#[testable]
fn bit_method(spec: &OpSpec) -> proc_macro2::Ident {
    return format_ident!("bit_{}", spec.method.trim_start_matches("bit"));
}

/// The methods that are not in the tables.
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
        Extras::None => Vec::new(),
    };
}

/// A constant of a trait.
struct Const {
    name: proc_macro2::Ident,
    ty: TokenStream,
    /// Its value. `None` if the primitive has a constant with this name.
    literal: Option<TokenStream>,
}

impl Const {
    /// A constant that the primitive has too.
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

    /// The constant in the trait.
    fn declaration(&self) -> TokenStream {
        let Self { name, ty, .. } = self;
        return quote! { const #name: #ty; };
    }

    /// The constant in the impl for this primitive.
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

/// The constants of a trait.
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
            Const::own("BITS", quote! { ::core::primitive::u32 }),
            Const::own("MIN", quote! { Self }),
            Const::own("MAX", quote! { Self }),
            literal("ZERO", quote! { 0 }),
            literal("ONE", quote! { 1 }),
        ],
    };
}

/// A trait and its impls for all primitives.
fn prim_trait(
    it: &RowTrait,
    variant: Variant,
) -> TokenStream {
    let name = format_ident!("{}", it.name);
    let doc = doc(it.doc);
    let konst = variant.only_if(it.konst).konst();
    let std = it
        .needs_std(variant.nightly())
        .then(|| quote! { #[cfg(feature = "std")] });
    let math = it.provider == Provider::Math && variant.nightly();
    let supertrait = match it.supertrait {
        Some(supertrait) => {
            let supertrait = format_ident!("{supertrait}");
            variant.only_if(it.konst).bound(quote! { #supertrait })
        }
        None => quote! { ::core::marker::Copy },
    };
    let assocs = it.assoc_types();
    let assoc_decls = assocs.iter().map(|it| {
        let ident = it.ident();
        return quote! { type #ident; };
    });
    let methods = it
        .rows()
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
            let value = it.plain().concrete(prim);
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

/// The trait `TryIntoPrim`: converts every primitive to every other one, or
/// returns an error if that would change the value.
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
                    quote! { return ::core::result::Result::Ok(__r as #target); },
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
                        let __r = self;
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
        converts exactly, as the types' `try_into_*` do.");
    return quote! {
        #doc
        #[allow(
            clippy::result_unit_err,
            reason = "the types' `try_into_*` reject with `()` as well"
        )]
        pub #konst trait TryIntoPrim: ::core::marker::Copy {
            #(#decls)*
        }

        #(#impls)*
    };
}

/// The whole file `zz_gen_num_stable.rs` or `zz_gen_num_nightly.rs`.
#[testable]
fn num(variant: Variant) -> TokenStream {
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
