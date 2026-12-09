use core::time::Duration;

#[doc(hidden)]
mod __timeout {
    #[repr(transparent)]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
        ::core::hash::Hash,
    )]
    pub struct Timeout(Duration);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " Serde `with` functions that read and write a plain `Duration` as [`Timeout`] does: its count. Serializing fails where `Timeout` would reject the duration. `option` does the same for an `Option<Duration>`."]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    pub mod timeout_serde {
        #[doc = r" `value` as a valid duration of the type, else the"]
        #[doc = r" rejection with its context."]
        #[inline(always)]
        fn checked<E>(value: &core::time::Duration) -> Result<super::Timeout, E>
        where
            E: serde::ser::Error,
        {
            let value = *value;
            let secs = core::time::Duration::as_secs(&value);
            let nanos = core::time::Duration::subsec_nanos(&value);
            if nanos % 1000000 != 0 {
                return Err(<E as serde::ser::Error>::custom(format_args!(
                    "{}{:?}",
                    "Timeout: duration not a whole number of millis: ", value
                )));
            }
            let count = match u64::checked_mul(secs, 1000) {
                Some(scaled) => {
                    match u64::checked_add(scaled, (nanos / 1000000) as u64) {
                        Some(it) => it,
                        None => {
                            return Err(<E as serde::ser::Error>::custom(
                                format_args!(
                                    "{}{:?}",
                                    "Timeout: duration longer than u64::MAX millis: ",
                                    value
                                ),
                            ));
                        }
                    }
                }
                None => {
                    return Err(<E as serde::ser::Error>::custom(
                        format_args!(
                            "{}{:?}",
                            "Timeout: duration longer than u64::MAX millis: ",
                            value
                        ),
                    ));
                }
            };
            if !((count >= 1) & (count <= 300_000)) {
                return Err(<E as serde::ser::Error>::custom(format_args!(
                    "{}{}",
                    "Timeout: millis not in 1..=300_000: ", count
                )));
            }
            return Ok(super::Timeout(value));
        }
        #[doc = r" Writes the count of `value`."]
        #[inline(always)]
        pub fn serialize<S>(
            value: &core::time::Duration,
            serializer: S,
        ) -> Result<S::Ok, S::Error>
        where
            S: serde::Serializer,
        {
            let value = checked::<S::Error>(value)?;
            return <super::Timeout as serde::Serialize>::serialize(
                &value,
                serializer,
            );
        }
        #[doc = r" Reads a count and validates it."]
        #[inline(always)]
        pub fn deserialize<'de, D>(
            deserializer: D
        ) -> Result<core::time::Duration, D::Error>
        where
            D: serde::Deserializer<'de>,
        {
            let value =
                <super::Timeout as serde::Deserialize<'de>>::deserialize(
                    deserializer,
                )?;
            return Ok(super::Timeout::raw(value));
        }
        #[doc = r" The same format for an `Option<Duration>`."]
        pub mod option {
            #[doc = r" Writes the count of a duration, or none."]
            #[inline(always)]
            pub fn serialize<S>(
                value: &Option<core::time::Duration>,
                serializer: S,
            ) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                return match value {
                    Some(value) => {
                        let value = super::checked::<S::Error>(value)?;
                        serde::Serializer::serialize_some(serializer, &value)
                    }
                    None => serde::Serializer::serialize_none(serializer),
                };
            }
            #[doc = r" Reads a count and validates it, or none."]
            #[inline(always)]
            pub fn deserialize<'de, D>(
                deserializer: D
            ) -> Result<Option<core::time::Duration>, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                let value =
                    <Option<super::super::Timeout> as serde::Deserialize<
                        'de,
                    >>::deserialize(deserializer)?;
                return Ok(match value {
                    Some(value) => Some(super::super::Timeout::raw(value)),
                    None => None,
                });
            }
        }
    }
    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_timeout_a113832343c2220d {
        (const $value: expr) => {
            const {
                match Timeout::try_from_count($value) {
                    ::core::result::Result::Ok(value) => {
                        value.__typekin_lit_a113832343c2220d();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Timeout: literal not in 1..=300_000: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const VALUE: Timeout = match Timeout::try_from_count($value) {
                ::core::result::Result::Ok(value) => {
                    value.__typekin_lit_a113832343c2220d();
                    value
                }
                ::core::result::Result::Err(_) => ::core::panic!(
                    "{}",
                    ::core::concat!(
                        "Timeout: literal not in 1..=300_000: ",
                        ::core::stringify!($value)
                    ),
                ),
            };
            VALUE
        }};
    }
    #[doc = " Builds a [`Timeout`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `timeout!(value)` uses a `const` item, checked by `cargo check`; `timeout!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_timeout_a113832343c2220d as timeout;
    impl Timeout {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_a113832343c2220d(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        impl Timeout {
            #[doc = " The number of millis this duration holds."]
            #[must_use]
            #[inline(always)]
            pub const fn count(self) -> u64 {
                return u64::wrapping_add(
                    u64::wrapping_mul(Duration::as_secs(&self.0), 1000),
                    (Duration::subsec_nanos(&self.0) / 1000000) as u64,
                );
            }
            #[doc = r" The `Duration`."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> Duration {
                return self.0;
            }
            #[doc = " The duration of `count` millis, when the domain admits the count."]
            #[inline(always)]
            pub const fn try_from_count(count: u64) -> Result<Self, u64> {
                return if (count >= 1) & (count <= 300_000) {
                    Ok(Self(Duration::from_millis(count)))
                }
                else {
                    Err(count)
                };
            }
            #[doc = " `value`, when it is a whole number of millis the domain admits; it is never rounded."]
            #[inline(always)]
            pub const fn try_make(value: Duration) -> Result<Self, Duration> {
                let secs = Duration::as_secs(&value);
                let nanos = Duration::subsec_nanos(&value);
                if nanos % 1000000 != 0 {
                    return Err(value);
                }
                let count = match u64::checked_mul(secs, 1000) {
                    Some(scaled) => {
                        match u64::checked_add(scaled, (nanos / 1000000) as u64)
                        {
                            Some(it) => it,
                            None => {
                                return Err(value);
                            }
                        }
                    }
                    None => {
                        return Err(value);
                    }
                };
                if !((count >= 1) & (count <= 300_000)) {
                    return Err(value);
                }
                return Ok(Self(value));
            }
        }
        impl Timeout {
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "1..=300_000";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(Duration::from_millis(1));
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(Duration::from_millis(300000));
            #[doc = " The duration of `count` millis clamped into the domain `1..=300_000`: `count` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub const fn from_count_clamped(count: u64) -> Self {
                let count = if count < 1 {
                    1
                }
                else if count > 300000 {
                    300000
                }
                else {
                    count
                };
                debug_assert!(
                    ((count >= (1)) & (count <= (300_000))),
                    "typekin clamp violated",
                );
                return Self(Duration::from_millis(count));
            }
        }
        impl Timeout {
            #[inline(always)]
            #[track_caller]
            fn _or_panic(value: Duration) -> Self {
                let secs = Duration::as_secs(&value);
                let nanos = Duration::subsec_nanos(&value);
                if nanos % 1000000 != 0 {
                    core::panic!(
                        "Timeout: duration not a whole number of millis"
                    );
                }
                let count = match u64::checked_mul(secs, 1000) {
                    Some(scaled) => {
                        match u64::checked_add(scaled, (nanos / 1000000) as u64)
                        {
                            Some(it) => it,
                            None => {
                                core::panic!(
                                    "Timeout: duration longer than u64::MAX millis"
                                );
                            }
                        }
                    }
                    None => {
                        core::panic!(
                            "Timeout: duration longer than u64::MAX millis"
                        );
                    }
                };
                if !((count >= 1) & (count <= 300_000)) {
                    core::panic!("Timeout: millis not in 1..=300_000");
                }
                return Self(value);
            }
            #[inline(always)]
            #[track_caller]
            fn _count_or_panic(count: u64) -> Self {
                return if (count >= 1) & (count <= 300_000) {
                    Self(Duration::from_millis(count))
                }
                else {
                    core::panic!("Timeout: millis not in 1..=300_000")
                };
            }
        }
        impl From<Timeout> for Duration {
            #[inline(always)]
            fn from(value: Timeout) -> Self {
                return value.0;
            }
        }
        impl core::ops::Add<Self> for Timeout {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Self,
            ) -> Self {
                let count =
                    match u64::checked_add(Self::count(self), Self::count(rhs))
                    {
                        Some(value) => value,
                        None => {
                            core::panic!("Timeout: arithmetic overflow")
                        }
                    };
                return Self::_count_or_panic(count);
            }
        }
        impl core::ops::AddAssign<Self> for Timeout {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Self,
            ) {
                *self = <Self as core::ops::Add<Self>>::add(*self, rhs);
            }
        }
        impl Timeout {
            #[doc = " `add`, or `None` where the count operation has no result or the domain rejects it."]
            #[must_use]
            #[inline(always)]
            pub const fn checked_add(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match u64::checked_add(
                    Self::count(self),
                    Self::count(rhs),
                ) {
                    Some(count) => match Self::try_from_count(count) {
                        Ok(it) => Some(it),
                        Err(_) => None,
                    },
                    None => None,
                };
            }
        }
        trait Seal {
            fn conv_timeout(self) -> Duration;
        }
        trait Make: Seal {
            fn make(self) -> Timeout;

            fn try_make(self) -> Result<Timeout, Duration>;
        }
        trait Rel: Seal {}
        impl Seal for Duration {
            #[inline(always)]
            fn conv_timeout(self) -> Duration {
                return Into::<Duration>::into(self);
            }
        }
        impl Make for Duration {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Timeout {
                let raw = <Self as Seal>::conv_timeout(self);
                return Timeout::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Timeout, Duration> {
                let raw = <Self as Seal>::conv_timeout(self);
                return Timeout::try_make(raw);
            }
        }
        impl Rel for Duration {}
        impl Timeout {
            #[doc = r" The duration of a `Make` friend; panics where it is no"]
            #[doc = r" whole number of units the domain admits."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> Self
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[doc = r" The duration of a `Make` friend, when it is a whole"]
            #[doc = r" number of units the domain admits; `try_make`'s error"]
            #[doc = r" otherwise."]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<Self, Duration>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
        }
        impl PartialEq<Duration> for Timeout
        where
            Duration: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &Duration,
            ) -> bool {
                return self.0 == <Duration as Seal>::conv_timeout(*rhs);
            }
        }
        impl PartialOrd<Duration> for Timeout
        where
            Duration: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Duration,
            ) -> Option<core::cmp::Ordering> {
                let rhs = <Duration as Seal>::conv_timeout(*rhs);
                return Some(Ord::cmp(&self.0, &rhs));
            }
        }
        impl PartialEq<Timeout> for Duration {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &Timeout,
            ) -> bool {
                return *self == rhs.0;
            }
        }
        impl PartialOrd<Timeout> for Duration {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Timeout,
            ) -> Option<core::cmp::Ordering> {
                return Some(Ord::cmp(self, &rhs.0));
            }
        }
        impl core::fmt::Display for Timeout {
            #[inline]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(&Self::count(*self), formatter);
            }
        }
        impl core::str::FromStr for Timeout {
            type Err = ();
            #[inline]
            fn from_str(text: &str) -> Result<Self, Self::Err> {
                let count = match <u64 as core::str::FromStr>::from_str(text) {
                    Ok(it) => it,
                    Err(_) => {
                        return Err(());
                    }
                };
                return match Self::try_from_count(count) {
                    Ok(it) => Ok(it),
                    Err(_) => Err(()),
                };
            }
        }
        impl serde::Serialize for Timeout {
            #[inline(always)]
            fn serialize<S>(
                &self,
                serializer: S,
            ) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                return serde::Serializer::serialize_u64(
                    serializer,
                    Self::count(*self),
                );
            }
        }
        impl<'de> serde::Deserialize<'de> for Timeout {
            #[inline(always)]
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                let count = <u64 as serde::Deserialize<'de>>::deserialize(
                    deserializer,
                )?;
                return if (count >= 1) & (count <= 300_000) {
                    Ok(Self(Duration::from_millis(count)))
                }
                else {
                    Err(<D::Error as serde::de::Error>::custom(format_args!(
                        "{}{}",
                        "Timeout: millis not in 1..=300_000: ", count
                    )))
                };
            }
        }
    };
}
#[allow(unused_imports)]
pub use __timeout::Timeout;
#[allow(unused_imports)]
pub use __timeout::timeout;
#[allow(unused_imports)]
pub use __timeout::timeout_serde;

