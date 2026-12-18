pub(crate) mod base;
// Renders `typekin-rt`'s generated modules; only their staleness tests run
// it.
#[cfg(test)]
pub(crate) mod render;
pub(crate) mod rows;
