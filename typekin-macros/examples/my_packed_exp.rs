//! Packed records: a named-field struct becomes a transparent `u32` whose
//! fields are typed bit windows. `make` and the `with_*` setters never
//! validate: each field value is already valid, and rustc proves that every
//! value of each field type fits its window. Only raw ingress (`try_make`)
//! checks the fields and the unclaimed bits.

#[doc(hidden)]
mod __page_id {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `1..`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as a `#[repr(u8)]` enum over `1..=255`: only the bit patterns of `1..=255` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u8` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub struct PageId(__PageIdStorage);

    #[allow(unused_imports)]
    use super::*;
    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    #[repr(u8)]
    enum __PageIdStorage {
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
    impl __PageIdStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn __typekin_store(__raw: u8) -> Option<Self> {
            if (1 <= __raw) & (__raw <= 255) {
                return Some(unsafe {
                    core::mem::transmute::<u8, Self>(__raw)
                });
            }
            return None;
        }
    }
    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_page_id_31064660153b11b4 {
        (const $value: expr) => {
            const {
                match PageId::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_31064660153b11b4();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "PageId: literal not in 1..: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_31064660153B11B4: PageId =
                match PageId::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_31064660153b11b4();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "PageId: literal not in 1..: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_31064660153B11B4
        }};
    }
    #[doc = " Builds a [`PageId`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `page_id!(value)` uses a `const` item, checked by `cargo check`; `page_id!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_page_id_31064660153b11b4 as page_id;
    impl PageId {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_31064660153b11b4(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<PageId>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<PageId>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_page_id(self) -> u8;
        }
        trait __Make: __Seal {
            fn make(self) -> PageId;

