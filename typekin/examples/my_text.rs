#![cfg_attr(feature = "nightly", feature(const_trait_impl))]

use std::sync::Arc;

use typekin::lit;
use typekin::prelude::*;

// `into_my_tag` is not `const`.
#[typekin::text(
    without = konst,
    std = true,
    domain = {"draft", "published", "published-new", "archive", "-"},
    tree = TextState {
        Valid,
        Invalid,
    },
    mapped = Make for into_my_tag(MyHeadline<'_>),
)]
pub struct MyTag(String);

/// Text borrowed for `'static`: `Copy`, and `try_make` and `lit!` work in
/// constants.
#[typekin::text(domain = {"draft", "published"})]
pub struct MyStage(&'static str);

pub const DRAFT: MyStage = lit!("draft" as MyStage);
const DRAFT_LEN: usize = DRAFT.len();

/// Text in a shared allocation: a clone does not copy it.
#[typekin::text(
    len = 1..=64,
    friend = Make for MyStage,
)]
pub struct MyLabel(Arc<str>);

pub struct MyHeadline<'a>(pub &'a str);

fn into_my_tag(source: MyHeadline) -> String {
    return source
        .0
        .split(':')
        .next()
        .expect("missing tag in headline")
        .to_string()
        .to_lowercase();
}

fn main() {
    fn assert_panics<T>(f: impl FnOnce() -> T + std::panic::UnwindSafe) {
        std::panic::set_hook(Box::new(move |_| {}));
        let result = std::panic::catch_unwind(f);
        let _ = std::panic::take_hook();
        assert!(result.is_err());
    }

    let it = MyTag::try_from_str("draft").unwrap();
    assert_eq!(it.len(), DRAFT_LEN);
    let it = it.try_replace_range(.., "published").unwrap();

    assert!(it.clone().try_clear().is_err());
    println!("empty text rejected: true");

    assert_panics(|| it.clone() + "-foo");
    println!("invalid suffix rejected: true");

    assert_panics(|| MyTag::of(MyHeadline("draft bad friend")));
    println!("from invalid friend rejected: true");
    assert!(MyTag::try_of(MyHeadline("draft bad friend")).is_err());
    println!("try_of invalid friend: Err");

    let stage = DRAFT;
    assert_eq!(MyStage::try_make("final").ok(), None);
    let label = MyLabel::of(stage);
    let shared = label.clone();
    println!("stage: {stage}, label: {shared}, len: {}", label.len());

    let that = MyHeadline("Archive: something happened");
    println!("from valid friend: {}", MyTag::of(that));
    println!("from valid string op: `{}`", it.clone() + "-new");
}
