//! Limits are compared and converted, never computed: no operator can leave
//! the domain at run time.

#[typekin::limit(domain = 1..=65535)]
struct ReplyPayloadLimit(usize);

fn main() {
    let limit = ReplyPayloadLimit::try_make(65535).unwrap();
    let payload = vec![0u8; 70_000];

    // Rejected by the types: `limit * 2usize`, `limit + limit`, `-limit`,
    // and `limit.try_into_u16()`.
    assert!(limit < payload.len());
    assert!(limit == 65535usize);
    assert_eq!(limit.into_u64(), 65535);
    assert_eq!(ReplyPayloadLimit::try_make(65535 * 2), Err(131070));
}
