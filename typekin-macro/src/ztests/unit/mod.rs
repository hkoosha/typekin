//! Tests of what other crates can't see, such as error messages of the macros.

/// Bitflags: which settings are rejected.
#[cfg(test)]
mod t_bitflag;

/// Reading and simplifying a domain.
#[cfg(test)]
mod t_domain;

/// Whether the result of an integer operation is always valid.
#[cfg(test)]
mod t_domain_int_closure;

/// The valid values as a list of ranges.
#[cfg(test)]
mod t_domain_int_form;

/// The same proofs, compared with a second and simpler calculation.
#[cfg(test)]
mod t_domain_prover;

/// The `external` flag and fixed dependency paths.
#[cfg(test)]
mod t_facet;

/// Whether the generated files of the facet crate are up to date.
#[cfg(test)]
mod t_facet_gen;

/// Float types: their domains, and which settings are rejected.
#[cfg(test)]
mod t_float;

/// `#[typekin::friend]`: which settings are rejected.
#[cfg(test)]
mod t_friendship;

/// The private module, and the paths in it.
#[cfg(test)]
mod t_hide;

/// `Rescale` friends.
#[cfg(test)]
mod t_integral_rescale;

/// `Within` friends.
#[cfg(test)]
mod t_integral_within;

/// The macro for literals.
#[cfg(test)]
mod t_lit;

/// Marker types.
#[cfg(test)]
mod t_marker_tree;

/// Names that you choose, and what they can clash with.
#[cfg(test)]
mod t_names;

/// The environment variable `TYPEKIN_NO_UNSAFE`.
#[cfg(test)]
mod t_no_unsafe;

/// What `numeric` generates, and which settings it rejects.
#[cfg(test)]
mod t_numeric;

/// Number types with generic parameters.
#[cfg(test)]
mod t_numeric_generic;

/// The order of the generated code.
#[cfg(test)]
mod t_order;

/// Several small values in one integer.
#[cfg(test)]
mod t_packed;

/// A `usize` and `isize` with 16, 32 or 64 bits.
#[cfg(test)]
mod t_pointer_width;

/// `prove = [...]`, and the checks that a proof removes.
#[cfg(test)]
mod t_proof;

/// The final spelling of generated names.
#[cfg(test)]
mod t_quote;

/// Text types: which settings are rejected.
#[cfg(test)]
mod t_text;

/// The rules of a text type, such as `len` and `chars`.
#[cfg(test)]
mod t_text_constraints;

/// Which structs can be a text type.
#[cfg(test)]
mod t_text_shape;

/// The primitives, and which numbers they can hold.
#[cfg(test)]
mod t_value_type;
