//! The callers of `hot::FieldReader::try_make` that `inline.py` measures: the
//! constructor of a nightly packed record, which reads its fields through it.

#![feature(const_trait_impl)]
#![allow(unexpected_cfgs)]

#[path = "../hot_inline.rs"]
mod hot_inline;

use hot_inline::{
    numbers,
    time,
};
use typekin_proof::internal::hot::FieldReader;
use typekin_proof::{
    IntDomain,
    IntKin,
};

/// A field type as the macro writes it: `read` is always inlined.
macro_rules! field {
    ($name:ident, $value:ident => $check:expr) => {
        #[derive(Clone, Copy)]
        pub struct $name(#[allow(dead_code)] u8);

        const impl IntKin for $name {
            const DOMAIN: IntDomain<Self> = IntDomain::new(false, 8);

            type Raw = u8;
            type Reader = FieldReader<Self>;

            #[inline(always)]
            fn read($value: u8) -> Option<Self> {
                if $check {
                    return Some(Self($value));
                }
                return None;
            }
        }
    };
}

field!(Every, value => value == value);
field!(Percent, value => 1 <= value && value <= 100);
field!(Even, value => value % 2 == 0);

/// `FieldReader::try_make` inlined as it is, or through a call.
#[cfg_attr(inlined, inline(always))]
#[cfg_attr(called, inline(never))]
fn measured<T: IntKin + Copy>(value: T::Raw) -> Result<T, T::Raw>
where
    T: const IntKin,
{
    return FieldReader::<T>::try_make(value);
}

/// Reads one field of a record, as its getter does.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn one_field(bits: u32) -> Option<Percent> {
    return measured::<Percent>((bits >> 8) as u8).ok();
}

/// Checks every field of a record, as its constructor does.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn four_fields(bits: u32) -> bool {
    return measured::<Percent>(bits as u8).is_ok()
        && measured::<Every>((bits >> 8) as u8).is_ok()
        && measured::<Even>((bits >> 16) as u8).is_ok()
        && measured::<Percent>((bits >> 24) as u8).is_ok();
}

fn main() {
    // Every byte is even and in `2..=100`: each check has to run.
    let records: Vec<_> = numbers()
        .iter()
        .map(|it| {
            return it
                .to_le_bytes()
                .first_chunk()
                .map(|it: &[u8; 4]| {
                    u32::from_le_bytes(it.map(|it| it % 50 * 2 + 2))
                })
                .expect("16 bytes hold 4");
        })
        .collect();
    time("1 field", "one_field", one_field, &records);
    time("4 fields", "four_fields", four_fields, &records);
}
