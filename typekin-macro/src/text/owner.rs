//! What a text holds its validated value in (ADR 0031): a `String`, a
//! `Box<str>`, an `Arc<str>`, or a `&'static str`, decided once from the
//! field type. Every capability that differs between them is a field of its
//! row or a method here; the emitters ask the owner, never the field type.

use proc_macro2::TokenStream;
use syn::Type;

use crate::text::methods::TextGroup;
use crate::zmachinery::facet::base::Facet;
use crate::zmachinery::zz_lib::Konsts;
use crate::zmachinery::zz_quote::quote;

/// What a text holds its value in.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum TextOwner {
    String,
    BoxStr,
    ArcStr,
    StaticStr,
}

/// How a `const fn` may take an owner by value, which may drop it.
#[derive(Clone, Copy, Eq, PartialEq)]
enum ConstMove {
    /// Never: its destructor is not `const`, even on nightly.
    Never,
    /// With nightly's `const_destruct`.
    Nightly,
    /// On stable: there is nothing to drop.
    Stable,
}

/// One owner's capabilities.
struct OwnerRow {
    owner: TextOwner,
    /// As written in a field, and in diagnostics.
    name: &'static str,
    /// A `String`, with its capacity and edits (`TextGroup::StringRead`,
    /// `TextGroup::Edit`), `map`, and `Add<&str>`.
    string: bool,
    /// Borrowed for `'static`: it cannot be built from a borrowed `&str`
    /// (`FromStr`, `try_from_str`, `From<&str>`, Serde's `Deserialize`),
    /// and it is `Copy`.
    borrowed: bool,
    /// Clones share one allocation, so another owner copies its text.
    shared: bool,
    /// A `const fn` can read it as `&str`.
    const_read: bool,
    const_move: ConstMove,
    /// The empty value is a constant: `EMPTY`, and a `Default` that
    /// `konst_default` can make `const`.
    const_empty: bool,
}

