use typekin::rt::{
    FlagEnum,
    FlagEnumNonConst,
    FlagSet,
    FlagSetNonConst,
};

/// Unvalidated, with value `Display` and `FromStr`.
#[typekin::bitflag(with = [rt, display], integral = [with = from_str])]
#[repr(u8)]
pub(crate) enum Perm {
    Read = 0b001,
    Write = 0b010,
    Exec = 0b100,
}

/// Validated values that publish their domain, with Serde.
#[typekin::bitflag(
    with = [rt, serde],
    integral = [domain = 0..=3, with = domain_consts],
)]
#[repr(u8)]
pub(crate) enum Small {
    A = 0b01,
    B = 0b10,
}

/// A signed representation.
#[typekin::bitflag(with = [rt, display])]
#[repr(i8)]
pub(crate) enum Signed {
    Low = 1,
    High = -128,
}

/// The names of any flag set, through the runtime alone.
pub(crate) fn count_known<V: FlagSet>(value: V) -> usize {
    let mut count = 0;
    for flag in <V::Flag as FlagEnum>::items() {
        if value.contains_all(flag.into_value()) {
            count += 1;
        }
    }
    return count;
}

/// A private enum: its value type is exported no wider than the enum.
#[typekin::bitflag(with = rt)]
#[repr(u8)]
enum Mode {
    Fast = 1,
    Safe = 2,
}

/// The names of any flag set; `FlagSetNonConst` alone is enough.
pub(crate) fn names<V: FlagSetNonConst>(value: V) -> Vec<&'static str> {
    return value.iter_names().map(|(name, _)| name).collect();
}

/// The variant names of any flag enum; `FlagEnumNonConst` alone is enough.
pub(crate) fn variant_names<F: FlagEnumNonConst>() -> Vec<&'static str> {
    return F::iter_defined_names().map(|(name, _)| name).collect();
}

/// The names of the private `Mode`'s full set.
pub(crate) fn mode_names() -> Vec<&'static str> {
    return names(ModeValue::all());
}

/// The variant names of the private `Mode`.
pub(crate) fn mode_variant_names() -> Vec<&'static str> {
    return variant_names::<Mode>();
}