            fn try_make(self) -> Result<PageId, u8>;
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for PageId {
            #[inline(always)]
            fn conv_page_id(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl __Make for PageId {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> PageId {
                let __raw = <Self as __Seal>::conv_page_id(self);
                return PageId::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageId, u8> {
                let __raw = <Self as __Seal>::conv_page_id(self);
                return PageId::_try_make(__raw);
            }
        }
        impl __Seal for u8 {
            #[inline(always)]
            fn conv_page_id(self) -> u8 {
                return self as u8;
            }
        }
        impl __Bit for u8 {}
        impl __Math for u8 {}
        impl __Rel for u8 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                __lhs: PageId,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: PageId,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                __lhs: PageId,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: PageId,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                __lhs: PageId,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: PageId,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                __lhs: PageId,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: PageId,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                __lhs: PageId,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: PageId,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitAndRhs {
            type Output;
            fn bitand(
                __lhs: PageId,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                __lhs: PageId,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitOrRhs {
            type Output;
            fn bitor(
                __lhs: PageId,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                __lhs: PageId,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitXorRhs {
            type Output;
            fn bitxor(
                __lhs: PageId,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                __lhs: PageId,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl PageId {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u8::BITS;
        }
        impl PageId {
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                __rhs: Self,
            ) -> u8 {
                return Self::raw(self).abs_diff(Self::raw(__rhs));
            }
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
            pub const fn rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return Self::_proven(Self::raw(self).isqrt());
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
                __base: Self,
            ) -> u32 {
                return Self::raw(self).ilog(Self::raw(__base));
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
                __base: Self,
            ) -> Option<u32> {
                return Self::raw(self).checked_ilog(Self::raw(__base));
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
            pub const fn rotate_left(
                self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rotate_left(__n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_left(
                self,
                __n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(__n)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_right(
                self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rotate_right(__n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_right(
                self,
                __n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(__n)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).swap_bytes());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).reverse_bits());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_be(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(__value: Self) -> Self {
                return Self::_result_or_panic(u8::from_be(Self::raw(__value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(__value: Self) -> Self {
                return Self::_result_or_panic(u8::from_le(Self::raw(__value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_le_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_div_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_div_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_rem_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_rem_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(__exp) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).midpoint(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(__rhs))) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shl(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(__rhs)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(__rhs)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).saturating_add(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_add(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_add(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_sub(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_sub(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).saturating_mul(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_mul(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_mul(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_div(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).saturating_div(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).saturating_pow(__exp)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_add(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).wrapping_add(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_sub(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).wrapping_sub(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_neg(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).wrapping_neg());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_neg(self) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_neg()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_mul(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_mul(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).wrapping_mul(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_div(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_rem(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_shl(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_shl(__rhs)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_shr(__rhs)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_pow(__exp)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(__exp));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_sub(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_neg(self) -> Self {
                return Self::_proven(Self::raw(self).strict_neg());
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_mul(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_add(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_add(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_sub(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_sub(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_neg(self) -> (Self, bool) {
                let (__value, __overflowed) = Self::raw(self).overflowing_neg();
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_mul(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_mul(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div_euclid(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem_euclid(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_shl(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shl(__rhs);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_shr(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shr(__rhs);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_pow(
                self,
                __exp: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_pow(__exp);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i8 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_multiple_of(
                self,
                __rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(__rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_power_of_two(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_ceil(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_ceil(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_multiple_of(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_multiple_of(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_add(
                self,
                __rhs: Self,
                __carry: bool,
            ) -> (Self, bool) {
                let (__value, __carry) =
                    Self::raw(self).carrying_add(Self::raw(__rhs), __carry);
                return (Self::_result_or_panic(__value), __carry);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn borrowing_sub(
                self,
                __rhs: Self,
                __borrow: bool,
            ) -> (Self, bool) {
                let (__value, __borrow) =
                    Self::raw(self).borrowing_sub(Self::raw(__rhs), __borrow);
                return (Self::_result_or_panic(__value), __borrow);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul(
                self,
                __rhs: Self,
                __carry: Self,
            ) -> (Self, Self) {
                let (__low, __high) = Self::raw(self)
                    .carrying_mul(Self::raw(__rhs), Self::raw(__carry));
                return (
                    Self::_result_or_panic(__low),
                    Self::_result_or_panic(__high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul_add(
                self,
                __rhs: Self,
                __carry: Self,
                __add: Self,
            ) -> (Self, Self) {
                let (__low, __high) = Self::raw(self).carrying_mul_add(
                    Self::raw(__rhs),
                    Self::raw(__carry),
                    Self::raw(__add),
                );
                return (
                    Self::_result_or_panic(__low),
                    Self::_result_or_panic(__high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_add<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __AddRhs>::Value>
            where
                __T: __AddRhs,
            {
                return <__T as __AddRhs>::checked_add(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_sub<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __SubRhs>::Value>
            where
                __T: __SubRhs,
            {
                return <__T as __SubRhs>::checked_sub(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_mul<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __MulRhs>::Value>
            where
                __T: __MulRhs,
            {
                return <__T as __MulRhs>::checked_mul(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_div<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __DivRhs>::Value>
            where
                __T: __DivRhs,
            {
                return <__T as __DivRhs>::checked_div(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_rem<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __RemRhs>::Value>
            where
                __T: __RemRhs,
            {
                return <__T as __RemRhs>::checked_rem(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitand<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __BitAndRhs>::Value>
            where
                __T: __BitAndRhs,
            {
                return <__T as __BitAndRhs>::checked_bitand(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitor<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __BitOrRhs>::Value>
            where
                __T: __BitOrRhs,
            {
                return <__T as __BitOrRhs>::checked_bitor(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitxor<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __BitXorRhs>::Value>
            where
                __T: __BitXorRhs,
            {
                return <__T as __BitXorRhs>::checked_bitxor(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shl(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match if __rhs > u32::MAX as usize {
                    None
                }
                else {
                    __lhs.checked_shl(__rhs as u32)
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match if __rhs > u32::MAX as usize {
                    None
                }
                else {
                    __lhs.checked_shr(__rhs as u32)
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_not(self) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match Some(!__lhs) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
        }
        impl PageId {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> PageId
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<PageId, u8>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let __it = Self::raw(self);
                return __it as usize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_isize(self) -> isize {
                let __it = Self::raw(self);
                return __it as isize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u8(self) -> u8 {
                let __it = Self::raw(self);
                return __it as u8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u16(self) -> u16 {
                let __it = Self::raw(self);
                return __it as u16;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u32(self) -> u32 {
                let __it = Self::raw(self);
                return __it as u32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u64(self) -> u64 {
                let __it = Self::raw(self);
                return __it as u64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u128(self) -> u128 {
                let __it = Self::raw(self);
                return __it as u128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i16(self) -> i16 {
                let __it = Self::raw(self);
                return __it as i16;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i32(self) -> i32 {
                let __it = Self::raw(self);
                return __it as i32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i64(self) -> i64 {
                let __it = Self::raw(self);
                return __it as i64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let __it = Self::raw(self);
                return __it as i128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f32(self) -> f32 {
                let __it = Self::raw(self);
                return __it as f32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let __it = Self::raw(self);
                return __it as f64;
            }
            #[inline(always)]
            pub fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, u8>
            where
                __F: FnOnce(u8) -> u8,
            {
                let __value = __function(Self::raw(self));
                if __value >= 1 {
                    if let Some(__value) =
                        __PageIdStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(u8) -> u8,
            {
                let __value = __function(Self::raw(self));
                if __value >= 1 {
                    if let Some(__value) =
                        __PageIdStorage::__typekin_store(__value)
                    {
                        return Self(__value);
                    }
                }
                core::panic!("PageId: map result not in 1..")
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let __r = Self::raw(self);
                let __t = __r as i8;
                let __s = __t as u8;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "1..";
            #[doc = " The smallest valid value."]
            pub const MIN: Self =
                Self(match __PageIdStorage::__typekin_store(1) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("PageId: value outside the stored range")
                    }
                });
            #[doc = " The largest valid value."]
            pub const MAX: Self =
                Self(match __PageIdStorage::__typekin_store(u8::MAX) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("PageId: value outside the stored range")
                    }
                });
            #[doc = " `__raw` clamped into the domain `1..`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: u8) -> Self {
                let __raw = if __raw < 1 { 1 } else { __raw };
                debug_assert!((__raw >= (1)), "typekin clamp violated",);
                return Self(match __PageIdStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("PageId: value outside the stored range")
                    }
                });
            }
            #[doc = " `__value` rounded half away from zero, then clamped into the domain `1..`; `None` only for NaN, and the infinities clamp to the ends."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_f64_clamped(__value: f64) -> Option<Self> {
                if __value.is_nan() {
                    return None;
                }
                let __rounded = if __value > -4503599627370496.0
                    && __value < 4503599627370496.0
                {
                    let __whole = __value as i64 as f64;
                    let __fraction = __value - __whole;
                    if __fraction >= 0.5 {
                        __whole + 1.0
                    }
                    else if __fraction <= -0.5 {
                        __whole - 1.0
                    }
                    else {
                        __whole
                    }
                }
                else {
                    __value
                };
                let __raw = __rounded as u8;
                let __raw = if __raw < 1 { 1 } else { __raw };
                debug_assert!((__raw >= (1)), "typekin clamp violated",);
                return Some(Self(
                    match __PageIdStorage::__typekin_store(__raw) {
                        Some(__value) => __value,
                        None => {
                            core::panic!(
                                "PageId: value outside the stored range"
                            )
                        }
                    },
                ));
            }
            #[inline(always)]
            pub const fn try_make(__it: u8) -> Result<Self, u8> {
                if __it >= 1 {
                    if let Some(__value) =
                        __PageIdStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: u8) -> Self {
                if __it >= 1 {
                    if let Some(__value) =
                        __PageIdStorage::__typekin_store(__it)
                    {
                        return Self(__value);
                    }
                }
                core::panic!("PageId: value not in 1..")
            }
            #[inline(always)]
            pub(self) fn _try_make(__it: u8) -> Result<Self, u8> {
                if __it >= 1 {
                    if let Some(__value) =
                        __PageIdStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(__raw: u8) -> Self {
                debug_assert!((__raw >= (1)), "typekin closure proof violated",);
                return Self(match __PageIdStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("PageId: value outside the stored range")
                    }
                });
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u8::BITS);
            #[doc = r" The values this type can hold, for typekin's proofs:"]
            #[doc = r" `Some((modulus, pieces))`, each piece"]
            #[doc = r" `(residue, lo_negative, lo, hi_negative, hi)` holding"]
            #[doc = r" `lo, lo + modulus, …, hi` (ends in sign and magnitude,"]
            #[doc = r" zero never negative), sorted by `(residue, lo)`. `None`"]
            #[doc = r" where the values have no such form; `WITHIN_NO_FORM`"]
            #[doc = r" says why. Per pointer width where they differ."]
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 1u128, false, 255u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = {
                let mut __table = [false; 256];
                let mut __index = 0;
                while __index < 256 {
                    let __value: u8 = __index as u8;
                    __table[__index] = __value >= 1;
                    __index += 1;
                }
                Some(__table)
            };
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(__value: u8) -> Option<Self> {
                if __value >= 1 {
                    if let Some(__value) =
                        __PageIdStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(__value: u8) -> Self {
                if __value >= 1 {
                    if let Some(__value) =
                        __PageIdStorage::__typekin_store(__value)
                    {
                        return Self(__value);
                    }
                }
                core::panic!("PageId: operation result not in 1..")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(__value: u8) -> Option<Self> {
                if __value >= 1 {
                    if let Some(__value) =
                        __PageIdStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(__value: u8) -> Option<Self> {
                return Some(Self::_proven(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl PageId {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl core::str::FromStr for PageId {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <u8 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                if __value >= 1 {
                    if let Some(__value) =
                        __PageIdStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(());
            }
        }
        impl Into<usize> for PageId {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        impl Into<isize> for PageId {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u8> for PageId {
            #[inline(always)]
            fn into(self) -> u8 {
                return Self::into_u8(self);
            }
        }
        impl Into<u16> for PageId {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        impl Into<u32> for PageId {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for PageId {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for PageId {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i16> for PageId {
            #[inline(always)]
            fn into(self) -> i16 {
                return Self::into_i16(self);
            }
        }
        impl Into<i32> for PageId {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for PageId {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for PageId {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for PageId {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for PageId {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl TryInto<i8> for PageId {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl core::fmt::Debug for PageId {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("PageId")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for PageId {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u8), __state);
            }
        }
        impl Eq for PageId {}
        impl Ord for PageId {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl __AddRhs for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: PageId,
                __rhs: PageId,
            ) -> Self::Output {
                let __lhs = PageId::raw(__lhs);
                let __rhs = PageId::raw(__rhs);
                let __value = __lhs + __rhs;
                let __value = PageId::_or_panic(__value);
                return __value;
            }
            type Value = PageId;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: PageId,
                __rhs: PageId,
            ) -> Option<Self::Value> {
                let __lhs = PageId::raw(__lhs);
                let __rhs = PageId::raw(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => PageId::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<PageId> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: PageId,
            ) -> Self::Output {
                return <PageId as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<PageId> for PageId {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: PageId,
            ) {
                *self = <PageId as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: PageId,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageId::raw(__lhs);
                let __rhs = __Seal::conv_page_id(__rhs);
                let __value = __lhs + __rhs;
                let __value = PageId::_or_panic(__value);
                return __value;
            }
            type Value = PageId;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: PageId,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageId::raw(__lhs);
                let __rhs = __Seal::conv_page_id(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => PageId::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u8> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u8> for PageId {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __AddRhs>::add(*self, __rhs);
            }
        }
        impl __SubRhs for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: PageId,
                __rhs: PageId,
            ) -> Self::Output {
                let __lhs = PageId::raw(__lhs);
                let __rhs = PageId::raw(__rhs);
                let __value = __lhs - __rhs;
                let __value = PageId::_or_panic(__value);
                return __value;
            }
            type Value = PageId;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: PageId,
                __rhs: PageId,
            ) -> Option<Self::Value> {
                let __lhs = PageId::raw(__lhs);
                let __rhs = PageId::raw(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => PageId::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<PageId> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: PageId,
            ) -> Self::Output {
                return <PageId as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<PageId> for PageId {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: PageId,
            ) {
                *self = <PageId as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: PageId,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageId::raw(__lhs);
                let __rhs = __Seal::conv_page_id(__rhs);
                let __value = __lhs - __rhs;
                let __value = PageId::_or_panic(__value);
                return __value;
            }
            type Value = PageId;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: PageId,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageId::raw(__lhs);
                let __rhs = __Seal::conv_page_id(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => PageId::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u8> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u8> for PageId {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl __MulRhs for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: PageId,
                __rhs: PageId,
            ) -> Self::Output {
                let __lhs = PageId::raw(__lhs);
                let __rhs = PageId::raw(__rhs);
                let __value = __lhs * __rhs;
                let __value = PageId::_or_panic(__value);
                return __value;
            }
            type Value = PageId;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: PageId,
                __rhs: PageId,
            ) -> Option<Self::Value> {
                let __lhs = PageId::raw(__lhs);
                let __rhs = PageId::raw(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => PageId::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<PageId> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: PageId,
            ) -> Self::Output {
                return <PageId as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<PageId> for PageId {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: PageId,
            ) {
                *self = <PageId as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: PageId,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageId::raw(__lhs);
                let __rhs = __Seal::conv_page_id(__rhs);
                let __value = __lhs * __rhs;
                let __value = PageId::_or_panic(__value);
                return __value;
            }
            type Value = PageId;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: PageId,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageId::raw(__lhs);
                let __rhs = __Seal::conv_page_id(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => PageId::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u8> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u8> for PageId {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl __DivRhs for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: PageId,
                __rhs: PageId,
            ) -> Self::Output {
                let __lhs = PageId::raw(__lhs);
                let __rhs = PageId::raw(__rhs);
                let __value = __lhs / __rhs;
                let __value = PageId::_or_panic(__value);
                return __value;
            }
            type Value = PageId;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: PageId,
                __rhs: PageId,
            ) -> Option<Self::Value> {
                let __lhs = PageId::raw(__lhs);
                let __rhs = PageId::raw(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => PageId::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<PageId> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: PageId,
            ) -> Self::Output {
                return <PageId as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<PageId> for PageId {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: PageId,
            ) {
                *self = <PageId as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: PageId,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageId::raw(__lhs);
                let __rhs = __Seal::conv_page_id(__rhs);
                let __value = __lhs / __rhs;
                let __value = PageId::_or_panic(__value);
                return __value;
            }
            type Value = PageId;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: PageId,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageId::raw(__lhs);
                let __rhs = __Seal::conv_page_id(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => PageId::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u8> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u8> for PageId {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __DivRhs>::div(*self, __rhs);
            }
        }
        impl __RemRhs for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: PageId,
                __rhs: PageId,
            ) -> Self::Output {
                let __lhs = PageId::raw(__lhs);
                let __rhs = PageId::raw(__rhs);
                let __value = __lhs % __rhs;
                let __value = PageId::_or_panic(__value);
                return __value;
            }
            type Value = PageId;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: PageId,
                __rhs: PageId,
            ) -> Option<Self::Value> {
                let __lhs = PageId::raw(__lhs);
                let __rhs = PageId::raw(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => PageId::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<PageId> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: PageId,
            ) -> Self::Output {
                return <PageId as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<PageId> for PageId {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: PageId,
            ) {
                *self = <PageId as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: PageId,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageId::raw(__lhs);
                let __rhs = __Seal::conv_page_id(__rhs);
                let __value = __lhs % __rhs;
                let __value = PageId::_or_panic(__value);
                return __value;
            }
            type Value = PageId;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: PageId,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageId::raw(__lhs);
                let __rhs = __Seal::conv_page_id(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => PageId::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u8> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u8> for PageId {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl __BitAndRhs for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: PageId,
                __rhs: PageId,
            ) -> Self::Output {
                let __lhs = PageId::raw(__lhs);
                let __rhs = PageId::raw(__rhs);
                let __value = __lhs & __rhs;
                let __value = PageId::_or_panic(__value);
                return __value;
            }
            type Value = PageId;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: PageId,
                __rhs: PageId,
            ) -> Option<Self::Value> {
                let __lhs = PageId::raw(__lhs);
                let __rhs = PageId::raw(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => PageId::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<PageId> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: PageId,
            ) -> Self::Output {
                return <PageId as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<PageId> for PageId {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: PageId,
            ) {
                *self = <PageId as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: PageId,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageId::raw(__lhs);
                let __rhs = __Seal::conv_page_id(__rhs);
                let __value = __lhs & __rhs;
                let __value = PageId::_or_panic(__value);
                return __value;
            }
            type Value = PageId;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: PageId,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageId::raw(__lhs);
                let __rhs = __Seal::conv_page_id(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => PageId::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u8> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u8> for PageId {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl __BitOrRhs for PageId {
            type Output = PageId;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: PageId,
                __rhs: PageId,
            ) -> Self::Output {
                let __lhs = PageId::raw(__lhs);
                let __rhs = PageId::raw(__rhs);
                let __value = __lhs | __rhs;
                let __value = PageId::_proven(__value);
                return __value;
            }
            type Value = PageId;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: PageId,
                __rhs: PageId,
            ) -> Option<Self::Value> {
                let __lhs = PageId::raw(__lhs);
                let __rhs = PageId::raw(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => PageId::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<PageId> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: PageId,
            ) -> Self::Output {
                return <PageId as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<PageId> for PageId {
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: PageId,
            ) {
                *self = <PageId as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = PageId;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: PageId,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageId::raw(__lhs);
                let __rhs = __Seal::conv_page_id(__rhs);
                let __value = __lhs | __rhs;
                let __value = PageId::_proven(__value);
                return __value;
            }
            type Value = PageId;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: PageId,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageId::raw(__lhs);
                let __rhs = __Seal::conv_page_id(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => PageId::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u8> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u8> for PageId {
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl __BitXorRhs for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: PageId,
                __rhs: PageId,
            ) -> Self::Output {
                let __lhs = PageId::raw(__lhs);
                let __rhs = PageId::raw(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = PageId::_or_panic(__value);
                return __value;
            }
            type Value = PageId;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: PageId,
                __rhs: PageId,
            ) -> Option<Self::Value> {
                let __lhs = PageId::raw(__lhs);
                let __rhs = PageId::raw(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => PageId::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<PageId> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: PageId,
            ) -> Self::Output {
                return <PageId as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<PageId> for PageId {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: PageId,
            ) {
                *self = <PageId as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: PageId,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageId::raw(__lhs);
                let __rhs = __Seal::conv_page_id(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = PageId::_or_panic(__value);
                return __value;
            }
            type Value = PageId;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: PageId,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageId::raw(__lhs);
                let __rhs = __Seal::conv_page_id(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => PageId::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u8> for PageId {
            type Output = PageId;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u8> for PageId {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl core::ops::Shl<usize> for PageId {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs << __rhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::ops::ShlAssign<usize> for PageId {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs << __rhs;
                *self = Self::_or_panic(__value);
            }
        }
        impl core::ops::Shr<usize> for PageId {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs >> __rhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::ops::ShrAssign<usize> for PageId {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs >> __rhs;
                *self = Self::_or_panic(__value);
            }
        }
        impl core::ops::Not for PageId {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = !__lhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::fmt::Binary for PageId {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for PageId {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for PageId {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for PageId {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<u8> for PageId
        where
            u8: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u8,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <u8 as __Seal>::conv_page_id(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<u8> for PageId
        where
            u8: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <u8 as __Seal>::conv_page_id(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self) < <u8 as __Seal>::conv_page_id(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    <= <u8 as __Seal>::conv_page_id(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self) > <u8 as __Seal>::conv_page_id(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    >= <u8 as __Seal>::conv_page_id(*__rhs);
            }
        }
        impl PartialOrd for PageId {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &Self,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = Self::raw(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) < Self::raw(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) <= Self::raw(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) > Self::raw(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) >= Self::raw(*__rhs);
            }
        }
    };
}
#[allow(unused_imports)]
pub use __page_id::PageId;
#[allow(unused_imports)]
pub use __page_id::page_id;

#[doc(hidden)]
mod __version {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `..64`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as a `#[repr(u8)]` enum over `0..=63`: only the bit patterns of `0..=63` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u8` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub struct Version(__VersionStorage);

    #[allow(unused_imports)]
    use super::*;
    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    #[repr(u8)]
    enum __VersionStorage {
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
    impl __VersionStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn __typekin_store(__raw: u8) -> Option<Self> {
            if (0 <= __raw) & (__raw <= 63) {
                return Some(unsafe {
                    core::mem::transmute::<u8, Self>(__raw)
                });
            }
            return None;
        }
    }
    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_version_aaf8c3070a588f18 {
        (const $value: expr) => {
            const {
                match Version::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_aaf8c3070a588f18();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Version: literal not in ..64: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_AAF8C3070A588F18: Version =
                match Version::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_aaf8c3070a588f18();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Version: literal not in ..64: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_AAF8C3070A588F18
        }};
    }
    #[doc = " Builds a [`Version`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `version!(value)` uses a `const` item, checked by `cargo check`; `version!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_version_aaf8c3070a588f18 as version;
    impl Version {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_aaf8c3070a588f18(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Version>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Version>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_version(self) -> u8;
        }
        trait __Make: __Seal {
            fn make(self) -> Version;

            fn try_make(self) -> Result<Version, u8>;
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for Version {
            #[inline(always)]
            fn conv_version(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl __Make for Version {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Version {
                let __raw = <Self as __Seal>::conv_version(self);
                return Version::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Version, u8> {
                let __raw = <Self as __Seal>::conv_version(self);
                return Version::_try_make(__raw);
            }
        }
        impl __Seal for u8 {
            #[inline(always)]
            fn conv_version(self) -> u8 {
                return self as u8;
            }
        }
        impl __Bit for u8 {}
        impl __Math for u8 {}
        impl __Rel for u8 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                __lhs: Version,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: Version,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                __lhs: Version,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: Version,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                __lhs: Version,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: Version,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                __lhs: Version,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: Version,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                __lhs: Version,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: Version,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitAndRhs {
            type Output;
            fn bitand(
                __lhs: Version,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                __lhs: Version,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitOrRhs {
            type Output;
            fn bitor(
                __lhs: Version,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                __lhs: Version,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitXorRhs {
            type Output;
            fn bitxor(
                __lhs: Version,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                __lhs: Version,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Version {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u8::BITS;
        }
        impl Version {
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                __rhs: Self,
            ) -> u8 {
                return Self::raw(self).abs_diff(Self::raw(__rhs));
            }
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
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).rem_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).div_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return Self::_proven(Self::raw(self).isqrt());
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
                __base: Self,
            ) -> u32 {
                return Self::raw(self).ilog(Self::raw(__base));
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
                __base: Self,
            ) -> Option<u32> {
                return Self::raw(self).checked_ilog(Self::raw(__base));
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
            pub const fn rotate_left(
                self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rotate_left(__n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_left(
                self,
                __n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(__n)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_right(
                self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rotate_right(__n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_right(
                self,
                __n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(__n)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).swap_bytes());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).reverse_bits());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_be(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(__value: Self) -> Self {
                return Self::_result_or_panic(u8::from_be(Self::raw(__value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(__value: Self) -> Self {
                return Self::_result_or_panic(u8::from_le(Self::raw(__value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_le_bytes(__bytes));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_div_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rem_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_rem_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(__exp) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).midpoint(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(__rhs))) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shl(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(__rhs)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).unbounded_shr(__rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(__rhs)) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_add(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_add(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).saturating_sub(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_sub(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_sub(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_mul(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_mul(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_mul(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).saturating_div(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_div(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).saturating_div(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).saturating_pow(__exp)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_add(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).wrapping_add(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_sub(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).wrapping_sub(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_neg(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).wrapping_neg());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_neg(self) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_neg()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_mul(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_mul(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).wrapping_mul(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).wrapping_div(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_div(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).wrapping_rem(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_rem(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_shl(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_shl(__rhs)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).wrapping_shr(__rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_shr(__rhs)) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_pow(__exp)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(__exp));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_add(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_sub(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_neg(self) -> Self {
                return Self::_proven(Self::raw(self).strict_neg());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_mul(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_div(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_rem(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_div_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_shl(__rhs),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).strict_shr(__rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_add(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_add(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_sub(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_sub(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_neg(self) -> (Self, bool) {
                let (__value, __overflowed) = Self::raw(self).overflowing_neg();
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_mul(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_mul(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div(Self::raw(__rhs));
                return (Self::_proven(__value), __overflowed);
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem(Self::raw(__rhs));
                return (Self::_proven(__value), __overflowed);
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div_euclid(Self::raw(__rhs));
                return (Self::_proven(__value), __overflowed);
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem_euclid(Self::raw(__rhs));
                return (Self::_proven(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_shl(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shl(__rhs);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_shr(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shr(__rhs);
                return (Self::_proven(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_pow(
                self,
                __exp: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_pow(__exp);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i8 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_multiple_of(
                self,
                __rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(__rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_power_of_two(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_ceil(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_ceil(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_multiple_of(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_multiple_of(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_add(
                self,
                __rhs: Self,
                __carry: bool,
            ) -> (Self, bool) {
                let (__value, __carry) =
                    Self::raw(self).carrying_add(Self::raw(__rhs), __carry);
                return (Self::_result_or_panic(__value), __carry);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn borrowing_sub(
                self,
                __rhs: Self,
                __borrow: bool,
            ) -> (Self, bool) {
                let (__value, __borrow) =
                    Self::raw(self).borrowing_sub(Self::raw(__rhs), __borrow);
                return (Self::_result_or_panic(__value), __borrow);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul(
                self,
                __rhs: Self,
                __carry: Self,
            ) -> (Self, Self) {
                let (__low, __high) = Self::raw(self)
                    .carrying_mul(Self::raw(__rhs), Self::raw(__carry));
                return (
                    Self::_result_or_panic(__low),
                    Self::_result_or_panic(__high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul_add(
                self,
                __rhs: Self,
                __carry: Self,
                __add: Self,
            ) -> (Self, Self) {
                let (__low, __high) = Self::raw(self).carrying_mul_add(
                    Self::raw(__rhs),
                    Self::raw(__carry),
                    Self::raw(__add),
                );
                return (
                    Self::_result_or_panic(__low),
                    Self::_result_or_panic(__high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_add<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __AddRhs>::Value>
            where
                __T: __AddRhs,
            {
                return <__T as __AddRhs>::checked_add(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_sub<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __SubRhs>::Value>
            where
                __T: __SubRhs,
            {
                return <__T as __SubRhs>::checked_sub(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_mul<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __MulRhs>::Value>
            where
                __T: __MulRhs,
            {
                return <__T as __MulRhs>::checked_mul(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_div<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __DivRhs>::Value>
            where
                __T: __DivRhs,
            {
                return <__T as __DivRhs>::checked_div(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_rem<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __RemRhs>::Value>
            where
                __T: __RemRhs,
            {
                return <__T as __RemRhs>::checked_rem(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitand<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __BitAndRhs>::Value>
            where
                __T: __BitAndRhs,
            {
                return <__T as __BitAndRhs>::checked_bitand(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitor<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __BitOrRhs>::Value>
            where
                __T: __BitOrRhs,
            {
                return <__T as __BitOrRhs>::checked_bitor(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitxor<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __BitXorRhs>::Value>
            where
                __T: __BitXorRhs,
            {
                return <__T as __BitXorRhs>::checked_bitxor(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shl(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match if __rhs > u32::MAX as usize {
                    None
                }
                else {
                    __lhs.checked_shl(__rhs as u32)
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match if __rhs > u32::MAX as usize {
                    None
                }
                else {
                    __lhs.checked_shr(__rhs as u32)
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_not(self) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match Some(!__lhs) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
        }
        impl Version {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Version
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Version, u8>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let __it = Self::raw(self);
                return __it as usize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_isize(self) -> isize {
                let __it = Self::raw(self);
                return __it as isize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u8(self) -> u8 {
                let __it = Self::raw(self);
                return __it as u8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u16(self) -> u16 {
                let __it = Self::raw(self);
                return __it as u16;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u32(self) -> u32 {
                let __it = Self::raw(self);
                return __it as u32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u64(self) -> u64 {
                let __it = Self::raw(self);
                return __it as u64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u128(self) -> u128 {
                let __it = Self::raw(self);
                return __it as u128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i8(self) -> i8 {
                let __it = Self::raw(self);
                return __it as i8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i16(self) -> i16 {
                let __it = Self::raw(self);
                return __it as i16;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i32(self) -> i32 {
                let __it = Self::raw(self);
                return __it as i32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i64(self) -> i64 {
                let __it = Self::raw(self);
                return __it as i64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let __it = Self::raw(self);
                return __it as i128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f32(self) -> f32 {
                let __it = Self::raw(self);
                return __it as f32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let __it = Self::raw(self);
                return __it as f64;
            }
            #[inline(always)]
            pub fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, u8>
            where
                __F: FnOnce(u8) -> u8,
            {
                let __value = __function(Self::raw(self));
                if __value < 64 {
                    if let Some(__value) =
                        __VersionStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(u8) -> u8,
            {
                let __value = __function(Self::raw(self));
                if __value < 64 {
                    if let Some(__value) =
                        __VersionStorage::__typekin_store(__value)
                    {
                        return Self(__value);
                    }
                }
                core::panic!("Version: map result not in ..64")
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "..64";
            #[doc = " The smallest valid value."]
            pub const MIN: Self =
                Self(match __VersionStorage::__typekin_store(u8::MIN) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Version: value outside the stored range")
                    }
                });
            #[doc = " The largest valid value."]
            pub const MAX: Self =
                Self(match __VersionStorage::__typekin_store(63) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Version: value outside the stored range")
                    }
                });
            #[doc = " `__raw` clamped into the domain `..64`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: u8) -> Self {
                let __raw = if __raw > 63 { 63 } else { __raw };
                debug_assert!((__raw < (64)), "typekin clamp violated",);
                return Self(match __VersionStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Version: value outside the stored range")
                    }
                });
            }
            #[doc = " `__value` rounded half away from zero, then clamped into the domain `..64`; `None` only for NaN, and the infinities clamp to the ends."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_f64_clamped(__value: f64) -> Option<Self> {
                if __value.is_nan() {
                    return None;
                }
                let __rounded = if __value > -4503599627370496.0
                    && __value < 4503599627370496.0
                {
                    let __whole = __value as i64 as f64;
                    let __fraction = __value - __whole;
                    if __fraction >= 0.5 {
                        __whole + 1.0
                    }
                    else if __fraction <= -0.5 {
                        __whole - 1.0
                    }
                    else {
                        __whole
                    }
                }
                else {
                    __value
                };
                let __raw = __rounded as u8;
                let __raw = if __raw > 63 { 63 } else { __raw };
                debug_assert!((__raw < (64)), "typekin clamp violated",);
                return Some(Self(
                    match __VersionStorage::__typekin_store(__raw) {
                        Some(__value) => __value,
                        None => {
                            core::panic!(
                                "Version: value outside the stored range"
                            )
                        }
                    },
                ));
            }
            #[inline(always)]
            pub const fn try_make(__it: u8) -> Result<Self, u8> {
                if __it < 64 {
                    if let Some(__value) =
                        __VersionStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: u8) -> Self {
                if __it < 64 {
                    if let Some(__value) =
                        __VersionStorage::__typekin_store(__it)
                    {
                        return Self(__value);
                    }
                }
                core::panic!("Version: value not in ..64")
            }
            #[inline(always)]
            pub(self) fn _try_make(__it: u8) -> Result<Self, u8> {
                if __it < 64 {
                    if let Some(__value) =
                        __VersionStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(__raw: u8) -> Self {
                debug_assert!((__raw < (64)), "typekin closure proof violated",);
                return Self(match __VersionStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Version: value outside the stored range")
                    }
                });
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u8::BITS);
            #[doc = r" The values this type can hold, for typekin's proofs:"]
            #[doc = r" `Some((modulus, pieces))`, each piece"]
            #[doc = r" `(residue, lo_negative, lo, hi_negative, hi)` holding"]
            #[doc = r" `lo, lo + modulus, …, hi` (ends in sign and magnitude,"]
            #[doc = r" zero never negative), sorted by `(residue, lo)`. `None`"]
            #[doc = r" where the values have no such form; `WITHIN_NO_FORM`"]
            #[doc = r" says why. Per pointer width where they differ."]
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 63u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = {
                let mut __table = [false; 256];
                let mut __index = 0;
                while __index < 256 {
                    let __value: u8 = __index as u8;
                    __table[__index] = __value < 64;
                    __index += 1;
                }
                Some(__table)
            };
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(__value: u8) -> Option<Self> {
                if __value < 64 {
                    if let Some(__value) =
                        __VersionStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(__value: u8) -> Self {
                if __value < 64 {
                    if let Some(__value) =
                        __VersionStorage::__typekin_store(__value)
                    {
                        return Self(__value);
                    }
                }
                core::panic!("Version: operation result not in ..64")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(__value: u8) -> Option<Self> {
                if __value < 64 {
                    if let Some(__value) =
                        __VersionStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(__value: u8) -> Option<Self> {
                return Some(Self::_proven(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Version {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl core::str::FromStr for Version {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <u8 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                if __value < 64 {
                    if let Some(__value) =
                        __VersionStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(());
            }
        }
        impl Into<usize> for Version {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        impl Into<isize> for Version {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u8> for Version {
            #[inline(always)]
            fn into(self) -> u8 {
                return Self::into_u8(self);
            }
        }
        impl Into<u16> for Version {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        impl Into<u32> for Version {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for Version {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for Version {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i8> for Version {
            #[inline(always)]
            fn into(self) -> i8 {
                return Self::into_i8(self);
            }
        }
        impl Into<i16> for Version {
            #[inline(always)]
            fn into(self) -> i16 {
                return Self::into_i16(self);
            }
        }
        impl Into<i32> for Version {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for Version {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for Version {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for Version {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for Version {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl core::fmt::Debug for Version {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("Version")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for Version {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u8), __state);
            }
        }
        impl Eq for Version {}
        impl Ord for Version {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl __AddRhs for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Version,
                __rhs: Version,
            ) -> Self::Output {
                let __lhs = Version::raw(__lhs);
                let __rhs = Version::raw(__rhs);
                let __value = __lhs + __rhs;
                let __value = Version::_or_panic(__value);
                return __value;
            }
            type Value = Version;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Version,
                __rhs: Version,
            ) -> Option<Self::Value> {
                let __lhs = Version::raw(__lhs);
                let __rhs = Version::raw(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Version::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<Version> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: Version,
            ) -> Self::Output {
                return <Version as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Version> for Version {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: Version,
            ) {
                *self = <Version as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Version,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Version::raw(__lhs);
                let __rhs = __Seal::conv_version(__rhs);
                let __value = __lhs + __rhs;
                let __value = Version::_or_panic(__value);
                return __value;
            }
            type Value = Version;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Version,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Version::raw(__lhs);
                let __rhs = __Seal::conv_version(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Version::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u8> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u8> for Version {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __AddRhs>::add(*self, __rhs);
            }
        }
        impl __SubRhs for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Version,
                __rhs: Version,
            ) -> Self::Output {
                let __lhs = Version::raw(__lhs);
                let __rhs = Version::raw(__rhs);
                let __value = __lhs - __rhs;
                let __value = Version::_or_panic(__value);
                return __value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Version,
                __rhs: Version,
            ) -> Option<Self::Value> {
                let __lhs = Version::raw(__lhs);
                let __rhs = Version::raw(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Version::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Version> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: Version,
            ) -> Self::Output {
                return <Version as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Version> for Version {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: Version,
            ) {
                *self = <Version as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Version,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Version::raw(__lhs);
                let __rhs = __Seal::conv_version(__rhs);
                let __value = __lhs - __rhs;
                let __value = Version::_or_panic(__value);
                return __value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Version,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Version::raw(__lhs);
                let __rhs = __Seal::conv_version(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Version::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u8> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u8> for Version {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl __MulRhs for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Version,
                __rhs: Version,
            ) -> Self::Output {
                let __lhs = Version::raw(__lhs);
                let __rhs = Version::raw(__rhs);
                let __value = __lhs * __rhs;
                let __value = Version::_or_panic(__value);
                return __value;
            }
            type Value = Version;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Version,
                __rhs: Version,
            ) -> Option<Self::Value> {
                let __lhs = Version::raw(__lhs);
                let __rhs = Version::raw(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Version::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<Version> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: Version,
            ) -> Self::Output {
                return <Version as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Version> for Version {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: Version,
            ) {
                *self = <Version as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Version,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Version::raw(__lhs);
                let __rhs = __Seal::conv_version(__rhs);
                let __value = __lhs * __rhs;
                let __value = Version::_or_panic(__value);
                return __value;
            }
            type Value = Version;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Version,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Version::raw(__lhs);
                let __rhs = __Seal::conv_version(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Version::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u8> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u8> for Version {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl __DivRhs for Version {
            type Output = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Version,
                __rhs: Version,
            ) -> Self::Output {
                let __lhs = Version::raw(__lhs);
                let __rhs = Version::raw(__rhs);
                let __value = __lhs / __rhs;
                let __value = Version::_proven(__value);
                return __value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Version,
                __rhs: Version,
            ) -> Option<Self::Value> {
                let __lhs = Version::raw(__lhs);
                let __rhs = Version::raw(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Version::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<Version> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: Version,
            ) -> Self::Output {
                return <Version as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Version> for Version {
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: Version,
            ) {
                *self = <Version as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Version,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Version::raw(__lhs);
                let __rhs = __Seal::conv_version(__rhs);
                let __value = __lhs / __rhs;
                let __value = Version::_proven(__value);
                return __value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Version,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Version::raw(__lhs);
                let __rhs = __Seal::conv_version(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Version::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u8> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u8> for Version {
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __DivRhs>::div(*self, __rhs);
            }
        }
        impl __RemRhs for Version {
            type Output = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: Version,
                __rhs: Version,
            ) -> Self::Output {
                let __lhs = Version::raw(__lhs);
                let __rhs = Version::raw(__rhs);
                let __value = __lhs % __rhs;
                let __value = Version::_proven(__value);
                return __value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: Version,
                __rhs: Version,
            ) -> Option<Self::Value> {
                let __lhs = Version::raw(__lhs);
                let __rhs = Version::raw(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => Version::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<Version> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: Version,
            ) -> Self::Output {
                return <Version as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<Version> for Version {
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: Version,
            ) {
                *self = <Version as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: Version,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Version::raw(__lhs);
                let __rhs = __Seal::conv_version(__rhs);
                let __value = __lhs % __rhs;
                let __value = Version::_proven(__value);
                return __value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: Version,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Version::raw(__lhs);
                let __rhs = __Seal::conv_version(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => Version::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u8> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u8> for Version {
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl __BitAndRhs for Version {
            type Output = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: Version,
                __rhs: Version,
            ) -> Self::Output {
                let __lhs = Version::raw(__lhs);
                let __rhs = Version::raw(__rhs);
                let __value = __lhs & __rhs;
                let __value = Version::_proven(__value);
                return __value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: Version,
                __rhs: Version,
            ) -> Option<Self::Value> {
                let __lhs = Version::raw(__lhs);
                let __rhs = Version::raw(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => Version::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<Version> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: Version,
            ) -> Self::Output {
                return <Version as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<Version> for Version {
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: Version,
            ) {
                *self = <Version as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: Version,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Version::raw(__lhs);
                let __rhs = __Seal::conv_version(__rhs);
                let __value = __lhs & __rhs;
                let __value = Version::_proven(__value);
                return __value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: Version,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Version::raw(__lhs);
                let __rhs = __Seal::conv_version(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => Version::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u8> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u8> for Version {
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl __BitOrRhs for Version {
            type Output = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: Version,
                __rhs: Version,
            ) -> Self::Output {
                let __lhs = Version::raw(__lhs);
                let __rhs = Version::raw(__rhs);
                let __value = __lhs | __rhs;
                let __value = Version::_proven(__value);
                return __value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: Version,
                __rhs: Version,
            ) -> Option<Self::Value> {
                let __lhs = Version::raw(__lhs);
                let __rhs = Version::raw(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => Version::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<Version> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: Version,
            ) -> Self::Output {
                return <Version as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<Version> for Version {
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: Version,
            ) {
                *self = <Version as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: Version,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Version::raw(__lhs);
                let __rhs = __Seal::conv_version(__rhs);
                let __value = __lhs | __rhs;
                let __value = Version::_or_panic(__value);
                return __value;
            }
            type Value = Version;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: Version,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Version::raw(__lhs);
                let __rhs = __Seal::conv_version(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => Version::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u8> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u8> for Version {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl __BitXorRhs for Version {
            type Output = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: Version,
                __rhs: Version,
            ) -> Self::Output {
                let __lhs = Version::raw(__lhs);
                let __rhs = Version::raw(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = Version::_proven(__value);
                return __value;
            }
            type Value = Version;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: Version,
                __rhs: Version,
            ) -> Option<Self::Value> {
                let __lhs = Version::raw(__lhs);
                let __rhs = Version::raw(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => Version::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<Version> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: Version,
            ) -> Self::Output {
                return <Version as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<Version> for Version {
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: Version,
            ) {
                *self = <Version as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: Version,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Version::raw(__lhs);
                let __rhs = __Seal::conv_version(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = Version::_or_panic(__value);
                return __value;
            }
            type Value = Version;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: Version,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Version::raw(__lhs);
                let __rhs = __Seal::conv_version(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => Version::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u8> for Version {
            type Output = Version;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u8> for Version {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl core::ops::Shl<usize> for Version {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs << __rhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::ops::ShlAssign<usize> for Version {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs << __rhs;
                *self = Self::_or_panic(__value);
            }
        }
        impl core::ops::Shr<usize> for Version {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs >> __rhs;
                return Self::_proven(__value);
            }
        }
        impl core::ops::ShrAssign<usize> for Version {
            #[doc = " Cannot fail validation: every result lies in the domain `..64` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs >> __rhs;
                *self = Self::_proven(__value);
            }
        }
        impl core::ops::Not for Version {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = !__lhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::fmt::Binary for Version {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for Version {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for Version {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for Version {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<u8> for Version
        where
            u8: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u8,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <u8 as __Seal>::conv_version(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<u8> for Version
        where
            u8: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <u8 as __Seal>::conv_version(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self) < <u8 as __Seal>::conv_version(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    <= <u8 as __Seal>::conv_version(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self) > <u8 as __Seal>::conv_version(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    >= <u8 as __Seal>::conv_version(*__rhs);
            }
        }
        impl PartialOrd for Version {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &Self,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = Self::raw(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) < Self::raw(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) <= Self::raw(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) > Self::raw(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) >= Self::raw(*__rhs);
            }
        }
    };
}
#[allow(unused_imports)]
pub use __version::Version;
#[allow(unused_imports)]
pub use __version::version;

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
    #[allow(unused_imports)]
    use super::*;
    #[derive(
        ::core::clone::Clone, ::core::cmp::PartialEq, ::core::marker::Copy,
    )]
    #[repr(transparent)]
    pub struct PageStateValue(u8);

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        #[allow(clippy::unnecessary_cast)]
        const KNOWN: u8 =
            0 as u8 | PageState::Dirty as u8 | PageState::Pinned as u8;
        if !(size_of::<PageStateValue>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<PageStateValue>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_page_state_value(self) -> u8;
        }
        trait __Make: __Seal {
            fn make(self) -> PageStateValue;

            fn try_make(self) -> Result<PageStateValue, u8>;
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for PageStateValue {
            #[inline(always)]
            fn conv_page_state_value(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl __Seal for PageState {
            #[inline(always)]
            fn conv_page_state_value(self) -> u8 {
                return PageState::raw(self);
            }
        }
        impl __Bit for PageState {}
        impl __Make for PageState {
            #[inline(always)]
            fn make(self) -> PageStateValue {
                let __raw = <Self as __Seal>::conv_page_state_value(self);
                return PageStateValue::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageStateValue, u8> {
                let __raw = <Self as __Seal>::conv_page_state_value(self);
                return PageStateValue::_try_make(__raw);
            }
        }
        impl __Make for PageStateValue {
            #[inline(always)]
            fn make(self) -> PageStateValue {
                let __raw = <Self as __Seal>::conv_page_state_value(self);
                return PageStateValue::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageStateValue, u8> {
                let __raw = <Self as __Seal>::conv_page_state_value(self);
                return PageStateValue::_try_make(__raw);
            }
        }
        impl __Seal for u8 {
            #[inline(always)]
            fn conv_page_state_value(self) -> u8 {
                return self as u8;
            }
        }
        impl __Bit for u8 {}
        impl __Make for u8 {
            #[inline(always)]
            fn make(self) -> PageStateValue {
                let __raw = <Self as __Seal>::conv_page_state_value(self);
                return PageStateValue::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PageStateValue, u8> {
                let __raw = <Self as __Seal>::conv_page_state_value(self);
                return PageStateValue::_try_make(__raw);
            }
        }
        impl __Math for u8 {}
        impl __Rel for u8 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                __lhs: PageStateValue,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: PageStateValue,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                __lhs: PageStateValue,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: PageStateValue,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                __lhs: PageStateValue,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: PageStateValue,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                __lhs: PageStateValue,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: PageStateValue,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                __lhs: PageStateValue,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: PageStateValue,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitAndRhs {
            type Output;
            fn bitand(
                __lhs: PageStateValue,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitOrRhs {
            type Output;
            fn bitor(
                __lhs: PageStateValue,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitXorRhs {
            type Output;
            fn bitxor(
                __lhs: PageStateValue,
                __rhs: Self,
            ) -> Self::Output;
        }
        impl PageStateValue {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u8::BITS;
        }
        impl PageStateValue {
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                __rhs: Self,
            ) -> u8 {
                return Self::raw(self).abs_diff(Self::raw(__rhs));
            }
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
            pub const fn rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).isqrt());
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
                __base: Self,
            ) -> u32 {
                return Self::raw(self).ilog(Self::raw(__base));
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
                __base: Self,
            ) -> Option<u32> {
                return Self::raw(self).checked_ilog(Self::raw(__base));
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
            pub const fn rotate_left(
                self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rotate_left(__n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn rotate_right(
                self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rotate_right(__n),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn swap_bytes(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).swap_bytes());
            }
            #[must_use]
            #[inline(always)]
            pub const fn reverse_bits(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).reverse_bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_highest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_lowest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be(__value: Self) -> Self {
                return Self::_result_or_panic(u8::from_be(Self::raw(__value)));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le(__value: Self) -> Self {
                return Self::_result_or_panic(u8::from_le(Self::raw(__value)));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_ne_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_le_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_div_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_div_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_rem_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_rem_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(__exp) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn midpoint(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).midpoint(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_mul(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_saturating_div(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).saturating_div(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_neg(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).wrapping_neg());
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_mul(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_wrapping_div(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_wrapping_rem(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(__exp));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_neg(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_neg());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_mul(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_add(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_add(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_sub(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_sub(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_neg(self) -> (Self, bool) {
                let (__value, __overflowed) = Self::raw(self).overflowing_neg();
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_mul(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_mul(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div_euclid(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem_euclid(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_shl(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shl(__rhs);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_shr(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shr(__rhs);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_pow(
                self,
                __exp: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_pow(__exp);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i8 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_multiple_of(
                self,
                __rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(__rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_power_of_two(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_ceil(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_div_ceil(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_multiple_of(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_multiple_of(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn carrying_add(
                self,
                __rhs: Self,
                __carry: bool,
            ) -> (Self, bool) {
                let (__value, __carry) =
                    Self::raw(self).carrying_add(Self::raw(__rhs), __carry);
                return (Self::_result_or_panic(__value), __carry);
            }
            #[must_use]
            #[inline(always)]
            pub fn borrowing_sub(
                self,
                __rhs: Self,
                __borrow: bool,
            ) -> (Self, bool) {
                let (__value, __borrow) =
                    Self::raw(self).borrowing_sub(Self::raw(__rhs), __borrow);
                return (Self::_result_or_panic(__value), __borrow);
            }
            #[must_use]
            #[inline(always)]
            pub fn carrying_mul(
                self,
                __rhs: Self,
                __carry: Self,
            ) -> (Self, Self) {
                let (__low, __high) = Self::raw(self)
                    .carrying_mul(Self::raw(__rhs), Self::raw(__carry));
                return (
                    Self::_result_or_panic(__low),
                    Self::_result_or_panic(__high),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn carrying_mul_add(
                self,
                __rhs: Self,
                __carry: Self,
                __add: Self,
            ) -> (Self, Self) {
                let (__low, __high) = Self::raw(self).carrying_mul_add(
                    Self::raw(__rhs),
                    Self::raw(__carry),
                    Self::raw(__add),
                );
                return (
                    Self::_result_or_panic(__low),
                    Self::_result_or_panic(__high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_add<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __AddRhs>::Value>
            where
                __T: __AddRhs,
            {
                return <__T as __AddRhs>::checked_add(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_sub<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __SubRhs>::Value>
            where
                __T: __SubRhs,
            {
                return <__T as __SubRhs>::checked_sub(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_mul<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __MulRhs>::Value>
            where
                __T: __MulRhs,
            {
                return <__T as __MulRhs>::checked_mul(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_div<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __DivRhs>::Value>
            where
                __T: __DivRhs,
            {
                return <__T as __DivRhs>::checked_div(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_rem<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __RemRhs>::Value>
            where
                __T: __RemRhs,
            {
                return <__T as __RemRhs>::checked_rem(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shl(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match if __rhs > u32::MAX as usize {
                    None
                }
                else {
                    __lhs.checked_shl(__rhs as u32)
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shr(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match if __rhs > u32::MAX as usize {
                    None
                }
                else {
                    __lhs.checked_shr(__rhs as u32)
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
        }
        impl PageStateValue {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> PageStateValue
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<PageStateValue, u8>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(__it: u8) -> PageStateValue {
                return Self::_or_panic(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let __it = Self::raw(self);
                return __it as usize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_isize(self) -> isize {
                let __it = Self::raw(self);
                return __it as isize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u8(self) -> u8 {
                let __it = Self::raw(self);
                return __it as u8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u16(self) -> u16 {
                let __it = Self::raw(self);
                return __it as u16;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u32(self) -> u32 {
                let __it = Self::raw(self);
                return __it as u32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u64(self) -> u64 {
                let __it = Self::raw(self);
                return __it as u64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u128(self) -> u128 {
                let __it = Self::raw(self);
                return __it as u128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i16(self) -> i16 {
                let __it = Self::raw(self);
                return __it as i16;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i32(self) -> i32 {
                let __it = Self::raw(self);
                return __it as i32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i64(self) -> i64 {
                let __it = Self::raw(self);
                return __it as i64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let __it = Self::raw(self);
                return __it as i128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f32(self) -> f32 {
                let __it = Self::raw(self);
                return __it as f32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let __it = Self::raw(self);
                return __it as f64;
            }
            #[inline(always)]
            pub fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, u8>
            where
                __F: FnOnce(u8) -> u8,
            {
                let __value = __function(Self::raw(self));
                return Ok(Self(__value));
            }
            #[must_use]
            #[inline(always)]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(u8) -> u8,
            {
                let __value = __function(Self::raw(self));
                return Self(__value);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let __r = Self::raw(self);
                let __t = __r as i8;
                let __s = __t as u8;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_make(__it: u8) -> Result<Self, u8> {
                return Ok(Self::_or_panic(__it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(__it: u8) -> Self {
                return Self(__it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(__it: u8) -> Result<Self, u8> {
                return Ok(Self::_or_panic(__it));
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u8::BITS);
            #[doc = r" The values this type can hold, for typekin's proofs:"]
            #[doc = r" `Some((modulus, pieces))`, each piece"]
            #[doc = r" `(residue, lo_negative, lo, hi_negative, hi)` holding"]
            #[doc = r" `lo, lo + modulus, …, hi` (ends in sign and magnitude,"]
            #[doc = r" zero never negative), sorted by `(residue, lo)`. `None`"]
            #[doc = r" where the values have no such form; `WITHIN_NO_FORM`"]
            #[doc = r" says why. Per pointer width where they differ."]
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 255u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = Some([true; 256]);
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(__value: u8) -> Option<Self> {
                return Some(Self(__value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _result_or_panic(__value: u8) -> Self {
                return Self(__value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(__value: u8) -> Option<Self> {
                return Some(Self(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl PageStateValue {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl AsRef<u8> for PageStateValue {
            #[inline(always)]
            fn as_ref(&self) -> &u8 {
                return &self.0;
            }
        }
        impl Into<usize> for PageStateValue {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        impl Into<isize> for PageStateValue {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u8> for PageStateValue {
            #[inline(always)]
            fn into(self) -> u8 {
                return Self::into_u8(self);
            }
        }
        impl Into<u16> for PageStateValue {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        impl Into<u32> for PageStateValue {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for PageStateValue {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for PageStateValue {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i16> for PageStateValue {
            #[inline(always)]
            fn into(self) -> i16 {
                return Self::into_i16(self);
            }
        }
        impl Into<i32> for PageStateValue {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for PageStateValue {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for PageStateValue {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for PageStateValue {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for PageStateValue {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl TryInto<i8> for PageStateValue {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl core::fmt::Debug for PageStateValue {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("PageStateValue")
                    .field(&self.0)
                    .finish();
            }
        }
        impl core::hash::Hash for PageStateValue {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, __state);
            }
        }
        impl Eq for PageStateValue {}
        impl Ord for PageStateValue {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl __AddRhs for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: PageStateValue,
                __rhs: PageStateValue,
            ) -> Self::Output {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = PageStateValue::raw(__rhs);
                let __value = __lhs + __rhs;
                let __value = PageStateValue::_or_panic(__value);
                return __value;
            }
            type Value = PageStateValue;
            #[inline(always)]
            fn checked_add(
                __lhs: PageStateValue,
                __rhs: PageStateValue,
            ) -> Option<Self::Value> {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = PageStateValue::raw(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => PageStateValue::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<PageStateValue> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: PageStateValue,
            ) -> Self::Output {
                return <PageStateValue as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<PageStateValue> for PageStateValue {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: PageStateValue,
            ) {
                *self = <PageStateValue as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: PageStateValue,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = __Seal::conv_page_state_value(__rhs);
                let __value = __lhs + __rhs;
                let __value = PageStateValue::_or_panic(__value);
                return __value;
            }
            type Value = PageStateValue;
            #[inline(always)]
            fn checked_add(
                __lhs: PageStateValue,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = __Seal::conv_page_state_value(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => PageStateValue::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u8> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u8> for PageStateValue {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __AddRhs>::add(*self, __rhs);
            }
        }
        impl __SubRhs for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: PageStateValue,
                __rhs: PageStateValue,
            ) -> Self::Output {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = PageStateValue::raw(__rhs);
                let __value = __lhs - __rhs;
                let __value = PageStateValue::_or_panic(__value);
                return __value;
            }
            type Value = PageStateValue;
            #[inline(always)]
            fn checked_sub(
                __lhs: PageStateValue,
                __rhs: PageStateValue,
            ) -> Option<Self::Value> {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = PageStateValue::raw(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => PageStateValue::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<PageStateValue> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: PageStateValue,
            ) -> Self::Output {
                return <PageStateValue as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<PageStateValue> for PageStateValue {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: PageStateValue,
            ) {
                *self = <PageStateValue as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: PageStateValue,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = __Seal::conv_page_state_value(__rhs);
                let __value = __lhs - __rhs;
                let __value = PageStateValue::_or_panic(__value);
                return __value;
            }
            type Value = PageStateValue;
            #[inline(always)]
            fn checked_sub(
                __lhs: PageStateValue,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = __Seal::conv_page_state_value(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => PageStateValue::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u8> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u8> for PageStateValue {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl __MulRhs for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: PageStateValue,
                __rhs: PageStateValue,
            ) -> Self::Output {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = PageStateValue::raw(__rhs);
                let __value = __lhs * __rhs;
                let __value = PageStateValue::_or_panic(__value);
                return __value;
            }
            type Value = PageStateValue;
            #[inline(always)]
            fn checked_mul(
                __lhs: PageStateValue,
                __rhs: PageStateValue,
            ) -> Option<Self::Value> {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = PageStateValue::raw(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => PageStateValue::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<PageStateValue> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: PageStateValue,
            ) -> Self::Output {
                return <PageStateValue as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<PageStateValue> for PageStateValue {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: PageStateValue,
            ) {
                *self = <PageStateValue as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: PageStateValue,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = __Seal::conv_page_state_value(__rhs);
                let __value = __lhs * __rhs;
                let __value = PageStateValue::_or_panic(__value);
                return __value;
            }
            type Value = PageStateValue;
            #[inline(always)]
            fn checked_mul(
                __lhs: PageStateValue,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = __Seal::conv_page_state_value(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => PageStateValue::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u8> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u8> for PageStateValue {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl __DivRhs for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: PageStateValue,
                __rhs: PageStateValue,
            ) -> Self::Output {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = PageStateValue::raw(__rhs);
                let __value = __lhs / __rhs;
                let __value = PageStateValue::_or_panic(__value);
                return __value;
            }
            type Value = PageStateValue;
            #[inline(always)]
            fn checked_div(
                __lhs: PageStateValue,
                __rhs: PageStateValue,
            ) -> Option<Self::Value> {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = PageStateValue::raw(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => PageStateValue::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<PageStateValue> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: PageStateValue,
            ) -> Self::Output {
                return <PageStateValue as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<PageStateValue> for PageStateValue {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: PageStateValue,
            ) {
                *self = <PageStateValue as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: PageStateValue,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = __Seal::conv_page_state_value(__rhs);
                let __value = __lhs / __rhs;
                let __value = PageStateValue::_or_panic(__value);
                return __value;
            }
            type Value = PageStateValue;
            #[inline(always)]
            fn checked_div(
                __lhs: PageStateValue,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = __Seal::conv_page_state_value(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => PageStateValue::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u8> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u8> for PageStateValue {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __DivRhs>::div(*self, __rhs);
            }
        }
        impl __RemRhs for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: PageStateValue,
                __rhs: PageStateValue,
            ) -> Self::Output {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = PageStateValue::raw(__rhs);
                let __value = __lhs % __rhs;
                let __value = PageStateValue::_or_panic(__value);
                return __value;
            }
            type Value = PageStateValue;
            #[inline(always)]
            fn checked_rem(
                __lhs: PageStateValue,
                __rhs: PageStateValue,
            ) -> Option<Self::Value> {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = PageStateValue::raw(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => PageStateValue::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<PageStateValue> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: PageStateValue,
            ) -> Self::Output {
                return <PageStateValue as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<PageStateValue> for PageStateValue {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: PageStateValue,
            ) {
                *self = <PageStateValue as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: PageStateValue,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = __Seal::conv_page_state_value(__rhs);
                let __value = __lhs % __rhs;
                let __value = PageStateValue::_or_panic(__value);
                return __value;
            }
            type Value = PageStateValue;
            #[inline(always)]
            fn checked_rem(
                __lhs: PageStateValue,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = __Seal::conv_page_state_value(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => PageStateValue::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u8> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u8> for PageStateValue {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl __BitAndRhs for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitand(
                __lhs: PageStateValue,
                __rhs: PageStateValue,
            ) -> Self::Output {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = PageStateValue::raw(__rhs);
                let __value = __lhs & __rhs;
                let __value = PageStateValue::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<PageStateValue> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: PageStateValue,
            ) -> Self::Output {
                return <PageStateValue as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<PageStateValue> for PageStateValue {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: PageStateValue,
            ) {
                *self = <PageStateValue as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitand(
                __lhs: PageStateValue,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = __Seal::conv_page_state_value(__rhs);
                let __value = __lhs & __rhs;
                let __value = PageStateValue::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<PageState> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: PageState,
            ) -> Self::Output {
                return <PageState as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u8> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<PageState> for PageStateValue {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: PageState,
            ) {
                *self = <PageState as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u8> for PageStateValue {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl __BitOrRhs for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitor(
                __lhs: PageStateValue,
                __rhs: PageStateValue,
            ) -> Self::Output {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = PageStateValue::raw(__rhs);
                let __value = __lhs | __rhs;
                let __value = PageStateValue::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<PageStateValue> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: PageStateValue,
            ) -> Self::Output {
                return <PageStateValue as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<PageStateValue> for PageStateValue {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: PageStateValue,
            ) {
                *self = <PageStateValue as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitor(
                __lhs: PageStateValue,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = __Seal::conv_page_state_value(__rhs);
                let __value = __lhs | __rhs;
                let __value = PageStateValue::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<PageState> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: PageState,
            ) -> Self::Output {
                return <PageState as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u8> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<PageState> for PageStateValue {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: PageState,
            ) {
                *self = <PageState as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u8> for PageStateValue {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl __BitXorRhs for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitxor(
                __lhs: PageStateValue,
                __rhs: PageStateValue,
            ) -> Self::Output {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = PageStateValue::raw(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = PageStateValue::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<PageStateValue> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: PageStateValue,
            ) -> Self::Output {
                return <PageStateValue as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<PageStateValue> for PageStateValue {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: PageStateValue,
            ) {
                *self = <PageStateValue as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitxor(
                __lhs: PageStateValue,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = PageStateValue::raw(__lhs);
                let __rhs = __Seal::conv_page_state_value(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = PageStateValue::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<PageState> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: PageState,
            ) -> Self::Output {
                return <PageState as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u8> for PageStateValue {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<PageState> for PageStateValue {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: PageState,
            ) {
                *self = <PageState as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u8> for PageStateValue {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl core::ops::Shl<usize> for PageStateValue {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs << __rhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::ops::ShlAssign<usize> for PageStateValue {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs << __rhs;
                *self = Self::_or_panic(__value);
            }
        }
        impl core::ops::Shr<usize> for PageStateValue {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs >> __rhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::ops::ShrAssign<usize> for PageStateValue {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs >> __rhs;
                *self = Self::_or_panic(__value);
            }
        }
        impl core::fmt::Binary for PageStateValue {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for PageStateValue {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for PageStateValue {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for PageStateValue {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<u8> for PageStateValue
        where
            u8: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u8,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <u8 as __Seal>::conv_page_state_value(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<u8> for PageStateValue
        where
            u8: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <u8 as __Seal>::conv_page_state_value(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    < <u8 as __Seal>::conv_page_state_value(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    <= <u8 as __Seal>::conv_page_state_value(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    > <u8 as __Seal>::conv_page_state_value(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    >= <u8 as __Seal>::conv_page_state_value(*__rhs);
            }
        }
        impl PartialOrd for PageStateValue {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &Self,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = Self::raw(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) < Self::raw(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) <= Self::raw(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) > Self::raw(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) >= Self::raw(*__rhs);
            }
        }
        impl PageStateValue {
            #[allow(non_upper_case_globals)]
            pub const Dirty: Self = Self::_or_panic(PageState::Dirty as u8);
            #[allow(non_upper_case_globals)]
            pub const Pinned: Self = Self::_or_panic(PageState::Pinned as u8);
            #[must_use]
            #[inline(always)]
            pub const fn bits(self) -> u8 {
                return PageStateValue::raw(self);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_retain(__bits: u8) -> Self {
                return Self::_or_panic(__bits);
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
            pub const fn all_named() -> Self {
                return Self::all();
            }
            #[must_use]
            #[inline(always)]
            pub const fn all_known() -> Self {
                return Self::all();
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
            pub const fn from_bits(__bits: u8) -> Option<Self> {
                return if __bits & !KNOWN != 0 {
                    None
                }
                else {
                    Some(Self::from_bits_retain(__bits))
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
            pub const fn from_bits_truncate(__bits: u8) -> Self {
                return Self::from_bits_retain(__bits & KNOWN);
            }
            #[must_use]
            #[inline(always)]
            pub const fn truncated_into_known_bits(self) -> Self {
                return self.truncated();
            }
            #[inline(always)]
            pub const fn truncate_into_known_bits(&mut self) {
                self.truncate();
            }
            #[must_use]
            #[inline(always)]
            pub fn from_name(__name: &str) -> Option<Self> {
                return match PageState::from_name(__name) {
                    Some(__flag) => Some(__flag.into_value()),
                    None => None,
                };
            }
            #[inline(always)]
            pub const fn into_flag(self) -> Result<PageState, Self> {
                let __items = PageState::items();
                let __max = __items.len();
                let mut __i = 0;
                while __i < __max {
                    let __flag = __items[__i];
                    if __flag.raw() == self.bits() {
                        return Ok(__flag);
                    }
                    __i += 1;
                }
                return Err(self);
            }
            #[inline(always)]
            pub fn iter_known_flags(self) -> impl Iterator<Item = PageState> {
                return __IterFlags {
                    source: self.bits(),
                    remaining: self.bits(),
                    index: 0,
                };
            }
            #[inline(always)]
            pub fn iter(self) -> impl Iterator<Item = Self> {
                return __IterValues {
                    source: self.bits(),
                    remaining: self.bits(),
                    index: 0,
                };
            }
            #[inline(always)]
            pub fn iter_names(
                self
            ) -> impl Iterator<Item = (&'static str, Self)> {
                return self
                    .iter_known_flags()
                    .map(|__flag| (__flag.name(), __flag.into_value()));
            }
            #[inline(always)]
            pub fn iter_defined_names()
            -> impl Iterator<Item = (&'static str, Self)> {
                return PageState::iter()
                    .map(|__flag| (__flag.name(), __flag.into_value()));
            }
            #[inline(always)]
            pub fn iter_equal_names(
                self
            ) -> impl Iterator<Item = &'static str> {
                return PageState::iter()
                    .filter(move |__flag| {
                        return __flag.raw() == self.bits();
                    })
                    .map(|__flag| __flag.name());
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
                __that: Self,
            ) -> bool {
                return self.bits() & __that.bits() != 0;
            }
            #[must_use]
            #[inline(always)]
            pub fn contains<__T>(
                self,
                __that: __T,
            ) -> bool
            where
                __T: Into<Self>,
            {
                return self.contains_all(__that.into());
            }
            #[must_use]
            #[inline(always)]
            pub const fn contains_all(
                self,
                __that: Self,
            ) -> bool {
                return self.bits() & __that.bits() == __that.bits();
            }
            #[must_use]
            #[inline(always)]
            pub const fn contains_any(
                self,
                __that: Self,
            ) -> bool {
                return self.intersects(__that);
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
                __that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() | __that.bits());
            }
            #[inline(always)]
            pub const fn insert(
                &mut self,
                __that: Self,
            ) {
                *self = self.inserted(__that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn removed(
                self,
                __that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() & !__that.bits());
            }
            #[inline(always)]
            pub const fn remove(
                &mut self,
                __that: Self,
            ) {
                *self = self.removed(__that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn toggled(
                self,
                __that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() ^ __that.bits());
            }
            #[inline(always)]
            pub const fn toggle(
                &mut self,
                __that: Self,
            ) {
                *self = self.toggled(__that);
            }
            #[inline(always)]
            pub const fn set(
                &mut self,
                __that: Self,
                __value: bool,
            ) {
                if __value {
                    self.insert(__that);
                }
                else {
                    self.remove(__that);
                }
            }
            #[inline(always)]
            pub const fn clear(&mut self) {
                *self = Self::empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn with(
                self,
                __that: Self,
            ) -> Self {
                return self.inserted(__that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn without(
                self,
                __that: Self,
            ) -> Self {
                return self.removed(__that);
            }
            #[inline(always)]
            pub const fn unset(
                &mut self,
                __that: Self,
            ) {
                self.remove(__that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn intersection(
                self,
                __that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() & __that.bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn union(
                self,
                __that: Self,
            ) -> Self {
                return self.inserted(__that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn difference(
                self,
                __that: Self,
            ) -> Self {
                return self.removed(__that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn symmetric_difference(
                self,
                __that: Self,
            ) -> Self {
                return self.toggled(__that);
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
            fn from(__flag: PageState) -> Self {
                return __flag.into_value();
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
            pub fn from_name(__name: &str) -> Option<Self> {
                return match __name {
                    "Dirty" => Some(PageState::Dirty),
                    "Pinned" => Some(PageState::Pinned),
                    _ => None,
                };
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
            #[inline(always)]
            pub fn iter() -> impl Iterator<Item = Self> {
                return __IterItems { index: 0 };
            }
            #[inline(always)]
            pub fn iter_values() -> impl Iterator<Item = PageStateValue> {
                return __IterValues {
                    source: KNOWN,
                    remaining: KNOWN,
                    index: 0,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn inserted(
                self,
                __that: Self,
            ) -> PageStateValue {
                return self.into_value().inserted(__that.into_value());
            }
        }
        impl PageState {
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_retain(__bits: u8) -> PageStateValue {
                return PageStateValue::from_bits_retain(__bits);
            }
            #[must_use]
            #[inline(always)]
            pub const fn empty() -> PageStateValue {
                return PageStateValue::empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn all_named() -> PageStateValue {
                return PageStateValue::all();
            }
            #[must_use]
            #[inline(always)]
            pub const fn all_known() -> PageStateValue {
                return PageStateValue::all();
            }
            #[must_use]
            #[inline(always)]
            pub const fn all_unknown() -> PageStateValue {
                return PageStateValue::from_bits_retain(!KNOWN);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits(__bits: u8) -> Option<PageStateValue> {
                return PageStateValue::from_bits(__bits);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_truncate(__bits: u8) -> PageStateValue {
                return PageStateValue::from_bits_truncate(__bits);
            }
            #[inline(always)]
            pub fn iter_defined_names()
            -> impl Iterator<Item = (&'static str, PageStateValue)>
            {
                return PageStateValue::iter_defined_names();
            }
        }
        impl<__T> core::ops::BitAnd<__T> for PageState
        where
            __T: __FlagBit + __FlagSeal,
        {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: __T,
            ) -> Self::Output {
                let __rhs = __FlagSeal::conv_page_state(__rhs);
                return self
                    .into_value()
                    .intersection(PageStateValue::from_bits_retain(__rhs));
            }
        }
        impl<__T> core::ops::BitOr<__T> for PageState
        where
            __T: __FlagBit + __FlagSeal,
        {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: __T,
            ) -> Self::Output {
                let __rhs = __FlagSeal::conv_page_state(__rhs);
                return self
                    .into_value()
                    .union(PageStateValue::from_bits_retain(__rhs));
            }
        }
        impl<__T> core::ops::BitXor<__T> for PageState
        where
            __T: __FlagBit + __FlagSeal,
        {
            type Output = PageStateValue;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: __T,
            ) -> Self::Output {
                let __rhs = __FlagSeal::conv_page_state(__rhs);
                return self.into_value().symmetric_difference(
                    PageStateValue::from_bits_retain(__rhs),
                );
            }
        }
        impl core::ops::Shl<usize> for PageState {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                __rhs: usize,
            ) -> Self::Output {
                return self.into_value() << __rhs;
            }
        }
        impl core::ops::Shr<usize> for PageState {
            type Output = PageStateValue;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: usize,
            ) -> Self::Output {
                return self.into_value() >> __rhs;
            }
        }
        impl PartialEq<PageStateValue> for PageState {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &PageStateValue,
            ) -> bool {
                return self.raw() == __rhs.raw();
            }
        }
        impl PartialOrd<PageStateValue> for PageState {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &PageStateValue,
            ) -> Option<core::cmp::Ordering> {
                return self.raw().partial_cmp(&__rhs.raw());
            }
        }
        impl core::ops::Not for PageState {
            type Output = PageStateValue;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return self.into_value().complemented();
            }
        }
        struct __IterItems {
            index: usize,
        }
        impl Iterator for __IterItems {
            type Item = PageState;
            fn next(&mut self) -> Option<Self::Item> {
                let __items = PageState::items();
                if self.index < __items.len() {
                    let __next = __items[self.index];
                    self.index += 1;
                    return Some(__next);
                }
                return None;
            }
            #[inline(always)]
            fn size_hint(&self) -> (usize, Option<usize>) {
                let __left = PageState::items().len() - self.index;
                return (__left, Some(__left));
            }
        }
        struct __IterFlags {
            source: u8,
            remaining: u8,
            index: usize,
        }
        impl Iterator for __IterFlags {
            type Item = PageState;
            fn next(&mut self) -> Option<Self::Item> {
                let __items = PageState::items();
                while self.index < __items.len() && self.remaining != 0 {
                    let __flag = __items[self.index];
                    let __bits = __flag.raw();
                    self.index += 1;
                    if self.source & __bits == __bits
                        && self.remaining & __bits != 0
                    {
                        self.remaining &= !__bits;
                        return Some(__flag);
                    }
                }
                return None;
            }
            #[inline(always)]
            fn size_hint(&self) -> (usize, Option<usize>) {
                return (0, Some(self.remaining.count_ones() as usize));
            }
        }
        struct __IterValues {
            source: u8,
            remaining: u8,
            index: usize,
        }
        impl Iterator for __IterValues {
            type Item = PageStateValue;
            fn next(&mut self) -> Option<Self::Item> {
                let __items = PageState::items();
                while self.index < __items.len() && self.remaining != 0 {
                    let __flag = __items[self.index];
                    let __bits = __flag.raw();
                    self.index += 1;
                    if self.source & __bits == __bits
                        && self.remaining & __bits != 0
                    {
                        self.remaining &= !__bits;
                        return Some(__flag.into_value());
                    }
                }
                if self.remaining != 0 {
                    let __unknown = self.remaining;
                    self.remaining = 0;
                    return Some(<Self::Item>::from_bits_retain(__unknown));
                }
                return None;
            }
            #[inline(always)]
            fn size_hint(&self) -> (usize, Option<usize>) {
                let __most = self.remaining.count_ones() as usize;
                let __least = if __most == 0 { 0 } else { 1 };
                return (__least, Some(__most));
            }
        }
        trait __FlagSeal {
            fn conv_page_state(self) -> u8;
        }
        trait __FlagBit: __FlagSeal {}
        impl __FlagSeal for PageState {
            #[inline(always)]
            fn conv_page_state(self) -> u8 {
                return PageState::raw(self);
            }
        }
        impl __FlagBit for PageState {}
        impl __FlagSeal for PageStateValue {
            #[inline(always)]
            fn conv_page_state(self) -> u8 {
                return PageStateValue::raw(self);
            }
        }
        impl __FlagBit for PageStateValue {}
        impl core::str::FromStr for PageState {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                return Self::from_name(__source.trim()).ok_or(());
            }
        }
        impl core::str::FromStr for PageStateValue {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __source = __source.trim();
                let mut __bits: u8 = 0;
                if !__source.is_empty() {
                    for __part in __source.split('|') {
                        let __part = __part.trim();
                        if __part.is_empty() {
                            return Err(());
                        }
                        let __value =
                            if let Some(__hex) = __part.strip_prefix("0x") {
                                if __hex.is_empty() {
                                    return Err(());
                                }
                                match <u8>::from_str_radix(__hex, 16) {
                                    Ok(__value) => __value as u8,
                                    Err(_) => {
                                        return Err(());
                                    }
                                }
                            }
                            else {
                                match PageState::from_name(__part) {
                                    Some(__flag) => __flag.raw(),
                                    None => {
                                        return Err(());
                                    }
                                }
                            };
                        __bits |= __value;
                    }
                }
                return Ok(Self(__bits));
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
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    pub struct PageHeader(core::num::NonZeroU32);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " The field values of [`PageHeader`], for `make` and `fields`."]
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
        pub id: PageId,
        pub state: PageStateValue,
        #[doc = " 6 bits: `..64` is proven to fit."]
        pub version: Version,
        pub sealed: bool,
        pub data: u8,
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<PageHeader>() == size_of::<u32>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<PageHeader>() == align_of::<u32>()) {
            core::panic!("invalid integral storage alignment");
        };
        impl PageHeader {
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return self.0.get();
            }
            #[inline(always)]
            pub const fn try_make(__it: u32) -> Result<Self, u32> {
                if __it != 0 && __typekin_packed_valid(__it) {
                    if let Some(__value) = core::num::NonZeroU32::new(__it) {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: u32) -> Self {
                if __it != 0 && __typekin_packed_valid(__it) {
                    if let Some(__value) = core::num::NonZeroU32::new(__it) {
                        return Self(__value);
                    }
                }
                core::panic!(
                    "PageHeader: value has unclaimed bits set or an invalid field"
                )
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u32::BITS);
            #[doc = r" The values this type can hold, for typekin's proofs:"]
            #[doc = r" `Some((modulus, pieces))`, each piece"]
            #[doc = r" `(residue, lo_negative, lo, hi_negative, hi)` holding"]
            #[doc = r" `lo, lo + modulus, …, hi` (ends in sign and magnitude,"]
            #[doc = r" zero never negative), sorted by `(residue, lo)`. `None`"]
            #[doc = r" where the values have no such form; `WITHIN_NO_FORM`"]
            #[doc = r" says why. Per pointer width where they differ."]
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = None;
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "PageHeader is a packed record, whose validation of unclaimed bits and fields is opaque to subdomain proofs";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(__value: u32) -> Option<Self> {
                if __value != 0 && __typekin_packed_valid(__value) {
                    if let Some(__value) = core::num::NonZeroU32::new(__value) {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(__value: u32) -> Option<Self> {
                if __value != 0 && __typekin_packed_valid(__value) {
                    if let Some(__value) = core::num::NonZeroU32::new(__value) {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl PageHeader {}
        impl core::hash::Hash for PageHeader {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0.get(), __state);
            }
        }
        impl Eq for PageHeader {}
        #[must_use]
        #[inline(always)]
        const fn __typekin_packed_valid(__raw: u32) -> bool {
            if __raw & 0x100 != 0 {
                return false;
            }
            if <PageId>::try_make(if <PageId>::WITHIN_RAW.0 {
                (((__raw >> 24 & 0xff) << 24) as i32 >> 24) as _
            }
            else {
                (__raw >> 24 & 0xff) as _
            })
            .is_err()
            {
                return false;
            }
            if <PageStateValue>::try_make(if <PageStateValue>::WITHIN_RAW.0 {
                (((__raw >> 16 & 0xff) << 24) as i32 >> 24) as _
            }
            else {
                (__raw >> 16 & 0xff) as _
            })
            .is_err()
            {
                return false;
            }
            if <Version>::try_make(if <Version>::WITHIN_RAW.0 {
                (((__raw >> 10 & 0x3f) << 26) as i32 >> 26) as _
            }
            else {
                (__raw >> 10 & 0x3f) as _
            })
            .is_err()
            {
                return false;
            }
            return true;
        }
        impl PageHeader {
            #[doc = r" Builds the record from its field values. Cannot fail: each"]
            #[doc = r" value is valid for its type, and each type's values fit its"]
            #[doc = r" bits (proven at compile time)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make(__values: PageHeaderValues) -> Self {
                let __raw: u32 = {
                    let __bits = <PageId>::raw(__values.id) as u32;
                    if <PageId>::WITHIN_RAW.0 {
                        __bits & 0xff
                    }
                    else {
                        __bits
                    }
                } << 24
                    | {
                        let __bits =
                            <PageStateValue>::raw(__values.state) as u32;
                        if <PageStateValue>::WITHIN_RAW.0 {
                            __bits & 0xff
                        }
                        else {
                            __bits
                        }
                    } << 16
                    | {
                        let __bits = <Version>::raw(__values.version) as u32;
                        if <Version>::WITHIN_RAW.0 {
                            __bits & 0x3f
                        }
                        else {
                            __bits
                        }
                    } << 10
                    | (__values.sealed as u32) << 9
                    | (__values.data as u8 as u32) << 0;
                debug_assert!(
                    __typekin_packed_valid(__raw),
                    "typekin packed record invariant violated",
                );
                return Self(match core::num::NonZeroU32::new(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("PageHeader: zero cannot be stored")
                    }
                });
            }
            #[doc = r" The record's field values."]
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
            pub const fn id(self) -> PageId {
                let __raw: u32 = self.0.get();
                return match <PageId>::within_read(if <PageId>::WITHIN_RAW.0 {
                    (((__raw >> 24 & 0xff) << 24) as i32 >> 24) as _
                }
                else {
                    (__raw >> 24 & 0xff) as _
                }) {
                    Some(__value) => __value,
                    None => {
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
                id: PageId,
            ) -> Self {
                let __raw: u32 = self.0.get() & 0xffffff | {
                    let __bits = <PageId>::raw(id) as u32;
                    if <PageId>::WITHIN_RAW.0 {
                        __bits & 0xff
                    }
                    else {
                        __bits
                    }
                } << 24;
                debug_assert!(
                    __typekin_packed_valid(__raw),
                    "typekin packed record invariant violated",
                );
                return Self(match core::num::NonZeroU32::new(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("PageHeader: zero cannot be stored")
                    }
                });
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn state(self) -> PageStateValue {
                let __raw: u32 = self.0.get();
                return match <PageStateValue>::within_read(
                    if <PageStateValue>::WITHIN_RAW.0 {
                        (((__raw >> 16 & 0xff) << 24) as i32 >> 24) as _
                    }
                    else {
                        (__raw >> 16 & 0xff) as _
                    },
                ) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("typekin packed field invariant violated")
                    }
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn with_state(
                self,
                state: PageStateValue,
            ) -> Self {
                let __raw: u32 = self.0.get() & 0xff00ffff | {
                    let __bits = <PageStateValue>::raw(state) as u32;
                    if <PageStateValue>::WITHIN_RAW.0 {
                        __bits & 0xff
                    }
                    else {
                        __bits
                    }
                } << 16;
                debug_assert!(
                    __typekin_packed_valid(__raw),
                    "typekin packed record invariant violated",
                );
                return Self(match core::num::NonZeroU32::new(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("PageHeader: zero cannot be stored")
                    }
                });
            }
            #[doc = " 6 bits: `..64` is proven to fit."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn version(self) -> Version {
                let __raw: u32 = self.0.get();
                return match <Version>::within_read(
                    if <Version>::WITHIN_RAW.0 {
                        (((__raw >> 10 & 0x3f) << 26) as i32 >> 26) as _
                    }
                    else {
                        (__raw >> 10 & 0x3f) as _
                    },
                ) {
                    Some(__value) => __value,
                    None => {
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
                version: Version,
            ) -> Self {
                let __raw: u32 = self.0.get() & 0xffff03ff | {
                    let __bits = <Version>::raw(version) as u32;
                    if <Version>::WITHIN_RAW.0 {
                        __bits & 0x3f
                    }
                    else {
                        __bits
                    }
                } << 10;
                debug_assert!(
                    __typekin_packed_valid(__raw),
                    "typekin packed record invariant violated",
                );
                return Self(match core::num::NonZeroU32::new(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("PageHeader: zero cannot be stored")
                    }
                });
            }
            #[must_use]
            #[inline(always)]
            pub const fn sealed(self) -> bool {
                let __raw: u32 = self.0.get();
                return __raw >> 9 & 1 != 0;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn with_sealed(
                self,
                sealed: bool,
            ) -> Self {
                let __raw: u32 =
                    self.0.get() & 0xfffffdff | (sealed as u32) << 9;
                debug_assert!(
                    __typekin_packed_valid(__raw),
                    "typekin packed record invariant violated",
                );
                return Self(match core::num::NonZeroU32::new(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("PageHeader: zero cannot be stored")
                    }
                });
            }
            #[must_use]
            #[inline(always)]
            pub const fn data(self) -> u8 {
                let __raw: u32 = self.0.get();
                return (__raw >> 0) as u8;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn with_data(
                self,
                data: u8,
            ) -> Self {
                let __raw: u32 =
                    self.0.get() & 0xffffff00 | (data as u8 as u32) << 0;
                debug_assert!(
                    __typekin_packed_valid(__raw),
                    "typekin packed record invariant violated",
                );
                return Self(match core::num::NonZeroU32::new(__raw) {
                    Some(__value) => __value,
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
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_struct("PageHeader")
                    .field("id", &Self::id(*self))
                    .field("state", &Self::state(*self))
                    .field("version", &Self::version(*self))
                    .field("sealed", &Self::sealed(*self))
                    .field("data", &Self::data(*self))
                    .finish();
            }
        }
        type __TypekinWithinValue = (bool, u128);
        type __TypekinWithinPiece = (u128, bool, u128, bool, u128);
        type __TypekinWithinForm<'a> = (u128, &'a [__TypekinWithinPiece]);
        enum __TypekinWithin {
            Proven,
            Range(bool, u128),
            Domain(bool, u128),
            Budget(u128),
        }
        const __TYPEKIN_WITHIN_BUDGET: u128 = 65_536;
        const fn __typekin_within_subset(
            __source: __TypekinWithinForm,
            __target: __TypekinWithinForm,
            __min: __TypekinWithinValue,
            __max: __TypekinWithinValue,
        ) -> __TypekinWithin {
            if let Some(__it) = __typekin_within_outside(__source, __min, __max)
            {
                return __TypekinWithin::Range(__it.0, __it.1);
            }
            let (__source_modulus, __source_pieces) = __source;
            let (__target_modulus, __target_pieces) = __target;
            let __divisor =
                __typekin_within_gcd(__source_modulus, __target_modulus);
            let __step = match (__source_modulus / __divisor)
                .checked_mul(__target_modulus)
            {
                Some(__it) => __it,
                None => {
                    return __TypekinWithin::Budget(u128::MAX);
                }
            };
            let __progressions = __step / __source_modulus;
            let __walks = match __progressions
                .checked_mul(__source_pieces.len() as u128)
            {
                Some(__it) => __it,
                None => {
                    return __TypekinWithin::Budget(u128::MAX);
                }
            };
            let __steps =
                match __walks.checked_mul(__target_pieces.len() as u128 + 1) {
                    Some(__it) => __it,
                    None => {
                        return __TypekinWithin::Budget(u128::MAX);
                    }
                };
            if __steps > __TYPEKIN_WITHIN_BUDGET {
                return __TypekinWithin::Budget(__steps);
            }
            let mut __least = None;
            let mut __index = 0;
            while __index < __source_pieces.len() {
                let (_, __lo_negative, __lo, __hi_negative, __hi) =
                    __source_pieces[__index];
                let mut __offset = 0;
                while __offset < __progressions {
                    if let Some(__point) = __typekin_within_walk(
                        (__lo_negative, __lo),
                        __offset * __source_modulus,
                        (__hi_negative, __hi),
                        __step,
                        __target,
                    ) {
                        __least = __typekin_within_least(__least, __point);
                    }
                    __offset += 1;
                }
                __index += 1;
            }
            return match __least {
                Some(__it) => __TypekinWithin::Domain(__it.0, __it.1),
                None => __TypekinWithin::Proven,
            };
        }
        const fn __typekin_within_outside(
            __form: __TypekinWithinForm,
            __min: __TypekinWithinValue,
            __max: __TypekinWithinValue,
        ) -> Option<__TypekinWithinValue> {
            let (__modulus, __pieces) = __form;
            let mut __least = None;
            let mut __index = 0;
            while __index < __pieces.len() {
                let (_, __lo_negative, __lo, __hi_negative, __hi) =
                    __pieces[__index];
                let (__lo, __hi) =
                    ((__lo_negative, __lo), (__hi_negative, __hi));
                if __typekin_within_less(__lo, __min) {
                    __least = __typekin_within_least(__least, __lo);
                }
                else if __typekin_within_less(__max, __hi) {
                    let __past =
                        match __typekin_within_after(__lo, __max, __modulus) {
                            Some(__it) => __it,
                            None => __hi,
                        };
                    __least = __typekin_within_least(__least, __past);
                }
                __index += 1;
            }
            return __least;
        }
        const fn __typekin_within_after(
            __start: __TypekinWithinValue,
            __bound: __TypekinWithinValue,
            __step: u128,
        ) -> Option<__TypekinWithinValue> {
            if __typekin_within_less(__bound, __start) {
                return Some(__start);
            }
            return match __typekin_within_gap(__start, __bound) {
                Some(__gap) => __typekin_within_jump(__start, __gap, __step),
                None => None,
            };
        }
        const fn __typekin_within_jump(
            __start: __TypekinWithinValue,
            __gap: u128,
            __step: u128,
        ) -> Option<__TypekinWithinValue> {
            let __jumps = match (__gap / __step).checked_add(1) {
                Some(__it) => __it,
                None => return None,
            };
            return match __jumps.checked_mul(__step) {
                Some(__jump) => __typekin_within_add(__start, __jump),
                None => None,
            };
        }
        const fn __typekin_within_least(
            __least: Option<__TypekinWithinValue>,
            __value: __TypekinWithinValue,
        ) -> Option<__TypekinWithinValue> {
            return match __least {
                Some(__it) if !__typekin_within_less(__value, __it) => {
                    Some(__it)
                }
                _ => Some(__value),
            };
        }
        const fn __typekin_within_walk(
            __lo: __TypekinWithinValue,
            __offset: u128,
            __end: __TypekinWithinValue,
            __step: u128,
            __target: __TypekinWithinForm,
        ) -> Option<__TypekinWithinValue> {
            let mut __point = match __typekin_within_add(__lo, __offset) {
                Some(__it) => __it,
                None => return None,
            };
            if __typekin_within_less(__end, __point) {
                return None;
            }
            let (__target_modulus, __pieces) = __target;
            let __residue = __typekin_within_residue(__point, __target_modulus);
            let mut __index = 0;
            while __index < __pieces.len() && __pieces[__index].0 < __residue {
                __index += 1;
            }
            loop {
                while __index < __pieces.len()
                    && __pieces[__index].0 == __residue
                    && __typekin_within_less(
                        (__pieces[__index].3, __pieces[__index].4),
                        __point,
                    )
                {
                    __index += 1;
                }
                if __index == __pieces.len()
                    || __pieces[__index].0 != __residue
                    || __typekin_within_less(
                        __point,
                        (__pieces[__index].1, __pieces[__index].2),
                    )
                {
                    return Some(__point);
                }
                let __gap = match __typekin_within_gap(
                    __point,
                    (__pieces[__index].3, __pieces[__index].4),
                ) {
                    Some(__it) => __it,
                    None => {
                        return Some(__point);
                    }
                };
                __point = match __typekin_within_jump(__point, __gap, __step) {
                    Some(__it) => __it,
                    None => {
                        return None;
                    }
                };
                if __typekin_within_less(__end, __point) {
                    return None;
                }
            }
        }
        const fn __typekin_within_less(
            __left: __TypekinWithinValue,
            __right: __TypekinWithinValue,
        ) -> bool {
            return match (__left.0, __right.0) {
                (true, false) => true,
                (false, true) => false,
                (false, false) => __left.1 < __right.1,
                (true, true) => __left.1 > __right.1,
            };
        }
        const fn __typekin_within_add(
            __value: __TypekinWithinValue,
            __delta: u128,
        ) -> Option<__TypekinWithinValue> {
            if !__value.0 {
                return match __value.1.checked_add(__delta) {
                    Some(__it) => Some((false, __it)),
                    None => None,
                };
            }
            if __delta >= __value.1 {
                return Some((false, __delta - __value.1));
            }
            return Some((true, __value.1 - __delta));
        }
        const fn __typekin_within_gap(
            __lo: __TypekinWithinValue,
            __hi: __TypekinWithinValue,
        ) -> Option<u128> {
            return match (__lo.0, __hi.0) {
                (false, false) => __hi.1.checked_sub(__lo.1),
                (true, true) => __lo.1.checked_sub(__hi.1),
                (true, false) => __lo.1.checked_add(__hi.1),
                (false, true) => None,
            };
        }
        const fn __typekin_within_residue(
            __value: __TypekinWithinValue,
            __modulus: u128,
        ) -> u128 {
            let __rest = __value.1 % __modulus;
            if __value.0 && __rest != 0 {
                return __modulus - __rest;
            }
            return __rest;
        }
        const fn __typekin_within_gcd(
            __left: u128,
            __right: u128,
        ) -> u128 {
            let (mut __left, mut __right) = (__left, __right);
            while __right != 0 {
                let __rest = __left % __right;
                __left = __right;
                __right = __rest;
            }
            return __left;
        }
        struct __TypekinWithinText {
            bytes: [u8; 512],
            len: usize,
        }
        impl __TypekinWithinText {
            const fn new() -> Self {
                return Self {
                    bytes: [0; 512],
                    len: 0,
                };
            }
            const fn push(
                &mut self,
                __text: &str,
            ) {
                let __bytes = __text.as_bytes();
                let mut __index = 0;
                while __index < __bytes.len() {
                    let __lead = __bytes[__index];
                    let __width = if __lead < 0x80 {
                        1
                    }
                    else if __lead >= 0xf0 {
                        4
                    }
                    else if __lead >= 0xe0 {
                        3
                    }
                    else {
                        2
                    };
                    if self.len + __width > self.bytes.len() {
                        return;
                    }
                    let mut __offset = 0;
                    while __offset < __width {
                        self.bytes[self.len] = __bytes[__index + __offset];
                        self.len += 1;
                        __offset += 1;
                    }
                    __index += __width;
                }
            }
            const fn push_value(
                &mut self,
                __value: __TypekinWithinValue,
            ) {
                if __value.0 {
                    self.push("-");
                }
                let mut __digits = [0u8; 39];
                let mut __count = 0;
                let mut __rest = __value.1;
                loop {
                    __digits[__count] = b'0' + (__rest % 10) as u8;
                    __count += 1;
                    __rest /= 10;
                    if __rest == 0 {
                        break;
                    }
                }
                while __count > 0 && self.len < self.bytes.len() {
                    __count -= 1;
                    self.bytes[self.len] = __digits[__count];
                    self.len += 1;
                }
            }
            const fn as_str(&self) -> &str {
                let (__text, _) = self.bytes.split_at(self.len);
                return match core::str::from_utf8(__text) {
                    Ok(__it) => __it,
                    Err(_) => "",
                };
            }
        }
        const fn __typekin_within_refute(
            __head: &str,
            __value: __TypekinWithinValue,
        ) -> ! {
            let mut __text = __TypekinWithinText::new();
            __text.push(__head);
            __text.push_value(__value);
            core::panic!("{}", __text.as_str());
        }
        const fn __typekin_within_explain(
            __head: &str,
            __reason: &str,
        ) -> ! {
            let mut __text = __TypekinWithinText::new();
            __text.push(__head);
            __text.push(__reason);
            core::panic!("{}", __text.as_str());
        }
        const _: () = {
            let (__signed, __bits): (bool, u32) = <PageId>::WITHIN_RAW;
            if __bits < 8 {
                __typekin_within_refute(
                    "PageId does not fit bits 24..32 of PageHeader: window wider than the bits of PageId: ",
                    (false, __bits as u128),
                );
            }
            if __bits > 8 {
                let (__min, __max): (
                    __TypekinWithinValue,
                    __TypekinWithinValue,
                ) = if __signed {
                    ((true, 128u128), (false, 127u128))
                }
                else {
                    ((false, 0u128), (false, 255u128))
                };
                let __window: &[__TypekinWithinPiece] =
                    &[(0, __min.0, __min.1, __max.0, __max.1)];
                match <PageId>::WITHIN_FORM {
                    Some(__source) => {
                        match __typekin_within_subset(
                            __source,
                            (1, __window),
                            __min,
                            __max,
                        ) {
                            __TypekinWithin::Proven => {}
                            __TypekinWithin::Range(__negative, __magnitude)
                            | __TypekinWithin::Domain(
                                __negative,
                                __magnitude,
                            ) => __typekin_within_refute(
                                "PageId does not fit bits 24..32 of PageHeader: value needs more than 8 bits: ",
                                (__negative, __magnitude),
                            ),
                            __TypekinWithin::Budget(__needed) => {
                                __typekin_within_refute(
                                    "cannot prove PageId fits bits 24..32 of PageHeader: steps above the subdomain proof budget of 65536: ",
                                    (false, __needed),
                                )
                            }
                        }
                    }
                    None => __typekin_within_explain(
                        "cannot prove PageId fits bits 24..32 of PageHeader: ",
                        <PageId>::WITHIN_NO_FORM,
                    ),
                }
            }
        };
        const _: () = {
            let (__signed, __bits): (bool, u32) = <PageStateValue>::WITHIN_RAW;
            if __bits < 8 {
                __typekin_within_refute(
                    "PageStateValue does not fit bits 16..24 of PageHeader: window wider than the bits of PageStateValue: ",
                    (false, __bits as u128),
                );
            }
            if __bits > 8 {
                let (__min, __max): (
                    __TypekinWithinValue,
                    __TypekinWithinValue,
                ) = if __signed {
                    ((true, 128u128), (false, 127u128))
                }
                else {
                    ((false, 0u128), (false, 255u128))
                };
                let __window: &[__TypekinWithinPiece] =
                    &[(0, __min.0, __min.1, __max.0, __max.1)];
                match <PageStateValue>::WITHIN_FORM {
                    Some(__source) => {
                        match __typekin_within_subset(
                            __source,
                            (1, __window),
                            __min,
                            __max,
                        ) {
                            __TypekinWithin::Proven => {}
                            __TypekinWithin::Range(__negative, __magnitude)
                            | __TypekinWithin::Domain(
                                __negative,
                                __magnitude,
                            ) => __typekin_within_refute(
                                "PageStateValue does not fit bits 16..24 of PageHeader: value needs more than 8 bits: ",
                                (__negative, __magnitude),
                            ),
                            __TypekinWithin::Budget(__needed) => {
                                __typekin_within_refute(
                                    "cannot prove PageStateValue fits bits 16..24 of PageHeader: steps above the subdomain proof budget of 65536: ",
                                    (false, __needed),
                                )
                            }
                        }
                    }
                    None => __typekin_within_explain(
                        "cannot prove PageStateValue fits bits 16..24 of PageHeader: ",
                        <PageStateValue>::WITHIN_NO_FORM,
                    ),
                }
            }
        };
        const _: () = {
            let (__signed, __bits): (bool, u32) = <Version>::WITHIN_RAW;
            if __bits < 6 {
                __typekin_within_refute(
                    "Version does not fit bits 10..16 of PageHeader: window wider than the bits of Version: ",
                    (false, __bits as u128),
                );
            }
            if __bits > 6 {
                let (__min, __max): (
                    __TypekinWithinValue,
                    __TypekinWithinValue,
                ) = if __signed {
                    ((true, 32u128), (false, 31u128))
                }
                else {
                    ((false, 0u128), (false, 63u128))
                };
                let __window: &[__TypekinWithinPiece] =
                    &[(0, __min.0, __min.1, __max.0, __max.1)];
                match <Version>::WITHIN_FORM {
                    Some(__source) => {
                        match __typekin_within_subset(
                            __source,
                            (1, __window),
                            __min,
                            __max,
                        ) {
                            __TypekinWithin::Proven => {}
                            __TypekinWithin::Range(__negative, __magnitude)
                            | __TypekinWithin::Domain(
                                __negative,
                                __magnitude,
                            ) => __typekin_within_refute(
                                "Version does not fit bits 10..16 of PageHeader: value needs more than 6 bits: ",
                                (__negative, __magnitude),
                            ),
                            __TypekinWithin::Budget(__needed) => {
                                __typekin_within_refute(
                                    "cannot prove Version fits bits 10..16 of PageHeader: steps above the subdomain proof budget of 65536: ",
                                    (false, __needed),
                                )
                            }
                        }
                    }
                    None => match <Version>::WITHIN_TABLE {
                        Some(__table) => {
                            let (lo, hi): (i16, i16) = if __signed {
                                (-32i16, 31i16)
                            }
                            else {
                                (0, 63i16)
                            };
                            let mut __index = 0usize;
                            while __index < 256 {
                                let __value: i16 = if __signed {
                                    __index as i16 - 128
                                }
                                else {
                                    __index as i16
                                };
                                if __table[__index]
                                    && (__value < lo || __value > hi)
                                {
                                    __typekin_within_refute(
                                        "Version does not fit bits 10..16 of PageHeader: value needs more than 6 bits: ",
                                        (
                                            __value < 0,
                                            __value.unsigned_abs() as u128,
                                        ),
                                    );
                                }
                                __index += 1;
                            }
                        }
                        None => __typekin_within_explain(
                            "cannot prove Version fits bits 10..16 of PageHeader: ",
                            <Version>::WITHIN_NO_FORM,
                        ),
                    },
                }
            }
        };
        const _: () = {
            if !(false
                || match <PageId>::WITHIN_FORM {
                    Some(__form) => matches!(
                        __typekin_within_subset(
                            (1, &[(0, false, 0, false, 0)]),
                            __form,
                            (false, 0),
                            (false, 0),
                        ),
                        __TypekinWithin::Domain(..)
                    ),
                    None => match <PageId>::WITHIN_TABLE {
                        Some(__table) => {
                            !__table
                                [if <PageId>::WITHIN_RAW.0 { 128 } else { 0 }]
                        }
                        None => false,
                    },
                }
                || match <PageStateValue>::WITHIN_FORM {
                    Some(__form) => matches!(
                        __typekin_within_subset(
                            (1, &[(0, false, 0, false, 0)]),
                            __form,
                            (false, 0),
                            (false, 0),
                        ),
                        __TypekinWithin::Domain(..)
                    ),
                    None => match <PageStateValue>::WITHIN_TABLE {
                        Some(__table) => {
                            !__table[if <PageStateValue>::WITHIN_RAW.0 {
                                128
                            }
                            else {
                                0
                            }]
                        }
                        None => false,
                    },
                }
                || match <Version>::WITHIN_FORM {
                    Some(__form) => matches!(
                        __typekin_within_subset(
                            (1, &[(0, false, 0, false, 0)]),
                            __form,
                            (false, 0),
                            (false, 0),
                        ),
                        __TypekinWithin::Domain(..)
                    ),
                    None => match <Version>::WITHIN_TABLE {
                        Some(__table) => {
                            !__table
                                [if <Version>::WITHIN_RAW.0 { 128 } else { 0 }]
                        }
                        None => false,
                    },
                })
            {
                core::panic!(
                    "cannot prove non_zero for PageHeader: every field admits zero"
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

    // Infallible, no validation.
    let header = PageHeader::make(PageHeaderValues {
        id,
        state: PageState::Dirty.into_value(),
        version,
        sealed: false,
        data: 0xFF,
    });
    let header = header.with_state(PageState::Pinned.into_value());
    let PageHeaderValues { data, .. } = header.fields();

    println!("{header:?} = {:#010x}", header.raw());
    println!("id {} data {data:#x}", header.id().raw());

    // Raw ingress validates: `id` bits 0, then unclaimed bit 8 set.
    assert!(PageHeader::try_make(0x0000_00FF).is_err());
    assert!(PageHeader::try_make(0x0100_0100).is_err());

    // `NonZero` storage, proven through `id`.
    assert_eq!(size_of::<Option<PageHeader>>(), 4);
}
