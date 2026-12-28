//! The string types that a text type can hold (ADR 0031): `String`, `Box<str>`,
//! `Arc<str>` or `&'static str`. The code calls this type the owner.
//!
//! They differ in what they can do. Only a `String` can be edited. A
//! `&'static str` can't be made from any `&str`, because that may not live long
//! enough. All these differences are in one table here, so the rest of the code
//! never has to look at the type itself.

use proc_macro2::TokenStream;
use syn::{
    GenericArgument,
    PathArguments,
    Type,
};

use crate::typ::text::methods::TextGroup;
use crate::zmachinery::facet::base::Facet;
use crate::zmachinery::lib::{
    Konst,
    Konsts,
    assert_in_order,
    peeled,
};
use crate::zmachinery::quote::quote;

/// One of the four string types.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum TextOwner {
    String,
    BoxStr,
    ArcStr,
    StaticStr,
}

/// What one of them can do.
struct OwnerRow {
    owner: TextOwner,
    /// The name, as you write it.
    name: &'static str,
    /// Whether it is a `String`. Only that can be edited.
    string: bool,
    /// Whether it is a `&'static str`. It can't be made from any `&str`, but it
    /// is `Copy`.
    borrowed: bool,
    /// Whether several values can share the same text, as with `Arc`. Then the
    /// text must be copied to turn it into another type.
    shared: bool,
    /// What `konst` must allow, so that a constant can read the text. `None` if
    /// that is never possible.
    const_read: Option<Konsts>,
    /// The same for taking the string out, or for dropping it.
    const_take: Option<Konsts>,
    /// Whether the empty text can be a constant.
    const_empty: bool,
}

impl TextOwner {
    /// The table, in the same order as the enum.
    const ROWS: &'static [OwnerRow] = &[
        OwnerRow {
            owner: Self::String,
            name: "String",
            string: true,
            borrowed: false,
            shared: false,
            const_read: Some(Konsts::TextAccess),
            const_take: Some(Konsts::Text),
            const_empty: true,
        },
        OwnerRow {
            owner: Self::BoxStr,
            name: "Box<str>",
            string: false,
            borrowed: false,
            shared: false,
            const_read: Some(Konsts::TextAccess),
            const_take: None,
            const_empty: false,
        },
        OwnerRow {
            owner: Self::ArcStr,
            name: "Arc<str>",
            string: false,
            borrowed: false,
            shared: true,
            const_read: None,
            const_take: None,
            const_empty: false,
        },
        OwnerRow {
            owner: Self::StaticStr,
            name: "&'static str",
            string: false,
            borrowed: true,
            shared: false,
            const_read: Some(Konsts::TextAccess),
            const_take: Some(Konsts::Value),
            const_empty: true,
        },
    ];

    /// The row of this type.
    fn row(self) -> &'static OwnerRow {
        return &Self::ROWS[self as usize];
    }

    /// All four.
    pub(crate) fn all() -> impl Iterator<Item = Self> {
        return Self::ROWS.iter().map(|it| it.owner);
    }

    /// The string type of a field. It must be written without a path, such as
    /// `Box<str>`. `None` if it is anything else.
    pub(crate) fn of(ty: &Type) -> Option<Self> {
        return match peeled(ty) {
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
                let path = &path.path;
                if path.is_ident("String") {
                    return Some(Self::String);
                }
                let segment = path.segments.first()?;
                if path.leading_colon.is_some()
                    || path.segments.len() != 1
                    || !holds_str(&segment.arguments)
                {
                    return None;
                }
                match segment.ident.to_string().as_str() {
                    "Box" => Some(Self::BoxStr),
                    "Arc" => Some(Self::ArcStr),
                    _ => None,
                }
            }
            _ => None,
        };
    }

    /// The name, as you write it.
    pub(crate) fn name(self) -> &'static str {
        return self.row().name;
    }

    /// The name in `typekin-proof`, as code.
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

    /// Whether it is a `String`.
    pub(crate) fn is_string(self) -> bool {
        return self.row().string;
    }

    /// Whether these methods exist for this type.
    pub(crate) fn has(
        self,
        group: TextGroup,
    ) -> bool {
        return self.row().string || !group.string_only();
    }

    /// Whether it can be made from any `&str`.
    pub(crate) fn builds_from_str(self) -> bool {
        return !self.row().borrowed;
    }

    /// Whether it is `Copy`.
    pub(crate) fn is_copy(self) -> bool {
        return self.row().borrowed;
    }

    /// Whether the empty text can be a constant.
    pub(crate) fn const_empty(self) -> bool {
        return self.row().const_empty;
    }

    /// Whether a constant can read the text.
    pub(crate) fn const_read(
        self,
        level: Konst,
    ) -> bool {
        return self.row().const_read.is_some_and(|it| level.enables(&[it]));
    }

    /// Whether a constant can take the string out, or drop it.
    pub(crate) fn const_take(
        self,
        level: Konst,
    ) -> bool {
        return self.row().const_take.is_some_and(|it| level.enables(&[it]));
    }

    /// Whether `try_make` can be used in a constant. If there is something to
    /// check, it has to read the text, and drop it if it is not valid.
    pub(crate) fn const_try_make(
        self,
        level: Konst,
        validates: bool,
    ) -> bool {
        return level.enables(&[Konsts::TryMake])
            && (!validates
                || (self.const_read(level) && self.const_take(level)));
    }

    /// The type as code, with its full path.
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

    /// The code that turns `value` into a `&str`.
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

    /// The code that copies a `&str` into this type. `None` for `&'static str`.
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

    /// The code that turns a `String` into this type. `None` for
    /// `&'static str`.
    pub(crate) fn of_string(
        self,
        std: bool,
        value: &TokenStream,
    ) -> Option<TokenStream> {
        return Self::String.converted_to(self, std, value);
    }

    /// The code of the empty text.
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

    /// Whether it can be turned into `target`.
    pub(crate) fn converts_to(
        self,
        target: Self,
    ) -> bool {
        return self == target || target.builds_from_str();
    }

    /// The code that does this. `None` if it is not possible.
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

assert_in_order!(TextOwner::ROWS, owner);

/// Whether these are the arguments `<str>`.
fn holds_str(arguments: &PathArguments) -> bool {
    let PathArguments::AngleBracketed(arguments) = arguments
    else {
        return false;
    };
    return arguments.args.len() == 1
        && matches!(&arguments.args[0], GenericArgument::Type(it) if is_str(it));
}

/// Whether the type is `str`, without a path.
fn is_str(ty: &Type) -> bool {
    return match peeled(ty) {
        Type::Path(path) => path.qself.is_none() && path.path.is_ident("str"),
        _ => false,
    };
}

/// The path of an item in `std` or in `alloc`.
pub(crate) fn alloc_path(
    std: bool,
    path: TokenStream,
) -> TokenStream {
    return match std {
        true => quote! { ::std::#path },
        false => quote! { ::alloc::#path },
    };
}
