use std::sync::Arc;

use typekin::prelude::*;

#[typekin::text(
    with = human_readable,
    std = true,
    domain = {"draft", "published", "published-new", "archive", "-"},
    tree = TextState {
        Valid,
        Invalid,
    },
    friend = into_my_tag(MyHeadline<'_>) -> Make,
)]
pub struct MyTag(String);

/// Text borrowed for `'static`: `Copy`, and `try_make` and the literal
/// macro work in constants.
#[typekin::text(domain = {"draft", "published"}, with = human_readable)]
pub struct MyStage(&'static str);

pub const DRAFT: MyStage = my_stage!("draft");

/// Text in a shared allocation: a clone does not copy it.
#[typekin::text(
    len = 1..=64,
    friend = typekin _(MyStage) -> Make,
    with = human_readable,
)]
pub struct MyLabel(Arc<str>);

const fn tag_len(tag: &MyTag) -> usize {
    return tag.len();
}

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

    let it = my_tag!("draft");
    assert_eq!(tag_len(&it), 5);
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