#[doc(hidden)]
mod __expiry {
    #[repr(transparent)]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
        ::core::hash::Hash,
    )]
    pub struct Expiry(Duration);

    #[allow(unused_imports)]
    use super::*;
    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_expiry_c7783f8991c934db {
        (const $value: expr) => {
            const {
                match Expiry::try_from_count($value) {
                    ::core::result::Result::Ok(value) => {
                        value.__typekin_lit_c7783f8991c934db();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Expiry: literal not in 1..=86_400: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const VALUE: Expiry = match Expiry::try_from_count($value) {
                ::core::result::Result::Ok(value) => {
                    value.__typekin_lit_c7783f8991c934db();
                    value
                }
                ::core::result::Result::Err(_) => ::core::panic!(
                    "{}",
                    ::core::concat!(
                        "Expiry: literal not in 1..=86_400: ",
                        ::core::stringify!($value)
                    ),
                ),
            };
            VALUE
        }};
    }
    #[doc = " Builds a [`Expiry`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `expiry!(value)` uses a `const` item, checked by `cargo check`; `expiry!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_expiry_c7783f8991c934db as expiry;
    impl Expiry {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_c7783f8991c934db(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        impl Expiry {
            #[doc = " The number of secs this duration holds."]
            #[must_use]
            #[inline(always)]
            pub const fn count(self) -> u64 {
                return Duration::as_secs(&self.0);
            }
            #[doc = r" The `Duration`."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> Duration {
                return self.0;
            }
            #[doc = " The duration of `count` secs, when the domain admits the count."]
            #[inline(always)]
            pub const fn try_from_count(count: u64) -> Result<Self, u64> {
                return if (count >= 1) & (count <= 86_400) {
                    Ok(Self(Duration::from_secs(count)))
                }
                else {
                    Err(count)
                };
            }
            #[doc = " `value`, when it is a whole number of secs the domain admits; it is never rounded."]
            #[inline(always)]
            pub const fn try_make(value: Duration) -> Result<Self, Duration> {
                let secs = Duration::as_secs(&value);
                let nanos = Duration::subsec_nanos(&value);
                if nanos != 0 {
                    return Err(value);
                }
                let count = secs;
                if !((count >= 1) & (count <= 86_400)) {
                    return Err(value);
                }
                return Ok(Self(value));
            }
        }
        impl Expiry {
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "1..=86_400";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(Duration::from_secs(1));
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(Duration::from_secs(86400));
            #[doc = " The duration of `count` secs clamped into the domain `1..=86_400`: `count` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub const fn from_count_clamped(count: u64) -> Self {
                let count = if count < 1 {
                    1
                }
                else if count > 86400 {
                    86400
                }
                else {
                    count
                };
                debug_assert!(
                    ((count >= (1)) & (count <= (86_400))),
                    "typekin clamp violated",
                );
                return Self(Duration::from_secs(count));
            }
        }
        impl From<Expiry> for Duration {
            #[inline(always)]
            fn from(value: Expiry) -> Self {
                return value.0;
            }
        }
    };
}
#[allow(unused_imports)]
pub use __expiry::Expiry;
#[allow(unused_imports)]
pub use __expiry::expiry;

