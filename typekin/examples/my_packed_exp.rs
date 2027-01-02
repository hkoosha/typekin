// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
//! Packed records: a named-field struct becomes a transparent `u32` whose
//! fields are typed bit windows. rustc proves that every value of each field
//! type fits its window, so `make` and the `with_*` setters cannot fail. Here
//! every field type has the `unsafe` overlay and vouches for its values, so
//! release builds do not check the record again. They would if one field type
//! had no such overlay. Raw ingress (`try_make`) checks the fields and the
//! unclaimed bits.

#![cfg_attr(
    feature = "nightly",
    feature(
        const_clone,
        const_cmp,
        const_convert,
        const_destruct,
        const_ops,
        const_trait_impl,
        const_unsigned_bigint_helpers,
        derive_const
    )
)]

#[doc(hidden)]
mod __page_id {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `1..`, storage = `#[repr(u8)]` enum"]
    pub struct PageId(PageIdStorage);

    #[doc(hidden)]
    pub struct PageIdItems;

    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[repr(u8)]
    enum PageIdStorage {
        V1 = 1,
        V2 = 2,
        V3 = 3,
        V4 = 4,
        V5 = 5,
        V6 = 6,
        V7 = 7,
        V8 = 8,
        V9 = 9,
        V10 = 10,
        V11 = 11,
        V12 = 12,
        V13 = 13,
        V14 = 14,
        V15 = 15,
        V16 = 16,
        V17 = 17,
        V18 = 18,
        V19 = 19,
        V20 = 20,
        V21 = 21,
        V22 = 22,
        V23 = 23,
        V24 = 24,
        V25 = 25,
        V26 = 26,
        V27 = 27,
        V28 = 28,
        V29 = 29,
        V30 = 30,
        V31 = 31,
        V32 = 32,
        V33 = 33,
        V34 = 34,
        V35 = 35,
        V36 = 36,
        V37 = 37,
        V38 = 38,
        V39 = 39,
        V40 = 40,
        V41 = 41,
        V42 = 42,
        V43 = 43,
        V44 = 44,
        V45 = 45,
        V46 = 46,
        V47 = 47,
        V48 = 48,
        V49 = 49,
        V50 = 50,
        V51 = 51,
        V52 = 52,
        V53 = 53,
        V54 = 54,
        V55 = 55,
        V56 = 56,
        V57 = 57,
        V58 = 58,
        V59 = 59,
        V60 = 60,
        V61 = 61,
        V62 = 62,
        V63 = 63,
        V64 = 64,
        V65 = 65,
        V66 = 66,
        V67 = 67,
        V68 = 68,
        V69 = 69,
        V70 = 70,
        V71 = 71,
        V72 = 72,
        V73 = 73,
        V74 = 74,
        V75 = 75,
        V76 = 76,
        V77 = 77,
        V78 = 78,
        V79 = 79,
        V80 = 80,
        V81 = 81,
        V82 = 82,
        V83 = 83,
        V84 = 84,
        V85 = 85,
        V86 = 86,
        V87 = 87,
        V88 = 88,
        V89 = 89,
        V90 = 90,
        V91 = 91,
        V92 = 92,
        V93 = 93,
        V94 = 94,
        V95 = 95,
        V96 = 96,
        V97 = 97,
        V98 = 98,
        V99 = 99,
        V100 = 100,
        V101 = 101,
        V102 = 102,
        V103 = 103,
        V104 = 104,
        V105 = 105,
        V106 = 106,
        V107 = 107,
        V108 = 108,
        V109 = 109,
        V110 = 110,
        V111 = 111,
        V112 = 112,
        V113 = 113,
        V114 = 114,
        V115 = 115,
        V116 = 116,
        V117 = 117,
        V118 = 118,
        V119 = 119,
        V120 = 120,
        V121 = 121,
        V122 = 122,
        V123 = 123,
        V124 = 124,
        V125 = 125,
        V126 = 126,
        V127 = 127,
        V128 = 128,
        V129 = 129,
        V130 = 130,
        V131 = 131,
        V132 = 132,
        V133 = 133,
        V134 = 134,
        V135 = 135,
        V136 = 136,
        V137 = 137,
        V138 = 138,
        V139 = 139,
        V140 = 140,
        V141 = 141,
        V142 = 142,
        V143 = 143,
        V144 = 144,
        V145 = 145,
        V146 = 146,
        V147 = 147,
        V148 = 148,
        V149 = 149,
        V150 = 150,
        V151 = 151,
        V152 = 152,
        V153 = 153,
        V154 = 154,
        V155 = 155,
        V156 = 156,
        V157 = 157,
        V158 = 158,
        V159 = 159,
        V160 = 160,
        V161 = 161,
        V162 = 162,
        V163 = 163,
        V164 = 164,
        V165 = 165,
        V166 = 166,
        V167 = 167,
        V168 = 168,
        V169 = 169,
        V170 = 170,
        V171 = 171,
        V172 = 172,
        V173 = 173,
        V174 = 174,
        V175 = 175,
        V176 = 176,
        V177 = 177,
        V178 = 178,
        V179 = 179,
        V180 = 180,
        V181 = 181,
        V182 = 182,
        V183 = 183,
        V184 = 184,
        V185 = 185,
        V186 = 186,
        V187 = 187,
        V188 = 188,
        V189 = 189,
        V190 = 190,
        V191 = 191,
        V192 = 192,
        V193 = 193,
        V194 = 194,
        V195 = 195,
        V196 = 196,
        V197 = 197,
        V198 = 198,
        V199 = 199,
        V200 = 200,
        V201 = 201,
        V202 = 202,
        V203 = 203,
        V204 = 204,
        V205 = 205,
        V206 = 206,
        V207 = 207,
        V208 = 208,
        V209 = 209,
        V210 = 210,
        V211 = 211,
        V212 = 212,
        V213 = 213,
        V214 = 214,
        V215 = 215,
        V216 = 216,
        V217 = 217,
        V218 = 218,
        V219 = 219,
        V220 = 220,
        V221 = 221,
        V222 = 222,
        V223 = 223,
        V224 = 224,
        V225 = 225,
        V226 = 226,
        V227 = 227,
        V228 = 228,
        V229 = 229,
        V230 = 230,
        V231 = 231,
        V232 = 232,
        V233 = 233,
        V234 = 234,
        V235 = 235,
        V236 = 236,
        V237 = 237,
        V238 = 238,
        V239 = 239,
        V240 = 240,
        V241 = 241,
        V242 = 242,
        V243 = 243,
        V244 = 244,
        V245 = 245,
        V246 = 246,
        V247 = 247,
        V248 = 248,
        V249 = 249,
        V250 = 250,
        V251 = 251,
        V252 = 252,
        V253 = 253,
        V254 = 254,
        V255 = 255,
    }
    impl PageIdStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn store(raw: u8) -> Option<Self> {
            if (1 <= raw) & (raw <= 255) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
            }
            return None;
        }
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<PageId, u8>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for PageId {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u8)> for PageId {
            type Rights =
                typekin::facet::Rights<false, false, true, true, true>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
            + typekin::facet::ApplyMul<W, Token>
            + typekin::facet::ApplyDiv<W, Token>
            + typekin::facet::ApplyRem<W, Token>
        {
        }
        impl MathRhs<PageId> for PageId {}
        impl typekin::facet::MathSlots<PageId, Token> for PageId {
            type Add = typekin::facet::Override;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::Override;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl MathRhs<PageId> for u8 {}
        impl<T> typekin::facet::MathSlots<T, Token> for PageId
        where
            T: typekin::facet::Math<PageId, Token>,
        {
            type Add = typekin::facet::Override;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        trait BitRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyBitAnd<W, Token>
            + typekin::facet::ApplyBitOr<W, Token>
            + typekin::facet::ApplyBitXor<W, Token>
        {
        }
        impl BitRhs<PageId> for PageId {}
        impl typekin::facet::BitSlots<PageId, Token> for PageId {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::Override;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<PageId> for u8 {}
        impl<T> typekin::facet::BitSlots<T, Token> for PageId
        where
            T: typekin::facet::Bit<PageId, Token>,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::Override;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl PageId {
            pub const BITS: u32 = u8::BITS;
        }
        impl PageId {
            #[must_use]
            #[inline(always)]
            pub const fn count_ones(self) -> u32 {
                return Self::raw(self).count_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn count_zeros(self) -> u32 {
                return Self::raw(self).count_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_zeros(self) -> u32 {
                return Self::raw(self).leading_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_zeros(self) -> u32 {
                return Self::raw(self).trailing_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_ones(self) -> u32 {
                return Self::raw(self).leading_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_ones(self) -> u32 {
                return Self::raw(self).trailing_ones();
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return PageIdItems::proven(Self::raw(self).isqrt());
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_power_of_two(self) -> bool {
                return Self::raw(self).is_power_of_two();
            }
            #[must_use]
            #[inline(always)]
            pub const fn highest_one(self) -> Option<u32> {
                return Self::raw(self).highest_one();
            }
            #[must_use]
            #[inline(always)]
            pub const fn lowest_one(self) -> Option<u32> {
                return Self::raw(self).lowest_one();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog(
                self,
                base: Self,
            ) -> u32 {
                return Self::raw(self).ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog2(self) -> u32 {
                return Self::raw(self).ilog2();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog10(self) -> u32 {
                return Self::raw(self).ilog10();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog(
                self,
                base: Self,
            ) -> Option<u32> {
                return Self::raw(self).checked_ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog2(self) -> Option<u32> {
                return Self::raw(self).checked_ilog2();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog10(self) -> Option<u32> {
                return Self::raw(self).checked_ilog10();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_left(
                self,
                n: u32,
            ) -> Self {
                return PageIdItems::result_or_panic(
                    Self::raw(self).rotate_left(n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return PageIdItems::result_or_panic(
                    Self::raw(self).rotate_right(n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return PageIdItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return PageIdItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return PageIdItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return PageIdItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return PageIdItems::result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(rhs)) {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return PageIdItems::result_or_panic(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return PageIdItems::result_or_panic(
                    Self::raw(self).funnel_shl(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u8::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(right), n))
                } {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return PageIdItems::result_or_panic(
                    Self::raw(self).funnel_shr(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u8::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(right), n))
                } {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_be(self) -> Self {
                return PageIdItems::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return PageIdItems::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return PageIdItems::result_or_panic(u8::from_be(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return PageIdItems::result_or_panic(u8::from_le(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return PageIdItems::result_or_panic(u8::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return PageIdItems::result_or_panic(u8::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return PageIdItems::result_or_panic(u8::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u8 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return PageIdItems::result_or_panic(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return PageIdItems::result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_pow(
                self,
                exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(exp) {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return PageIdItems::proven(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => PageIdItems::make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn pow(
                self,
                exp: u32,
            ) -> Self {
                return PageIdItems::result_or_panic(Self::raw(self).pow(exp));
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i8 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_multiple_of(
                self,
                rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_power_of_two(self) -> Self {
                return PageIdItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_ceil(
                self,
                rhs: Self,
            ) -> Self {
                return PageIdItems::result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_ceil(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(rhs)))
                } {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_multiple_of(
                self,
                rhs: Self,
            ) -> Self {
                return PageIdItems::result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_multiple_of(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(rhs))
                {
                    Some(value) => PageIdItems::make(value),
                    None => None,
                };
            }
        }
        impl PageId {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> PageId
            where
                T: typekin::facet::Make<PageId, Token>,
            {
                return <T as typekin::facet::Make<PageId, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<PageId, u8>
            where
                T: typekin::facet::TryMake<PageId, Token, Rejection = u8>,
            {
                return <T as typekin::facet::TryMake<PageId, Token>>::try_make(
                    it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u8(self) -> u8 {
                return Self::raw(self) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u16(self) -> u16 {
                return Self::raw(self) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u32(self) -> u32 {
                return Self::raw(self) as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u64(self) -> u64 {
                return Self::raw(self) as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u128(self) -> u128 {
                return Self::raw(self) as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i16(self) -> i16 {
                return Self::raw(self) as i16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i32(self) -> i32 {
                return Self::raw(self) as i32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i64(self) -> i64 {
                return Self::raw(self) as i64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i128(self) -> i128 {
                return Self::raw(self) as i128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f32(self) -> f32 {
                return Self::raw(self) as f32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                return if t as u8 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u8) -> Self {
                let raw = if raw < 1 { 1 } else { raw };
                debug_assert!(
                    self::PageIdItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self({
                    let value: u8 = raw;
                    #[allow(unused_comparisons)]
                    let held = (1 <= value) & (value <= 255);
                    if cfg!(debug_assertions) && !held {
                        core::panic!("PageId: value outside the stored range")
                    }
                    unsafe { core::mem::transmute::<u8, PageIdStorage>(value) }
                });
            }
            #[doc = " Rounds half away from zero, then clamps to the type's domain. Returns `None` only for NaN."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_f64_clamped(value: f64) -> Option<Self> {
                if value.is_nan() {
                    return None;
                }
                let rounded = if value > -4503599627370496.0
                    && value < 4503599627370496.0
                {
                    let whole = value as i64 as f64;
                    let fraction = value - whole;
                    if fraction >= 0.5 {
                        whole + 1.0
                    }
                    else if fraction <= -0.5 {
                        whole - 1.0
                    }
                    else {
                        whole
                    }
                }
                else {
                    value
                };
                let raw = rounded as u8;
                let raw = if raw < 1 { 1 } else { raw };
                debug_assert!(
                    self::PageIdItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self({
                    let value: u8 = raw;
                    #[allow(unused_comparisons)]
                    let held = (1 <= value) & (value <= 255);
                    if cfg!(debug_assertions) && !held {
                        core::panic!("PageId: value outside the stored range")
                    }
                    unsafe { core::mem::transmute::<u8, PageIdStorage>(value) }
                }));
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if it >= 1 {
                    if let Some(value) = PageIdStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn __make_or_panic(value: u8) -> Self {
                return match Self::try_make(value) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!("PageId: value not in 1..")
                    }
                };
            }
        }
        impl PageIdItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return value >= 1;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u8) -> PageId {
                if it >= 1 {
                    if let Some(value) = PageIdStorage::store(it) {
                        return PageId(value);
                    }
                }
                core::panic!("PageId: value not in 1..")
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u8) -> PageId {
                debug_assert!(
                    self::PageIdItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return PageId({
                    let value: u8 = raw;
                    #[allow(unused_comparisons)]
                    let held = (1 <= value) & (value <= 255);
                    if cfg!(debug_assertions) && !held {
                        core::panic!("PageId: value outside the stored range")
                    }
                    unsafe { core::mem::transmute::<u8, PageIdStorage>(value) }
                });
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: u8) -> PageId {
                if value >= 1 {
                    if let Some(value) = PageIdStorage::store(value) {
                        return PageId(value);
                    }
                }
                core::panic!("PageId: operation result not in 1..")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make(value: u8) -> Option<PageId> {
                if value >= 1 {
                    if let Some(value) = PageIdStorage::store(value) {
                        return Some(PageId(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make_proven(value: u8) -> Option<PageId> {
                return Some(PageIdItems::proven(value));
            }
        }
        impl PageId {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl typekin::proof::IntKin for PageId {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u8::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(1, 255),
                    ]))
                    .with_table(
                        &const {
                            let mut table = [false; 256];
                            let mut index = 0;
                            while index < 256 {
                                let value: u8 = index as u8;
                                table[index] = PageIdItems::is_valid(value);
                                index += 1;
                            }
                            table
                        },
                    )
                    .with_extremes(
                        Self({
                            let value: u8 = 1;
                            #[allow(unused_comparisons)]
                            let held = (1 <= value) & (value <= 255);
                            if cfg!(debug_assertions) && !held {
                                core::panic!(
                                    "PageId: value outside the stored range"
                                )
                            }
                            unsafe {
                                core::mem::transmute::<u8, PageIdStorage>(value)
                            }
                        }),
                        Self({
                            let value: u8 = u8::MAX;
                            #[allow(unused_comparisons)]
                            let held = (1 <= value) & (value <= 255);
                            if cfg!(debug_assertions) && !held {
                                core::panic!(
                                    "PageId: value outside the stored range"
                                )
                            }
                            unsafe {
                                core::mem::transmute::<u8, PageIdStorage>(value)
                            }
                        }),
                    )
                    .with_domain_dsl("1..");
                unsafe { domain.vouched() }
            };
        }
        impl core::str::FromStr for PageId {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u8 as core::str::FromStr>::from_str(source) {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                if value >= 1 {
                    if let Some(value) = PageIdStorage::store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl From<PageId> for usize {
            #[inline(always)]
            fn from(value: PageId) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageId> for isize {
            #[inline(always)]
            fn from(value: PageId) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageId> for u8 {
            #[inline(always)]
            fn from(value: PageId) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageId> for u16 {
            #[inline(always)]
            fn from(value: PageId) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageId> for u32 {
            #[inline(always)]
            fn from(value: PageId) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageId> for u64 {
            #[inline(always)]
            fn from(value: PageId) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageId> for u128 {
            #[inline(always)]
            fn from(value: PageId) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageId> for i16 {
            #[inline(always)]
            fn from(value: PageId) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageId> for i32 {
            #[inline(always)]
            fn from(value: PageId) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageId> for i64 {
            #[inline(always)]
            fn from(value: PageId) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageId> for i128 {
            #[inline(always)]
            fn from(value: PageId) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageId> for f32 {
            #[inline(always)]
            fn from(value: PageId) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageId> for f64 {
            #[inline(always)]
            fn from(value: PageId) -> Self {
                return value.raw() as Self;
            }
        }
        impl TryFrom<PageId> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: PageId) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl core::fmt::Debug for PageId {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("PageId").field(&(self.0 as u8)).finish();
            }
        }
        impl core::hash::Hash for PageId {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u8), state);
            }
        }
        impl typekin::facet::AddRhs<PageId, Token> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: PageId,
            ) -> Self::Output {
                let lhs = PageId::raw(self);
                let rhs = PageId::raw(rhs);
                let value = lhs + rhs;
                let value = PageIdItems::or_panic(value);
                return value;
            }
            type Value = PageId;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                self,
                rhs: PageId,
            ) -> Option<Self::Value> {
                let lhs = PageId::raw(self);
                let rhs = PageId::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => PageIdItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::AddRhs<u8, Token> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = PageId::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<PageId, Token>>::conversion(
                        rhs,
                    );
                let value = lhs + rhs;
                let value = PageIdItems::or_panic(value);
                return value;
            }
            type Value = PageId;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = PageId::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<PageId, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_add(rhs) {
                    Some(value) => PageIdItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for PageId {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_add(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for PageId {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for PageId {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_sub(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for PageId {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl typekin::facet::MulRhs<PageId, Token> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: PageId,
            ) -> Self::Output {
                let lhs = PageId::raw(self);
                let rhs = PageId::raw(rhs);
                let value = lhs * rhs;
                let value = PageIdItems::or_panic(value);
                return value;
            }
            type Value = PageId;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                self,
                rhs: PageId,
            ) -> Option<Self::Value> {
                let lhs = PageId::raw(self);
                let rhs = PageId::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => PageIdItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for PageId {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_mul(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for PageId {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for PageId {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_div(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for PageId {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for PageId {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_rem(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for PageId {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for PageId {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for PageId {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl typekin::facet::BitOrRhs<PageId, Token> for PageId {
            type Output = PageId;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: PageId,
            ) -> Self::Output {
                let lhs = PageId::raw(self);
                let rhs = PageId::raw(rhs);
                let value = lhs | rhs;
                let value = PageIdItems::proven(value);
                return value;
            }
            type Value = PageId;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                self,
                rhs: PageId,
            ) -> Option<Self::Value> {
                let lhs = PageId::raw(self);
                let rhs = PageId::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => PageIdItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::BitOrRhs<u8, Token> for PageId {
            type Output = PageId;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = PageId::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<PageId, Token>>::conversion(
                        rhs,
                    );
                let value = lhs | rhs;
                let value = PageIdItems::proven(value);
                return value;
            }
            type Value = PageId;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = PageId::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<PageId, Token>>::conversion(
                        rhs,
                    );
                return match Some(lhs | rhs) {
                    Some(value) => PageIdItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for PageId {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for PageId {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for PageId {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for PageId {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for PageId {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shl(self, rhs);
            }
        }
        impl core::ops::ShlAssign<u32> for PageId {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for PageId {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shr(self, rhs);
            }
        }
        impl core::ops::ShrAssign<u32> for PageId {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for PageId {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for PageId {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for PageId {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for PageId {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for PageId {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerExp for PageId {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperExp for PageId {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for PageId
        where
            u8: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u8 as typekin::facet::Seal<PageId, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for PageId
        where
            u8: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl typekin::facet::Typekin for PageId {
            type Raw = u8;
            type Error = u8;
            type Conversions = typekin::facet::conversions::U8;
            const FAILURE_VALUE: &'static str = "PageId: value not in 1..";
            const FAILURE_RESULT: &'static str =
                "PageId: operation result not in 1..";
            const FAILURE_MAP: &'static str = "PageId: map result not in 1..";
            const FAILURE_OVERFLOW: &'static str =
                "PageId: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "PageId: division by zero";
            const FAILURE_SYNTAX: &'static str = "PageId: text not a u8";
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                if it >= 1 {
                    if let Some(value) = PageIdStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self.0 as u8;
            }
        }
        impl typekin::facet::CoreBits for PageId {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn isqrt(self) -> Self {
                return PageIdItems::proven(Self::raw(self).isqrt());
            }
        }
        impl typekin::facet::CoreMath for PageId {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return PageIdItems::proven(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => PageIdItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::TypekinCore for PageId {
            type Operations = typekin::facet::CoreOps<
                true,
                true,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
            >;
        }
        impl typekin::facet::Aspects for PageId {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for PageId {
            type Operations = typekin::facet::MathOps<
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
            >;
        }
    };
}
#[allow(unused_imports)]
pub use __page_id::PageId;

#[doc(hidden)]
mod __version {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `..64`, storage = `#[repr(u8)]` enum"]
    pub struct Version(VersionStorage);

    #[doc(hidden)]
    pub struct VersionItems;

    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[repr(u8)]
    enum VersionStorage {
        V0 = 0,
        V1 = 1,
        V2 = 2,
        V3 = 3,
        V4 = 4,
        V5 = 5,
        V6 = 6,
        V7 = 7,
        V8 = 8,
        V9 = 9,
        V10 = 10,
        V11 = 11,
        V12 = 12,
        V13 = 13,
        V14 = 14,
        V15 = 15,
        V16 = 16,
        V17 = 17,
        V18 = 18,
        V19 = 19,
        V20 = 20,
        V21 = 21,
        V22 = 22,
        V23 = 23,
        V24 = 24,
        V25 = 25,
        V26 = 26,
        V27 = 27,
        V28 = 28,
        V29 = 29,
        V30 = 30,
        V31 = 31,
        V32 = 32,
        V33 = 33,
        V34 = 34,
        V35 = 35,
        V36 = 36,
        V37 = 37,
        V38 = 38,
        V39 = 39,
        V40 = 40,
        V41 = 41,
        V42 = 42,
        V43 = 43,
        V44 = 44,
        V45 = 45,
        V46 = 46,
        V47 = 47,
        V48 = 48,
        V49 = 49,
        V50 = 50,
        V51 = 51,
        V52 = 52,
        V53 = 53,
        V54 = 54,
        V55 = 55,
        V56 = 56,
        V57 = 57,
        V58 = 58,
        V59 = 59,
        V60 = 60,
        V61 = 61,
        V62 = 62,
        V63 = 63,
    }
    impl VersionStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn store(raw: u8) -> Option<Self> {
            if (0 <= raw) & (raw <= 63) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
            }
            return None;
        }
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<Version, u8>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Version {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u8)> for Version {
            type Rights =
                typekin::facet::Rights<false, false, true, true, true>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
            + typekin::facet::ApplyMul<W, Token>
            + typekin::facet::ApplyDiv<W, Token>
            + typekin::facet::ApplyRem<W, Token>
        {
        }
        impl MathRhs<Version> for Version {}
        impl typekin::facet::MathSlots<Version, Token> for Version {
            type Add = typekin::facet::Override;
            type Sub = typekin::facet::Override;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::Override;
            type Rem = typekin::facet::Override;
        }
        impl MathRhs<Version> for u8 {}
        impl<T> typekin::facet::MathSlots<T, Token> for Version
        where
            T: typekin::facet::Math<Version, Token>,
        {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::Override;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::Override;
            type Rem = typekin::facet::Override;
        }
        trait BitRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyBitAnd<W, Token>
            + typekin::facet::ApplyBitOr<W, Token>
            + typekin::facet::ApplyBitXor<W, Token>
        {
        }
        impl BitRhs<Version> for Version {}
        impl BitRhs<Version> for u8 {}
        impl<T> typekin::facet::BitSlots<T, Token> for Version
        where
            T: typekin::facet::Bit<Version, Token>,
        {
            type BitAnd = typekin::facet::Override;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl Version {
            pub const BITS: u32 = u8::BITS;
        }
        impl Version {
            #[must_use]
            #[inline(always)]
            pub const fn count_ones(self) -> u32 {
                return Self::raw(self).count_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn count_zeros(self) -> u32 {
                return Self::raw(self).count_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_zeros(self) -> u32 {
                return Self::raw(self).leading_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_zeros(self) -> u32 {
                return Self::raw(self).trailing_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_ones(self) -> u32 {
                return Self::raw(self).leading_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_ones(self) -> u32 {
                return Self::raw(self).trailing_ones();
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return VersionItems::proven(Self::raw(self).isqrt());
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_power_of_two(self) -> bool {
                return Self::raw(self).is_power_of_two();
            }
            #[must_use]
            #[inline(always)]
            pub const fn highest_one(self) -> Option<u32> {
                return Self::raw(self).highest_one();
            }
            #[must_use]
            #[inline(always)]
            pub const fn lowest_one(self) -> Option<u32> {
                return Self::raw(self).lowest_one();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog(
                self,
                base: Self,
            ) -> u32 {
                return Self::raw(self).ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog2(self) -> u32 {
                return Self::raw(self).ilog2();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog10(self) -> u32 {
                return Self::raw(self).ilog10();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog(
                self,
                base: Self,
            ) -> Option<u32> {
                return Self::raw(self).checked_ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog2(self) -> Option<u32> {
                return Self::raw(self).checked_ilog2();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog10(self) -> Option<u32> {
                return Self::raw(self).checked_ilog10();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_left(
                self,
                n: u32,
            ) -> Self {
                return VersionItems::result_or_panic(
                    Self::raw(self).rotate_left(n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value) => VersionItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return VersionItems::result_or_panic(
                    Self::raw(self).rotate_right(n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value) => VersionItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return VersionItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => VersionItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return VersionItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => VersionItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return VersionItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => VersionItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return VersionItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => VersionItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return VersionItems::result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(rhs)) {
                    Some(value) => VersionItems::make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return VersionItems::proven(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return VersionItems::result_or_panic(
                    Self::raw(self).funnel_shl(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u8::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(right), n))
                } {
                    Some(value) => VersionItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return VersionItems::result_or_panic(
                    Self::raw(self).funnel_shr(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u8::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(right), n))
                } {
                    Some(value) => VersionItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_be(self) -> Self {
                return VersionItems::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => VersionItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return VersionItems::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => VersionItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return VersionItems::result_or_panic(u8::from_be(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return VersionItems::result_or_panic(u8::from_le(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return VersionItems::result_or_panic(u8::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return VersionItems::result_or_panic(u8::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return VersionItems::result_or_panic(u8::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u8 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return VersionItems::proven(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return VersionItems::proven(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_pow(
                self,
                exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(exp) {
                    Some(value) => VersionItems::make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return VersionItems::proven(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn pow(
                self,
                exp: u32,
            ) -> Self {
                return VersionItems::result_or_panic(Self::raw(self).pow(exp));
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i8 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_multiple_of(
                self,
                rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_power_of_two(self) -> Self {
                return VersionItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => VersionItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_ceil(
                self,
                rhs: Self,
            ) -> Self {
                return VersionItems::result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_ceil(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(rhs)))
                } {
                    Some(value) => VersionItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_multiple_of(
                self,
                rhs: Self,
            ) -> Self {
                return VersionItems::result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_multiple_of(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(rhs))
                {
                    Some(value) => VersionItems::make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shr(rhs) {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl Version {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Version
            where
                T: typekin::facet::Make<Version, Token>,
            {
                return <T as typekin::facet::Make<Version, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Version, u8>
            where
                T: typekin::facet::TryMake<Version, Token, Rejection = u8>,
            {
                return<T as typekin::facet::TryMake<Version, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u8(self) -> u8 {
                return Self::raw(self) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u16(self) -> u16 {
                return Self::raw(self) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u32(self) -> u32 {
                return Self::raw(self) as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u64(self) -> u64 {
                return Self::raw(self) as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u128(self) -> u128 {
                return Self::raw(self) as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i8(self) -> i8 {
                return Self::raw(self) as i8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i16(self) -> i16 {
                return Self::raw(self) as i16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i32(self) -> i32 {
                return Self::raw(self) as i32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i64(self) -> i64 {
                return Self::raw(self) as i64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i128(self) -> i128 {
                return Self::raw(self) as i128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f32(self) -> f32 {
                return Self::raw(self) as f32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u8) -> Self {
                let raw = if raw > 63 { 63 } else { raw };
                debug_assert!(
                    self::VersionItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self({
                    let value: u8 = raw;
                    #[allow(unused_comparisons)]
                    let held = (0 <= value) & (value <= 63);
                    if cfg!(debug_assertions) && !held {
                        core::panic!("Version: value outside the stored range")
                    }
                    unsafe { core::mem::transmute::<u8, VersionStorage>(value) }
                });
            }
            #[doc = " Rounds half away from zero, then clamps to the type's domain. Returns `None` only for NaN."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_f64_clamped(value: f64) -> Option<Self> {
                if value.is_nan() {
                    return None;
                }
                let rounded = if value > -4503599627370496.0
                    && value < 4503599627370496.0
                {
                    let whole = value as i64 as f64;
                    let fraction = value - whole;
                    if fraction >= 0.5 {
                        whole + 1.0
                    }
                    else if fraction <= -0.5 {
                        whole - 1.0
                    }
                    else {
                        whole
                    }
                }
                else {
                    value
                };
                let raw = rounded as u8;
                let raw = if raw > 63 { 63 } else { raw };
                debug_assert!(
                    self::VersionItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self({
                    let value: u8 = raw;
                    #[allow(unused_comparisons)]
                    let held = (0 <= value) & (value <= 63);
                    if cfg!(debug_assertions) && !held {
                        core::panic!("Version: value outside the stored range")
                    }
                    unsafe { core::mem::transmute::<u8, VersionStorage>(value) }
                }));
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if it < 64 {
                    if let Some(value) = VersionStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn __make_or_panic(value: u8) -> Self {
                return match Self::try_make(value) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!("Version: value not in ..64")
                    }
                };
            }
        }
        impl VersionItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return value < 64;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u8) -> Version {
                if it < 64 {
                    if let Some(value) = VersionStorage::store(it) {
                        return Version(value);
                    }
                }
                core::panic!("Version: value not in ..64")
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u8) -> Version {
                debug_assert!(
                    self::VersionItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Version({
                    let value: u8 = raw;
                    #[allow(unused_comparisons)]
                    let held = (0 <= value) & (value <= 63);
                    if cfg!(debug_assertions) && !held {
                        core::panic!("Version: value outside the stored range")
                    }
                    unsafe { core::mem::transmute::<u8, VersionStorage>(value) }
                });
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: u8) -> Version {
                if value < 64 {
                    if let Some(value) = VersionStorage::store(value) {
                        return Version(value);
                    }
                }
                core::panic!("Version: operation result not in ..64")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make(value: u8) -> Option<Version> {
                if value < 64 {
                    if let Some(value) = VersionStorage::store(value) {
                        return Some(Version(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make_proven(value: u8) -> Option<Version> {
                return Some(VersionItems::proven(value));
            }
        }
        impl Version {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl typekin::proof::IntKin for Version {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u8::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(0, 63),
                    ]))
                    .with_table(
                        &const {
                            let mut table = [false; 256];
                            let mut index = 0;
                            while index < 256 {
                                let value: u8 = index as u8;
                                table[index] = VersionItems::is_valid(value);
                                index += 1;
                            }
                            table
                        },
                    )
                    .with_extremes(
                        Self({
                            let value: u8 = u8::MIN;
                            #[allow(unused_comparisons)]
                            let held = (0 <= value) & (value <= 63);
                            if cfg!(debug_assertions) && !held {
                                core::panic!(
                                    "Version: value outside the stored range"
                                )
                            }
                            unsafe {
                                core::mem::transmute::<u8, VersionStorage>(
                                    value,
                                )
                            }
                        }),
                        Self({
                            let value: u8 = 63;
                            #[allow(unused_comparisons)]
                            let held = (0 <= value) & (value <= 63);
                            if cfg!(debug_assertions) && !held {
                                core::panic!(
                                    "Version: value outside the stored range"
                                )
                            }
                            unsafe {
                                core::mem::transmute::<u8, VersionStorage>(
                                    value,
                                )
                            }
                        }),
                    )
                    .with_domain_dsl("..64");
                unsafe { domain.vouched() }
            };
        }
        impl core::str::FromStr for Version {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u8 as core::str::FromStr>::from_str(source) {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                if value < 64 {
                    if let Some(value) = VersionStorage::store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl From<Version> for usize {
            #[inline(always)]
            fn from(value: Version) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Version> for isize {
            #[inline(always)]
            fn from(value: Version) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Version> for u8 {
            #[inline(always)]
            fn from(value: Version) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Version> for u16 {
            #[inline(always)]
            fn from(value: Version) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Version> for u32 {
            #[inline(always)]
            fn from(value: Version) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Version> for u64 {
            #[inline(always)]
            fn from(value: Version) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Version> for u128 {
            #[inline(always)]
            fn from(value: Version) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Version> for i8 {
            #[inline(always)]
            fn from(value: Version) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Version> for i16 {
            #[inline(always)]
            fn from(value: Version) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Version> for i32 {
            #[inline(always)]
            fn from(value: Version) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Version> for i64 {
            #[inline(always)]
            fn from(value: Version) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Version> for i128 {
            #[inline(always)]
            fn from(value: Version) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Version> for f32 {
            #[inline(always)]
            fn from(value: Version) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Version> for f64 {
            #[inline(always)]
            fn from(value: Version) -> Self {
                return value.raw() as Self;
            }
        }
        impl core::fmt::Debug for Version {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Version")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for Version {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u8), state);
            }
        }
        impl typekin::facet::AddRhs<Version, Token> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Version,
            ) -> Self::Output {
                let lhs = Version::raw(self);
                let rhs = Version::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = VersionItems::or_panic(value);
                return value;
            }
            type Value = Version;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                self,
                rhs: Version,
            ) -> Option<Self::Value> {
                let lhs = Version::raw(self);
                let rhs = Version::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => VersionItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for Version {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_add(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Version {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl typekin::facet::SubRhs<Version, Token> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Version,
            ) -> Self::Output {
                let lhs = Version::raw(self);
                let rhs = Version::raw(rhs);
                let value = lhs - rhs;
                let value = VersionItems::or_panic(value);
                return value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                self,
                rhs: Version,
            ) -> Option<Self::Value> {
                let lhs = Version::raw(self);
                let rhs = Version::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::SubRhs<u8, Token> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Version::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Version, Token>>::conversion(
                        rhs,
                    );
                let value = lhs - rhs;
                let value = VersionItems::or_panic(value);
                return value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Version::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Version, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_sub(rhs) {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Version {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_sub(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Version {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Version {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_mul(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Version {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl typekin::facet::DivRhs<Version, Token> for Version {
            type Output = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Version,
            ) -> Self::Output {
                let lhs = Version::raw(self);
                let rhs = Version::raw(rhs);
                let value = lhs / rhs;
                let value = VersionItems::proven(value);
                return value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                self,
                rhs: Version,
            ) -> Option<Self::Value> {
                let lhs = Version::raw(self);
                let rhs = Version::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::DivRhs<u8, Token> for Version {
            type Output = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Version::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Version, Token>>::conversion(
                        rhs,
                    );
                let value = lhs / rhs;
                let value = VersionItems::proven(value);
                return value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Version::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Version, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_div(rhs) {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Version {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_div(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Version {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl typekin::facet::RemRhs<Version, Token> for Version {
            type Output = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Version,
            ) -> Self::Output {
                let lhs = Version::raw(self);
                let rhs = Version::raw(rhs);
                let value = lhs % rhs;
                let value = VersionItems::proven(value);
                return value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                self,
                rhs: Version,
            ) -> Option<Self::Value> {
                let lhs = Version::raw(self);
                let rhs = Version::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::RemRhs<u8, Token> for Version {
            type Output = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Version::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Version, Token>>::conversion(
                        rhs,
                    );
                let value = lhs % rhs;
                let value = VersionItems::proven(value);
                return value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Version::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Version, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_rem(rhs) {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Version {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_rem(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for Version {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl typekin::facet::BitAndRhs<Version, Token> for Version {
            type Output = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Version,
            ) -> Self::Output {
                let lhs = Version::raw(self);
                let rhs = Version::raw(rhs);
                let value = lhs & rhs;
                let value = VersionItems::proven(value);
                return value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                self,
                rhs: Version,
            ) -> Option<Self::Value> {
                let lhs = Version::raw(self);
                let rhs = Version::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::BitAndRhs<u8, Token> for Version {
            type Output = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Version::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Version, Token>>::conversion(
                        rhs,
                    );
                let value = lhs & rhs;
                let value = VersionItems::proven(value);
                return value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Version::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Version, Token>>::conversion(
                        rhs,
                    );
                return match Some(lhs & rhs) {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for Version {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for Version {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl typekin::facet::BitOrRhs<Version, Token> for Version {
            type Output = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Version,
            ) -> Self::Output {
                let lhs = Version::raw(self);
                let rhs = Version::raw(rhs);
                let value = lhs | rhs;
                let value = VersionItems::proven(value);
                return value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                self,
                rhs: Version,
            ) -> Option<Self::Value> {
                let lhs = Version::raw(self);
                let rhs = Version::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for Version {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for Version {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl typekin::facet::BitXorRhs<Version, Token> for Version {
            type Output = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: Version,
            ) -> Self::Output {
                let lhs = Version::raw(self);
                let rhs = Version::raw(rhs);
                let value = lhs ^ rhs;
                let value = VersionItems::proven(value);
                return value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                self,
                rhs: Version,
            ) -> Option<Self::Value> {
                let lhs = Version::raw(self);
                let rhs = Version::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for Version {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for Version {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Version {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shl(self, rhs);
            }
        }
        impl core::ops::ShlAssign<u32> for Version {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Version {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return VersionItems::proven(value);
            }
        }
        impl core::ops::ShrAssign<u32> for Version {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for Version {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for Version {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Version {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Version {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Version {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerExp for Version {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperExp for Version {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for Version
        where
            u8: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u8 as typekin::facet::Seal<Version, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for Version
        where
            u8: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl typekin::facet::Typekin for Version {
            type Raw = u8;
            type Error = u8;
            type Conversions = typekin::facet::conversions::All;
            const FAILURE_VALUE: &'static str = "Version: value not in ..64";
            const FAILURE_RESULT: &'static str =
                "Version: operation result not in ..64";
            const FAILURE_MAP: &'static str = "Version: map result not in ..64";
            const FAILURE_OVERFLOW: &'static str =
                "Version: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Version: division by zero";
            const FAILURE_SYNTAX: &'static str = "Version: text not a u8";
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                if it < 64 {
                    if let Some(value) = VersionStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self.0 as u8;
            }
        }
        impl typekin::facet::TryIntoPrim for Version {
            #[inline(always)]
            fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
        }
        impl typekin::facet::CoreBits for Version {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn isqrt(self) -> Self {
                return VersionItems::proven(Self::raw(self).isqrt());
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return VersionItems::proven(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::CoreMath for Version {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return VersionItems::proven(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return VersionItems::proven(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return VersionItems::proven(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => VersionItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::TypekinCore for Version {
            type Operations = typekin::facet::CoreOps<
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
            >;
        }
        impl typekin::facet::Aspects for Version {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for Version {
            type Operations = typekin::facet::MathOps<
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                true,
            >;
        }
    };
}
#[allow(unused_imports)]
pub use __version::Version;

#[doc(hidden)]
mod __page_state {
    #[derive(
        ::core::clone::Clone,
        ::core::cmp::Eq,
        ::core::cmp::PartialEq,
        ::core::cmp::Ord,
        ::core::cmp::PartialOrd,
        ::core::marker::Copy,
        ::core::hash::Hash,
        ::core::fmt::Debug,
    )]
    #[repr(u8)]
    pub enum PageState {
        Dirty = 0b01,
        Pinned = 0b10,
    }
    #[derive(
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
        ::core::marker::Copy,
    )]
    #[repr(transparent)]
    pub struct PageStateValue(u8);

    #[doc(hidden)]
    pub struct PageStateValueItems;

    #[doc(hidden)]
    pub struct PageStateItems;

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        use typekin::facet::FlagEnum as _;
        const KNOWN: u8 =
            0 as u8 | PageState::Dirty as u8 | PageState::Pinned as u8;
        typekin::facet::assert_layout::<PageStateValue, u8>();
        pub struct Token;

        impl typekin::facet::Seal<PageStateValue, Token> for PageState {
            #[inline(always)]
            fn conversion(self) -> u8 {
                return PageState::raw(self);
            }
        }
        impl typekin::facet::Bit<PageStateValue, Token> for PageState {}
        impl typekin::facet::TryMake<PageStateValue, Token> for PageState {
            type Rejection = u8;
            #[inline(always)]
            fn try_make(self) -> Result<PageStateValue, u8> {
                return<PageStateValue as typekin::facet::Typekin> ::try_construct(<Self as typekin::facet::Seal<PageStateValue, Token> > ::conversion(self),);
            }
        }
        impl typekin::facet::Make<PageStateValue, Token> for PageState {}
        impl typekin::facet::Grant<(Token, Self)> for PageStateValue {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u8)> for PageStateValue {
            type Rights = typekin::facet::Rights<true, true, true, true, true>;
        }
        trait BitRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyBitAnd<W, Token>
            + typekin::facet::ApplyBitOr<W, Token>
            + typekin::facet::ApplyBitXor<W, Token>
        {
        }
        impl BitRhs<PageStateValue> for PageStateValue {}
        impl typekin::facet::BitSlots<PageStateValue, Token> for PageStateValue {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<PageStateValue> for PageState {}
        impl BitRhs<PageStateValue> for u8 {}
        impl<T> typekin::facet::BitSlots<T, Token> for PageStateValue
        where
            T: typekin::facet::Bit<PageStateValue, Token>,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl PageStateValue {
            pub const BITS: u32 = u8::BITS;
        }
        impl PageStateValue {
            #[must_use]
            #[inline(always)]
            pub const fn count_ones(self) -> u32 {
                return Self::raw(self).count_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn count_zeros(self) -> u32 {
                return Self::raw(self).count_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_zeros(self) -> u32 {
                return Self::raw(self).leading_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_zeros(self) -> u32 {
                return Self::raw(self).trailing_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_ones(self) -> u32 {
                return Self::raw(self).leading_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_ones(self) -> u32 {
                return Self::raw(self).trailing_ones();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return PageStateValueItems::result_or_panic(
                    Self::raw(self).isqrt(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_power_of_two(self) -> bool {
                return Self::raw(self).is_power_of_two();
            }
            #[must_use]
            #[inline(always)]
            pub const fn highest_one(self) -> Option<u32> {
                return Self::raw(self).highest_one();
            }
            #[must_use]
            #[inline(always)]
            pub const fn lowest_one(self) -> Option<u32> {
                return Self::raw(self).lowest_one();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog(
                self,
                base: Self,
            ) -> u32 {
                return Self::raw(self).ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog2(self) -> u32 {
                return Self::raw(self).ilog2();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog10(self) -> u32 {
                return Self::raw(self).ilog10();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog(
                self,
                base: Self,
            ) -> Option<u32> {
                return Self::raw(self).checked_ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog2(self) -> Option<u32> {
                return Self::raw(self).checked_ilog2();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog10(self) -> Option<u32> {
                return Self::raw(self).checked_ilog10();
            }
            #[must_use]
            #[inline(always)]
            pub const fn rotate_left(
                self,
                n: u32,
            ) -> Self {
                return PageStateValueItems::result_or_panic(
                    Self::raw(self).rotate_left(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return PageStateValueItems::result_or_panic(
                    Self::raw(self).rotate_right(n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn swap_bytes(self) -> Self {
                return PageStateValueItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn reverse_bits(self) -> Self {
                return PageStateValueItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_highest_one(self) -> Self {
                return PageStateValueItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_lowest_one(self) -> Self {
                return PageStateValueItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return PageStateValueItems::result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return PageStateValueItems::result_or_panic(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return PageStateValueItems::result_or_panic(
                    Self::raw(self).funnel_shl(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u8::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(right), n))
                } {
                    Some(value) => PageStateValueItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return PageStateValueItems::result_or_panic(
                    Self::raw(self).funnel_shr(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u8::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(right), n))
                } {
                    Some(value) => PageStateValueItems::make(value),
                    None => None,
                };
            }
        }
        impl PageStateValue {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> PageStateValue
            where
                T: typekin::facet::Make<PageStateValue, Token>,
            {
                return<T as typekin::facet::Make<PageStateValue, Token> > ::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<PageStateValue, u8>
            where
                T: typekin::facet::TryMake<
                        PageStateValue,
                        Token,
                        Rejection = u8,
                    >,
            {
                return<T as typekin::facet::TryMake<PageStateValue, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u8) -> PageStateValue {
                return PageStateValueItems::or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u8(self) -> u8 {
                return Self::raw(self) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u16(self) -> u16 {
                return Self::raw(self) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u32(self) -> u32 {
                return Self::raw(self) as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u64(self) -> u64 {
                return Self::raw(self) as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u128(self) -> u128 {
                return Self::raw(self) as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i16(self) -> i16 {
                return Self::raw(self) as i16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i32(self) -> i32 {
                return Self::raw(self) as i32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i64(self) -> i64 {
                return Self::raw(self) as i64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i128(self) -> i128 {
                return Self::raw(self) as i128;
            }
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                return if t as u8 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                return Ok(PageStateValueItems::or_panic(it));
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn __make_or_panic(value: u8) -> Self {
                return match Self::try_make(value) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!("PageStateValue: value rejected")
                    }
                };
            }
        }
        impl PageStateValueItems {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: u8) -> PageStateValue {
                return PageStateValue(it);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn result_or_panic(value: u8) -> PageStateValue {
                return PageStateValue(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make(value: u8) -> Option<PageStateValue> {
                return Some(PageStateValue(value));
            }
        }
        impl PageStateValue {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl typekin::proof::IntKin for PageStateValue {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u8::BITS)
                    .with_table(&[true; 256])
                    .with_extremes(Self(u8::MIN), Self(u8::MAX))
                    .with_domain_dsl("_");
                unsafe { domain.vouched() }
            };
        }
        impl AsRef<u8> for PageStateValue {
            #[inline(always)]
            fn as_ref(&self) -> &u8 {
                return &self.0;
            }
        }
        impl From<PageStateValue> for usize {
            #[inline(always)]
            fn from(value: PageStateValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageStateValue> for isize {
            #[inline(always)]
            fn from(value: PageStateValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageStateValue> for u8 {
            #[inline(always)]
            fn from(value: PageStateValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageStateValue> for u16 {
            #[inline(always)]
            fn from(value: PageStateValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageStateValue> for u32 {
            #[inline(always)]
            fn from(value: PageStateValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageStateValue> for u64 {
            #[inline(always)]
            fn from(value: PageStateValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageStateValue> for u128 {
            #[inline(always)]
            fn from(value: PageStateValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageStateValue> for i16 {
            #[inline(always)]
            fn from(value: PageStateValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageStateValue> for i32 {
            #[inline(always)]
            fn from(value: PageStateValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageStateValue> for i64 {
            #[inline(always)]
            fn from(value: PageStateValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<PageStateValue> for i128 {
            #[inline(always)]
            fn from(value: PageStateValue) -> Self {
                return value.raw() as Self;
            }
        }
        impl TryFrom<PageStateValue> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: PageStateValue) -> Result<Self, Self::Error> {
                return <PageStateValue>::try_into_i8(value);
            }
        }
        impl core::fmt::Debug for PageStateValue {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("PageStateValue").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for PageStateValue {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, state);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for PageStateValue {
            type Output = Self;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for PageStateValue {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for PageStateValue {
            type Output = Self;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for PageStateValue {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for PageStateValue {
            type Output = Self;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for PageStateValue {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for PageStateValue {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shl(self, rhs);
            }
        }
        impl core::ops::ShlAssign<u32> for PageStateValue {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for PageStateValue {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shr(self, rhs);
            }
        }
        impl core::ops::ShrAssign<u32> for PageStateValue {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::fmt::Binary for PageStateValue {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for PageStateValue {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for PageStateValue {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for PageStateValue {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for PageStateValue
        where
            u8: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =  < u8 as typekin::facet::Seal<PageStateValue, Token> > ::conversion(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for PageStateValue
        where
            u8: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl typekin::facet::Typekin for PageStateValue {
            type Raw = u8;
            type Error = u8;
            type Conversions = typekin::facet::Targets<
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                false,
                false,
            >;
            const FAILURE_VALUE: &'static str =
                "PageStateValue: value rejected";
            const FAILURE_RESULT: &'static str =
                "PageStateValue: operation result rejected";
            const FAILURE_MAP: &'static str =
                "PageStateValue: map result rejected";
            const FAILURE_OVERFLOW: &'static str =
                "PageStateValue: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "PageStateValue: division by zero";
            const FAILURE_SYNTAX: &'static str =
                "PageStateValue: text not PageState names and hex bits";
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                return Ok(PageStateValueItems::or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self.0;
            }
        }
        impl typekin::facet::Construct for PageStateValue {
            #[inline(always)]
            fn construct(it: u8) -> Self {
                return PageStateValueItems::or_panic(it);
            }
        }
        impl typekin::facet::TypekinCore for PageStateValue {
            type Operations = typekin::facet::UnsignedBitOps;
        }
        impl typekin::facet::Aspects for PageStateValue {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for PageStateValue {
            type Operations = typekin::facet::ShiftOps;
        }
        impl PageStateValue {
            #[allow(non_upper_case_globals)]
            pub const Dirty: Self =
                PageStateValueItems::or_panic(PageState::Dirty as u8);
            #[allow(non_upper_case_globals)]
            pub const Pinned: Self =
                PageStateValueItems::or_panic(PageState::Pinned as u8);
            #[must_use]
            #[inline(always)]
            pub const fn bits(self) -> u8 {
                return PageStateValue::raw(self);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_retain(bits: u8) -> Self {
                return PageStateValueItems::or_panic(bits);
            }
            #[must_use]
            #[inline(always)]
            pub const fn empty() -> Self {
                return Self::from_bits_retain(0);
            }
            #[must_use]
            #[inline(always)]
            pub const fn all() -> Self {
                return Self::from_bits_retain(KNOWN);
            }
            #[must_use]
            #[inline(always)]
            pub const fn all_unknown() -> Self {
                return Self::from_bits_retain(!KNOWN);
            }
            #[must_use]
            #[inline(always)]
            pub const fn known_bits(self) -> u8 {
                return self.bits() & KNOWN;
            }
            #[must_use]
            #[inline(always)]
            pub const fn unknown_bits(self) -> u8 {
                return self.bits() & !KNOWN;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_known_bits(self) -> Self {
                return Self::from_bits_retain(self.known_bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_unknown_bits(self) -> Self {
                return Self::from_bits_retain(self.unknown_bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn contains_unknown_bits(self) -> bool {
                return self.unknown_bits() != 0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits(bits: u8) -> Option<Self> {
                return if bits & !KNOWN != 0 {
                    None
                }
                else {
                    Some(Self::from_bits_retain(bits))
                };
            }
            #[inline(always)]
            pub const fn try_as_known_bits_only(self) -> Result<Self, Self> {
                return if self.contains_unknown_bits() {
                    Err(self)
                }
                else {
                    Ok(self)
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_truncate(bits: u8) -> Self {
                return Self::from_bits_retain(bits & KNOWN);
            }
            #[inline(always)]
            pub const fn into_flag(self) -> Result<PageState, Self> {
                let items = PageState::items();
                let max = items.len();
                let mut i = 0;
                while i < max {
                    let flag = items[i];
                    if flag.raw() == self.bits() {
                        return Ok(flag);
                    }
                    i += 1;
                }
                return Err(self);
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_empty(self) -> bool {
                return self.bits() == 0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_all(self) -> bool {
                return self.bits() & KNOWN == KNOWN;
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_exactly_all_known_bits(self) -> bool {
                return self.bits() == KNOWN;
            }
            #[must_use]
            #[inline(always)]
            pub const fn intersects(
                self,
                that: Self,
            ) -> bool {
                return self.bits() & that.bits() != 0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn contains_all(
                self,
                that: Self,
            ) -> bool {
                return self.bits() & that.bits() == that.bits();
            }
            #[must_use]
            #[inline(always)]
            pub const fn truncated(self) -> Self {
                return Self::from_bits_retain(self.known_bits());
            }
            #[inline(always)]
            pub const fn truncate(&mut self) {
                *self = self.truncated();
            }
            #[must_use]
            #[inline(always)]
            pub const fn inserted(
                self,
                that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() | that.bits());
            }
            #[inline(always)]
            pub const fn insert(
                &mut self,
                that: Self,
            ) {
                *self = self.inserted(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn removed(
                self,
                that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() & !that.bits());
            }
            #[inline(always)]
            pub const fn remove(
                &mut self,
                that: Self,
            ) {
                *self = self.removed(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn toggled(
                self,
                that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() ^ that.bits());
            }
            #[inline(always)]
            pub const fn toggle(
                &mut self,
                that: Self,
            ) {
                *self = self.toggled(that);
            }
            #[inline(always)]
            pub const fn set(
                &mut self,
                that: Self,
                value: bool,
            ) {
                if value {
                    self.insert(that);
                }
                else {
                    self.remove(that);
                }
            }
            #[inline(always)]
            pub const fn clear(&mut self) {
                *self = Self::empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn intersection(
                self,
                that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() & that.bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn union(
                self,
                that: Self,
            ) -> Self {
                return self.inserted(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn difference(
                self,
                that: Self,
            ) -> Self {
                return self.removed(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn symmetric_difference(
                self,
                that: Self,
            ) -> Self {
                return self.toggled(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn complemented(self) -> Self {
                return Self::from_bits_retain(!self.bits() & KNOWN);
            }
            #[inline(always)]
            pub const fn complement(&mut self) {
                *self = self.complemented();
            }
        }
        impl From<PageState> for PageStateValue {
            #[inline(always)]
            fn from(flag: PageState) -> Self {
                return flag.into_value();
            }
        }
        impl core::ops::Not for PageStateValue {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return self.complemented();
            }
        }
        impl PageState {
            #[must_use]
            #[inline(always)]
            pub const fn name(self) -> &'static str {
                return match self {
                    PageState::Dirty => "Dirty",
                    PageState::Pinned => "Pinned",
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn items() -> &'static [Self] {
                const ITEMS: &'static [PageState] = &[
                    PageState::Dirty,
                    PageState::Pinned,
                ];
                return ITEMS;
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_value(self) -> PageStateValue {
                return PageStateValue::from_bits_retain(self.raw());
            }
            #[must_use]
            #[inline(always)]
            pub const fn all() -> PageStateValue {
                return PageStateValue::from_bits_retain(KNOWN);
            }
            #[must_use]
            #[inline(always)]
            pub const fn inserted(
                self,
                that: Self,
            ) -> PageStateValue {
                return self.into_value().inserted(that.into_value());
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_retain(bits: u8) -> PageStateValue {
                return PageStateValue::from_bits_retain(bits);
            }
            #[must_use]
            #[inline(always)]
            pub const fn empty() -> PageStateValue {
                return PageStateValue::empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn all_unknown() -> PageStateValue {
                return PageStateValue::from_bits_retain(!KNOWN);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits(bits: u8) -> Option<PageStateValue> {
                return PageStateValue::from_bits(bits);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_truncate(bits: u8) -> PageStateValue {
                return PageStateValue::from_bits_truncate(bits);
            }
        }
        impl<T> core::ops::BitAnd<T> for PageState
        where
            T: typekin::facet::Bit<PageStateValue, FlagToken>
                + typekin::facet::Seal<PageStateValue, FlagToken>,
        {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                let rhs = <T as typekin::facet::Seal<
                    PageStateValue,
                    FlagToken,
                >>::conversion(rhs);
                return PageStateValue::from_bits_retain(self.raw() & rhs);
            }
        }
        impl<T> core::ops::BitOr<T> for PageState
        where
            T: typekin::facet::Bit<PageStateValue, FlagToken>
                + typekin::facet::Seal<PageStateValue, FlagToken>,
        {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                let rhs = <T as typekin::facet::Seal<
                    PageStateValue,
                    FlagToken,
                >>::conversion(rhs);
                return PageStateValue::from_bits_retain(self.raw() | rhs);
            }
        }
        impl<T> core::ops::BitXor<T> for PageState
        where
            T: typekin::facet::Bit<PageStateValue, FlagToken>
                + typekin::facet::Seal<PageStateValue, FlagToken>,
        {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                let rhs = <T as typekin::facet::Seal<
                    PageStateValue,
                    FlagToken,
                >>::conversion(rhs);
                return PageStateValue::from_bits_retain(self.raw() ^ rhs);
            }
        }
        impl core::ops::Shl<u32> for PageState {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                return self.into_value() << rhs;
            }
        }
        impl core::ops::Shr<u32> for PageState {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                return self.into_value() >> rhs;
            }
        }
        impl PartialEq<PageStateValue> for PageState {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &PageStateValue,
            ) -> bool {
                return self.raw() == rhs.raw();
            }
        }
        impl PartialEq<PageState> for PageStateValue {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &PageState,
            ) -> bool {
                return self.raw() == rhs.raw();
            }
        }
        impl PartialOrd<PageStateValue> for PageState {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &PageStateValue,
            ) -> Option<core::cmp::Ordering> {
                return self.raw().partial_cmp(&rhs.raw());
            }
        }
        impl core::ops::Not for PageState {
            type Output = PageStateValue;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return self.into_value().complemented();
            }
        }
        impl typekin::facet::FlagEnum for PageState {
            type Value = PageStateValue;
            #[inline(always)]
            fn name(self) -> &'static str {
                return Self::name(self);
            }
            #[inline(always)]
            fn items() -> &'static [Self] {
                return Self::items();
            }
            #[inline(always)]
            fn from_name(name: &str) -> Option<Self> {
                return match name {
                    "Dirty" => Some(PageState::Dirty),
                    "Pinned" => Some(PageState::Pinned),
                    _ => None,
                };
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return Self::raw(self);
            }
            const FAILURE_FLAG_NAME: &'static str =
                "PageState: unknown flag name";
            const FAILURE_FLAG_VALUE: &'static str =
                "PageState: unknown flag value";
        }
        impl typekin::facet::FlagEnumNonConst for PageState {}
        impl typekin::facet::FlagSet for PageStateValue {
            type Flag = PageState;
            const ALL: u8 = KNOWN;
        }
        impl typekin::facet::FlagSetNonConst for PageStateValue {}
        pub struct FlagToken;

        impl typekin::facet::Seal<PageStateValue, FlagToken> for PageState {
            #[inline(always)]
            fn conversion(self) -> u8 {
                return PageState::raw(self);
            }
        }
        impl typekin::facet::Bit<PageStateValue, FlagToken> for PageState {}
        impl typekin::facet::Seal<PageStateValue, FlagToken> for PageStateValue {
            #[inline(always)]
            fn conversion(self) -> u8 {
                return PageStateValue::raw(self);
            }
        }
        impl typekin::facet::Bit<PageStateValue, FlagToken> for PageStateValue {}
        impl core::str::FromStr for PageState {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return Self::from_name(source).ok_or(());
            }
        }
        impl core::str::FromStr for PageStateValue {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let bits =
                    match typekin::facet::flags::parse::<PageState>(source) {
                        Ok(bits) => bits,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return Ok(Self(bits));
            }
        }
    };
}
#[allow(unused_imports)]
pub use __page_state::PageState;
#[allow(unused_imports)]
pub use __page_state::PageStateValue;

#[doc(hidden)]
mod __page_header {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub struct PageHeader(core::num::NonZeroU32);

    #[doc = " The field values of [`PageHeader`]."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::hash::Hash,
    )]
    pub struct PageHeaderValues {
        #[doc = " Page number; 0 is reserved."]
        pub id: super::PageId,
        pub state: super::PageStateValue,
        #[doc = " 6 bits: `..64` is proven to fit."]
        pub version: super::Version,
        pub sealed: bool,
        pub data: u8,
    }
    #[doc(hidden)]
    pub struct PageHeaderItems;

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<PageHeader, u32>();
        pub struct Token;

        impl PageHeader {
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return self.0.get();
            }
            #[inline(always)]
            pub const fn try_make(it: u32) -> Result<Self, u32> {
                if it != 0 && PageHeaderItems::fields_valid(it) {
                    if let Some(value) = core::num::NonZeroU32::new(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn __make_or_panic(value: u32) -> Self {
                return match Self::try_make(value) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!(
                            "PageHeader: value has unclaimed bits set or an invalid field"
                        )
                    }
                };
            }
        }
        impl PageHeaderItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u32) -> bool {
                return value != 0 && PageHeaderItems::fields_valid(value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u32) -> PageHeader {
                if it != 0 && PageHeaderItems::fields_valid(it) {
                    if let Some(value) = core::num::NonZeroU32::new(it) {
                        return PageHeader(value);
                    }
                }
                core::panic!(
                    "PageHeader: value has unclaimed bits set or an invalid field"
                )
            }
        }
        impl typekin::proof::IntKin for PageHeader {
            const DOMAIN: typekin::proof::IntDomain<Self>  =  typekin::proof::IntDomain::of_unsigned(u32::BITS).with_form(typekin::proof::IntForm::new(&[typekin::proof::IntPiece::new(0, 4294967039)])).with_domain_dsl("#[bits(24..32)] id: PageId, #[bits(16..24)] state: PageStateValue, #[bits(10..16)] version: Version, #[bit(9)] sealed: bool, #[bits(0..8)] data: u8");
        }
        impl core::hash::Hash for PageHeader {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0.get(), state);
            }
        }
        impl typekin::facet::Typekin for PageHeader {
            type Raw = u32;
            type Error = u32;
            type Conversions = typekin::facet::conversions::None;
            const FAILURE_VALUE: &'static str =
                "PageHeader: value has unclaimed bits set or an invalid field";
            const FAILURE_RESULT: &'static str = "PageHeader: operation result has unclaimed bits set or an invalid field";
            const FAILURE_MAP: &'static str = "PageHeader: map result has unclaimed bits set or an invalid field";
            const FAILURE_OVERFLOW: &'static str =
                "PageHeader: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "PageHeader: division by zero";
            const FAILURE_SYNTAX: &'static str = "PageHeader: text not a u32";
            #[inline(always)]
            fn try_construct(it: u32) -> Result<Self, u32> {
                if it != 0 && PageHeaderItems::fields_valid(it) {
                    if let Some(value) = core::num::NonZeroU32::new(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return self.0.get();
            }
        }
        impl PageHeaderItems {
            #[must_use]
            #[inline(always)]
            const fn fields_valid(raw: u32) -> bool {
                if raw & 0x100 != 0 {
                    return false;
                }
                if <super::PageId>::try_make(
                    if const {
                        <super::PageId as typekin::proof::IntKin>::DOMAIN
                            .signed()
                    } {
                        (((raw >> 24 & 0xff) << 24) as i32 >> 24) as _
                    }
                    else {
                        (raw >> 24 & 0xff) as _
                    },
                )
                .is_err()
                {
                    return false;
                }
                if<super::PageStateValue> ::try_make(if const {
                    <super::PageStateValue as typekin::proof::IntKin> ::DOMAIN.signed()
                }{
                    (((raw>>16&0xff)<<24)as i32>>24)as _
                }else {
                    (raw>>16&0xff)as _
                }).is_err(){
                    return false;
                }
                if <super::Version>::try_make(
                    if const {
                        <super::Version as typekin::proof::IntKin>::DOMAIN
                            .signed()
                    } {
                        (((raw >> 10 & 0x3f) << 26) as i32 >> 26) as _
                    }
                    else {
                        (raw >> 10 & 0x3f) as _
                    },
                )
                .is_err()
                {
                    return false;
                }
                return true;
            }
        }
        impl PageHeader {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make(values: PageHeaderValues) -> Self {
                let raw: u32 = {
                    let bits = <super::PageId>::raw(values.id) as u32;
                    if const {
                        <super::PageId as typekin::proof::IntKin> ::DOMAIN.signed()|| ! <super::PageId as typekin::proof::IntKin> ::DOMAIN.is_vouched()
                    } {
                        bits & 0xff
                    }
                    else {
                        bits
                    }
                } << 24
                    | {
                        let bits =
                            <super::PageStateValue>::raw(values.state) as u32;
                        if const {
                            <super::PageStateValue as typekin::proof::IntKin> ::DOMAIN.signed()|| ! <super::PageStateValue as typekin::proof::IntKin> ::DOMAIN.is_vouched()
                        } {
                            bits & 0xff
                        }
                        else {
                            bits
                        }
                    } << 16
                    | {
                        let bits = <super::Version>::raw(values.version) as u32;
                        if const {
                            <super::Version as typekin::proof::IntKin> ::DOMAIN.signed()|| ! <super::Version as typekin::proof::IntKin> ::DOMAIN.is_vouched()
                        } {
                            bits & 0x3f
                        }
                        else {
                            bits
                        }
                    } << 10
                    | (values.sealed as u32) << 9
                    | (values.data as u8 as u32) << 0;
                if !const {
                    true&& <super::PageId as typekin::proof::IntKin> ::DOMAIN.is_vouched()&& <super::PageStateValue as typekin::proof::IntKin> ::DOMAIN.is_vouched()&& <super::Version as typekin::proof::IntKin> ::DOMAIN.is_vouched()
                } && !PageHeaderItems::fields_valid(raw)
                {
                    core::panic!(
                        "PageHeader: value has unclaimed bits set or an invalid field"
                    )
                }
                debug_assert!(
                    self::PageHeaderItems::fields_valid(raw),
                    "typekin packed record invariant violated",
                );
                return Self(match core::num::NonZeroU32::new(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("PageHeader: zero cannot be stored")
                    }
                });
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn fields(self) -> PageHeaderValues {
                return PageHeaderValues {
                    id: Self::id(self),
                    state: Self::state(self),
                    version: Self::version(self),
                    sealed: Self::sealed(self),
                    data: Self::data(self),
                };
            }
            #[doc = " Page number; 0 is reserved."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn id(self) -> super::PageId {
                let raw: u32 = self.0.get();
                return match <super::PageId>::try_make(
                    if const {
                        <super::PageId as typekin::proof::IntKin>::DOMAIN
                            .signed()
                    } {
                        (((raw >> 24 & 0xff) << 24) as i32 >> 24) as _
                    }
                    else {
                        (raw >> 24 & 0xff) as _
                    },
                ) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!("typekin packed field invariant violated")
                    }
                };
            }
            #[doc = " Page number; 0 is reserved."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn with_id(
                self,
                id: super::PageId,
            ) -> Self {
                let raw: u32 = self.0.get() & 0xffffff
                    | {
                        let bits = <super::PageId>::raw(id) as u32;
                        if const {
                            <super::PageId as typekin::proof::IntKin> ::DOMAIN.signed()|| ! <super::PageId as typekin::proof::IntKin> ::DOMAIN.is_vouched()
                        } {
                            bits & 0xff
                        }
                        else {
                            bits
                        }
                    } << 24;
                if !const {
                    true&& <super::PageId as typekin::proof::IntKin> ::DOMAIN.is_vouched()&& <super::PageStateValue as typekin::proof::IntKin> ::DOMAIN.is_vouched()&& <super::Version as typekin::proof::IntKin> ::DOMAIN.is_vouched()
                } && !PageHeaderItems::fields_valid(raw)
                {
                    core::panic!(
                        "PageHeader: value has unclaimed bits set or an invalid field"
                    )
                }
                debug_assert!(
                    self::PageHeaderItems::fields_valid(raw),
                    "typekin packed record invariant violated",
                );
                return Self(match core::num::NonZeroU32::new(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("PageHeader: zero cannot be stored")
                    }
                });
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn state(self) -> super::PageStateValue {
                let raw: u32 = self.0.get();
                return match <super::PageStateValue>::try_make(
                    if const {
                        <super::PageStateValue as typekin::proof::IntKin> ::DOMAIN.signed()
                    } {
                        (((raw >> 16 & 0xff) << 24) as i32 >> 24) as _
                    }
                    else {
                        (raw >> 16 & 0xff) as _
                    },
                ) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!("typekin packed field invariant violated")
                    }
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn with_state(
                self,
                state: super::PageStateValue,
            ) -> Self {
                let raw: u32 = self.0.get() & 0xff00ffff
                    | {
                        let bits = <super::PageStateValue>::raw(state) as u32;
                        if const {
                            <super::PageStateValue as typekin::proof::IntKin> ::DOMAIN.signed()|| ! <super::PageStateValue as typekin::proof::IntKin> ::DOMAIN.is_vouched()
                        } {
                            bits & 0xff
                        }
                        else {
                            bits
                        }
                    } << 16;
                if !const {
                    true&& <super::PageId as typekin::proof::IntKin> ::DOMAIN.is_vouched()&& <super::PageStateValue as typekin::proof::IntKin> ::DOMAIN.is_vouched()&& <super::Version as typekin::proof::IntKin> ::DOMAIN.is_vouched()
                } && !PageHeaderItems::fields_valid(raw)
                {
                    core::panic!(
                        "PageHeader: value has unclaimed bits set or an invalid field"
                    )
                }
                debug_assert!(
                    self::PageHeaderItems::fields_valid(raw),
                    "typekin packed record invariant violated",
                );
                return Self(match core::num::NonZeroU32::new(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("PageHeader: zero cannot be stored")
                    }
                });
            }
            #[doc = " 6 bits: `..64` is proven to fit."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn version(self) -> super::Version {
                let raw: u32 = self.0.get();
                return match <super::Version>::try_make(
                    if const {
                        <super::Version as typekin::proof::IntKin>::DOMAIN
                            .signed()
                    } {
                        (((raw >> 10 & 0x3f) << 26) as i32 >> 26) as _
                    }
                    else {
                        (raw >> 10 & 0x3f) as _
                    },
                ) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!("typekin packed field invariant violated")
                    }
                };
            }
            #[doc = " 6 bits: `..64` is proven to fit."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn with_version(
                self,
                version: super::Version,
            ) -> Self {
                let raw: u32 = self.0.get() & 0xffff03ff
                    | {
                        let bits = <super::Version>::raw(version) as u32;
                        if const {
                            <super::Version as typekin::proof::IntKin> ::DOMAIN.signed()|| ! <super::Version as typekin::proof::IntKin> ::DOMAIN.is_vouched()
                        } {
                            bits & 0x3f
                        }
                        else {
                            bits
                        }
                    } << 10;
                if !const {
                    true&& <super::PageId as typekin::proof::IntKin> ::DOMAIN.is_vouched()&& <super::PageStateValue as typekin::proof::IntKin> ::DOMAIN.is_vouched()&& <super::Version as typekin::proof::IntKin> ::DOMAIN.is_vouched()
                } && !PageHeaderItems::fields_valid(raw)
                {
                    core::panic!(
                        "PageHeader: value has unclaimed bits set or an invalid field"
                    )
                }
                debug_assert!(
                    self::PageHeaderItems::fields_valid(raw),
                    "typekin packed record invariant violated",
                );
                return Self(match core::num::NonZeroU32::new(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("PageHeader: zero cannot be stored")
                    }
                });
            }
            #[must_use]
            #[inline(always)]
            pub const fn sealed(self) -> bool {
                let raw: u32 = self.0.get();
                return raw >> 9 & 1 != 0;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn with_sealed(
                self,
                sealed: bool,
            ) -> Self {
                let raw: u32 = self.0.get() & 0xfffffdff | (sealed as u32) << 9;
                if !const {
                    true&& <super::PageId as typekin::proof::IntKin> ::DOMAIN.is_vouched()&& <super::PageStateValue as typekin::proof::IntKin> ::DOMAIN.is_vouched()&& <super::Version as typekin::proof::IntKin> ::DOMAIN.is_vouched()
                } && !PageHeaderItems::fields_valid(raw)
                {
                    core::panic!(
                        "PageHeader: value has unclaimed bits set or an invalid field"
                    )
                }
                debug_assert!(
                    self::PageHeaderItems::fields_valid(raw),
                    "typekin packed record invariant violated",
                );
                return Self(match core::num::NonZeroU32::new(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("PageHeader: zero cannot be stored")
                    }
                });
            }
            #[must_use]
            #[inline(always)]
            pub const fn data(self) -> u8 {
                let raw: u32 = self.0.get();
                return (raw >> 0) as u8;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn with_data(
                self,
                data: u8,
            ) -> Self {
                let raw: u32 =
                    self.0.get() & 0xffffff00 | (data as u8 as u32) << 0;
                if !const {
                    true&& <super::PageId as typekin::proof::IntKin> ::DOMAIN.is_vouched()&& <super::PageStateValue as typekin::proof::IntKin> ::DOMAIN.is_vouched()&& <super::Version as typekin::proof::IntKin> ::DOMAIN.is_vouched()
                } && !PageHeaderItems::fields_valid(raw)
                {
                    core::panic!(
                        "PageHeader: value has unclaimed bits set or an invalid field"
                    )
                }
                debug_assert!(
                    self::PageHeaderItems::fields_valid(raw),
                    "typekin packed record invariant violated",
                );
                return Self(match core::num::NonZeroU32::new(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("PageHeader: zero cannot be stored")
                    }
                });
            }
        }
        impl core::fmt::Debug for PageHeader {
            #[inline(always)]
            #[track_caller]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_struct("PageHeader")
                    .field("id", &Self::id(*self))
                    .field("state", &Self::state(*self))
                    .field("version", &Self::version(*self))
                    .field("sealed", &Self::sealed(*self))
                    .field("data", &Self::data(*self))
                    .finish();
            }
        }
        const _: () = typekin::proof::internal::int_within::assert_window(
            &<super::PageId as typekin::proof::IntKin>::DOMAIN,
            8,
            (
                "PageId does not fit bits 24..32 of PageHeader: value needs more than 8 bits: ",
                "PageId does not fit bits 24..32 of PageHeader: window wider than the bits of PageId: ",
                "cannot prove PageId fits bits 24..32 of PageHeader: ",
            ),
        );
        const _: () = typekin::proof::internal::int_within::assert_window(
            &<super::PageStateValue as typekin::proof::IntKin>::DOMAIN,
            8,
            (
                "PageStateValue does not fit bits 16..24 of PageHeader: value needs more than 8 bits: ",
                "PageStateValue does not fit bits 16..24 of PageHeader: window wider than the bits of PageStateValue: ",
                "cannot prove PageStateValue fits bits 16..24 of PageHeader: ",
            ),
        );
        const _: () = typekin::proof::internal::int_within::assert_window(
            &<super::Version as typekin::proof::IntKin>::DOMAIN,
            6,
            (
                "Version does not fit bits 10..16 of PageHeader: value needs more than 6 bits: ",
                "Version does not fit bits 10..16 of PageHeader: window wider than the bits of Version: ",
                "cannot prove Version fits bits 10..16 of PageHeader: ",
            ),
        );
        const _: () = {
            if !(false
                || typekin::proof::internal::int_within::excludes_zero(
                    &<super::PageId as typekin::proof::IntKin>::DOMAIN,
                )
                || typekin::proof::internal::int_within::excludes_zero(
                    &<super::PageStateValue as typekin::proof::IntKin>::DOMAIN,
                )
                || typekin::proof::internal::int_within::excludes_zero(
                    &<super::Version as typekin::proof::IntKin>::DOMAIN,
                ))
            {
                core::panic!(
                    "cannot prove non_zero for PageHeader: no field is proven to exclude zero"
                );
            }
        };
    };
}
#[allow(unused_imports)]
pub use __page_header::PageHeader;
#[allow(unused_imports)]
pub use __page_header::PageHeaderValues;

fn main() {
    let id = PageId::try_make(5).unwrap();
    let version = Version::try_make(42).unwrap();

    // Infallible: every field type is proven to fit.
    let header = PageHeader::make(PageHeaderValues {
        id,
        state: PageState::Dirty.into(),
        version,
        sealed: false,
        data: 0xFF,
    });
    let header = header.with_state(PageState::Pinned.into());
    let PageHeaderValues { data, .. } = header.fields();

    println!("{header:?} = {:#010x}", header.raw());
    println!("id {} data {data:#x}", header.id().raw());

    // Raw ingress validates: `id` bits 0, then unclaimed bit 8 set.
    assert!(PageHeader::try_make(0x0000_00FF).is_err());
    assert!(PageHeader::try_make(0x0100_0100).is_err());

    // `NonZero` storage, proven through `id`.
    assert_eq!(size_of::<Option<PageHeader>>(), 4);
}
