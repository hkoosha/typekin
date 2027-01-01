#![cfg_attr(feature = "nightly", feature(const_destruct, const_trait_impl))]

use typekin::prelude::*;

#[typekin::text(
    len = 3..=30,
    chars = [ascii_alphanumeric, ' ', '-', '_'],
    error = DisplayNameError,
    overlay = unsafe,
)]
pub struct DisplayName(String);

#[typekin::text(
    len = 1..,
    chars = ascii_graphic,
    forbid = ['/', '"'],
)]
pub struct ToolId(String);

#[typekin::text(
    forbid = ascii_control,
    allow = '\t',
    case = lower,
)]
pub struct FieldValue(String);

/// Every `DisplayName` is a `Label`. With its `unsafe` overlay it vouches for
/// that, and the construction skips validation.
#[typekin::text(
    len = ..=64,
    chars = [ascii_alphanumeric, ' ', '-', '_', '.'],
    friend = Make for DisplayName,
)]
pub struct Label(String);

fn main() {
    let name = DisplayName::try_from_str("Ada Lovelace").unwrap();
    println!("valid: {name}");

    let short = DisplayName::try_from_str("Al").unwrap_err();
    println!("{short}");
    assert_eq!(short, DisplayNameError::Length { length: 2 });

    let sign = DisplayName::try_from_str("Ada!").unwrap_err();
    println!("{sign}");
    assert_eq!(
        sign,
        DisplayNameError::Chars {
            character: '!',
            offset: 3,
        },
    );

    let slash = ToolId::try_from_str("bin/tool");
    println!("tool id rejected: {}", slash.is_err());

    let field = FieldValue::try_from_str("a\tb").unwrap();
    println!("tab allowed: {field:?}");
    println!(
        "upper case rejected: {}",
        FieldValue::try_from_str("A").is_err()
    );

    let pushed = name.clone().try_push('?');
    println!("push revalidates: {}", pushed.is_err());

    let label = Label::of(name);
    println!("label: {label}");
}
