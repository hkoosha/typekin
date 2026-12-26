// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
//! Rescaling and clamping: `Rescale for Source` maps the hull of the
//! source's domain linearly onto the target's, rounding half away from zero
//! (or as `round` says). Both domains must be single intervals.
//! The examples also show `make_clamped` and `from_f64_clamped`.

#[doc(hidden)]
mod channel {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = " A colour channel, every `u8`."]
    #[doc = "\n\ndomain = `..=255`, storage = `#[repr(u16)]` enum"]
    pub struct Channel(ChannelStorage);

    #[doc(hidden)]
    pub struct ChannelItems;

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
    #[repr(u16)]
    enum ChannelStorage {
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
    impl ChannelStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn store(raw: u16) -> Option<Self> {
            if (0 <= raw) & (raw <= 255) {
                return Some(unsafe { core::mem::transmute::<u16, Self>(raw) });
            }
            return None;
        }
    }
    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_channel_5ccb9258c640b831 {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match Channel::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <Channel as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 6686598981742540849u64
                            );
                            value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Channel: literal not in ..=255: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_5CCB9258C640B831: Channel = {
                #[allow(clippy::redundant_pattern)]
                let value = match Channel::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <Channel as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 6686598981742540849u64
                        );
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Channel: literal not in ..=255: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                value
            };
            TYPEKIN_LIT_5CCB9258C640B831
        }};
    }
    #[doc = " A compile-time checked [`Channel`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_channel_5ccb9258c640b831 as channel;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<Channel, u16>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Channel {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u16)> for Channel {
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
        impl MathRhs<Channel> for Channel {}
        impl MathRhs<Channel> for u16 {}
        impl<T> typekin::facet::MathSlots<T, Token> for Channel
        where
            T: typekin::facet::Math<Channel, Token>,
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
        impl BitRhs<Channel> for Channel {}
        impl BitRhs<Channel> for u16 {}
        impl<T> typekin::facet::BitSlots<T, Token> for Channel
        where
            T: typekin::facet::Bit<Channel, Token>,
        {
            type BitAnd = typekin::facet::Override;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl Channel {
            pub const BITS: u32 = u16::BITS;
        }
        impl Channel {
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
                return ChannelItems::proven(Self::raw(self).isqrt());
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
                return ChannelItems::result_or_panic(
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
                    Some(value) => ChannelItems::make(value),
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
                return ChannelItems::result_or_panic(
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
                    Some(value) => ChannelItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return ChannelItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => ChannelItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return ChannelItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => ChannelItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return ChannelItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => ChannelItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return ChannelItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => ChannelItems::make(value),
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
                return ChannelItems::result_or_panic(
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
                    Some(value) => ChannelItems::make(value),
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
                return ChannelItems::proven(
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
                    Some(value) => ChannelItems::make_proven(value),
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
                return ChannelItems::result_or_panic(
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
                return match if n >= u16::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(right), n))
                } {
                    Some(value) => ChannelItems::make(value),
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
                return ChannelItems::result_or_panic(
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
                return match if n >= u16::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(right), n))
                } {
                    Some(value) => ChannelItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<u16>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u16>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u16>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_be(self) -> Self {
                return ChannelItems::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => ChannelItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return ChannelItems::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => ChannelItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return ChannelItems::result_or_panic(u16::from_be(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return ChannelItems::result_or_panic(u16::from_le(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return ChannelItems::result_or_panic(u16::from_ne_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return ChannelItems::result_or_panic(u16::from_be_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return ChannelItems::result_or_panic(u16::from_le_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u16 {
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
                return ChannelItems::proven(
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
                return ChannelItems::proven(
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
                    Some(value) => ChannelItems::make_proven(value),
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
                    Some(value) => ChannelItems::make_proven(value),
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
                    Some(value) => ChannelItems::make(value),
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
                return ChannelItems::proven(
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
                    Some(value) => ChannelItems::make_proven(value),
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
                return ChannelItems::result_or_panic(Self::raw(self).pow(exp));
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i16 {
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
                return ChannelItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => ChannelItems::make(value),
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
                return ChannelItems::result_or_panic(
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
                    Some(value) => ChannelItems::make(value),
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
                return ChannelItems::result_or_panic(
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
                    Some(value) => ChannelItems::make(value),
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
                    Some(value) => ChannelItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl Channel {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Channel
            where
                T: typekin::facet::Make<Channel, Token>,
            {
                return <T as typekin::facet::Make<Channel, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Channel, u16>
            where
                T: typekin::facet::TryMake<Channel, Token>,
            {
                return<T as typekin::facet::TryMake<Channel, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return self.0 as u16;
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
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u16) -> Self {
                let raw = if raw > 255 { 255 } else { raw };
                debug_assert!(
                    self::ChannelItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self(match ChannelStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Channel: value outside the stored range")
                    }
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
                let raw = rounded as u16;
                let raw = if raw > 255 { 255 } else { raw };
                debug_assert!(
                    self::ChannelItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self(match ChannelStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Channel: value outside the stored range")
                    }
                }));
            }
            #[inline(always)]
            pub const fn try_make(it: u16) -> Result<Self, u16> {
                if it <= 255 {
                    if let Some(value) = ChannelStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
        }
        impl ChannelItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u16) -> bool {
                return value <= 255;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u16) -> Channel {
                if it <= 255 {
                    if let Some(value) = ChannelStorage::store(it) {
                        return Channel(value);
                    }
                }
                core::panic!("Channel: value not in ..=255")
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u16) -> Channel {
                debug_assert!(
                    self::ChannelItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Channel(match ChannelStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Channel: value outside the stored range")
                    }
                });
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: u16) -> Channel {
                if value <= 255 {
                    if let Some(value) = ChannelStorage::store(value) {
                        return Channel(value);
                    }
                }
                core::panic!("Channel: operation result not in ..=255")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make(value: u16) -> Option<Channel> {
                if value <= 255 {
                    if let Some(value) = ChannelStorage::store(value) {
                        return Some(Channel(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make_proven(value: u16) -> Option<Channel> {
                return Some(ChannelItems::proven(value));
            }
        }
        impl Channel {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u16) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte1(self) -> u8 {
                return (Self::raw(self) >> 8 * 1usize & 0xFF as u16) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word0(self) -> u16 {
                return (Self::raw(self) >> 16 * 0usize & 0xFFFF as u16) as u16;
            }
        }
        impl typekin::proof::IntKin for Channel {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::new(false, u16::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(0, 255),
                    ]))
                    .with_extremes(
                        Self(match ChannelStorage::store(u16::MIN) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "Channel: value outside the stored range"
                                )
                            }
                        }),
                        Self(match ChannelStorage::store(255) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "Channel: value outside the stored range"
                                )
                            }
                        }),
                    )
                    .with_domain_dsl("..=255")
                    .with_declaration(6686598981742540849u64);
                unsafe { domain.vouched() }
            };
        }
        impl core::str::FromStr for Channel {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u16 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                if value <= 255 {
                    if let Some(value) = ChannelStorage::store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl From<Channel> for usize {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Channel> for isize {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Channel> for u8 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Channel> for u16 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Channel> for u32 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Channel> for u64 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Channel> for u128 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Channel> for i16 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Channel> for i32 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Channel> for i64 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Channel> for i128 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Channel> for f32 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Channel> for f64 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return value.raw() as Self;
            }
        }
        impl TryFrom<Channel> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Channel) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl core::fmt::Debug for Channel {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Channel")
                    .field(&(self.0 as u16))
                    .finish();
            }
        }
        impl core::hash::Hash for Channel {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u16), state);
            }
        }
        impl typekin::facet::AddRhs<Channel, Token> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Channel,
            ) -> Self::Output {
                let lhs = Channel::raw(self);
                let rhs = Channel::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = ChannelItems::or_panic(value);
                return value;
            }
            type Value = Channel;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                self,
                rhs: Channel,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(self);
                let rhs = Channel::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => ChannelItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for Channel {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Channel {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl typekin::facet::SubRhs<Channel, Token> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Channel,
            ) -> Self::Output {
                let lhs = Channel::raw(self);
                let rhs = Channel::raw(rhs);
                let value = lhs - rhs;
                let value = ChannelItems::or_panic(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                self,
                rhs: Channel,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(self);
                let rhs = Channel::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => ChannelItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::SubRhs<u16, Token> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u16,
            ) -> Self::Output {
                let lhs = Channel::raw(self);
                let rhs =
                    <u16 as typekin::facet::Seal<Channel, Token>>::conversion(
                        rhs,
                    );
                let value = lhs - rhs;
                let value = ChannelItems::or_panic(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                self,
                rhs: u16,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(self);
                let rhs =
                    <u16 as typekin::facet::Seal<Channel, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_sub(rhs) {
                    Some(value) => ChannelItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Channel {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Channel {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl typekin::facet::MulRhs<Channel, Token> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Channel,
            ) -> Self::Output {
                let lhs = Channel::raw(self);
                let rhs = Channel::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_mul(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_mul(rhs) }
                };
                let value = ChannelItems::or_panic(value);
                return value;
            }
            type Value = Channel;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                self,
                rhs: Channel,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(self);
                let rhs = Channel::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => ChannelItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Channel {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Channel {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl typekin::facet::DivRhs<Channel, Token> for Channel {
            type Output = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Channel,
            ) -> Self::Output {
                let lhs = Channel::raw(self);
                let rhs = Channel::raw(rhs);
                let value = lhs / rhs;
                let value = ChannelItems::proven(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                self,
                rhs: Channel,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(self);
                let rhs = Channel::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => ChannelItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::DivRhs<u16, Token> for Channel {
            type Output = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u16,
            ) -> Self::Output {
                let lhs = Channel::raw(self);
                let rhs =
                    <u16 as typekin::facet::Seal<Channel, Token>>::conversion(
                        rhs,
                    );
                let value = lhs / rhs;
                let value = ChannelItems::proven(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                self,
                rhs: u16,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(self);
                let rhs =
                    <u16 as typekin::facet::Seal<Channel, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_div(rhs) {
                    Some(value) => ChannelItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Channel {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Channel {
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
        impl typekin::facet::RemRhs<Channel, Token> for Channel {
            type Output = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Channel,
            ) -> Self::Output {
                let lhs = Channel::raw(self);
                let rhs = Channel::raw(rhs);
                let value = lhs % rhs;
                let value = ChannelItems::proven(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                self,
                rhs: Channel,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(self);
                let rhs = Channel::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => ChannelItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::RemRhs<u16, Token> for Channel {
            type Output = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u16,
            ) -> Self::Output {
                let lhs = Channel::raw(self);
                let rhs =
                    <u16 as typekin::facet::Seal<Channel, Token>>::conversion(
                        rhs,
                    );
                let value = lhs % rhs;
                let value = ChannelItems::proven(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                self,
                rhs: u16,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(self);
                let rhs =
                    <u16 as typekin::facet::Seal<Channel, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_rem(rhs) {
                    Some(value) => ChannelItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Channel {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for Channel {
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
        impl typekin::facet::BitAndRhs<Channel, Token> for Channel {
            type Output = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Channel,
            ) -> Self::Output {
                let lhs = Channel::raw(self);
                let rhs = Channel::raw(rhs);
                let value = lhs & rhs;
                let value = ChannelItems::proven(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                self,
                rhs: Channel,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(self);
                let rhs = Channel::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => ChannelItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::BitAndRhs<u16, Token> for Channel {
            type Output = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u16,
            ) -> Self::Output {
                let lhs = Channel::raw(self);
                let rhs =
                    <u16 as typekin::facet::Seal<Channel, Token>>::conversion(
                        rhs,
                    );
                let value = lhs & rhs;
                let value = ChannelItems::proven(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                self,
                rhs: u16,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(self);
                let rhs =
                    <u16 as typekin::facet::Seal<Channel, Token>>::conversion(
                        rhs,
                    );
                return match Some(lhs & rhs) {
                    Some(value) => ChannelItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for Channel {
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
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for Channel {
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
        impl typekin::facet::BitOrRhs<Channel, Token> for Channel {
            type Output = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Channel,
            ) -> Self::Output {
                let lhs = Channel::raw(self);
                let rhs = Channel::raw(rhs);
                let value = lhs | rhs;
                let value = ChannelItems::proven(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                self,
                rhs: Channel,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(self);
                let rhs = Channel::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => ChannelItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for Channel {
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
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for Channel {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl typekin::facet::BitXorRhs<Channel, Token> for Channel {
            type Output = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: Channel,
            ) -> Self::Output {
                let lhs = Channel::raw(self);
                let rhs = Channel::raw(rhs);
                let value = lhs ^ rhs;
                let value = ChannelItems::proven(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                self,
                rhs: Channel,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(self);
                let rhs = Channel::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => ChannelItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for Channel {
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
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for Channel {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Channel {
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
        impl core::ops::ShlAssign<u32> for Channel {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Channel {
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
                return ChannelItems::proven(value);
            }
        }
        impl core::ops::ShrAssign<u32> for Channel {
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
        impl core::ops::Not for Channel {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for Channel {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Channel {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Channel {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Channel {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u16> for Channel
        where
            u16: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u16,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u16 as typekin::facet::Seal<Channel, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u16> for Channel
        where
            u16: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u16,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl typekin::facet::Typekin for Channel {
            type Raw = u16;
            type Error = u16;
            type Conversions = typekin::facet::conversions::U8;
            const FAILURE_VALUE: &'static str = "Channel: value not in ..=255";
            const FAILURE_RESULT: &'static str =
                "Channel: operation result not in ..=255";
            const FAILURE_MAP: &'static str =
                "Channel: map result not in ..=255";
            const FAILURE_OVERFLOW: &'static str =
                "Channel: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Channel: division by zero";
            const FAILURE_SYNTAX: &'static str = "Channel: text not a u16";
            #[inline(always)]
            fn try_construct(it: u16) -> Result<Self, u16> {
                if it <= 255 {
                    if let Some(value) = ChannelStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[inline(always)]
            fn raw(self) -> u16 {
                return self.0 as u16;
            }
        }
        impl typekin::facet::TryIntoPrim for Channel {
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
        }
        impl typekin::facet::CoreBits for Channel {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn isqrt(self) -> Self {
                return ChannelItems::proven(Self::raw(self).isqrt());
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return ChannelItems::proven(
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
                    Some(value) => ChannelItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::CoreMath for Channel {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return ChannelItems::proven(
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
                return ChannelItems::proven(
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
                    Some(value) => ChannelItems::make_proven(value),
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
                    Some(value) => ChannelItems::make_proven(value),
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
                return ChannelItems::proven(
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
                    Some(value) => ChannelItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::TypekinCore for Channel {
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
        impl typekin::facet::Aspects for Channel {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for Channel {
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
pub use channel::Channel;
#[allow(unused_imports)]
pub use channel::channel;

#[doc(hidden)]
mod percent {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `..=100`, storage = `#[repr(u8)]` enum"]
    pub struct Percent(PercentStorage);

    #[doc(hidden)]
    pub struct PercentItems;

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
    enum PercentStorage {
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
    }
    impl PercentStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn store(raw: u8) -> Option<Self> {
            if (0 <= raw) & (raw <= 100) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
            }
            return None;
        }
    }
    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_percent_6fb2e49ce6302edf {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match Percent::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <Percent as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 8048746846592446175u64
                            );
                            value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Percent: literal not in ..=100: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_6FB2E49CE6302EDF: Percent = {
                #[allow(clippy::redundant_pattern)]
                let value = match Percent::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <Percent as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 8048746846592446175u64
                        );
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Percent: literal not in ..=100: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                value
            };
            TYPEKIN_LIT_6FB2E49CE6302EDF
        }};
    }
    #[doc = " A compile-time checked [`Percent`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_percent_6fb2e49ce6302edf as percent;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<Percent, u8>();
        const _: (
            typekin::proof::internal::hot::Scale,
            typekin::proof::internal::hot::Scale,
        ) = PercentItems::RESCALE_0;
        pub struct Token;

        impl typekin::facet::Seal<Percent, Token> for super::Channel {
            #[inline(always)]
            #[track_caller]
            fn conversion(self) -> u8 {
                return {
                    let (source, target) = PercentItems::RESCALE_0;
                    let value = <super::Channel>::raw(self) as u128;
                    if const {
                        !<super::Channel as typekin::proof::IntKin>::DOMAIN
                            .is_vouched()
                    } && value.wrapping_sub(source.least) > source.span
                    {
                        core::panic!(
                            "Percent: value outside the published domain of Channel"
                        )
                    }
                    let bits: u128 = {
                        let steps = typekin::proof::internal::hot::map(
                            value,
                            source,
                            target,
                            false,
                            typekin::proof::internal::hot::Round::HalfAway,
                        )
                        .wrapping_sub(target.least);
                        let steps = if steps > target.span {
                            target.span
                        }
                        else {
                            steps
                        };
                        target.least.wrapping_add(steps)
                    };
                    bits as u8
                };
            }
        }
        impl typekin::facet::Rescale<Percent, Token> for super::Channel {
            #[doc = " Cannot fail validation: the source's hull maps linearly onto the target's domain."]
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Percent {
                let raw = {
                    let (source, target) = PercentItems::RESCALE_0;
                    let value = <super::Channel>::raw(self) as u128;
                    if const {
                        !<super::Channel as typekin::proof::IntKin>::DOMAIN
                            .is_vouched()
                    } && value.wrapping_sub(source.least) > source.span
                    {
                        core::panic!(
                            "Percent: value outside the published domain of Channel"
                        )
                    }
                    let bits: u128 = {
                        let steps = typekin::proof::internal::hot::map(
                            value,
                            source,
                            target,
                            false,
                            typekin::proof::internal::hot::Round::HalfAway,
                        )
                        .wrapping_sub(target.least);
                        let steps = if steps > target.span {
                            target.span
                        }
                        else {
                            steps
                        };
                        target.least.wrapping_add(steps)
                    };
                    bits as u8
                };
                return PercentItems::rescaled(raw);
            }
        }
        impl typekin::facet::Seal<Percent, Token> for u64 {
            #[inline(always)]
            fn conversion(self) -> u8 {
                return {
                    let (source, target) = PercentItems::RESCALE_1;
                    let value = self as u128;
                    let bits: u128 = {
                        let steps = typekin::proof::internal::hot::map(
                            value,
                            source,
                            target,
                            false,
                            typekin::proof::internal::hot::Round::HalfAway,
                        )
                        .wrapping_sub(target.least);
                        let steps = if steps > target.span {
                            target.span
                        }
                        else {
                            steps
                        };
                        target.least.wrapping_add(steps)
                    };
                    bits as u8
                };
            }
        }
        impl typekin::facet::Rescale<Percent, Token> for u64 {
            #[doc = " Cannot fail validation: the source's hull maps linearly onto the target's domain."]
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Percent {
                let raw = {
                    let (source, target) = PercentItems::RESCALE_1;
                    let value = self as u128;
                    let bits: u128 = {
                        let steps = typekin::proof::internal::hot::map(
                            value,
                            source,
                            target,
                            false,
                            typekin::proof::internal::hot::Round::HalfAway,
                        )
                        .wrapping_sub(target.least);
                        let steps = if steps > target.span {
                            target.span
                        }
                        else {
                            steps
                        };
                        target.least.wrapping_add(steps)
                    };
                    bits as u8
                };
                return PercentItems::rescaled(raw);
            }
        }
        impl typekin::facet::Grant<(Token, Self)> for Percent {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u8)> for Percent {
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
        impl MathRhs<Percent> for Percent {}
        impl typekin::facet::MathSlots<Percent, Token> for Percent {
            type Add = typekin::facet::Override;
            type Sub = typekin::facet::Override;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::Override;
            type Rem = typekin::facet::Override;
        }
        impl MathRhs<Percent> for u8 {}
        impl<T> typekin::facet::MathSlots<T, Token> for Percent
        where
            T: typekin::facet::Math<Percent, Token>,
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
        impl BitRhs<Percent> for Percent {}
        impl typekin::facet::BitSlots<Percent, Token> for Percent {
            type BitAnd = typekin::facet::Override;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<Percent> for u8 {}
        impl<T> typekin::facet::BitSlots<T, Token> for Percent
        where
            T: typekin::facet::Bit<Percent, Token>,
        {
            type BitAnd = typekin::facet::Override;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl Percent {
            pub const BITS: u32 = u8::BITS;
        }
        impl Percent {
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
                return PercentItems::proven(Self::raw(self).isqrt());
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
                return PercentItems::result_or_panic(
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
                    Some(value) => PercentItems::make(value),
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
                return PercentItems::result_or_panic(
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
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return PercentItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return PercentItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return PercentItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return PercentItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => PercentItems::make(value),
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
                return PercentItems::result_or_panic(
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
                    Some(value) => PercentItems::make(value),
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
                return PercentItems::proven(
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
                    Some(value) => PercentItems::make_proven(value),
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
                return PercentItems::result_or_panic(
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
                    Some(value) => PercentItems::make(value),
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
                return PercentItems::result_or_panic(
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
                    Some(value) => PercentItems::make(value),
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
                return PercentItems::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return PercentItems::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return PercentItems::result_or_panic(u8::from_be(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return PercentItems::result_or_panic(u8::from_le(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return PercentItems::result_or_panic(u8::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return PercentItems::result_or_panic(u8::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return PercentItems::result_or_panic(u8::from_le_bytes(bytes));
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
                return PercentItems::proven(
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
                return PercentItems::proven(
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
                    Some(value) => PercentItems::make_proven(value),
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
                    Some(value) => PercentItems::make_proven(value),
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
                    Some(value) => PercentItems::make(value),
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
                return PercentItems::proven(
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
                    Some(value) => PercentItems::make_proven(value),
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
                return PercentItems::result_or_panic(Self::raw(self).pow(exp));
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
                return PercentItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => PercentItems::make(value),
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
                return PercentItems::result_or_panic(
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
                    Some(value) => PercentItems::make(value),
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
                return PercentItems::result_or_panic(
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
                    Some(value) => PercentItems::make(value),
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
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl Percent {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Percent
            where
                T: typekin::facet::Make<Percent, Token>,
            {
                return <T as typekin::facet::Make<Percent, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Percent, u8>
            where
                T: typekin::facet::TryMake<Percent, Token>,
            {
                return<T as typekin::facet::TryMake<Percent, Token> > ::try_make(it);
            }
            #[doc = " Cannot fail validation: maps a `Rescale` friend's hull linearly onto the type's domain, rounding half away from zero."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn rescale<T>(it: T) -> Percent
            where
                T: typekin::facet::Rescale<Percent, Token>,
            {
                return <T as typekin::facet::Rescale<Percent, Token>>::make(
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
                let raw = if raw > 100 { 100 } else { raw };
                debug_assert!(
                    self::PercentItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self(match PercentStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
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
                let raw = if raw > 100 { 100 } else { raw };
                debug_assert!(
                    self::PercentItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self(match PercentStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                }));
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if it <= 100 {
                    if let Some(value) = PercentStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
        }
        impl PercentItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return value <= 100;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u8) -> Percent {
                if it <= 100 {
                    if let Some(value) = PercentStorage::store(it) {
                        return Percent(value);
                    }
                }
                core::panic!("Percent: value not in ..=100")
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u8) -> Percent {
                debug_assert!(
                    self::PercentItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Percent(match PercentStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn rescaled(raw: u8) -> Percent {
                debug_assert!(
                    self::PercentItems::is_valid(raw),
                    "typekin rescale proof violated",
                );
                return Percent(match PercentStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            }
            const RESCALE_0: (
                typekin::proof::internal::hot::Scale,
                typekin::proof::internal::hot::Scale,
            ) = (
                typekin::proof::internal::rescale::source_hull(
                    &<super::Channel as typekin::proof::IntKin>::DOMAIN,
                    "cannot rescale Channel onto Percent: ",
                    "the domain of Channel is not one interval",
                    "the domain of Channel holds a single value",
                ),
                typekin::proof::internal::hot::Scale {
                    least: 0u128,
                    span: 100u128,
                },
            );
            const RESCALE_1: (
                typekin::proof::internal::hot::Scale,
                typekin::proof::internal::hot::Scale,
            ) = (
                typekin::proof::internal::hot::Scale {
                    least: 0u128,
                    span: 18446744073709551615u128,
                },
                typekin::proof::internal::hot::Scale {
                    least: 0u128,
                    span: 100u128,
                },
            );
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: u8) -> Percent {
                if value <= 100 {
                    if let Some(value) = PercentStorage::store(value) {
                        return Percent(value);
                    }
                }
                core::panic!("Percent: operation result not in ..=100")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make(value: u8) -> Option<Percent> {
                if value <= 100 {
                    if let Some(value) = PercentStorage::store(value) {
                        return Some(Percent(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make_proven(value: u8) -> Option<Percent> {
                return Some(PercentItems::proven(value));
            }
        }
        impl Percent {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl typekin::proof::IntKin for Percent {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::new(false, u8::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(0, 100),
                    ]))
                    .with_table(
                        &const {
                            let mut table = [false; 256];
                            let mut index = 0;
                            while index < 256 {
                                let value: u8 = index as u8;
                                table[index] = PercentItems::is_valid(value);
                                index += 1;
                            }
                            table
                        },
                    )
                    .with_extremes(
                        Self(match PercentStorage::store(u8::MIN) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "Percent: value outside the stored range"
                                )
                            }
                        }),
                        Self(match PercentStorage::store(100) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "Percent: value outside the stored range"
                                )
                            }
                        }),
                    )
                    .with_domain_dsl("..=100")
                    .with_declaration(8048746846592446175u64);
                unsafe { domain.vouched() }
            };
        }
        impl core::str::FromStr for Percent {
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
                if value <= 100 {
                    if let Some(value) = PercentStorage::store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl From<Percent> for usize {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for isize {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for u8 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for u16 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for u32 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for u64 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for u128 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for i8 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for i16 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for i32 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for i64 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for i128 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for f32 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Percent> for f64 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return value.raw() as Self;
            }
        }
        impl core::fmt::Debug for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Percent")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for Percent {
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
        impl typekin::facet::AddRhs<Percent, Token> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = PercentItems::or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                self,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => PercentItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for Percent {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Percent {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl typekin::facet::SubRhs<Percent, Token> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                let value = lhs - rhs;
                let value = PercentItems::or_panic(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                self,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::SubRhs<u8, Token> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        rhs,
                    );
                let value = lhs - rhs;
                let value = PercentItems::or_panic(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_sub(rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Percent {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Percent {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Percent {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Percent {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl typekin::facet::DivRhs<Percent, Token> for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                let value = lhs / rhs;
                let value = PercentItems::proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                self,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::DivRhs<u8, Token> for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        rhs,
                    );
                let value = lhs / rhs;
                let value = PercentItems::proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_div(rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Percent {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Percent {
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
        impl typekin::facet::RemRhs<Percent, Token> for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                let value = lhs % rhs;
                let value = PercentItems::proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                self,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::RemRhs<u8, Token> for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        rhs,
                    );
                let value = lhs % rhs;
                let value = PercentItems::proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_rem(rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Percent {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for Percent {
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
        impl typekin::facet::BitAndRhs<Percent, Token> for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                let value = lhs & rhs;
                let value = PercentItems::proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                self,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs = Percent::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::BitAndRhs<u8, Token> for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Percent::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        rhs,
                    );
                let value = lhs & rhs;
                let value = PercentItems::proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        rhs,
                    );
                return match Some(lhs & rhs) {
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for Percent {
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
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for Percent {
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
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for Percent {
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
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for Percent {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for Percent {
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
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for Percent {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Percent {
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
        impl core::ops::ShlAssign<u32> for Percent {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Percent {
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
                return PercentItems::proven(value);
            }
        }
        impl core::ops::ShrAssign<u32> for Percent {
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
        impl core::ops::Not for Percent {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for Percent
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
                    <u8 as typekin::facet::Seal<Percent, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for Percent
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
        impl typekin::facet::Typekin for Percent {
            type Raw = u8;
            type Error = u8;
            type Conversions = typekin::facet::conversions::All;
            const FAILURE_VALUE: &'static str = "Percent: value not in ..=100";
            const FAILURE_RESULT: &'static str =
                "Percent: operation result not in ..=100";
            const FAILURE_MAP: &'static str =
                "Percent: map result not in ..=100";
            const FAILURE_OVERFLOW: &'static str =
                "Percent: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Percent: division by zero";
            const FAILURE_SYNTAX: &'static str = "Percent: text not a u8";
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                if it <= 100 {
                    if let Some(value) = PercentStorage::store(it) {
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
        impl typekin::facet::TryIntoPrim for Percent {
            #[inline(always)]
            fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
        }
        impl typekin::facet::CoreBits for Percent {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn isqrt(self) -> Self {
                return PercentItems::proven(Self::raw(self).isqrt());
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return PercentItems::proven(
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
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::CoreMath for Percent {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return PercentItems::proven(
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
                return PercentItems::proven(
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
                    Some(value) => PercentItems::make_proven(value),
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
                    Some(value) => PercentItems::make_proven(value),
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
                return PercentItems::proven(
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
                    Some(value) => PercentItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::TypekinCore for Percent {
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
        impl typekin::facet::Aspects for Percent {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for Percent {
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
pub use percent::Percent;
#[allow(unused_imports)]
pub use percent::percent;

#[doc(hidden)]
mod digit {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = " `round = floor`: only the greatest `u8` reaches 9."]
    #[doc = "\n\ndomain = `..=9`, storage = `#[repr(u8)]` enum"]
    pub struct Digit(DigitStorage);

    #[doc(hidden)]
    pub struct DigitItems;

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
    enum DigitStorage {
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
    }
    impl DigitStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn store(raw: u8) -> Option<Self> {
            if (0 <= raw) & (raw <= 9) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
            }
            return None;
        }
    }
    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_digit_6787b8cb4528b813 {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match Digit::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <Digit as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 7460134490940684307u64
                            );
                            value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Digit: literal not in ..=9: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_6787B8CB4528B813: Digit = {
                #[allow(clippy::redundant_pattern)]
                let value = match Digit::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <Digit as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 7460134490940684307u64
                        );
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Digit: literal not in ..=9: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                value
            };
            TYPEKIN_LIT_6787B8CB4528B813
        }};
    }
    #[doc = " A compile-time checked [`Digit`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_digit_6787b8cb4528b813 as digit;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<Digit, u8>();
        pub struct Token;

        impl typekin::facet::Seal<Digit, Token> for u8 {
            #[inline(always)]
            fn conversion(self) -> u8 {
                return self as u8;
            }
        }
        impl typekin::facet::Bit<Digit, Token> for u8 {}
        impl typekin::facet::Math<Digit, Token> for u8 {}
        impl typekin::facet::Rel<Digit, Token> for u8 {}
        impl typekin::facet::Rescale<Digit, Token> for u8 {
            #[doc = " Cannot fail validation: the source's hull maps linearly onto the target's domain."]
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Digit {
                let raw = {
                    let (source, target) = DigitItems::RESCALE_0;
                    let value = self as u128;
                    let bits: u128 = {
                        let steps = typekin::proof::internal::hot::map(
                            value,
                            source,
                            target,
                            false,
                            typekin::proof::internal::hot::Round::Floor,
                        )
                        .wrapping_sub(target.least);
                        let steps = if steps > target.span {
                            target.span
                        }
                        else {
                            steps
                        };
                        target.least.wrapping_add(steps)
                    };
                    bits as u8
                };
                return DigitItems::rescaled(raw);
            }
        }
        impl typekin::facet::Grant<(Token, Self)> for Digit {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
            + typekin::facet::ApplyMul<W, Token>
            + typekin::facet::ApplyDiv<W, Token>
            + typekin::facet::ApplyRem<W, Token>
        {
        }
        impl MathRhs<Digit> for Digit {}
        impl MathRhs<Digit> for u8 {}
        impl<T> typekin::facet::MathSlots<T, Token> for Digit
        where
            T: typekin::facet::Math<Digit, Token>,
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
        impl BitRhs<Digit> for Digit {}
        impl typekin::facet::BitSlots<Digit, Token> for Digit {
            type BitAnd = typekin::facet::Override;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<Digit> for u8 {}
        impl<T> typekin::facet::BitSlots<T, Token> for Digit
        where
            T: typekin::facet::Bit<Digit, Token>,
        {
            type BitAnd = typekin::facet::Override;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl Digit {
            pub const BITS: u32 = u8::BITS;
        }
        impl Digit {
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
                return DigitItems::proven(Self::raw(self).isqrt());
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
                return DigitItems::result_or_panic(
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
                    Some(value) => DigitItems::make(value),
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
                return DigitItems::result_or_panic(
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
                    Some(value) => DigitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return DigitItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => DigitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return DigitItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => DigitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return DigitItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => DigitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return DigitItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => DigitItems::make(value),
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
                return DigitItems::result_or_panic(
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
                    Some(value) => DigitItems::make(value),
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
                return DigitItems::proven(Self::raw(self).unbounded_shr(rhs));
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
                    Some(value) => DigitItems::make_proven(value),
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
                return DigitItems::result_or_panic(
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
                    Some(value) => DigitItems::make(value),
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
                return DigitItems::result_or_panic(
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
                    Some(value) => DigitItems::make(value),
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
                return DigitItems::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => DigitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return DigitItems::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => DigitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return DigitItems::result_or_panic(u8::from_be(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return DigitItems::result_or_panic(u8::from_le(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return DigitItems::result_or_panic(u8::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return DigitItems::result_or_panic(u8::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return DigitItems::result_or_panic(u8::from_le_bytes(bytes));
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
                return DigitItems::proven(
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
                return DigitItems::proven(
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
                    Some(value) => DigitItems::make_proven(value),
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
                    Some(value) => DigitItems::make_proven(value),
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
                    Some(value) => DigitItems::make(value),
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
                return DigitItems::proven(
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
                    Some(value) => DigitItems::make_proven(value),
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
                return DigitItems::result_or_panic(Self::raw(self).pow(exp));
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
                return DigitItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => DigitItems::make(value),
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
                return DigitItems::result_or_panic(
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
                    Some(value) => DigitItems::make(value),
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
                return DigitItems::result_or_panic(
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
                    Some(value) => DigitItems::make(value),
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
                    Some(value) => DigitItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl Digit {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Digit
            where
                T: typekin::facet::Make<Digit, Token>,
            {
                return <T as typekin::facet::Make<Digit, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Digit, u8>
            where
                T: typekin::facet::TryMake<Digit, Token>,
            {
                return <T as typekin::facet::TryMake<Digit, Token>>::try_make(
                    it,
                );
            }
            #[doc = " Cannot fail validation: maps a `Rescale` friend's hull linearly onto the type's domain, rounding down (`round = floor`)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn rescale<T>(it: T) -> Digit
            where
                T: typekin::facet::Rescale<Digit, Token>,
            {
                return <T as typekin::facet::Rescale<Digit, Token>>::make(it);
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
                let raw = if raw > 9 { 9 } else { raw };
                debug_assert!(
                    self::DigitItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self(match DigitStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Digit: value outside the stored range")
                    }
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
                let raw = if raw > 9 { 9 } else { raw };
                debug_assert!(
                    self::DigitItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self(match DigitStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Digit: value outside the stored range")
                    }
                }));
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if it <= 9 {
                    if let Some(value) = DigitStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
        }
        impl DigitItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return value <= 9;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u8) -> Digit {
                if it <= 9 {
                    if let Some(value) = DigitStorage::store(it) {
                        return Digit(value);
                    }
                }
                core::panic!("Digit: value not in ..=9")
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u8) -> Digit {
                debug_assert!(
                    self::DigitItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Digit(match DigitStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Digit: value outside the stored range")
                    }
                });
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn rescaled(raw: u8) -> Digit {
                debug_assert!(
                    self::DigitItems::is_valid(raw),
                    "typekin rescale proof violated",
                );
                return Digit(match DigitStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Digit: value outside the stored range")
                    }
                });
            }
            const RESCALE_0: (
                typekin::proof::internal::hot::Scale,
                typekin::proof::internal::hot::Scale,
            ) = (
                typekin::proof::internal::hot::Scale {
                    least: 0u128,
                    span: 255u128,
                },
                typekin::proof::internal::hot::Scale {
                    least: 0u128,
                    span: 9u128,
                },
            );
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: u8) -> Digit {
                if value <= 9 {
                    if let Some(value) = DigitStorage::store(value) {
                        return Digit(value);
                    }
                }
                core::panic!("Digit: operation result not in ..=9")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make(value: u8) -> Option<Digit> {
                if value <= 9 {
                    if let Some(value) = DigitStorage::store(value) {
                        return Some(Digit(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make_proven(value: u8) -> Option<Digit> {
                return Some(DigitItems::proven(value));
            }
        }
        impl Digit {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl typekin::proof::IntKin for Digit {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::new(false, u8::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(0, 9),
                    ]))
                    .with_table(
                        &const {
                            let mut table = [false; 256];
                            let mut index = 0;
                            while index < 256 {
                                let value: u8 = index as u8;
                                table[index] = DigitItems::is_valid(value);
                                index += 1;
                            }
                            table
                        },
                    )
                    .with_extremes(
                        Self(match DigitStorage::store(u8::MIN) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "Digit: value outside the stored range"
                                )
                            }
                        }),
                        Self(match DigitStorage::store(9) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "Digit: value outside the stored range"
                                )
                            }
                        }),
                    )
                    .with_domain_dsl("..=9")
                    .with_declaration(7460134490940684307u64);
                unsafe { domain.vouched() }
            };
        }
        impl core::str::FromStr for Digit {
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
                if value <= 9 {
                    if let Some(value) = DigitStorage::store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl From<Digit> for usize {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Digit> for isize {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Digit> for u8 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Digit> for u16 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Digit> for u32 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Digit> for u64 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Digit> for u128 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Digit> for i8 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Digit> for i16 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Digit> for i32 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Digit> for i64 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Digit> for i128 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Digit> for f32 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Digit> for f64 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return value.raw() as Self;
            }
        }
        impl core::fmt::Debug for Digit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Digit").field(&(self.0 as u8)).finish();
            }
        }
        impl core::hash::Hash for Digit {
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
        impl typekin::facet::AddRhs<Digit, Token> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Digit,
            ) -> Self::Output {
                let lhs = Digit::raw(self);
                let rhs = Digit::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = DigitItems::or_panic(value);
                return value;
            }
            type Value = Digit;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                self,
                rhs: Digit,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(self);
                let rhs = Digit::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => DigitItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for Digit {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Digit {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl typekin::facet::SubRhs<Digit, Token> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Digit,
            ) -> Self::Output {
                let lhs = Digit::raw(self);
                let rhs = Digit::raw(rhs);
                let value = lhs - rhs;
                let value = DigitItems::or_panic(value);
                return value;
            }
            type Value = Digit;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                self,
                rhs: Digit,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(self);
                let rhs = Digit::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => DigitItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::SubRhs<u8, Token> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Digit::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Digit, Token>>::conversion(rhs);
                let value = lhs - rhs;
                let value = DigitItems::or_panic(value);
                return value;
            }
            type Value = Digit;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Digit, Token>>::conversion(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => DigitItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Digit {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Digit {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl typekin::facet::MulRhs<Digit, Token> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Digit,
            ) -> Self::Output {
                let lhs = Digit::raw(self);
                let rhs = Digit::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_mul(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_mul(rhs) }
                };
                let value = DigitItems::or_panic(value);
                return value;
            }
            type Value = Digit;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                self,
                rhs: Digit,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(self);
                let rhs = Digit::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => DigitItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Digit {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Digit {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl typekin::facet::DivRhs<Digit, Token> for Digit {
            type Output = Digit;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Digit,
            ) -> Self::Output {
                let lhs = Digit::raw(self);
                let rhs = Digit::raw(rhs);
                let value = lhs / rhs;
                let value = DigitItems::proven(value);
                return value;
            }
            type Value = Digit;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                self,
                rhs: Digit,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(self);
                let rhs = Digit::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => DigitItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::DivRhs<u8, Token> for Digit {
            type Output = Digit;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Digit::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Digit, Token>>::conversion(rhs);
                let value = lhs / rhs;
                let value = DigitItems::proven(value);
                return value;
            }
            type Value = Digit;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Digit, Token>>::conversion(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => DigitItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Digit {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Digit {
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
        impl typekin::facet::RemRhs<Digit, Token> for Digit {
            type Output = Digit;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Digit,
            ) -> Self::Output {
                let lhs = Digit::raw(self);
                let rhs = Digit::raw(rhs);
                let value = lhs % rhs;
                let value = DigitItems::proven(value);
                return value;
            }
            type Value = Digit;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                self,
                rhs: Digit,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(self);
                let rhs = Digit::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => DigitItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::RemRhs<u8, Token> for Digit {
            type Output = Digit;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Digit::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Digit, Token>>::conversion(rhs);
                let value = lhs % rhs;
                let value = DigitItems::proven(value);
                return value;
            }
            type Value = Digit;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Digit, Token>>::conversion(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => DigitItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Digit {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for Digit {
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
        impl typekin::facet::BitAndRhs<Digit, Token> for Digit {
            type Output = Digit;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Digit,
            ) -> Self::Output {
                let lhs = Digit::raw(self);
                let rhs = Digit::raw(rhs);
                let value = lhs & rhs;
                let value = DigitItems::proven(value);
                return value;
            }
            type Value = Digit;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                self,
                rhs: Digit,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(self);
                let rhs = Digit::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => DigitItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::BitAndRhs<u8, Token> for Digit {
            type Output = Digit;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u8,
            ) -> Self::Output {
                let lhs = Digit::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Digit, Token>>::conversion(rhs);
                let value = lhs & rhs;
                let value = DigitItems::proven(value);
                return value;
            }
            type Value = Digit;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                self,
                rhs: u8,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(self);
                let rhs =
                    <u8 as typekin::facet::Seal<Digit, Token>>::conversion(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => DigitItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for Digit {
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
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for Digit {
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
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for Digit {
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
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for Digit {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for Digit {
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
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for Digit {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Digit {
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
        impl core::ops::ShlAssign<u32> for Digit {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Digit {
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
                return DigitItems::proven(value);
            }
        }
        impl core::ops::ShrAssign<u32> for Digit {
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
        impl core::ops::Not for Digit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for Digit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Digit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Digit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Digit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for Digit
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
                    <u8 as typekin::facet::Seal<Digit, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for Digit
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
        impl typekin::facet::Typekin for Digit {
            type Raw = u8;
            type Error = u8;
            type Conversions = typekin::facet::conversions::All;
            const FAILURE_VALUE: &'static str = "Digit: value not in ..=9";
            const FAILURE_RESULT: &'static str =
                "Digit: operation result not in ..=9";
            const FAILURE_MAP: &'static str = "Digit: map result not in ..=9";
            const FAILURE_OVERFLOW: &'static str = "Digit: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Digit: division by zero";
            const FAILURE_SYNTAX: &'static str = "Digit: text not a u8";
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                if it <= 9 {
                    if let Some(value) = DigitStorage::store(it) {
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
        impl typekin::facet::TryIntoPrim for Digit {
            #[inline(always)]
            fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
        }
        impl typekin::facet::CoreBits for Digit {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn isqrt(self) -> Self {
                return DigitItems::proven(Self::raw(self).isqrt());
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return DigitItems::proven(Self::raw(self).unbounded_shr(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => DigitItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::CoreMath for Digit {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return DigitItems::proven(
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
                return DigitItems::proven(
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
                    Some(value) => DigitItems::make_proven(value),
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
                    Some(value) => DigitItems::make_proven(value),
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
                return DigitItems::proven(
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
                    Some(value) => DigitItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::TypekinCore for Digit {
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
        impl typekin::facet::Aspects for Digit {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for Digit {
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
pub use digit::Digit;
#[allow(unused_imports)]
pub use digit::digit;

#[doc(hidden)]
mod unit {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[cfg_attr(
        not(any(target_arch = "aarch64", target_arch = "arm")),
        derive(::core::cmp::PartialOrd)
    )]
    #[doc = "\n\ndomain = `0.0..=1.0`, storage = `f64`"]
    pub struct Unit(f64);

    #[doc(hidden)]
    pub struct UnitItems;

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_unit_ac7349ebbed4d348 {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match Unit::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <Unit as ::typekin::proof::FloatKin>::DOMAIN
                                    .declaration()
                                    == 12426357073713091400u64
                            );
                            value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Unit: literal not in 0.0..=1.0: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_AC7349EBBED4D348: Unit = {
                #[allow(clippy::redundant_pattern)]
                let value = match Unit::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <Unit as ::typekin::proof::FloatKin>::DOMAIN
                                .declaration()
                                == 12426357073713091400u64
                        );
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Unit: literal not in 0.0..=1.0: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                value
            };
            TYPEKIN_LIT_AC7349EBBED4D348
        }};
    }
    #[doc = " A compile-time checked [`Unit`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_unit_ac7349ebbed4d348 as unit;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<Unit, f64>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Unit {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, f64)> for Unit {
            type Rights =
                typekin::facet::Rights<false, false, true, false, true>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
            + typekin::facet::ApplyMul<W, Token>
            + typekin::facet::ApplyDiv<W, Token>
            + typekin::facet::ApplyRem<W, Token>
        {
        }
        impl MathRhs<Unit> for Unit {}
        impl typekin::facet::MathSlots<Unit, Token> for Unit {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl MathRhs<Unit> for f64 {}
        impl<T> typekin::facet::MathSlots<T, Token> for Unit
        where
            T: typekin::facet::Math<Unit, Token>,
        {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl Unit {
            #[doc = " Always `false`: no value in the type's domain is NaN."]
            #[must_use]
            #[inline(always)]
            pub const fn is_nan(self) -> bool {
                return false;
            }
            #[doc = " Always `true`: every value in the type's domain is finite."]
            #[must_use]
            #[inline(always)]
            pub const fn is_finite(self) -> bool {
                return true;
            }
            #[doc = " Always `false`: no value in the type's domain is infinite."]
            #[must_use]
            #[inline(always)]
            pub const fn is_infinite(self) -> bool {
                return false;
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_normal(self) -> bool {
                return Self::raw(self).is_normal();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_subnormal(self) -> bool {
                return Self::raw(self).is_subnormal();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_sign_positive(self) -> bool {
                return Self::raw(self).is_sign_positive();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_sign_negative(self) -> bool {
                return Self::raw(self).is_sign_negative();
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs(self) -> Self {
                let it = Self::raw(self).abs();
                return Self(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_abs(self) -> Option<Self> {
                return match Some(Self::raw(self).abs()) {
                    Some(value) => UnitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn signum(self) -> Self {
                let it = Self::raw(self).signum();
                return UnitItems::result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_signum(self) -> Option<Self> {
                return match Some(Self::raw(self).signum()) {
                    Some(value) => UnitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn copysign(
                self,
                sign: Self,
            ) -> Self {
                let it = Self::raw(self).copysign(Self::raw(sign));
                return UnitItems::result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_copysign(
                self,
                sign: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).copysign(Self::raw(sign))) {
                    Some(value) => UnitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn recip(self) -> Self {
                let it = Self::raw(self).recip();
                return UnitItems::result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_recip(self) -> Option<Self> {
                return match Some(Self::raw(self).recip()) {
                    Some(value) => UnitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_degrees(self) -> Self {
                let it = Self::raw(self).to_degrees();
                return UnitItems::result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_degrees(self) -> Option<Self> {
                return match Some(Self::raw(self).to_degrees()) {
                    Some(value) => UnitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_radians(self) -> Self {
                let it = Self::raw(self).to_radians();
                return UnitItems::result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_radians(self) -> Option<Self> {
                return match Some(Self::raw(self).to_radians()) {
                    Some(value) => UnitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_up(self) -> Self {
                let it = Self::raw(self).next_up();
                return UnitItems::result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_up(self) -> Option<Self> {
                return match Some(Self::raw(self).next_up()) {
                    Some(value) => UnitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_down(self) -> Self {
                let it = Self::raw(self).next_down();
                return UnitItems::result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_down(self) -> Option<Self> {
                return match Some(Self::raw(self).next_down()) {
                    Some(value) => UnitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                that: Self,
            ) -> Self {
                let it = Self::raw(self).midpoint(Self::raw(that));
                return UnitItems::result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_midpoint(
                self,
                that: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(that))) {
                    Some(value) => UnitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn min(
                self,
                that: Self,
            ) -> Self {
                let it = Self::raw(self).min(Self::raw(that));
                return Self(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_min(
                self,
                that: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).min(Self::raw(that))) {
                    Some(value) => UnitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn max(
                self,
                that: Self,
            ) -> Self {
                let it = Self::raw(self).max(Self::raw(that));
                return Self(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_max(
                self,
                that: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).max(Self::raw(that))) {
                    Some(value) => UnitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn clamp(
                self,
                min: Self,
                max: Self,
            ) -> Self {
                let it = Self::raw(self).clamp(Self::raw(min), Self::raw(max));
                return Self(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn classify(self) -> core::num::FpCategory {
                return Self::raw(self).classify();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_bits(self) -> u64 {
                return Self::raw(self).to_bits();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_bits(bits: u64) -> Self {
                return UnitItems::result_or_panic(f64::from_bits(bits));
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<f64>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<f64>()]) -> Self {
                return UnitItems::result_or_panic(f64::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<f64>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<f64>()]) -> Self {
                return UnitItems::result_or_panic(f64::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<f64>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<f64>()]) -> Self {
                return UnitItems::result_or_panic(f64::from_le_bytes(bytes));
            }
        }
        impl Unit {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Unit
            where
                T: typekin::facet::Make<Unit, Token>,
            {
                return <T as typekin::facet::Make<Unit, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Unit, f64>
            where
                T: typekin::facet::TryMake<Unit, Token>,
            {
                return <T as typekin::facet::TryMake<Unit, Token>>::try_make(
                    it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> f64 {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as f64 == r && r < 18446744073709551616.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as f64 == r && r < 9223372036854775808.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                return if t as f64 == r && r < 18446744073709551616.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                let r = Self::raw(self);
                let t = r as u128;
                return if t as f64 == r
                    && r < 340282366920938463463374607431768211456.0
                {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let r = Self::raw(self);
                let t = r as i64;
                return if t as f64 == r && r < 9223372036854775808.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                let r = Self::raw(self);
                let t = r as i128;
                return if t as f64 == r
                    && r < 170141183460469231731687303715884105728.0
                {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let r = Self::raw(self);
                let t = r as f32;
                return if t as f64 == r || r.is_nan() {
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
            pub const fn make_clamped(raw: f64) -> Self {
                let raw = if raw < 0.0 {
                    0.0
                }
                else if raw > 1.0 {
                    1.0
                }
                else {
                    raw
                };
                if raw.is_nan() {
                    core::panic!("Unit: value not in 0.0..=1.0")
                }
                if cfg!(debug_assertions) && !UnitItems::is_valid(raw) {
                    core::panic!("Unit: value not in 0.0..=1.0")
                }
                return Self(raw);
            }
            #[inline(always)]
            pub const fn try_make(it: f64) -> Result<Self, f64> {
                return if it >= 0.0 && it <= 1.0 {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
        }
        impl UnitItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: f64) -> bool {
                return value >= 0.0 && value <= 1.0;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: f64) -> Unit {
                return if it >= 0.0 && it <= 1.0 {
                    Unit(it)
                }
                else {
                    core::panic!("Unit: value not in 0.0..=1.0")
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: f64) -> Unit {
                return if value >= 0.0 && value <= 1.0 {
                    Unit(value)
                }
                else {
                    core::panic!("Unit: operation result not in 0.0..=1.0")
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn make(value: f64) -> Option<Unit> {
                return if value >= 0.0 && value <= 1.0 {
                    Some(Unit(value))
                }
                else {
                    None
                };
            }
        }
        impl typekin::proof::FloatKin for Unit {
            const DOMAIN: typekin::proof::FloatDomain<Self> = {
                let domain = typekin::proof::FloatDomain::new(
                    typekin::proof::FloatKind::F64,
                )
                .with_form(typekin::proof::FloatForm::f64(
                    &[typekin::proof::FloatInterval::f64(0.0, 1.0)],
                    typekin::proof::FloatFlags::ZEROS,
                ))
                .with_extremes(Self(0.0), Self(1.0))
                .with_domain_dsl("0.0..=1.0")
                .with_declaration(12426357073713091400u64);
                unsafe { domain.vouched() }
            };
        }
        impl AsRef<f64> for Unit {
            #[inline(always)]
            fn as_ref(&self) -> &f64 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Unit {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <f64 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if value >= 0.0 && value <= 1.0 {
                    Ok(Self(value))
                }
                else {
                    Err(())
                };
            }
        }
        impl From<Unit> for f64 {
            #[inline(always)]
            fn from(value: Unit) -> Self {
                return value.raw() as Self;
            }
        }
        impl TryFrom<Unit> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        impl TryFrom<Unit> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<Unit> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<Unit> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl TryFrom<Unit> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u32(value);
            }
        }
        impl TryFrom<Unit> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u64(value);
            }
        }
        impl TryFrom<Unit> for u128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u128(value);
            }
        }
        impl TryFrom<Unit> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<Unit> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl TryFrom<Unit> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i32(value);
            }
        }
        impl TryFrom<Unit> for i64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i64(value);
            }
        }
        impl TryFrom<Unit> for i128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i128(value);
            }
        }
        impl TryFrom<Unit> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f32(value);
            }
        }
        impl core::fmt::Debug for Unit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Unit").field(&self.0).finish();
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for Unit {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Unit {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Unit {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Unit {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Unit {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Unit {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Unit {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Unit {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Unit {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for Unit {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl core::ops::Neg for Unit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn neg(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::neg(self);
            }
        }
        impl PartialEq<f64> for Unit
        where
            f64: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &f64,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <f64 as typekin::facet::Seal<Unit, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        #[cfg(any(target_arch = "aarch64", target_arch = "arm"))]
        impl PartialOrd<f64> for Unit
        where
            f64: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &f64,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs =
                    <f64 as typekin::facet::Seal<Unit, Token>>::conversion(
                        *rhs,
                    );
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    < <f64 as typekin::facet::Seal<Unit, Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    <= <f64 as typekin::facet::Seal<Unit, Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    > <f64 as typekin::facet::Seal<Unit, Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    >= <f64 as typekin::facet::Seal<Unit, Token>>::conversion(
                        *rhs,
                    );
            }
        }
        #[cfg(not(any(target_arch = "aarch64", target_arch = "arm")))]
        impl PartialOrd<f64> for Unit
        where
            f64: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &f64,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        #[cfg(any(target_arch = "aarch64", target_arch = "arm"))]
        impl PartialOrd for Unit {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Self,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = Self::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &Self,
            ) -> bool {
                return Self::raw(*self) < Self::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &Self,
            ) -> bool {
                return Self::raw(*self) <= Self::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &Self,
            ) -> bool {
                return Self::raw(*self) > Self::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &Self,
            ) -> bool {
                return Self::raw(*self) >= Self::raw(*rhs);
            }
        }
        impl core::fmt::LowerExp for Unit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperExp for Unit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
        impl core::iter::Sum for Unit {
            #[inline(always)]
            fn sum<I>(iter: I) -> Self
            where
                I: Iterator<Item = Self>,
            {
                let raw = {
                    let mut items = iter.map(|it| Self::raw(it));
                    match items.next() {
                        Some(first) => {
                            items.fold(first, |folded, it| folded + it)
                        }
                        None => 0.0,
                    }
                };
                return UnitItems::result_or_panic(raw);
            }
        }
        impl<'item> core::iter::Sum<&'item Unit> for Unit {
            #[inline(always)]
            fn sum<I>(iter: I) -> Self
            where
                I: Iterator<Item = &'item Self>,
            {
                let raw = {
                    let mut items = iter.map(|it| Self::raw(*it));
                    match items.next() {
                        Some(first) => {
                            items.fold(first, |folded, it| folded + it)
                        }
                        None => 0.0,
                    }
                };
                return UnitItems::result_or_panic(raw);
            }
        }
        impl core::iter::Product for Unit {
            #[inline(always)]
            fn product<I>(iter: I) -> Self
            where
                I: Iterator<Item = Self>,
            {
                let raw = {
                    let mut items = iter.map(|it| Self::raw(it));
                    match items.next() {
                        Some(first) => {
                            items.fold(first, |folded, it| folded * it)
                        }
                        None => 1.0,
                    }
                };
                return UnitItems::result_or_panic(raw);
            }
        }
        impl<'item> core::iter::Product<&'item Unit> for Unit {
            #[inline(always)]
            fn product<I>(iter: I) -> Self
            where
                I: Iterator<Item = &'item Self>,
            {
                let raw = {
                    let mut items = iter.map(|it| Self::raw(*it));
                    match items.next() {
                        Some(first) => {
                            items.fold(first, |folded, it| folded * it)
                        }
                        None => 1.0,
                    }
                };
                return UnitItems::result_or_panic(raw);
            }
        }
        impl typekin::facet::Typekin for Unit {
            type Raw = f64;
            type Error = f64;
            type Conversions = typekin::facet::conversions::F64;
            const FAILURE_VALUE: &'static str = "Unit: value not in 0.0..=1.0";
            const FAILURE_RESULT: &'static str =
                "Unit: operation result not in 0.0..=1.0";
            const FAILURE_MAP: &'static str =
                "Unit: map result not in 0.0..=1.0";
            const FAILURE_OVERFLOW: &'static str = "Unit: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Unit: division by zero";
            const FAILURE_SYNTAX: &'static str = "Unit: text not an f64";
            #[inline(always)]
            fn try_construct(it: f64) -> Result<Self, f64> {
                return if it >= 0.0 && it <= 1.0 {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
            #[inline(always)]
            fn raw(self) -> f64 {
                return self.0;
            }
        }
        impl typekin::facet::CoreFloat for Unit {
            #[doc = " Always `false`: no value in the type's domain is NaN."]
            #[inline(always)]
            fn is_nan(self) -> bool {
                return false;
            }
            #[doc = " Always `true`: every value in the type's domain is finite."]
            #[inline(always)]
            fn is_finite(self) -> bool {
                return true;
            }
            #[doc = " Always `false`: no value in the type's domain is infinite."]
            #[inline(always)]
            fn is_infinite(self) -> bool {
                return false;
            }
            #[inline(always)]
            fn abs(self) -> Self {
                let it = Self::raw(self).abs();
                return Self(it);
            }
            #[inline(always)]
            fn checked_abs(self) -> Option<Self> {
                return match Some(Self::raw(self).abs()) {
                    Some(value) => UnitItems::make(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::CoreFloatUnordered for Unit {
            #[inline(always)]
            fn min(
                self,
                that: Self,
            ) -> Self {
                let it = Self::raw(self).min(Self::raw(that));
                return Self(it);
            }
            #[inline(always)]
            fn checked_min(
                self,
                that: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).min(Self::raw(that))) {
                    Some(value) => UnitItems::make(value),
                    None => None,
                };
            }
            #[inline(always)]
            fn max(
                self,
                that: Self,
            ) -> Self {
                let it = Self::raw(self).max(Self::raw(that));
                return Self(it);
            }
            #[inline(always)]
            fn checked_max(
                self,
                that: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).max(Self::raw(that))) {
                    Some(value) => UnitItems::make(value),
                    None => None,
                };
            }
            #[inline(always)]
            #[track_caller]
            fn clamp(
                self,
                min: Self,
                max: Self,
            ) -> Self {
                let it = Self::raw(self).clamp(Self::raw(min), Self::raw(max));
                return Self(it);
            }
        }
        impl typekin::facet::TypekinCore for Unit {
            type Operations = typekin::facet::CoreOps<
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
                false,
                false,
                false,
                false,
                false,
            >;
        }
        impl typekin::facet::Aspects for Unit {
            type Arith = typekin::facet::Float;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for Unit {
            type Operations = typekin::facet::CheckedFloatOps;
        }
    };
}
#[allow(unused_imports)]
pub use unit::Unit;
#[allow(unused_imports)]
pub use unit::unit;

fn main() {
    let channel = Channel::try_make(128).unwrap();

    // `(128 * 100 + 127) / 255` by hand; here no `expect` and no overflow.
    let percent = Percent::rescale(channel);
    let wide = Percent::rescale(u64::MAX / 2);
    let digit = Digit::rescale(255u8);

    // The nearest valid value; `None` only for NaN.
    let clamped = Percent::make_clamped(250);
    let rounded = Percent::from_f64_clamped(42.5);
    let unit = Unit::make_clamped(-3.0);

    println!("{} {} {}", percent.raw(), wide.raw(), digit.raw());
    println!(
        "{} {:?} {}",
        clamped.raw(),
        rounded.map(Percent::raw),
        unit.raw()
    );
}
