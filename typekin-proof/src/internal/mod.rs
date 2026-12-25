//! What generated code calls: public only because it runs in other crates.
//! Nothing handwritten should use it, but it is not free to change either: a
//! dependency graph can hold code that an older typekin generated.
//!
//! `within` asks whether one integer domain fits into another, `text_within` the
//! same for text, and `implied` adds floats. `rescale` maps one domain onto
//! another, and `closure` asks whether an operator stays inside its domain.
//! `message` words their failures.

pub mod closure;
#[cfg(feature = "nightly")]
mod field_reader;
pub mod implied;
pub mod message;
pub mod rescale;
pub mod text_within;
pub mod within;

#[cfg(feature = "nightly")]
pub use field_reader::FieldReader;