impl TextOwner {
    /// Every variant's row, in declaration order:
    /// `ROWS[i].owner as usize == i`.
    const ROWS: &'static [OwnerRow] = &[
        OwnerRow {
            owner: Self::String,
            name: "String",
            string: true,
            borrowed: false,
            shared: false,
            const_read: true,
            const_move: ConstMove::Nightly,
            const_empty: true,
        },
        OwnerRow {
            owner: Self::BoxStr,
            name: "Box<str>",
            string: false,
            borrowed: false,
            shared: false,
            const_read: true,
            const_move: ConstMove::Never,
            const_empty: false,
        },
        OwnerRow {
            owner: Self::ArcStr,
            name: "Arc<str>",
            string: false,
            borrowed: false,
            shared: true,
            const_read: false,
            const_move: ConstMove::Never,
            const_empty: false,
        },
        OwnerRow {
            owner: Self::StaticStr,
            name: "&'static str",
            string: false,
            borrowed: true,
            shared: false,
            const_read: true,
            const_move: ConstMove::Stable,
            const_empty: true,
        },
    ];

    fn row(self) -> &'static OwnerRow {
        return &Self::ROWS[self as usize];
    }

    /// Every owner, in table order.
    pub(crate) fn all() -> impl Iterator<Item = Self> {
        return Self::ROWS.iter().map(|it| it.owner);
    }

    /// The owner a field type names, unqualified as written: `String`,
    /// `Box<str>`, `Arc<str>`, or `&'static str`.
    pub(crate) fn of(ty: &Type) -> Option<Self> {
        return match crate::zmachinery::zz_lib::peeled(ty) {
            Type::Reference(reference)
                if reference.mutability.is_none()
                    && reference
                        .lifetime
                        .as_ref()
                        .is_some_and(|it| it.ident == "static")
                    && is_str(&reference.elem) =>
            {
                Some(Self::StaticStr)
            }
            Type::Path(path) if path.qself.is_none() => {
                let [segment] =
                    path.path.segments.iter().collect::<Vec<_>>()[..]
                else {
                    return None;
                };
                if path.path.leading_colon.is_some() {
                    return None;
                }
                match &segment.arguments {
                    syn::PathArguments::None if segment.ident == "String" => {
                        Some(Self::String)
                    }
                    syn::PathArguments::AngleBracketed(arguments)
                        if arguments.args.len() == 1
                            && matches!(
                                &arguments.args[0],
                                syn::GenericArgument::Type(it) if is_str(it)
                            ) =>
                    {
                        if segment.ident == "Box" {
                            Some(Self::BoxStr)
                        }
                        else if segment.ident == "Arc" {
                            Some(Self::ArcStr)
                        }
                        else {
                            None
                        }
                    }
                    _ => None,
                }
            }
            _ => None,
        };
    }

    /// The owner as written in a field: `Box<str>`.
    pub(crate) fn name(self) -> &'static str {
        return self.row().name;
    }

    /// The typed storage tag in a `TextDomain`, also used in patterns.
    pub(crate) fn tag(
        self,
        facet: Option<&Facet>,
    ) -> TokenStream {
        let owner = Facet::proof(facet, "TextOwner");
        return match self {
            Self::String => quote! { #owner::String },
            Self::BoxStr => quote! { #owner::BoxStr },
            Self::ArcStr => quote! { #owner::ArcStr },
            Self::StaticStr => quote! { #owner::StaticStr },
        };
    }

    /// Whether it is a `String`, with what only a `String` has: `capacity`,
    /// `into_bytes`, the checked edits, `map`, and `Add<&str>`.
    pub(crate) fn is_string(self) -> bool {
        return self.row().string;
    }

    /// Whether a text of this owner has `group`'s methods.
    pub(crate) fn has(
        self,
        group: TextGroup,
    ) -> bool {
        return self.row().string || !group.string_only();
    }

    /// Whether it can be built from a borrowed `&str`: `FromStr`,
    /// `try_from_str`, `From<&str>`, and Serde's `Deserialize`.
    pub(crate) fn builds_from_str(self) -> bool {
        return !self.row().borrowed;
    }

    /// Whether the wrapper is `Copy` beside `Clone`.
    pub(crate) fn is_copy(self) -> bool {
        return self.row().borrowed;
    }

    /// Whether the empty text is a constant (`EMPTY`).
    pub(crate) fn const_empty(self) -> bool {
        return self.row().const_empty;
    }

    /// The constness groups that decide whether `try_make` is `const`, most
    /// specific first: `konst_try_make`, on under `konst = stable`, where a
    /// `const fn` can drop the owner on stable, else `konst_text`.
    pub(crate) fn ingress_konsts(self) -> &'static [Konsts] {
        return match self.row().const_move {
            ConstMove::Stable => &[
                Konsts::TryMake,
                Konsts::Text,
            ],
            ConstMove::Nightly | ConstMove::Never => &[Konsts::Text],
        };
    }

    /// Whether the functions `konst` makes `const` can be `const` for this
    /// owner: reads need a `const` read, what takes the owner by value a
    /// `const` destructor, `konst_try_make` one on stable. Moving it in
    /// (`From<Raw>`) always can.
    pub(crate) fn allows(
        self,
        konst: Konsts,
    ) -> bool {
        let row = self.row();
        return match konst {
            Konsts::TextAccess => row.const_read,
            Konsts::TryMake if row.const_move == ConstMove::Nightly => false,
            Konsts::TryMake
            | Konsts::Text
            | Konsts::Friendship
            | Konsts::Default
            | Konsts::Facet => row.const_move != ConstMove::Never,
            _ => true,
        };
    }

    /// The owner's type, `String`, `Box` and `Arc` by their `std` or
    /// `alloc` path.
    pub(crate) fn raw(
        self,
        std: bool,
    ) -> TokenStream {
        return match self {
            Self::String => alloc_path(std, quote! { string::String }),
            Self::BoxStr => {
                alloc_path(std, quote! { boxed::Box<::core::primitive::str> })
            }
            Self::ArcStr => {
                alloc_path(std, quote! { sync::Arc<::core::primitive::str> })
            }
            Self::StaticStr => quote! { &'static ::core::primitive::str },
        };
    }

    /// `value`, a place of this owner, as `&str`: `const` where
    /// `const_read` says so.
    pub(crate) fn as_str(
        self,
        value: &TokenStream,
    ) -> TokenStream {
        return match self {
            Self::String => quote! { #value.as_str() },
            Self::BoxStr | Self::ArcStr => quote! { &*#value },
            Self::StaticStr => quote! { #value },
        };
    }

    /// This owner of `text`, a `&str`, copied; `None` for a borrowed owner.
    pub(crate) fn copy_of(
        self,
        std: bool,
        text: &TokenStream,
    ) -> Option<TokenStream> {
        let raw = self.raw(std);
        return self.builds_from_str().then(|| {
            return quote! { <#raw as ::core::convert::From<&::core::primitive::str>>::from(#text) };
        });
    }

    /// This owner of `value`, a `String`; `None` for a borrowed owner.
    pub(crate) fn of_string(
        self,
        std: bool,
        value: &TokenStream,
    ) -> Option<TokenStream> {
        return Self::String.converted_to(self, std, value);
    }

    /// The empty text.
    pub(crate) fn empty(
        self,
        std: bool,
    ) -> TokenStream {
        return match self {
            Self::String => {
                let string = self.raw(std);
                quote! { #string::new() }
            }
            Self::StaticStr => quote! { "" },
            Self::BoxStr | Self::ArcStr => self
                .copy_of(std, &quote! { "" })
                .expect("an owned text is built from a `&str`"),
        };
    }

    /// Whether a value of this owner converts to `target`'s: every owner
    /// to itself and to an owner built from a `&str`.
    pub(crate) fn converts_to(
        self,
        target: Self,
    ) -> bool {
        return self == target || target.builds_from_str();
    }

    /// `value`, of this owner, as `target`'s: moved for the same owner,
    /// else by `From` (a shared owner's text copied through `&str`); `None`
    /// where `target` borrows for `'static` and this owner does not.
    pub(crate) fn converted_to(
        self,
        target: Self,
        std: bool,
        value: &TokenStream,
    ) -> Option<TokenStream> {
        if self == target {
            return Some(value.clone());
        }
        if !self.converts_to(target) {
            return None;
        }
        if self.row().borrowed || self.row().shared {
            return target.copy_of(std, &self.as_str(value));
        }
        let (source, raw) = (self.raw(std), target.raw(std));
        return Some(quote! {
            <#raw as ::core::convert::From<#source>>::from(#value)
        });
    }
}

// Every row of `ROWS` is at its variant's index.
const _: () = {
    let rows = TextOwner::ROWS;
    let mut index = 0;
    while index < rows.len() {
        assert!(rows[index].owner as usize == index);
        index += 1;
    }
};

/// Whether `ty` is the unqualified `str`.
fn is_str(ty: &Type) -> bool {
    return matches!(crate::zmachinery::zz_lib::peeled(ty), Type::Path(path) if path.qself.is_none() && path.path.is_ident("str"));
}

/// `::std::#path`, or `::alloc::#path` without `std`.
pub(crate) fn alloc_path(
    std: bool,
    path: TokenStream,
) -> TokenStream {
    return match std {
        true => quote! { ::std::#path },
        false => quote! { ::alloc::#path },
    };
}
