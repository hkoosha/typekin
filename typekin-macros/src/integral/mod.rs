pub(crate) mod cast;
pub(crate) mod cfg;
pub(crate) mod compute;
pub(crate) mod conv;
pub(crate) mod error;
pub(crate) mod flags;
pub(crate) mod float;
pub(crate) mod forward;
pub(crate) mod friend;
pub(crate) mod impls;
pub(crate) mod items;
pub(crate) mod maker;
pub(crate) mod profile;
pub(crate) mod proof;
pub(crate) mod rescale;
// Emitted with its items private; only typekin's tests call it. Its
// refutable bindings carry the `@ _` its emitted copies need.
#[allow(dead_code, clippy::redundant_pattern)]
pub(crate) mod rescale_const;
pub(crate) mod storage;
pub(crate) mod within;
