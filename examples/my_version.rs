//! A format version: every raw value deserializes, so the reader reports the
//! version it found instead of failing inside the deserializer.

#[typekin::version(supported = 1..=2, current = 2, with = display)]
pub struct FormatVersion(u16);

/// What this build reads: the version first, then the rest by version.
fn read(version: u16) -> Result<FormatVersion, FormatVersionUnsupported> {
    let found = FormatVersion::make(version);
    return found.require_supported();
}

fn main() {
    // Writers stamp the current version; readers compare versions.
    let written = FormatVersion::CURRENT;
    assert_eq!(written.raw(), 2);
    assert!(FormatVersion::make(1) < written);

    assert_eq!(read(1).map(FormatVersion::raw), Ok(1));
    let error = read(7).unwrap_err();
    assert_eq!(error.0, 7);
    println!("{error}; this build reads {}", FormatVersion::SUPPORTED);

    // Rejected by the types: `written + 1`, `written.next()`.
    assert!(!FormatVersion::make(0).is_supported());
    println!("writing version {written}");
}