fn main() {
    let timeout = Timeout::try_from_count(500).unwrap();
    let duration: Duration = timeout.into();
    assert_eq!(duration, timeout.raw());
    assert_eq!(timeout.count(), 500);
    println!("timeout: {timeout} ms, {timeout:?}");

    let fraction = Duration::from_micros(1500);
    assert_eq!(Timeout::try_make(fraction), Err(fraction));
    println!("1.5ms rejected: true");

    const QUICK: Timeout = timeout!(250);
    assert_eq!(QUICK + QUICK, timeout);
    assert_eq!(QUICK.checked_add(timeout!(300_000)), None);
    assert!(timeout > Duration::from_millis(499));
    assert_eq!(Timeout::of(Duration::from_secs(1)).count(), 1000);

    assert_eq!("500".parse::<Timeout>(), Ok(timeout));
    assert!("500ms".parse::<Timeout>().is_err());

    let expiry = Expiry::try_make(Duration::from_secs(3600)).unwrap();
    println!("expiry: {} s", expiry.count());
    println!(
        "too long rejected: {}",
        Expiry::try_from_count(86_401).is_err()
    );

    assert_eq!(Timeout::MIN.raw(), Duration::from_millis(1));
    assert_eq!(Timeout::MAX.count(), 300_000);
    assert_eq!(Timeout::DOMAIN, "1..=300_000");
    let clamped = Timeout::from_count_clamped(400_000);
    assert_eq!(clamped, Timeout::MAX);
    println!("400000 clamped into {}: {clamped} ms", Timeout::DOMAIN);

    serde_test::assert_tokens(&timeout, &[serde_test::Token::U64(500)]);
    serde_test::assert_de_tokens_error::<Timeout>(
        &[serde_test::Token::U64(500_000)],
        "Timeout: millis not in 1..=300_000: 500000",
    );
    println!("serde reads and writes the count: true");
}
