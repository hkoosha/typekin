//! Versions (ADR 0050): every raw value constructs and deserializes;
//! `supported` is checked only on request.

use crate::*;

/// The plan's declaration: Serde and `Display`.
#[typekin::version(supported = 1..=2, current = 2, with = [serde, display])]
pub(crate) struct FormatVersion(u16);

/// A supported set with a hole, a chosen error name, and a noun.
#[typekin::version(
    supported = 1..=3 | {5},
    current = 5,
    error = WireRejected,
    noun = "wire protocol",
)]
pub(crate) struct WireVersion(u8);

/// The current version at the raw type's maximum, at every pointer width.
#[typekin::version(supported = 3.., current = usize::MAX)]
pub(crate) struct Revision(usize);

/// `FromStr`, which the nominal preset leaves out, opted back in.
#[typekin::version(supported = 1..=2, current = 1, with = from_str)]
pub(crate) struct ParsedVersion(u32);

/// Without `hide_in`: the error is declared beside the item.
#[typekin::version(supported = ..=3, current = 3, hide_in = none)]
pub(crate) struct Unhidden(u64);

/// The constants of a version, evaluated by rustc.
pub(crate) const CURRENT_IS_SUPPORTED: bool =
    FormatVersion::CURRENT.is_supported();

/// `require_supported` in a constant: the version found.
pub(crate) const REQUIRED_FOUND: Option<u16> =
    match FormatVersion::make(9).require_supported() {
        Ok(_) => None,
        Err(error) => Some(error.0),
    };
