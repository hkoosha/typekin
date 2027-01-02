//! Limits are compared and converted, never computed: no operator can leave
//! the domain at run time.

#![cfg_attr(
    feature = "nightly",
    feature(
        const_clone,
        const_cmp,
        const_convert,
        const_destruct,
        const_trait_impl,
        derive_const
    )
)]

use typekin::prelude::*;

#[typekin::limit(domain = 1..=65535, overlay = primitive_left)]
struct ReplyPayloadLimit(usize);

fn main() {
    let limit = ReplyPayloadLimit::try_make(65535).unwrap();
    let payload = vec![0u8; 70_000];

    // Rejected by the types: `limit * 2usize`, `limit + limit`, `-limit`,
    // and `limit.try_into_u16()`.
    assert!(payload.len() > limit);
    assert!(limit == 65535usize);
    assert_eq!(limit.into_u64(), 65535);
    assert_eq!(ReplyPayloadLimit::try_make(65535 * 2), Err(131070));

    // The domain as constants: no restated range in messages or defaults.
    assert_eq!(ReplyPayloadLimit::DOMAIN.max().unwrap(), limit);
    assert_eq!(ReplyPayloadLimit::DOMAIN.min().unwrap().raw(), 1);
    println!(
        "payload limit in {}",
        ReplyPayloadLimit::DOMAIN.domain_dsl().unwrap()
    );
}
