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

#[typekin::integral(domain = 1.., overlay = unsafe)]
pub struct PageId(u8);

#[typekin::integral(domain = ..64, overlay = unsafe)]
pub struct Version(u8);

#[typekin::bitflag(repr = u8, overlay = unsafe)]
pub enum PageState {
    Dirty = 0b01,
    Pinned = 0b10,
}

// `domain = ..=64` on `Version` would not compile:
// error: `Version` does not fit bits 10..16 of `PageHeader`: 64 needs more
// than 6 bits
#[typekin::packed(repr = u32, overlay = non_zero)]
pub struct PageHeader {
    /// Page number; 0 is reserved.
    #[bits(24..32)]
    pub id: PageId,
    #[bits(16..24)]
    pub state: PageStateValue,
    /// 6 bits: `..64` is proven to fit.
    #[bits(10..16)]
    pub version: Version,
    #[bit(9)]
    pub sealed: bool,
    // Bit 8 is unclaimed: always zero.
    #[bits(0..8)]
    pub data: u8,
}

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
