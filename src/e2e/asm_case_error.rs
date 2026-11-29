//! `error = Name`: `raw_*` returns hand-written error types of the same
//! layout (an enum carrying the raw value, a zero-sized parse error),
//! `wrapped_*` the generated ones. Optimized, they must be identical. The
//! domains admit zero: `NonZero` storage is `asm_case_domain_int`'s. The
//! code stays safe (`unsafe_code = deny`), as the probes are written.

#[typekin::integral(domain = ..=60000, error = DelayError, unsafe_code = deny)]
pub struct Delay(u32);

#[typekin::integral(
    konst = none,
    panic_at = nothing,
    domain = ..=1000,
    error = GaugeError,
    unsafe_code = deny,
)]
pub struct Gauge(u32);

#[derive(Clone, Copy)]
pub enum RawDelayError {
    Invalid(u32),
}

#[derive(Clone, Copy)]
pub struct RawDelayParseError;

#[derive(Clone, Copy)]
pub enum RawGaugeError {
    Invalid(u32),
    Arithmetic,
}

#[allow(improper_ctypes_definitions)]
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_error_try_make(it: u32) -> Result<u32, RawDelayError> {
    return if it <= 60000 {
        Ok(it)
    }
    else {
        Err(RawDelayError::Invalid(it))
    };
}

#[allow(improper_ctypes_definitions)]
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_error_try_make(it: u32) -> Result<Delay, DelayError> {
    return Delay::try_make(it);
}

/// The parse behind one `#[inline(always)]` layer, as in `FromStr`.
#[inline(always)]
fn raw_from_str_body(source: &str) -> Result<u32, RawDelayParseError> {
    let value = match <u32 as core::str::FromStr>::from_str(source) {
        Ok(value) => value,
        Err(_) => return Err(RawDelayParseError),
    };
    return if value <= 60000 {
        Ok(value)
    }
    else {
        Err(RawDelayParseError)
    };
}

#[allow(improper_ctypes_definitions)]
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_error_from_str(
    source: &str
) -> Result<u32, RawDelayParseError> {
    return raw_from_str_body(source);
}

#[allow(improper_ctypes_definitions)]
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_error_from_str(
    source: &str
) -> Result<Delay, DelayParseError> {
    return <Delay as core::str::FromStr>::from_str(source);
}

#[allow(improper_ctypes_definitions)]
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_error_add(
    lhs: u32,
    rhs: u32,
) -> Result<u32, RawGaugeError> {
    let Some(it) = lhs.checked_add(rhs)
    else {
        return Err(RawGaugeError::Arithmetic);
    };
    return if it <= 1000 {
        Ok(it)
    }
    else {
        Err(RawGaugeError::Invalid(it))
    };
}

#[allow(improper_ctypes_definitions)]
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_error_add(
    lhs: Gauge,
    rhs: Gauge,
) -> Result<Gauge, GaugeError> {
    return lhs + rhs;
}

pub fn main() {
    let raw_try_make: extern "C" fn(u32) -> Result<u32, RawDelayError> =
        std::hint::black_box(raw_error_try_make);
    let try_make: extern "C" fn(u32) -> Result<Delay, DelayError> =
        std::hint::black_box(wrapped_error_try_make);
    for raw in [
        0u32,
        60000,
        60001,
    ] {
        let expected = match raw_try_make(raw) {
            Ok(it) => Ok(it),
            Err(RawDelayError::Invalid(it)) => Err(DelayError::Invalid(it)),
        };
        assert_eq!(try_make(raw).map(Delay::raw), expected);
    }

    let raw_from_str: extern "C" fn(&str) -> Result<u32, RawDelayParseError> =
        std::hint::black_box(raw_error_from_str);
    let from_str: extern "C" fn(&str) -> Result<Delay, DelayParseError> =
        std::hint::black_box(wrapped_error_from_str);
    for text in [
        "300",
        "70000",
        "soon",
    ] {
        let expected = raw_from_str(text).map_err(|_| DelayParseError);
        assert_eq!(from_str(text).map(Delay::raw), expected);
    }

    let raw_add: extern "C" fn(u32, u32) -> Result<u32, RawGaugeError> =
        std::hint::black_box(raw_error_add);
    let add: extern "C" fn(Gauge, Gauge) -> Result<Gauge, GaugeError> =
        std::hint::black_box(wrapped_error_add);
    for (lhs, rhs) in [
        (1u32, 2u32),
        (600, 600),
        (1000, 0),
    ] {
        let expected = match raw_add(lhs, rhs) {
            Ok(it) => Ok(it),
            Err(RawGaugeError::Invalid(it)) => Err(GaugeError::Invalid(it)),
            Err(RawGaugeError::Arithmetic) => Err(GaugeError::Arithmetic),
        };
        let lhs = Gauge::try_make(lhs).unwrap();
        let rhs = Gauge::try_make(rhs).unwrap();
        assert_eq!(add(lhs, rhs).map(Gauge::raw), expected);
    }
}
