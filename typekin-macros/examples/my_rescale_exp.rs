//! Rescaling and clamping: `_(Source) -> Rescale` maps the hull of the
//! source's domain linearly onto the target's, rounding half away from zero
//! (or as `round` says), without validation: both hulls are one interval,
//! proven by typekin at expansion (primitives) or by rustc at compile time
//! (typekin wrappers). Every wrapper whose domain is one interval also gets
//! `make_clamped` and, for integers, `from_f64_clamped`.

#[doc(hidden)]
mod channel {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = " A colour channel, every `u8`."]
    #[doc = "\n# Domain\n\nValid values: `..=255`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = "\n# Layout\n\nStored as a `#[repr(u16)]` enum over `0..=255`: only the bit patterns of `0..=255` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u16` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub struct Channel(ChannelStorage);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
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
        const fn typekin_store(raw: u16) -> Option<Self> {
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
                match Channel::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_5ccb9258c640b831();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Channel: literal not in ..=255: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_5CCB9258C640B831: Channel =
                match Channel::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_5ccb9258c640b831();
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
            TYPEKIN_LIT_5CCB9258C640B831
        }};
    }
    #[doc = " Builds a [`Channel`] from a constant checked at compile time: an invalid value is a compile error.\n"]
    #[doc = " `channel!(value)` uses a `const` item, checked by `cargo check`; `channel!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_channel_5ccb9258c640b831 as channel;
    impl Channel {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_5ccb9258c640b831(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Channel>() == size_of::<u16>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Channel>() == align_of::<u16>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_channel(self) -> u16;
        }
        trait Make: Seal {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Channel
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_channel(self);
                return Channel::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Channel, u16>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_channel(self);
                return Channel::_try_make(raw);
            }
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for Channel {
            #[inline(always)]
            fn conv_channel(self) -> u16 {
                return Self::raw(self);
            }
        }
        impl Make for Channel {}
        impl Seal for u16 {
            #[inline(always)]
            fn conv_channel(self) -> u16 {
                return self as u16;
            }
        }
        impl Bit for u16 {}
        impl Math for u16 {}
        impl Rel for u16 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait AddRhs {
            type Output;
            fn add(
                lhs: Channel,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Channel,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait SubRhs {
            type Output;
            fn sub(
                lhs: Channel,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Channel,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait MulRhs {
            type Output;
            fn mul(
                lhs: Channel,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Channel,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait DivRhs {
            type Output;
            fn div(
                lhs: Channel,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Channel,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait RemRhs {
            type Output;
            fn rem(
                lhs: Channel,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Channel,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: Channel,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: Channel,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: Channel,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: Channel,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: Channel,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: Channel,
                rhs: Self,
            ) -> Option<Self::Value>;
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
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
                return Self::_result_or_panic(Self::raw(self).rotate_left(n));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value) => Self::_make(value),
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
                return Self::_result_or_panic(Self::raw(self).rotate_right(n));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value) => Self::_make(value),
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
                    Some(value) => Self::_make(value),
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
                    Some(value) => Self::_make(value),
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
                    Some(value) => Self::_make(value),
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
                    Some(value) => Self::_make(value),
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
                return Self::_result_or_panic(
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
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).unbounded_shr(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => Self::_make_proven(value),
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
                return Self::_result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => Self::_make(value),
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
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return Self::_result_or_panic(u16::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u16::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u16 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => Self::_make_proven(value),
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
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(Self::raw(self).midpoint(Self::raw(rhs)));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => Self::_make_proven(value),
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
                return Self::_result_or_panic(Self::raw(self).pow(exp));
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
                return Self::_result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => Self::_make(value),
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
                return Self::_result_or_panic(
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
                    Some(value) => Self::_make(value),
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
                return Self::_result_or_panic(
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
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_add(
                self,
                rhs: Self,
                carry: bool,
            ) -> (Self, bool) {
                let (value, carry) =
                    Self::raw(self).carrying_add(Self::raw(rhs), carry);
                return (Self::_result_or_panic(value), carry);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn borrowing_sub(
                self,
                rhs: Self,
                borrow: bool,
            ) -> (Self, bool) {
                let (value, borrow) =
                    Self::raw(self).borrowing_sub(Self::raw(rhs), borrow);
                return (Self::_result_or_panic(value), borrow);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul(
                self,
                rhs: Self,
                carry: Self,
            ) -> (Self, Self) {
                let (low, high) = Self::raw(self)
                    .carrying_mul(Self::raw(rhs), Self::raw(carry));
                return (
                    Self::_result_or_panic(low),
                    Self::_result_or_panic(high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul_add(
                self,
                rhs: Self,
                carry: Self,
                add: Self,
            ) -> (Self, Self) {
                let (low, high) = Self::raw(self).carrying_mul_add(
                    Self::raw(rhs),
                    Self::raw(carry),
                    Self::raw(add),
                );
                return (
                    Self::_result_or_panic(low),
                    Self::_result_or_panic(high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_add<T>(
                self,
                rhs: T,
            ) -> Option<<T as AddRhs>::Value>
            where
                T: AddRhs,
            {
                return <T as AddRhs>::checked_add(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_sub<T>(
                self,
                rhs: T,
            ) -> Option<<T as SubRhs>::Value>
            where
                T: SubRhs,
            {
                return <T as SubRhs>::checked_sub(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_mul<T>(
                self,
                rhs: T,
            ) -> Option<<T as MulRhs>::Value>
            where
                T: MulRhs,
            {
                return <T as MulRhs>::checked_mul(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_div<T>(
                self,
                rhs: T,
            ) -> Option<<T as DivRhs>::Value>
            where
                T: DivRhs,
            {
                return <T as DivRhs>::checked_div(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_rem<T>(
                self,
                rhs: T,
            ) -> Option<<T as RemRhs>::Value>
            where
                T: RemRhs,
            {
                return <T as RemRhs>::checked_rem(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitand<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitAndRhs>::Value>
            where
                T: BitAndRhs,
            {
                return <T as BitAndRhs>::checked_bitand(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitOrRhs>::Value>
            where
                T: BitOrRhs,
            {
                return <T as BitOrRhs>::checked_bitor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitxor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitXorRhs>::Value>
            where
                T: BitXorRhs,
            {
                return <T as BitXorRhs>::checked_bitxor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shl(rhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shr(rhs) {
                    Some(value) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_not(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(!lhs) {
                    Some(value) => Self::_make(value),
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
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Channel, u16>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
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
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u16>
            where
                F: FnOnce(u16) -> u16,
            {
                let value = function(Self::raw(self));
                if value <= 255 {
                    if let Some(value) = ChannelStorage::typekin_store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<F>(
                self,
                function: F,
            ) -> Self
            where
                F: FnOnce(u16) -> u16,
            {
                let value = function(Self::raw(self));
                if value <= 255 {
                    if let Some(value) = ChannelStorage::typekin_store(value) {
                        return Self(value);
                    }
                }
                core::panic!("Channel: map result not in ..=255")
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
            pub const DOMAIN: &'static str = "..=255";
            pub const MIN: Self =
                Self(match ChannelStorage::typekin_store(u16::MIN) {
                    Some(value) => value,
                    None => {
                        core::panic!("Channel: value outside the stored range")
                    }
                });
            pub const MAX: Self =
                Self(match ChannelStorage::typekin_store(255) {
                    Some(value) => value,
                    None => {
                        core::panic!("Channel: value outside the stored range")
                    }
                });
            #[doc = " The value clamped into the domain `..=255`: the value itself where it is valid, else the nearer end."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u16) -> Self {
                let raw = if raw > 255 { 255 } else { raw };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Self(match ChannelStorage::typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Channel: value outside the stored range")
                    }
                });
            }
            #[doc = " The value rounded half away from zero, then clamped into the domain `..=255`; `None` only for NaN, and the infinities clamp to the ends."]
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
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Some(Self(match ChannelStorage::typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Channel: value outside the stored range")
                    }
                }));
            }
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u16) -> bool {
                return value <= 255;
            }
            #[inline(always)]
            pub const fn try_make(it: u16) -> Result<Self, u16> {
                if it <= 255 {
                    if let Some(value) = ChannelStorage::typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u16) -> Self {
                if it <= 255 {
                    if let Some(value) = ChannelStorage::typekin_store(it) {
                        return Self(value);
                    }
                }
                core::panic!("Channel: value not in ..=255")
            }
            #[inline(always)]
            pub(self) fn _try_make(it: u16) -> Result<Self, u16> {
                if it <= 255 {
                    if let Some(value) = ChannelStorage::typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u16) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self(match ChannelStorage::typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Channel: value outside the stored range")
                    }
                });
            }
            pub const WITHIN_RAW: (bool, u32) = (false, u16::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 255u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u16) -> Option<Self> {
                if value <= 255 {
                    if let Some(value) = ChannelStorage::typekin_store(value) {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: u16) -> Self {
                if value <= 255 {
                    if let Some(value) = ChannelStorage::typekin_store(value) {
                        return Self(value);
                    }
                }
                core::panic!("Channel: operation result not in ..=255")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: u16) -> Option<Self> {
                if value <= 255 {
                    if let Some(value) = ChannelStorage::typekin_store(value) {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(value: u16) -> Option<Self> {
                return Some(Self::_proven(value));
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
                    if let Some(value) = ChannelStorage::typekin_store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl From<Channel> for usize {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return <Channel>::into_usize(value);
            }
        }
        impl From<Channel> for isize {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return <Channel>::into_isize(value);
            }
        }
        impl From<Channel> for u8 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return <Channel>::into_u8(value);
            }
        }
        impl From<Channel> for u16 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return <Channel>::into_u16(value);
            }
        }
        impl From<Channel> for u32 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return <Channel>::into_u32(value);
            }
        }
        impl From<Channel> for u64 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return <Channel>::into_u64(value);
            }
        }
        impl From<Channel> for u128 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return <Channel>::into_u128(value);
            }
        }
        impl From<Channel> for i16 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return <Channel>::into_i16(value);
            }
        }
        impl From<Channel> for i32 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return <Channel>::into_i32(value);
            }
        }
        impl From<Channel> for i64 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return <Channel>::into_i64(value);
            }
        }
        impl From<Channel> for i128 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return <Channel>::into_i128(value);
            }
        }
        impl From<Channel> for f32 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return <Channel>::into_f32(value);
            }
        }
        impl From<Channel> for f64 {
            #[inline(always)]
            fn from(value: Channel) -> Self {
                return <Channel>::into_f64(value);
            }
        }
        impl TryFrom<Channel> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Channel) -> Result<Self, Self::Error> {
                return <Channel>::try_into_i8(value);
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
        impl Eq for Channel {}
        impl Ord for Channel {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl AddRhs for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Channel,
                rhs: Channel,
            ) -> Self::Output {
                let lhs = Channel::raw(lhs);
                let rhs = Channel::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = Channel::_or_panic(value);
                return value;
            }
            type Value = Channel;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Channel,
                rhs: Channel,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(lhs);
                let rhs = Channel::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Channel::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<Channel> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Channel,
            ) -> Self::Output {
                return <Channel as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<Channel> for Channel {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Channel,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Channel,
                rhs: T,
            ) -> Self::Output {
                let lhs = Channel::raw(lhs);
                let rhs = Seal::conv_channel(rhs);
                let value = lhs + rhs;
                let value = Channel::_or_panic(value);
                return value;
            }
            type Value = Channel;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Channel,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(lhs);
                let rhs = Seal::conv_channel(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Channel::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<u16> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<u16> for Channel {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self + rhs;
            }
        }
        impl SubRhs for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Channel,
                rhs: Channel,
            ) -> Self::Output {
                let lhs = Channel::raw(lhs);
                let rhs = Channel::raw(rhs);
                let value = lhs - rhs;
                let value = Channel::_or_panic(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Channel,
                rhs: Channel,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(lhs);
                let rhs = Channel::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Channel::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<Channel> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Channel,
            ) -> Self::Output {
                return <Channel as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<Channel> for Channel {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Channel,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Channel,
                rhs: T,
            ) -> Self::Output {
                let lhs = Channel::raw(lhs);
                let rhs = Seal::conv_channel(rhs);
                let value = lhs - rhs;
                let value = Channel::_or_panic(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Channel,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(lhs);
                let rhs = Seal::conv_channel(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Channel::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<u16> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<u16> for Channel {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self - rhs;
            }
        }
        impl MulRhs for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Channel,
                rhs: Channel,
            ) -> Self::Output {
                let lhs = Channel::raw(lhs);
                let rhs = Channel::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_mul(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_mul(rhs) }
                };
                let value = Channel::_or_panic(value);
                return value;
            }
            type Value = Channel;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Channel,
                rhs: Channel,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(lhs);
                let rhs = Channel::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Channel::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<Channel> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Channel,
            ) -> Self::Output {
                return <Channel as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<Channel> for Channel {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Channel,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Channel,
                rhs: T,
            ) -> Self::Output {
                let lhs = Channel::raw(lhs);
                let rhs = Seal::conv_channel(rhs);
                let value = lhs * rhs;
                let value = Channel::_or_panic(value);
                return value;
            }
            type Value = Channel;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Channel,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(lhs);
                let rhs = Seal::conv_channel(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Channel::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<u16> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<u16> for Channel {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self * rhs;
            }
        }
        impl DivRhs for Channel {
            type Output = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Channel,
                rhs: Channel,
            ) -> Self::Output {
                let lhs = Channel::raw(lhs);
                let rhs = Channel::raw(rhs);
                let value = lhs / rhs;
                let value = Channel::_proven(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Channel,
                rhs: Channel,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(lhs);
                let rhs = Channel::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Channel::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<Channel> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Channel,
            ) -> Self::Output {
                return <Channel as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<Channel> for Channel {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Channel,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Channel,
                rhs: T,
            ) -> Self::Output {
                let lhs = Channel::raw(lhs);
                let rhs = Seal::conv_channel(rhs);
                let value = lhs / rhs;
                let value = Channel::_proven(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Channel,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(lhs);
                let rhs = Seal::conv_channel(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Channel::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<u16> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<u16> for Channel {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self / rhs;
            }
        }
        impl RemRhs for Channel {
            type Output = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Channel,
                rhs: Channel,
            ) -> Self::Output {
                let lhs = Channel::raw(lhs);
                let rhs = Channel::raw(rhs);
                let value = lhs % rhs;
                let value = Channel::_proven(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Channel,
                rhs: Channel,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(lhs);
                let rhs = Channel::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Channel::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<Channel> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Channel,
            ) -> Self::Output {
                return <Channel as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<Channel> for Channel {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Channel,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Channel,
                rhs: T,
            ) -> Self::Output {
                let lhs = Channel::raw(lhs);
                let rhs = Seal::conv_channel(rhs);
                let value = lhs % rhs;
                let value = Channel::_proven(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Channel,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(lhs);
                let rhs = Seal::conv_channel(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Channel::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<u16> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<u16> for Channel {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self % rhs;
            }
        }
        impl BitAndRhs for Channel {
            type Output = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Channel,
                rhs: Channel,
            ) -> Self::Output {
                let lhs = Channel::raw(lhs);
                let rhs = Channel::raw(rhs);
                let value = lhs & rhs;
                let value = Channel::_proven(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Channel,
                rhs: Channel,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(lhs);
                let rhs = Channel::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Channel::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<Channel> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Channel,
            ) -> Self::Output {
                return <Channel as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<Channel> for Channel {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: Channel,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Channel,
                rhs: T,
            ) -> Self::Output {
                let lhs = Channel::raw(lhs);
                let rhs = Seal::conv_channel(rhs);
                let value = lhs & rhs;
                let value = Channel::_proven(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Channel,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(lhs);
                let rhs = Seal::conv_channel(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Channel::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<u16> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<u16> for Channel {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self & rhs;
            }
        }
        impl BitOrRhs for Channel {
            type Output = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Channel,
                rhs: Channel,
            ) -> Self::Output {
                let lhs = Channel::raw(lhs);
                let rhs = Channel::raw(rhs);
                let value = lhs | rhs;
                let value = Channel::_proven(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Channel,
                rhs: Channel,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(lhs);
                let rhs = Channel::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => Channel::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<Channel> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Channel,
            ) -> Self::Output {
                return <Channel as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<Channel> for Channel {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: Channel,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Channel,
                rhs: T,
            ) -> Self::Output {
                let lhs = Channel::raw(lhs);
                let rhs = Seal::conv_channel(rhs);
                let value = lhs | rhs;
                let value = Channel::_or_panic(value);
                return value;
            }
            type Value = Channel;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Channel,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(lhs);
                let rhs = Seal::conv_channel(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => Channel::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<u16> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<u16> for Channel {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self | rhs;
            }
        }
        impl BitXorRhs for Channel {
            type Output = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Channel,
                rhs: Channel,
            ) -> Self::Output {
                let lhs = Channel::raw(lhs);
                let rhs = Channel::raw(rhs);
                let value = lhs ^ rhs;
                let value = Channel::_proven(value);
                return value;
            }
            type Value = Channel;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Channel,
                rhs: Channel,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(lhs);
                let rhs = Channel::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => Channel::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<Channel> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: Channel,
            ) -> Self::Output {
                return <Channel as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<Channel> for Channel {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: Channel,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Channel,
                rhs: T,
            ) -> Self::Output {
                let lhs = Channel::raw(lhs);
                let rhs = Seal::conv_channel(rhs);
                let value = lhs ^ rhs;
                let value = Channel::_or_panic(value);
                return value;
            }
            type Value = Channel;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Channel,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Channel::raw(lhs);
                let rhs = Seal::conv_channel(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => Channel::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<u16> for Channel {
            type Output = Channel;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<u16> for Channel {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: u16,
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
                let lhs = Self::raw(self);
                let value = lhs << rhs;
                return Self::_or_panic(value);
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return Self::_proven(value);
            }
        }
        impl core::ops::ShrAssign<u32> for Channel {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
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
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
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
            u16: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u16,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u16 as Seal>::conv_channel(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u16> for Channel
        where
            u16: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u16,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u16 as Seal>::conv_channel(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) < <u16 as Seal>::conv_channel(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) <= <u16 as Seal>::conv_channel(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) > <u16 as Seal>::conv_channel(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) >= <u16 as Seal>::conv_channel(*rhs);
            }
        }
        impl PartialOrd for Channel {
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
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = "\n# Domain\n\nValid values: `..=100`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = "\n# Layout\n\nStored as a `#[repr(u8)]` enum over `0..=100`: only the bit patterns of `0..=100` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u8` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub struct Percent(PercentStorage);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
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
        const fn typekin_store(raw: u8) -> Option<Self> {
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
                match Percent::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_6fb2e49ce6302edf();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Percent: literal not in ..=100: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_6FB2E49CE6302EDF: Percent =
                match Percent::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_6fb2e49ce6302edf();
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
            TYPEKIN_LIT_6FB2E49CE6302EDF
        }};
    }
    #[doc = " Builds a [`Percent`] from a constant checked at compile time: an invalid value is a compile error.\n"]
    #[doc = " `percent!(value)` uses a `const` item, checked by `cargo check`; `percent!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_percent_6fb2e49ce6302edf as percent;
    impl Percent {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_6fb2e49ce6302edf(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        #[allow(unused_imports)]
        use super::*;
        if !(size_of::<Percent>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Percent>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        type TypekinWithinValue = (bool, u128);
        type TypekinWithinPiece = (u128, bool, u128, bool, u128);
        type TypekinWithinForm<'a> = (u128, &'a [TypekinWithinPiece]);
        type TypekinWithinPair = (
            TypekinWithinValue,
            Option<TypekinWithinValue>,
            TypekinWithinValue,
        );
        struct TypekinWithinText {
            bytes: [u8; 512],
            len: usize,
        }
        impl TypekinWithinText {
            const fn new() -> Self {
                return Self {
                    bytes: [0; 512],
                    len: 0,
                };
            }
            const fn push(
                &mut self,
                text: &str,
            ) {
                let bytes = text.as_bytes();
                let mut index = 0;
                while index < bytes.len() {
                    let lead = bytes[index];
                    let width = if lead < 0x80 {
                        1
                    }
                    else if lead >= 0xf0 {
                        4
                    }
                    else if lead >= 0xe0 {
                        3
                    }
                    else {
                        2
                    };
                    if self.len + width > self.bytes.len() {
                        return;
                    }
                    let mut offset = 0;
                    while offset < width {
                        self.bytes[self.len] = bytes[index + offset];
                        self.len += 1;
                        offset += 1;
                    }
                    index += width;
                }
            }
            const fn push_value(
                &mut self,
                value: TypekinWithinValue,
            ) {
                if value.0 {
                    self.push("-");
                }
                let mut digits = [0u8; 39];
                let mut count = 0;
                let mut rest = value.1;
                loop {
                    digits[count] = b'0' + (rest % 10) as u8;
                    count += 1;
                    rest /= 10;
                    if rest == 0 {
                        break;
                    }
                }
                while count > 0 && self.len < self.bytes.len() {
                    count -= 1;
                    self.bytes[self.len] = digits[count];
                    self.len += 1;
                }
            }
            const fn as_str(&self) -> &str {
                let (text, _) = self.bytes.split_at(self.len);
                return match core::str::from_utf8(text) {
                    Ok(it @ _) => it,
                    Err(_) => "",
                };
            }
        }
        const fn typekin_within_refute(
            head: &str,
            value: TypekinWithinValue,
        ) -> ! {
            let mut text = TypekinWithinText::new();
            text.push(head);
            text.push_value(value);
            core::panic!("{}", text.as_str());
        }
        const fn typekin_within_refute_pair(
            head: &str,
            shape: (&str, &str, &str),
            pair: (
                TypekinWithinValue,
                Option<TypekinWithinValue>,
                TypekinWithinValue,
            ),
        ) -> ! {
            let (before, between, after) = shape;
            let (lhs, rhs, result) = pair;
            let mut text = TypekinWithinText::new();
            text.push(head);
            text.push(before);
            text.push_value(lhs);
            if let Some(rhs @ _) = rhs {
                text.push(between);
                text.push_value(rhs);
            }
            text.push(after);
            text.push(" = ");
            text.push_value(result);
            core::panic!("{}", text.as_str());
        }
        const fn typekin_within_explain(
            head: &str,
            reason: &str,
        ) -> ! {
            let mut text = TypekinWithinText::new();
            text.push(head);
            text.push(reason);
            core::panic!("{}", text.as_str());
        }
        enum TypekinRescaleHull {
            Interval(u128, u128),
            Opaque,
            Holes,
            Point,
        }
        const fn typekin_rescale_bits(value: (bool, u128)) -> u128 {
            if value.0 {
                return 0u128.wrapping_sub(value.1);
            }
            return value.1;
        }
        const fn typekin_rescale_less(
            left: (bool, u128),
            right: (bool, u128),
        ) -> bool {
            return match (left.0, right.0) {
                (true, false) => true,
                (false, true) => false,
                (false, false) => left.1 < right.1,
                (true, true) => left.1 > right.1,
            };
        }
        type TypekinRescalePiece = (u128, bool, u128, bool, u128);
        const fn typekin_rescale_hull(
            form: Option<(u128, &[TypekinRescalePiece])>
        ) -> TypekinRescaleHull {
            let (modulus, pieces) = match form {
                Some(it @ _) => it,
                None => {
                    return TypekinRescaleHull::Opaque;
                }
            };
            if pieces.is_empty() {
                return TypekinRescaleHull::Point;
            }
            let mut least = (pieces[0].1, pieces[0].2);
            let mut greatest = (pieces[0].3, pieces[0].4);
            let mut steps = 0u128;
            let mut index = 0;
            while index < pieces.len() {
                let lo = (pieces[index].1, pieces[index].2);
                let hi = (pieces[index].3, pieces[index].4);
                if typekin_rescale_less(lo, least) {
                    least = lo;
                }
                if typekin_rescale_less(greatest, hi) {
                    greatest = hi;
                }
                let gap = typekin_rescale_bits(hi)
                    .wrapping_sub(typekin_rescale_bits(lo));
                let piece = match index {
                    0 => gap / modulus,
                    _ => gap / modulus + 1,
                };
                steps = match steps.checked_add(piece) {
                    Some(it @ _) => it,
                    None => return TypekinRescaleHull::Holes,
                };
                index += 1;
            }
            let least = typekin_rescale_bits(least);
            let span = typekin_rescale_bits(greatest).wrapping_sub(least);
            if span == 0 {
                return TypekinRescaleHull::Point;
            }
            if steps != span {
                return TypekinRescaleHull::Holes;
            }
            return TypekinRescaleHull::Interval(least, span);
        }
        enum TypekinRescaleRound {
            HalfAway,
            Floor,
            Ceil,
        }
        #[inline(always)]
        const fn typekin_rescale_wide(
            left: u128,
            right: u128,
        ) -> (u128, u128) {
            let half = u64::MAX as u128;
            let (left_high, left_low) = (left >> 64, left & half);
            let (right_high, right_low) = (right >> 64, right & half);
            let low = left_low.wrapping_mul(right_low);
            let cross = left_low.wrapping_mul(right_high);
            let other = left_high.wrapping_mul(right_low);
            let high = left_high.wrapping_mul(right_high);
            let middle = (low >> 64)
                .wrapping_add(cross & half)
                .wrapping_add(other & half);
            let high = high
                .wrapping_add(cross >> 64)
                .wrapping_add(other >> 64)
                .wrapping_add(middle >> 64);
            return (high, middle << 64 | low & half);
        }
        #[inline(always)]
        const fn typekin_rescale_digit(
            top: u128,
            next: u128,
            divisor: u128,
        ) -> (u128, u128) {
            let base = 1u128 << 64;
            let divisor_high = divisor >> 64;
            let divisor_low = divisor & base - 1;
            let mut digit = top / divisor_high;
            let mut rest = top.wrapping_sub(digit.wrapping_mul(divisor_high));
            if digit >= base
                || digit.wrapping_mul(divisor_low) > rest << 64 | next
            {
                digit = digit.wrapping_sub(1);
                rest = rest.wrapping_add(divisor_high);
                if rest < base
                    && (digit >= base
                        || digit.wrapping_mul(divisor_low) > rest << 64 | next)
                {
                    digit = digit.wrapping_sub(1);
                }
            }
            let remainder =
                (top << 64 | next).wrapping_sub(digit.wrapping_mul(divisor));
            return (digit, remainder);
        }
        #[inline(always)]
        const fn typekin_rescale_divide(
            high: u128,
            low: u128,
            divisor: u128,
        ) -> (u128, u128) {
            let shift = divisor.leading_zeros();
            let divisor = divisor << shift;
            let top = match shift {
                0 => high,
                _ => high << shift | low >> 128 - shift,
            };
            let low = low << shift;
            let (first, top) = typekin_rescale_digit(top, low >> 64, divisor);
            let (second, rest) =
                typekin_rescale_digit(top, low & u64::MAX as u128, divisor);
            return (first << 64 | second, rest >> shift);
        }
        #[inline(always)]
        const fn typekin_rescale_muldiv(
            left: u128,
            right: u128,
            divisor: u128,
        ) -> (u128, u128) {
            if divisor <= u64::MAX as u128 && right <= u64::MAX as u128 {
                let product = left.wrapping_mul(right);
                return (product / divisor, product % divisor);
            }
            let (high, low) = typekin_rescale_wide(left, right);
            return typekin_rescale_divide(high, low, divisor);
        }
        #[inline(always)]
        const fn typekin_rescale(
            value: u128,
            source: (u128, u128),
            target: (u128, u128),
            signed: bool,
            round: TypekinRescaleRound,
        ) -> u128 {
            let offset = value.wrapping_sub(source.0);
            let (quotient, remainder) =
                typekin_rescale_muldiv(offset, target.1, source.1);
            let rest = source.1.wrapping_sub(remainder);
            let up = match round {
                TypekinRescaleRound::Floor => false,
                TypekinRescaleRound::Ceil => remainder != 0,
                TypekinRescaleRound::HalfAway => {
                    if remainder != rest {
                        remainder > rest
                    }
                    else {
                        let below = target.0.wrapping_add(quotient);
                        !signed || below as i128 >= 0
                    }
                }
            };
            let steps = match up {
                true => quotient.wrapping_add(1),
                false => quotient,
            };
            return target.0.wrapping_add(steps);
        }
        const _: (u128, u128, u128, u128) = <Percent>::TYPEKIN_RESCALE_0;
        trait Seal {
            fn conv_percent(self) -> u8;
        }
        trait Make: Seal {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Percent
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_percent(self);
                return Percent::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Percent, u8>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_percent(self);
                return Percent::_try_make(raw);
            }
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        trait _Rescale: Seal {
            fn make(self) -> Percent;
        }
        impl Seal for Percent {
            #[inline(always)]
            fn conv_percent(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl Seal for Channel {
            #[inline(always)]
            fn conv_percent(self) -> u8 {
                return {
                    let hulls = <Percent>::TYPEKIN_RESCALE_0;
                    let bits: u128 = {
                        let steps = typekin_rescale(
                            <Channel>::raw(self) as u128,
                            (hulls.0, hulls.1),
                            (hulls.2, hulls.3),
                            false,
                            TypekinRescaleRound::HalfAway,
                        )
                        .wrapping_sub(hulls.2);
                        let steps =
                            if steps > hulls.3 { hulls.3 } else { steps };
                        hulls.2.wrapping_add(steps)
                    };
                    bits as u8
                };
            }
        }
        impl _Rescale for Channel {
            #[doc = " Cannot fail validation: the hull of `Channel` maps linearly onto the domain of `Percent` (`..=100`) (proven one interval by rustc at compile time)."]
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Percent {
                let raw = {
                    let hulls = <Percent>::TYPEKIN_RESCALE_0;
                    let bits: u128 = {
                        let steps = typekin_rescale(
                            <Channel>::raw(self) as u128,
                            (hulls.0, hulls.1),
                            (hulls.2, hulls.3),
                            false,
                            TypekinRescaleRound::HalfAway,
                        )
                        .wrapping_sub(hulls.2);
                        let steps =
                            if steps > hulls.3 { hulls.3 } else { steps };
                        hulls.2.wrapping_add(steps)
                    };
                    bits as u8
                };
                return Percent::_rescaled(raw);
            }
        }
        impl Make for Percent {}
        impl Seal for u64 {
            #[inline(always)]
            fn conv_percent(self) -> u8 {
                return {
                    let hulls = <Percent>::TYPEKIN_RESCALE_1;
                    let bits: u128 = {
                        let steps = typekin_rescale(
                            self as u128,
                            (hulls.0, hulls.1),
                            (hulls.2, hulls.3),
                            false,
                            TypekinRescaleRound::HalfAway,
                        )
                        .wrapping_sub(hulls.2);
                        let steps =
                            if steps > hulls.3 { hulls.3 } else { steps };
                        hulls.2.wrapping_add(steps)
                    };
                    bits as u8
                };
            }
        }
        impl _Rescale for u64 {
            #[doc = " Cannot fail validation: the hull of `u64` maps linearly onto the domain of `Percent` (`..=100`) (proven one interval by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Percent {
                let raw = {
                    let hulls = <Percent>::TYPEKIN_RESCALE_1;
                    let bits: u128 = {
                        let steps = typekin_rescale(
                            self as u128,
                            (hulls.0, hulls.1),
                            (hulls.2, hulls.3),
                            false,
                            TypekinRescaleRound::HalfAway,
                        )
                        .wrapping_sub(hulls.2);
                        let steps =
                            if steps > hulls.3 { hulls.3 } else { steps };
                        hulls.2.wrapping_add(steps)
                    };
                    bits as u8
                };
                return Percent::_rescaled(raw);
            }
        }
        impl Seal for u8 {
            #[inline(always)]
            fn conv_percent(self) -> u8 {
                return self as u8;
            }
        }
        impl Bit for u8 {}
        impl Math for u8 {}
        impl Rel for u8 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait AddRhs {
            type Output;
            fn add(
                lhs: Percent,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Percent,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait SubRhs {
            type Output;
            fn sub(
                lhs: Percent,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Percent,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait MulRhs {
            type Output;
            fn mul(
                lhs: Percent,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Percent,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait DivRhs {
            type Output;
            fn div(
                lhs: Percent,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Percent,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait RemRhs {
            type Output;
            fn rem(
                lhs: Percent,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Percent,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: Percent,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: Percent,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: Percent,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: Percent,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: Percent,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: Percent,
                rhs: Self,
            ) -> Option<Self::Value>;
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
                return Self::_result_or_panic(Self::raw(self).rotate_left(n));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value @ _) => Self::_make(value),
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
                return Self::_result_or_panic(Self::raw(self).rotate_right(n));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                return Self::_result_or_panic(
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
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).unbounded_shr(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value @ _) => Self::_make_proven(value),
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
                return Self::_result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return Self::_result_or_panic(u8::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u8::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u8 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value @ _) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value @ _) => Self::_make_proven(value),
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
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(Self::raw(self).midpoint(Self::raw(rhs)));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value @ _) => Self::_make_proven(value),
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
                return Self::_result_or_panic(Self::raw(self).pow(exp));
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
                return Self::_result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value @ _) => Self::_make(value),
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
                return Self::_result_or_panic(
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
                    Some(value @ _) => Self::_make(value),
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
                return Self::_result_or_panic(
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
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_add(
                self,
                rhs: Self,
                carry: bool,
            ) -> (Self, bool) {
                let (value, carry) =
                    Self::raw(self).carrying_add(Self::raw(rhs), carry);
                return (Self::_result_or_panic(value), carry);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn borrowing_sub(
                self,
                rhs: Self,
                borrow: bool,
            ) -> (Self, bool) {
                let (value, borrow) =
                    Self::raw(self).borrowing_sub(Self::raw(rhs), borrow);
                return (Self::_result_or_panic(value), borrow);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul(
                self,
                rhs: Self,
                carry: Self,
            ) -> (Self, Self) {
                let (low, high) = Self::raw(self)
                    .carrying_mul(Self::raw(rhs), Self::raw(carry));
                return (
                    Self::_result_or_panic(low),
                    Self::_result_or_panic(high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul_add(
                self,
                rhs: Self,
                carry: Self,
                add: Self,
            ) -> (Self, Self) {
                let (low, high) = Self::raw(self).carrying_mul_add(
                    Self::raw(rhs),
                    Self::raw(carry),
                    Self::raw(add),
                );
                return (
                    Self::_result_or_panic(low),
                    Self::_result_or_panic(high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_add<T>(
                self,
                rhs: T,
            ) -> Option<<T as AddRhs>::Value>
            where
                T: AddRhs,
            {
                return <T as AddRhs>::checked_add(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_sub<T>(
                self,
                rhs: T,
            ) -> Option<<T as SubRhs>::Value>
            where
                T: SubRhs,
            {
                return <T as SubRhs>::checked_sub(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_mul<T>(
                self,
                rhs: T,
            ) -> Option<<T as MulRhs>::Value>
            where
                T: MulRhs,
            {
                return <T as MulRhs>::checked_mul(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_div<T>(
                self,
                rhs: T,
            ) -> Option<<T as DivRhs>::Value>
            where
                T: DivRhs,
            {
                return <T as DivRhs>::checked_div(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_rem<T>(
                self,
                rhs: T,
            ) -> Option<<T as RemRhs>::Value>
            where
                T: RemRhs,
            {
                return <T as RemRhs>::checked_rem(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitand<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitAndRhs>::Value>
            where
                T: BitAndRhs,
            {
                return <T as BitAndRhs>::checked_bitand(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitOrRhs>::Value>
            where
                T: BitOrRhs,
            {
                return <T as BitOrRhs>::checked_bitor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitxor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitXorRhs>::Value>
            where
                T: BitXorRhs,
            {
                return <T as BitXorRhs>::checked_bitxor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shl(rhs) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shr(rhs) {
                    Some(value @ _) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_not(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(!lhs) {
                    Some(value @ _) => Self::_make(value),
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
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Percent, u8>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[doc = " Cannot fail validation: maps a `Rescale` friend's hull linearly onto the domain of `Percent` (`..=100`), rounding half away from zero."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn rescale<T>(it: T) -> Percent
            where
                T: _Rescale,
            {
                return <T as _Rescale>::make(it);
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
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u8>
            where
                F: FnOnce(u8) -> u8,
            {
                let value = function(Self::raw(self));
                if value <= 100 {
                    if let Some(value @ _) =
                        PercentStorage::typekin_store(value)
                    {
                        return Ok(Self(value));
                    }
                }
                return Err(value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<F>(
                self,
                function: F,
            ) -> Self
            where
                F: FnOnce(u8) -> u8,
            {
                let value = function(Self::raw(self));
                if value <= 100 {
                    if let Some(value @ _) =
                        PercentStorage::typekin_store(value)
                    {
                        return Self(value);
                    }
                }
                core::panic!("Percent: map result not in ..=100")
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
            pub const DOMAIN: &'static str = "..=100";
            pub const MIN: Self =
                Self(match PercentStorage::typekin_store(u8::MIN) {
                    Some(value @ _) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            pub const MAX: Self =
                Self(match PercentStorage::typekin_store(100) {
                    Some(value @ _) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            #[doc = " The value clamped into the domain `..=100`: the value itself where it is valid, else the nearer end."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u8) -> Self {
                let raw = if raw > 100 { 100 } else { raw };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Self(match PercentStorage::typekin_store(raw) {
                    Some(value @ _) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            }
            #[doc = " The value rounded half away from zero, then clamped into the domain `..=100`; `None` only for NaN, and the infinities clamp to the ends."]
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
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Some(Self(match PercentStorage::typekin_store(raw) {
                    Some(value @ _) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                }));
            }
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return value <= 100;
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if it <= 100 {
                    if let Some(value @ _) = PercentStorage::typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u8) -> Self {
                if it <= 100 {
                    if let Some(value @ _) = PercentStorage::typekin_store(it) {
                        return Self(value);
                    }
                }
                core::panic!("Percent: value not in ..=100")
            }
            #[inline(always)]
            pub(self) fn _try_make(it: u8) -> Result<Self, u8> {
                if it <= 100 {
                    if let Some(value @ _) = PercentStorage::typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u8) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self(match PercentStorage::typekin_store(raw) {
                    Some(value @ _) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _rescaled(raw: u8) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin rescale proof violated",
                );
                return Self(match PercentStorage::typekin_store(raw) {
                    Some(value @ _) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            }
            const TYPEKIN_RESCALE_0: (u128, u128, u128, u128) = {
                let (lo, span) =
                    match typekin_rescale_hull(<Channel>::WITHIN_FORM) {
                        TypekinRescaleHull::Interval(lo @ _, span @ _) => {
                            (lo, span)
                        }
                        TypekinRescaleHull::Opaque => typekin_within_explain(
                            "cannot rescale Channel onto Percent: ",
                            <Channel>::WITHIN_NO_FORM,
                        ),
                        TypekinRescaleHull::Holes => typekin_within_explain(
                            "cannot rescale Channel onto Percent: ",
                            "the domain of Channel is not one interval",
                        ),
                        TypekinRescaleHull::Point => typekin_within_explain(
                            "cannot rescale Channel onto Percent: ",
                            "the domain of Channel holds a single value",
                        ),
                    };
                (lo, span, 0u128, 100u128)
            };
            const TYPEKIN_RESCALE_1: (u128, u128, u128, u128) = {
                let (lo, span) = (0u128, 18446744073709551615u128);
                (lo, span, 0u128, 100u128)
            };
            pub const WITHIN_RAW: (bool, u32) = (false, u8::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 100u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = {
                let mut table = [false; 256];
                let mut index = 0;
                while index < 256 {
                    let value: u8 = index as u8;
                    table[index] = Self::is_valid(value);
                    index += 1;
                }
                Some(table)
            };
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u8) -> Option<Self> {
                if value <= 100 {
                    if let Some(value @ _) =
                        PercentStorage::typekin_store(value)
                    {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: u8) -> Self {
                if value <= 100 {
                    if let Some(value @ _) =
                        PercentStorage::typekin_store(value)
                    {
                        return Self(value);
                    }
                }
                core::panic!("Percent: operation result not in ..=100")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: u8) -> Option<Self> {
                if value <= 100 {
                    if let Some(value @ _) =
                        PercentStorage::typekin_store(value)
                    {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(value: u8) -> Option<Self> {
                return Some(Self::_proven(value));
            }
        }
        impl Percent {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl core::str::FromStr for Percent {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u8 as core::str::FromStr>::from_str(source) {
                    Ok(value @ _) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                if value <= 100 {
                    if let Some(value @ _) =
                        PercentStorage::typekin_store(value)
                    {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl From<Percent> for usize {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_usize(value);
            }
        }
        impl From<Percent> for isize {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_isize(value);
            }
        }
        impl From<Percent> for u8 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_u8(value);
            }
        }
        impl From<Percent> for u16 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_u16(value);
            }
        }
        impl From<Percent> for u32 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_u32(value);
            }
        }
        impl From<Percent> for u64 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_u64(value);
            }
        }
        impl From<Percent> for u128 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_u128(value);
            }
        }
        impl From<Percent> for i8 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_i8(value);
            }
        }
        impl From<Percent> for i16 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_i16(value);
            }
        }
        impl From<Percent> for i32 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_i32(value);
            }
        }
        impl From<Percent> for i64 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_i64(value);
            }
        }
        impl From<Percent> for i128 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_i128(value);
            }
        }
        impl From<Percent> for f32 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_f32(value);
            }
        }
        impl From<Percent> for f64 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_f64(value);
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
        impl Eq for Percent {}
        impl Ord for Percent {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl AddRhs for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value @ _) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<Percent> for Percent {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Percent,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs + rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value @ _) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<u8> for Percent {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self + rhs;
            }
        }
        impl SubRhs for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs - rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value @ _) => Percent::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<Percent> for Percent {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Percent,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs - rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value @ _) => Percent::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<u8> for Percent {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self - rhs;
            }
        }
        impl MulRhs for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs * rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value @ _) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<Percent> for Percent {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Percent,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs * rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value @ _) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<u8> for Percent {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self * rhs;
            }
        }
        impl DivRhs for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs / rhs;
                let value = Percent::_proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value @ _) => Percent::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<Percent> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Percent,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs / rhs;
                let value = Percent::_proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value @ _) => Percent::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<u8> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self / rhs;
            }
        }
        impl RemRhs for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs % rhs;
                let value = Percent::_proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value @ _) => Percent::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<Percent> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Percent,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs % rhs;
                let value = Percent::_proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value @ _) => Percent::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<u8> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self % rhs;
            }
        }
        impl BitAndRhs for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs & rhs;
                let value = Percent::_proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value @ _) => Percent::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<Percent> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: Percent,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs & rhs;
                let value = Percent::_proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match Some(lhs & rhs) {
                    Some(value @ _) => Percent::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<u8> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self & rhs;
            }
        }
        impl BitOrRhs for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs | rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value @ _) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<Percent> for Percent {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: Percent,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs | rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match Some(lhs | rhs) {
                    Some(value @ _) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<u8> for Percent {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self | rhs;
            }
        }
        impl BitXorRhs for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs ^ rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value @ _) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<Percent> for Percent {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: Percent,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs ^ rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value @ _) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<u8> for Percent {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: u8,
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
                let lhs = Self::raw(self);
                let value = lhs << rhs;
                return Self::_or_panic(value);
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return Self::_proven(value);
            }
        }
        impl core::ops::ShrAssign<u32> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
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
            u8: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u8 as Seal>::conv_percent(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for Percent
        where
            u8: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u8 as Seal>::conv_percent(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) < <u8 as Seal>::conv_percent(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) <= <u8 as Seal>::conv_percent(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) > <u8 as Seal>::conv_percent(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) >= <u8 as Seal>::conv_percent(*rhs);
            }
        }
        impl PartialOrd for Percent {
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
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = " `round = floor`: only the greatest `u8` reaches 9."]
    #[doc = "\n# Domain\n\nValid values: `..=9`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = "\n# Layout\n\nStored as a `#[repr(u8)]` enum over `0..=9`: only the bit patterns of `0..=9` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u8` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub struct Digit(DigitStorage);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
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
        const fn typekin_store(raw: u8) -> Option<Self> {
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
                match Digit::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_6787b8cb4528b813();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Digit: literal not in ..=9: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_6787B8CB4528B813: Digit =
                match Digit::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_6787b8cb4528b813();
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
            TYPEKIN_LIT_6787B8CB4528B813
        }};
    }
    #[doc = " Builds a [`Digit`] from a constant checked at compile time: an invalid value is a compile error.\n"]
    #[doc = " `digit!(value)` uses a `const` item, checked by `cargo check`; `digit!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_digit_6787b8cb4528b813 as digit;
    impl Digit {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_6787b8cb4528b813(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Digit>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Digit>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        enum TypekinRescaleRound {
            HalfAway,
            Floor,
            Ceil,
        }
        #[inline(always)]
        const fn typekin_rescale_wide(
            left: u128,
            right: u128,
        ) -> (u128, u128) {
            let half = u64::MAX as u128;
            let (left_high, left_low) = (left >> 64, left & half);
            let (right_high, right_low) = (right >> 64, right & half);
            let low = left_low.wrapping_mul(right_low);
            let cross = left_low.wrapping_mul(right_high);
            let other = left_high.wrapping_mul(right_low);
            let high = left_high.wrapping_mul(right_high);
            let middle = (low >> 64)
                .wrapping_add(cross & half)
                .wrapping_add(other & half);
            let high = high
                .wrapping_add(cross >> 64)
                .wrapping_add(other >> 64)
                .wrapping_add(middle >> 64);
            return (high, middle << 64 | low & half);
        }
        #[inline(always)]
        const fn typekin_rescale_digit(
            top: u128,
            next: u128,
            divisor: u128,
        ) -> (u128, u128) {
            let base = 1u128 << 64;
            let divisor_high = divisor >> 64;
            let divisor_low = divisor & base - 1;
            let mut digit = top / divisor_high;
            let mut rest = top.wrapping_sub(digit.wrapping_mul(divisor_high));
            if digit >= base
                || digit.wrapping_mul(divisor_low) > rest << 64 | next
            {
                digit = digit.wrapping_sub(1);
                rest = rest.wrapping_add(divisor_high);
                if rest < base
                    && (digit >= base
                        || digit.wrapping_mul(divisor_low) > rest << 64 | next)
                {
                    digit = digit.wrapping_sub(1);
                }
            }
            let remainder =
                (top << 64 | next).wrapping_sub(digit.wrapping_mul(divisor));
            return (digit, remainder);
        }
        #[inline(always)]
        const fn typekin_rescale_divide(
            high: u128,
            low: u128,
            divisor: u128,
        ) -> (u128, u128) {
            let shift = divisor.leading_zeros();
            let divisor = divisor << shift;
            let top = match shift {
                0 => high,
                _ => high << shift | low >> 128 - shift,
            };
            let low = low << shift;
            let (first, top) = typekin_rescale_digit(top, low >> 64, divisor);
            let (second, rest) =
                typekin_rescale_digit(top, low & u64::MAX as u128, divisor);
            return (first << 64 | second, rest >> shift);
        }
        #[inline(always)]
        const fn typekin_rescale_muldiv(
            left: u128,
            right: u128,
            divisor: u128,
        ) -> (u128, u128) {
            if divisor <= u64::MAX as u128 && right <= u64::MAX as u128 {
                let product = left.wrapping_mul(right);
                return (product / divisor, product % divisor);
            }
            let (high, low) = typekin_rescale_wide(left, right);
            return typekin_rescale_divide(high, low, divisor);
        }
        #[inline(always)]
        const fn typekin_rescale(
            value: u128,
            source: (u128, u128),
            target: (u128, u128),
            signed: bool,
            round: TypekinRescaleRound,
        ) -> u128 {
            let offset = value.wrapping_sub(source.0);
            let (quotient, remainder) =
                typekin_rescale_muldiv(offset, target.1, source.1);
            let rest = source.1.wrapping_sub(remainder);
            let up = match round {
                TypekinRescaleRound::Floor => false,
                TypekinRescaleRound::Ceil => remainder != 0,
                TypekinRescaleRound::HalfAway => {
                    if remainder != rest {
                        remainder > rest
                    }
                    else {
                        let below = target.0.wrapping_add(quotient);
                        !signed || below as i128 >= 0
                    }
                }
            };
            let steps = match up {
                true => quotient.wrapping_add(1),
                false => quotient,
            };
            return target.0.wrapping_add(steps);
        }
        trait Seal {
            fn conv_digit(self) -> u8;
        }
        trait Make: Seal {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Digit
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_digit(self);
                return Digit::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Digit, u8>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_digit(self);
                return Digit::_try_make(raw);
            }
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        trait _Rescale: Seal {
            fn make(self) -> Digit;
        }
        impl Seal for Digit {
            #[inline(always)]
            fn conv_digit(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl Make for Digit {}
        impl Seal for u8 {
            #[inline(always)]
            fn conv_digit(self) -> u8 {
                return self as u8;
            }
        }
        impl Bit for u8 {}
        impl Math for u8 {}
        impl Rel for u8 {}
        impl _Rescale for u8 {
            #[doc = " Cannot fail validation: the hull of `u8` maps linearly onto the domain of `Digit` (`..=9`) (proven one interval by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Digit {
                let raw = {
                    let hulls = <Digit>::TYPEKIN_RESCALE_0;
                    let bits: u128 = {
                        let steps = typekin_rescale(
                            self as u128,
                            (hulls.0, hulls.1),
                            (hulls.2, hulls.3),
                            false,
                            TypekinRescaleRound::Floor,
                        )
                        .wrapping_sub(hulls.2);
                        let steps =
                            if steps > hulls.3 { hulls.3 } else { steps };
                        hulls.2.wrapping_add(steps)
                    };
                    bits as u8
                };
                return Digit::_rescaled(raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait AddRhs {
            type Output;
            fn add(
                lhs: Digit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Digit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait SubRhs {
            type Output;
            fn sub(
                lhs: Digit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Digit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait MulRhs {
            type Output;
            fn mul(
                lhs: Digit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Digit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait DivRhs {
            type Output;
            fn div(
                lhs: Digit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Digit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait RemRhs {
            type Output;
            fn rem(
                lhs: Digit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Digit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: Digit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: Digit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: Digit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: Digit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: Digit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: Digit,
                rhs: Self,
            ) -> Option<Self::Value>;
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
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
                return Self::_result_or_panic(Self::raw(self).rotate_left(n));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value) => Self::_make(value),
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
                return Self::_result_or_panic(Self::raw(self).rotate_right(n));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value) => Self::_make(value),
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
                    Some(value) => Self::_make(value),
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
                    Some(value) => Self::_make(value),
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
                    Some(value) => Self::_make(value),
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
                    Some(value) => Self::_make(value),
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
                return Self::_result_or_panic(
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
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).unbounded_shr(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => Self::_make_proven(value),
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
                return Self::_result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => Self::_make(value),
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
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return Self::_result_or_panic(u8::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u8::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u8 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => Self::_make_proven(value),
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
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(Self::raw(self).midpoint(Self::raw(rhs)));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => Self::_make_proven(value),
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
                return Self::_result_or_panic(Self::raw(self).pow(exp));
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
                return Self::_result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => Self::_make(value),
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
                return Self::_result_or_panic(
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
                    Some(value) => Self::_make(value),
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
                return Self::_result_or_panic(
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
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_add(
                self,
                rhs: Self,
                carry: bool,
            ) -> (Self, bool) {
                let (value, carry) =
                    Self::raw(self).carrying_add(Self::raw(rhs), carry);
                return (Self::_result_or_panic(value), carry);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn borrowing_sub(
                self,
                rhs: Self,
                borrow: bool,
            ) -> (Self, bool) {
                let (value, borrow) =
                    Self::raw(self).borrowing_sub(Self::raw(rhs), borrow);
                return (Self::_result_or_panic(value), borrow);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul(
                self,
                rhs: Self,
                carry: Self,
            ) -> (Self, Self) {
                let (low, high) = Self::raw(self)
                    .carrying_mul(Self::raw(rhs), Self::raw(carry));
                return (
                    Self::_result_or_panic(low),
                    Self::_result_or_panic(high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul_add(
                self,
                rhs: Self,
                carry: Self,
                add: Self,
            ) -> (Self, Self) {
                let (low, high) = Self::raw(self).carrying_mul_add(
                    Self::raw(rhs),
                    Self::raw(carry),
                    Self::raw(add),
                );
                return (
                    Self::_result_or_panic(low),
                    Self::_result_or_panic(high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_add<T>(
                self,
                rhs: T,
            ) -> Option<<T as AddRhs>::Value>
            where
                T: AddRhs,
            {
                return <T as AddRhs>::checked_add(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_sub<T>(
                self,
                rhs: T,
            ) -> Option<<T as SubRhs>::Value>
            where
                T: SubRhs,
            {
                return <T as SubRhs>::checked_sub(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_mul<T>(
                self,
                rhs: T,
            ) -> Option<<T as MulRhs>::Value>
            where
                T: MulRhs,
            {
                return <T as MulRhs>::checked_mul(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_div<T>(
                self,
                rhs: T,
            ) -> Option<<T as DivRhs>::Value>
            where
                T: DivRhs,
            {
                return <T as DivRhs>::checked_div(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_rem<T>(
                self,
                rhs: T,
            ) -> Option<<T as RemRhs>::Value>
            where
                T: RemRhs,
            {
                return <T as RemRhs>::checked_rem(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitand<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitAndRhs>::Value>
            where
                T: BitAndRhs,
            {
                return <T as BitAndRhs>::checked_bitand(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitOrRhs>::Value>
            where
                T: BitOrRhs,
            {
                return <T as BitOrRhs>::checked_bitor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitxor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitXorRhs>::Value>
            where
                T: BitXorRhs,
            {
                return <T as BitXorRhs>::checked_bitxor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shl(rhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shr(rhs) {
                    Some(value) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_not(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(!lhs) {
                    Some(value) => Self::_make(value),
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
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Digit, u8>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[doc = " Cannot fail validation: maps a `Rescale` friend's hull linearly onto the domain of `Digit` (`..=9`), rounding down (`round = floor`)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn rescale<T>(it: T) -> Digit
            where
                T: _Rescale,
            {
                return <T as _Rescale>::make(it);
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
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u8>
            where
                F: FnOnce(u8) -> u8,
            {
                let value = function(Self::raw(self));
                if value <= 9 {
                    if let Some(value) = DigitStorage::typekin_store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<F>(
                self,
                function: F,
            ) -> Self
            where
                F: FnOnce(u8) -> u8,
            {
                let value = function(Self::raw(self));
                if value <= 9 {
                    if let Some(value) = DigitStorage::typekin_store(value) {
                        return Self(value);
                    }
                }
                core::panic!("Digit: map result not in ..=9")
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
            pub const DOMAIN: &'static str = "..=9";
            pub const MIN: Self =
                Self(match DigitStorage::typekin_store(u8::MIN) {
                    Some(value) => value,
                    None => {
                        core::panic!("Digit: value outside the stored range")
                    }
                });
            pub const MAX: Self = Self(match DigitStorage::typekin_store(9) {
                Some(value) => value,
                None => {
                    core::panic!("Digit: value outside the stored range")
                }
            });
            #[doc = " The value clamped into the domain `..=9`: the value itself where it is valid, else the nearer end."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u8) -> Self {
                let raw = if raw > 9 { 9 } else { raw };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Self(match DigitStorage::typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Digit: value outside the stored range")
                    }
                });
            }
            #[doc = " The value rounded half away from zero, then clamped into the domain `..=9`; `None` only for NaN, and the infinities clamp to the ends."]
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
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Some(Self(match DigitStorage::typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Digit: value outside the stored range")
                    }
                }));
            }
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return value <= 9;
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if it <= 9 {
                    if let Some(value) = DigitStorage::typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u8) -> Self {
                if it <= 9 {
                    if let Some(value) = DigitStorage::typekin_store(it) {
                        return Self(value);
                    }
                }
                core::panic!("Digit: value not in ..=9")
            }
            #[inline(always)]
            pub(self) fn _try_make(it: u8) -> Result<Self, u8> {
                if it <= 9 {
                    if let Some(value) = DigitStorage::typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u8) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self(match DigitStorage::typekin_store(raw) {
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
            pub(self) const fn _rescaled(raw: u8) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin rescale proof violated",
                );
                return Self(match DigitStorage::typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Digit: value outside the stored range")
                    }
                });
            }
            const TYPEKIN_RESCALE_0: (u128, u128, u128, u128) = {
                let (lo, span) = (0u128, 255u128);
                (lo, span, 0u128, 9u128)
            };
            pub const WITHIN_RAW: (bool, u32) = (false, u8::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 9u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = {
                let mut table = [false; 256];
                let mut index = 0;
                while index < 256 {
                    let value: u8 = index as u8;
                    table[index] = Self::is_valid(value);
                    index += 1;
                }
                Some(table)
            };
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u8) -> Option<Self> {
                if value <= 9 {
                    if let Some(value) = DigitStorage::typekin_store(value) {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: u8) -> Self {
                if value <= 9 {
                    if let Some(value) = DigitStorage::typekin_store(value) {
                        return Self(value);
                    }
                }
                core::panic!("Digit: operation result not in ..=9")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: u8) -> Option<Self> {
                if value <= 9 {
                    if let Some(value) = DigitStorage::typekin_store(value) {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(value: u8) -> Option<Self> {
                return Some(Self::_proven(value));
            }
        }
        impl Digit {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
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
                    if let Some(value) = DigitStorage::typekin_store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl From<Digit> for usize {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return <Digit>::into_usize(value);
            }
        }
        impl From<Digit> for isize {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return <Digit>::into_isize(value);
            }
        }
        impl From<Digit> for u8 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return <Digit>::into_u8(value);
            }
        }
        impl From<Digit> for u16 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return <Digit>::into_u16(value);
            }
        }
        impl From<Digit> for u32 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return <Digit>::into_u32(value);
            }
        }
        impl From<Digit> for u64 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return <Digit>::into_u64(value);
            }
        }
        impl From<Digit> for u128 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return <Digit>::into_u128(value);
            }
        }
        impl From<Digit> for i8 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return <Digit>::into_i8(value);
            }
        }
        impl From<Digit> for i16 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return <Digit>::into_i16(value);
            }
        }
        impl From<Digit> for i32 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return <Digit>::into_i32(value);
            }
        }
        impl From<Digit> for i64 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return <Digit>::into_i64(value);
            }
        }
        impl From<Digit> for i128 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return <Digit>::into_i128(value);
            }
        }
        impl From<Digit> for f32 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return <Digit>::into_f32(value);
            }
        }
        impl From<Digit> for f64 {
            #[inline(always)]
            fn from(value: Digit) -> Self {
                return <Digit>::into_f64(value);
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
        impl Eq for Digit {}
        impl Ord for Digit {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl AddRhs for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Digit,
                rhs: Digit,
            ) -> Self::Output {
                let lhs = Digit::raw(lhs);
                let rhs = Digit::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = Digit::_or_panic(value);
                return value;
            }
            type Value = Digit;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Digit,
                rhs: Digit,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(lhs);
                let rhs = Digit::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Digit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<Digit> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Digit,
            ) -> Self::Output {
                return <Digit as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<Digit> for Digit {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Digit,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Digit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Digit::raw(lhs);
                let rhs = Seal::conv_digit(rhs);
                let value = lhs + rhs;
                let value = Digit::_or_panic(value);
                return value;
            }
            type Value = Digit;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Digit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(lhs);
                let rhs = Seal::conv_digit(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Digit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<u8> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<u8> for Digit {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self + rhs;
            }
        }
        impl SubRhs for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Digit,
                rhs: Digit,
            ) -> Self::Output {
                let lhs = Digit::raw(lhs);
                let rhs = Digit::raw(rhs);
                let value = lhs - rhs;
                let value = Digit::_or_panic(value);
                return value;
            }
            type Value = Digit;
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Digit,
                rhs: Digit,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(lhs);
                let rhs = Digit::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Digit::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<Digit> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Digit,
            ) -> Self::Output {
                return <Digit as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<Digit> for Digit {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Digit,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Digit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Digit::raw(lhs);
                let rhs = Seal::conv_digit(rhs);
                let value = lhs - rhs;
                let value = Digit::_or_panic(value);
                return value;
            }
            type Value = Digit;
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Digit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(lhs);
                let rhs = Seal::conv_digit(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Digit::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<u8> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<u8> for Digit {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self - rhs;
            }
        }
        impl MulRhs for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Digit,
                rhs: Digit,
            ) -> Self::Output {
                let lhs = Digit::raw(lhs);
                let rhs = Digit::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_mul(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_mul(rhs) }
                };
                let value = Digit::_or_panic(value);
                return value;
            }
            type Value = Digit;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Digit,
                rhs: Digit,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(lhs);
                let rhs = Digit::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Digit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<Digit> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Digit,
            ) -> Self::Output {
                return <Digit as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<Digit> for Digit {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Digit,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Digit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Digit::raw(lhs);
                let rhs = Seal::conv_digit(rhs);
                let value = lhs * rhs;
                let value = Digit::_or_panic(value);
                return value;
            }
            type Value = Digit;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Digit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(lhs);
                let rhs = Seal::conv_digit(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Digit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<u8> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<u8> for Digit {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self * rhs;
            }
        }
        impl DivRhs for Digit {
            type Output = Digit;
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Digit,
                rhs: Digit,
            ) -> Self::Output {
                let lhs = Digit::raw(lhs);
                let rhs = Digit::raw(rhs);
                let value = lhs / rhs;
                let value = Digit::_proven(value);
                return value;
            }
            type Value = Digit;
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Digit,
                rhs: Digit,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(lhs);
                let rhs = Digit::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Digit::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<Digit> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Digit,
            ) -> Self::Output {
                return <Digit as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<Digit> for Digit {
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Digit,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Digit;
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Digit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Digit::raw(lhs);
                let rhs = Seal::conv_digit(rhs);
                let value = lhs / rhs;
                let value = Digit::_proven(value);
                return value;
            }
            type Value = Digit;
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Digit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(lhs);
                let rhs = Seal::conv_digit(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Digit::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<u8> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<u8> for Digit {
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self / rhs;
            }
        }
        impl RemRhs for Digit {
            type Output = Digit;
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Digit,
                rhs: Digit,
            ) -> Self::Output {
                let lhs = Digit::raw(lhs);
                let rhs = Digit::raw(rhs);
                let value = lhs % rhs;
                let value = Digit::_proven(value);
                return value;
            }
            type Value = Digit;
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Digit,
                rhs: Digit,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(lhs);
                let rhs = Digit::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Digit::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<Digit> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Digit,
            ) -> Self::Output {
                return <Digit as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<Digit> for Digit {
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Digit,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Digit;
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Digit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Digit::raw(lhs);
                let rhs = Seal::conv_digit(rhs);
                let value = lhs % rhs;
                let value = Digit::_proven(value);
                return value;
            }
            type Value = Digit;
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Digit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(lhs);
                let rhs = Seal::conv_digit(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Digit::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<u8> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<u8> for Digit {
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self % rhs;
            }
        }
        impl BitAndRhs for Digit {
            type Output = Digit;
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Digit,
                rhs: Digit,
            ) -> Self::Output {
                let lhs = Digit::raw(lhs);
                let rhs = Digit::raw(rhs);
                let value = lhs & rhs;
                let value = Digit::_proven(value);
                return value;
            }
            type Value = Digit;
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Digit,
                rhs: Digit,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(lhs);
                let rhs = Digit::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Digit::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<Digit> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Digit,
            ) -> Self::Output {
                return <Digit as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<Digit> for Digit {
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: Digit,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Digit;
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Digit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Digit::raw(lhs);
                let rhs = Seal::conv_digit(rhs);
                let value = lhs & rhs;
                let value = Digit::_proven(value);
                return value;
            }
            type Value = Digit;
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Digit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(lhs);
                let rhs = Seal::conv_digit(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Digit::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<u8> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<u8> for Digit {
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self & rhs;
            }
        }
        impl BitOrRhs for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Digit,
                rhs: Digit,
            ) -> Self::Output {
                let lhs = Digit::raw(lhs);
                let rhs = Digit::raw(rhs);
                let value = lhs | rhs;
                let value = Digit::_or_panic(value);
                return value;
            }
            type Value = Digit;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Digit,
                rhs: Digit,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(lhs);
                let rhs = Digit::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => Digit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<Digit> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Digit,
            ) -> Self::Output {
                return <Digit as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<Digit> for Digit {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: Digit,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Digit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Digit::raw(lhs);
                let rhs = Seal::conv_digit(rhs);
                let value = lhs | rhs;
                let value = Digit::_or_panic(value);
                return value;
            }
            type Value = Digit;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Digit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(lhs);
                let rhs = Seal::conv_digit(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => Digit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<u8> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<u8> for Digit {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self | rhs;
            }
        }
        impl BitXorRhs for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Digit,
                rhs: Digit,
            ) -> Self::Output {
                let lhs = Digit::raw(lhs);
                let rhs = Digit::raw(rhs);
                let value = lhs ^ rhs;
                let value = Digit::_or_panic(value);
                return value;
            }
            type Value = Digit;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Digit,
                rhs: Digit,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(lhs);
                let rhs = Digit::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => Digit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<Digit> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: Digit,
            ) -> Self::Output {
                return <Digit as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<Digit> for Digit {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: Digit,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Digit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Digit::raw(lhs);
                let rhs = Seal::conv_digit(rhs);
                let value = lhs ^ rhs;
                let value = Digit::_or_panic(value);
                return value;
            }
            type Value = Digit;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Digit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Digit::raw(lhs);
                let rhs = Seal::conv_digit(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => Digit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<u8> for Digit {
            type Output = Digit;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<u8> for Digit {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: u8,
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
                let lhs = Self::raw(self);
                let value = lhs << rhs;
                return Self::_or_panic(value);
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return Self::_proven(value);
            }
        }
        impl core::ops::ShrAssign<u32> for Digit {
            #[doc = " Cannot fail validation: every result lies in the domain `..=9` at every pointer width (proven by typekin at expansion)."]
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
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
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
            u8: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u8 as Seal>::conv_digit(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for Digit
        where
            u8: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u8 as Seal>::conv_digit(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) < <u8 as Seal>::conv_digit(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) <= <u8 as Seal>::conv_digit(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) > <u8 as Seal>::conv_digit(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) >= <u8 as Seal>::conv_digit(*rhs);
            }
        }
        impl PartialOrd for Digit {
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
    #[doc = "\n# Domain\n\nValid values: `0.0..=1.0`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    pub struct Unit(f64);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_unit_ac7349ebbed4d348 {
        (const $value: expr) => {
            const {
                match Unit::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_ac7349ebbed4d348();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Unit: literal not in 0.0..=1.0: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_AC7349EBBED4D348: Unit =
                match Unit::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_ac7349ebbed4d348();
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
            TYPEKIN_LIT_AC7349EBBED4D348
        }};
    }
    #[doc = " Builds a [`Unit`] from a constant checked at compile time: an invalid value is a compile error.\n"]
    #[doc = " `unit!(value)` uses a `const` item, checked by `cargo check`; `unit!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_unit_ac7349ebbed4d348 as unit;
    impl Unit {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_ac7349ebbed4d348(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Unit>() == size_of::<f64>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Unit>() == align_of::<f64>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_unit(self) -> f64;
        }
        trait Make: Seal {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Unit
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_unit(self);
                return Unit::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Unit, f64>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_unit(self);
                return Unit::_try_make(raw);
            }
        }
        trait Math: Seal {}
        trait Rel: Seal {}
        impl Seal for Unit {
            #[inline(always)]
            fn conv_unit(self) -> f64 {
                return Self::raw(self);
            }
        }
        impl Make for Unit {}
        impl Seal for f64 {
            #[inline(always)]
            fn conv_unit(self) -> f64 {
                return self as f64;
            }
        }
        impl Math for f64 {}
        impl Rel for f64 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait AddRhs {
            type Output;
            fn add(
                lhs: Unit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Unit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait SubRhs {
            type Output;
            fn sub(
                lhs: Unit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Unit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait MulRhs {
            type Output;
            fn mul(
                lhs: Unit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Unit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait DivRhs {
            type Output;
            fn div(
                lhs: Unit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Unit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait RemRhs {
            type Output;
            fn rem(
                lhs: Unit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Unit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Unit {
            #[doc = " Always `false`: every value in the domain `0.0..=1.0` answers alike (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub const fn is_nan(self) -> bool {
                return false;
            }
            #[doc = " Always `true`: every value in the domain `0.0..=1.0` answers alike (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub const fn is_finite(self) -> bool {
                return true;
            }
            #[doc = " Always `false`: every value in the domain `0.0..=1.0` answers alike (decided by typekin at expansion)."]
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
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn signum(self) -> Self {
                let it = Self::raw(self).signum();
                return Self::_result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_signum(self) -> Option<Self> {
                return match Some(Self::raw(self).signum()) {
                    Some(value) => Self::_make(value),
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
                return Self::_result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_copysign(
                self,
                sign: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).copysign(Self::raw(sign))) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn recip(self) -> Self {
                let it = Self::raw(self).recip();
                return Self::_result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_recip(self) -> Option<Self> {
                return match Some(Self::raw(self).recip()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_degrees(self) -> Self {
                let it = Self::raw(self).to_degrees();
                return Self::_result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_degrees(self) -> Option<Self> {
                return match Some(Self::raw(self).to_degrees()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_radians(self) -> Self {
                let it = Self::raw(self).to_radians();
                return Self::_result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_radians(self) -> Option<Self> {
                return match Some(Self::raw(self).to_radians()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_up(self) -> Self {
                let it = Self::raw(self).next_up();
                return Self::_result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_up(self) -> Option<Self> {
                return match Some(Self::raw(self).next_up()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_down(self) -> Self {
                let it = Self::raw(self).next_down();
                return Self::_result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_down(self) -> Option<Self> {
                return match Some(Self::raw(self).next_down()) {
                    Some(value) => Self::_make(value),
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
                return Self::_result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_midpoint(
                self,
                that: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(that))) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
                return Self::_result_or_panic(f64::from_bits(bits));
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
                return Self::_result_or_panic(f64::from_ne_bytes(bytes));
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
                return Self::_result_or_panic(f64::from_be_bytes(bytes));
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
                return Self::_result_or_panic(f64::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub fn total_cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return Self::raw(*self).total_cmp(&Self::raw(*that));
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_add<T>(
                self,
                rhs: T,
            ) -> Option<<T as AddRhs>::Value>
            where
                T: AddRhs,
            {
                return <T as AddRhs>::checked_add(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_sub<T>(
                self,
                rhs: T,
            ) -> Option<<T as SubRhs>::Value>
            where
                T: SubRhs,
            {
                return <T as SubRhs>::checked_sub(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_mul<T>(
                self,
                rhs: T,
            ) -> Option<<T as MulRhs>::Value>
            where
                T: MulRhs,
            {
                return <T as MulRhs>::checked_mul(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_div<T>(
                self,
                rhs: T,
            ) -> Option<<T as DivRhs>::Value>
            where
                T: DivRhs,
            {
                return <T as DivRhs>::checked_div(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_rem<T>(
                self,
                rhs: T,
            ) -> Option<<T as RemRhs>::Value>
            where
                T: RemRhs,
            {
                return <T as RemRhs>::checked_rem(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_neg(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(-lhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl Unit {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Unit
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Unit, f64>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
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
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, f64>
            where
                F: FnOnce(f64) -> f64,
            {
                let value = function(Self::raw(self));
                return if value >= 0.0 && value <= 1.0 {
                    Ok(Self(value))
                }
                else {
                    Err(value)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<F>(
                self,
                function: F,
            ) -> Self
            where
                F: FnOnce(f64) -> f64,
            {
                let value = function(Self::raw(self));
                return if value >= 0.0 && value <= 1.0 {
                    Self(value)
                }
                else {
                    core::panic!("Unit: map result not in 0.0..=1.0")
                };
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
            pub const DOMAIN: &'static str = "0.0..=1.0";
            pub const MIN: Self = Self(0.0);
            pub const MAX: Self = Self(1.0);
            #[doc = " The value clamped into the domain `0.0..=1.0`: the value itself where it is valid, else the nearer end."]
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
                if cfg!(debug_assertions) && !Self::is_valid(raw) {
                    core::panic!("Unit: value not in 0.0..=1.0")
                }
                return Self(raw);
            }
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: f64) -> bool {
                return value >= 0.0 && value <= 1.0;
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: f64) -> Self {
                return if it >= 0.0 && it <= 1.0 {
                    Self(it)
                }
                else {
                    core::panic!("Unit: value not in 0.0..=1.0")
                };
            }
            #[inline(always)]
            pub(self) fn _try_make(it: f64) -> Result<Self, f64> {
                return if it >= 0.0 && it <= 1.0 {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: f64) -> Self {
                return if value >= 0.0 && value <= 1.0 {
                    Self(value)
                }
                else {
                    core::panic!("Unit: operation result not in 0.0..=1.0")
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: f64) -> Option<Self> {
                return if value >= 0.0 && value <= 1.0 {
                    Some(Self(value))
                }
                else {
                    None
                };
            }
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
                return <Unit>::into_f64(value);
            }
        }
        impl TryFrom<Unit> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return <Unit>::try_into_usize(value);
            }
        }
        impl TryFrom<Unit> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return <Unit>::try_into_isize(value);
            }
        }
        impl TryFrom<Unit> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return <Unit>::try_into_u8(value);
            }
        }
        impl TryFrom<Unit> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return <Unit>::try_into_u16(value);
            }
        }
        impl TryFrom<Unit> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return <Unit>::try_into_u32(value);
            }
        }
        impl TryFrom<Unit> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return <Unit>::try_into_u64(value);
            }
        }
        impl TryFrom<Unit> for u128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return <Unit>::try_into_u128(value);
            }
        }
        impl TryFrom<Unit> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return <Unit>::try_into_i8(value);
            }
        }
        impl TryFrom<Unit> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return <Unit>::try_into_i16(value);
            }
        }
        impl TryFrom<Unit> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return <Unit>::try_into_i32(value);
            }
        }
        impl TryFrom<Unit> for i64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return <Unit>::try_into_i64(value);
            }
        }
        impl TryFrom<Unit> for i128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return <Unit>::try_into_i128(value);
            }
        }
        impl TryFrom<Unit> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Unit) -> Result<Self, Self::Error> {
                return <Unit>::try_into_f32(value);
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
        impl core::hash::Hash for Unit {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &(self.0 + 0.0).to_bits(),
                    state,
                );
            }
        }
        impl Eq for Unit {}
        impl Ord for Unit {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                let lhs = Self::raw(*self);
                let rhs = Self::raw(*that);
                return if lhs < rhs {
                    core::cmp::Ordering::Less
                }
                else if lhs > rhs {
                    core::cmp::Ordering::Greater
                }
                else {
                    core::cmp::Ordering::Equal
                };
            }
        }
        impl AddRhs for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Unit,
                rhs: Unit,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                let value = lhs + rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_add(
                lhs: Unit,
                rhs: Unit,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                return match Some(lhs + rhs) {
                    Some(value) => Unit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<Unit> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Unit,
            ) -> Self::Output {
                return <Unit as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Unit,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Unit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                let value = lhs + rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_add(
                lhs: Unit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                return match Some(lhs + rhs) {
                    Some(value) => Unit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<f64> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: f64,
            ) -> Self::Output {
                return <f64 as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<f64> for Unit {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = *self + rhs;
            }
        }
        impl SubRhs for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Unit,
                rhs: Unit,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                let value = lhs - rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_sub(
                lhs: Unit,
                rhs: Unit,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                return match Some(lhs - rhs) {
                    Some(value) => Unit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<Unit> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Unit,
            ) -> Self::Output {
                return <Unit as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Unit,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Unit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                let value = lhs - rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_sub(
                lhs: Unit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                return match Some(lhs - rhs) {
                    Some(value) => Unit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<f64> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: f64,
            ) -> Self::Output {
                return <f64 as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<f64> for Unit {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = *self - rhs;
            }
        }
        impl MulRhs for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Unit,
                rhs: Unit,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                let value = lhs * rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_mul(
                lhs: Unit,
                rhs: Unit,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                return match Some(lhs * rhs) {
                    Some(value) => Unit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<Unit> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Unit,
            ) -> Self::Output {
                return <Unit as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Unit,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Unit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                let value = lhs * rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_mul(
                lhs: Unit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                return match Some(lhs * rhs) {
                    Some(value) => Unit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<f64> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: f64,
            ) -> Self::Output {
                return <f64 as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<f64> for Unit {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = *self * rhs;
            }
        }
        impl DivRhs for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Unit,
                rhs: Unit,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                let value = lhs / rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_div(
                lhs: Unit,
                rhs: Unit,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                return match Some(lhs / rhs) {
                    Some(value) => Unit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<Unit> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Unit,
            ) -> Self::Output {
                return <Unit as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Unit,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Unit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                let value = lhs / rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_div(
                lhs: Unit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                return match Some(lhs / rhs) {
                    Some(value) => Unit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<f64> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: f64,
            ) -> Self::Output {
                return <f64 as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<f64> for Unit {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = *self / rhs;
            }
        }
        impl RemRhs for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Unit,
                rhs: Unit,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                let value = lhs % rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_rem(
                lhs: Unit,
                rhs: Unit,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                return match Some(lhs % rhs) {
                    Some(value) => Unit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<Unit> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Unit,
            ) -> Self::Output {
                return <Unit as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Unit,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Unit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                let value = lhs % rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_rem(
                lhs: Unit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                return match Some(lhs % rhs) {
                    Some(value) => Unit::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<f64> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: f64,
            ) -> Self::Output {
                return <f64 as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<f64> for Unit {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = *self % rhs;
            }
        }
        impl core::ops::Neg for Unit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn neg(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = -lhs;
                return Self::_or_panic(value);
            }
        }
        impl PartialEq<f64> for Unit
        where
            f64: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &f64,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <f64 as Seal>::conv_unit(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<f64> for Unit
        where
            f64: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &f64,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <f64 as Seal>::conv_unit(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self) < <f64 as Seal>::conv_unit(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self) <= <f64 as Seal>::conv_unit(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self) > <f64 as Seal>::conv_unit(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self) >= <f64 as Seal>::conv_unit(*rhs);
            }
        }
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
                return Self::_result_or_panic(raw);
            }
        }
        impl<'typekin_item> core::iter::Sum<&'typekin_item Unit> for Unit {
            #[inline(always)]
            fn sum<I>(iter: I) -> Self
            where
                I: Iterator<Item = &'typekin_item Self>,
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
                return Self::_result_or_panic(raw);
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
                return Self::_result_or_panic(raw);
            }
        }
        impl<'typekin_item> core::iter::Product<&'typekin_item Unit> for Unit {
            #[inline(always)]
            fn product<I>(iter: I) -> Self
            where
                I: Iterator<Item = &'typekin_item Self>,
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
                return Self::_result_or_panic(raw);
            }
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
