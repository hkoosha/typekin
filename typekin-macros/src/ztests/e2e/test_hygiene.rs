//! Declarations whose names meet the names typekin generates compile, and
//! the wrappers they declare work: each test touches every family its row
//! declares.

use crate::fx_hygiene::*;

/// Wrappers named like a generic parameter, a protocol trait, or a private
/// helper item.
#[cfg(test)]
mod wrapper_names {
    use super::*;

    #[test]
    fn wrapper_named_t_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            wrapper_t::integral::T::try_make(raw)
                .map(wrapper_t::integral::T::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_t::checked::T::try_make(raw)
                .map(wrapper_t::checked::T::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_t::float::T::try_make(ratio).map(wrapper_t::float::T::raw),
            Ok(ratio)
        );
        assert_eq!(
            wrapper_t::checked_float::T::try_make(ratio)
                .map(wrapper_t::checked_float::T::raw),
            Ok(ratio)
        );
        assert_eq!(wrapper_t::nominal::T::make(wide).raw(), wide);
        assert_eq!(wrapper_t::bitflag::T::Read.into_value().raw(), bits);
        assert_eq!(
            wrapper_t::bytes::T::try_from_bytes(bytes)
                .map(wrapper_t::bytes::T::raw),
            Ok(bytes)
        );
        assert!(wrapper_t::text::T::try_from_str(text).is_ok(), "{text}");
        assert_eq!(
            wrapper_t::duration::T::try_from_count(count)
                .map(wrapper_t::duration::T::count),
            Ok(count)
        );
    }

    #[test]
    fn wrapper_named_i_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            wrapper_i::integral::I::try_make(raw)
                .map(wrapper_i::integral::I::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_i::checked::I::try_make(raw)
                .map(wrapper_i::checked::I::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_i::float::I::try_make(ratio).map(wrapper_i::float::I::raw),
            Ok(ratio)
        );
        assert_eq!(
            wrapper_i::checked_float::I::try_make(ratio)
                .map(wrapper_i::checked_float::I::raw),
            Ok(ratio)
        );
        assert_eq!(wrapper_i::nominal::I::make(wide).raw(), wide);
        assert_eq!(wrapper_i::bitflag::I::Read.into_value().raw(), bits);
        assert_eq!(
            wrapper_i::bytes::I::try_from_bytes(bytes)
                .map(wrapper_i::bytes::I::raw),
            Ok(bytes)
        );
        assert!(wrapper_i::text::I::try_from_str(text).is_ok(), "{text}");
        assert_eq!(
            wrapper_i::duration::I::try_from_count(count)
                .map(wrapper_i::duration::I::count),
            Ok(count)
        );
    }

    #[test]
    fn wrapper_named_e_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            wrapper_e::integral::E::try_make(raw)
                .map(wrapper_e::integral::E::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_e::checked::E::try_make(raw)
                .map(wrapper_e::checked::E::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_e::float::E::try_make(ratio).map(wrapper_e::float::E::raw),
            Ok(ratio)
        );
        assert_eq!(
            wrapper_e::checked_float::E::try_make(ratio)
                .map(wrapper_e::checked_float::E::raw),
            Ok(ratio)
        );
        assert_eq!(wrapper_e::nominal::E::make(wide).raw(), wide);
        assert_eq!(wrapper_e::bitflag::E::Read.into_value().raw(), bits);
        assert_eq!(
            wrapper_e::bytes::E::try_from_bytes(bytes)
                .map(wrapper_e::bytes::E::raw),
            Ok(bytes)
        );
        assert!(wrapper_e::text::E::try_from_str(text).is_ok(), "{text}");
        assert_eq!(
            wrapper_e::duration::E::try_from_count(count)
                .map(wrapper_e::duration::E::count),
            Ok(count)
        );
    }

    #[test]
    fn wrapper_named_a_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            wrapper_a::integral::A::try_make(raw)
                .map(wrapper_a::integral::A::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_a::checked::A::try_make(raw)
                .map(wrapper_a::checked::A::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_a::float::A::try_make(ratio).map(wrapper_a::float::A::raw),
            Ok(ratio)
        );
        assert_eq!(
            wrapper_a::checked_float::A::try_make(ratio)
                .map(wrapper_a::checked_float::A::raw),
            Ok(ratio)
        );
        assert_eq!(wrapper_a::nominal::A::make(wide).raw(), wide);
        assert_eq!(wrapper_a::bitflag::A::Read.into_value().raw(), bits);
        assert_eq!(
            wrapper_a::bytes::A::try_from_bytes(bytes)
                .map(wrapper_a::bytes::A::raw),
            Ok(bytes)
        );
        assert!(wrapper_a::text::A::try_from_str(text).is_ok(), "{text}");
        assert_eq!(
            wrapper_a::duration::A::try_from_count(count)
                .map(wrapper_a::duration::A::count),
            Ok(count)
        );
    }

    #[test]
    fn wrapper_named_bit_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            wrapper_bit::integral::Bit::try_make(raw)
                .map(wrapper_bit::integral::Bit::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_bit::checked::Bit::try_make(raw)
                .map(wrapper_bit::checked::Bit::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_bit::float::Bit::try_make(ratio)
                .map(wrapper_bit::float::Bit::raw),
            Ok(ratio)
        );
        assert_eq!(
            wrapper_bit::checked_float::Bit::try_make(ratio)
                .map(wrapper_bit::checked_float::Bit::raw),
            Ok(ratio)
        );
        assert_eq!(wrapper_bit::nominal::Bit::make(wide).raw(), wide);
        assert_eq!(wrapper_bit::bitflag::Bit::Read.into_value().raw(), bits);
        assert_eq!(
            wrapper_bit::bytes::Bit::try_from_bytes(bytes)
                .map(wrapper_bit::bytes::Bit::raw),
            Ok(bytes)
        );
        assert!(wrapper_bit::text::Bit::try_from_str(text).is_ok(), "{text}");
        assert_eq!(
            wrapper_bit::duration::Bit::try_from_count(count)
                .map(wrapper_bit::duration::Bit::count),
            Ok(count)
        );
    }

    #[test]
    fn wrapper_named_make_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            wrapper_make::integral::Make::try_make(raw)
                .map(wrapper_make::integral::Make::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_make::checked::Make::try_make(raw)
                .map(wrapper_make::checked::Make::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_make::float::Make::try_make(ratio)
                .map(wrapper_make::float::Make::raw),
            Ok(ratio)
        );
        assert_eq!(
            wrapper_make::checked_float::Make::try_make(ratio)
                .map(wrapper_make::checked_float::Make::raw),
            Ok(ratio)
        );
        assert_eq!(wrapper_make::nominal::Make::make(wide).raw(), wide);
        assert_eq!(wrapper_make::bitflag::Make::Read.into_value().raw(), bits);
        assert_eq!(
            wrapper_make::bytes::Make::try_from_bytes(bytes)
                .map(wrapper_make::bytes::Make::raw),
            Ok(bytes)
        );
        assert!(
            wrapper_make::text::Make::try_from_str(text).is_ok(),
            "{text}"
        );
        assert_eq!(
            wrapper_make::duration::Make::try_from_count(count)
                .map(wrapper_make::duration::Make::count),
            Ok(count)
        );
    }

    #[test]
    fn wrapper_named_math_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            wrapper_math::integral::Math::try_make(raw)
                .map(wrapper_math::integral::Math::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_math::checked::Math::try_make(raw)
                .map(wrapper_math::checked::Math::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_math::float::Math::try_make(ratio)
                .map(wrapper_math::float::Math::raw),
            Ok(ratio)
        );
        assert_eq!(
            wrapper_math::checked_float::Math::try_make(ratio)
                .map(wrapper_math::checked_float::Math::raw),
            Ok(ratio)
        );
        assert_eq!(wrapper_math::nominal::Math::make(wide).raw(), wide);
        assert_eq!(wrapper_math::bitflag::Math::Read.into_value().raw(), bits);
        assert_eq!(
            wrapper_math::bytes::Math::try_from_bytes(bytes)
                .map(wrapper_math::bytes::Math::raw),
            Ok(bytes)
        );
        assert!(
            wrapper_math::text::Math::try_from_str(text).is_ok(),
            "{text}"
        );
        assert_eq!(
            wrapper_math::duration::Math::try_from_count(count)
                .map(wrapper_math::duration::Math::count),
            Ok(count)
        );
    }

    #[test]
    fn wrapper_named_rel_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            wrapper_rel::integral::Rel::try_make(raw)
                .map(wrapper_rel::integral::Rel::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_rel::checked::Rel::try_make(raw)
                .map(wrapper_rel::checked::Rel::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_rel::float::Rel::try_make(ratio)
                .map(wrapper_rel::float::Rel::raw),
            Ok(ratio)
        );
        assert_eq!(
            wrapper_rel::checked_float::Rel::try_make(ratio)
                .map(wrapper_rel::checked_float::Rel::raw),
            Ok(ratio)
        );
        assert_eq!(wrapper_rel::nominal::Rel::make(wide).raw(), wide);
        assert_eq!(wrapper_rel::bitflag::Rel::Read.into_value().raw(), bits);
        assert_eq!(
            wrapper_rel::bytes::Rel::try_from_bytes(bytes)
                .map(wrapper_rel::bytes::Rel::raw),
            Ok(bytes)
        );
        assert!(wrapper_rel::text::Rel::try_from_str(text).is_ok(), "{text}");
        assert_eq!(
            wrapper_rel::duration::Rel::try_from_count(count)
                .map(wrapper_rel::duration::Rel::count),
            Ok(count)
        );
    }

    #[test]
    fn wrapper_named_seal_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            wrapper_seal::integral::Seal::try_make(raw)
                .map(wrapper_seal::integral::Seal::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_seal::checked::Seal::try_make(raw)
                .map(wrapper_seal::checked::Seal::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_seal::float::Seal::try_make(ratio)
                .map(wrapper_seal::float::Seal::raw),
            Ok(ratio)
        );
        assert_eq!(
            wrapper_seal::checked_float::Seal::try_make(ratio)
                .map(wrapper_seal::checked_float::Seal::raw),
            Ok(ratio)
        );
        assert_eq!(wrapper_seal::nominal::Seal::make(wide).raw(), wide);
        assert_eq!(wrapper_seal::bitflag::Seal::Read.into_value().raw(), bits);
        assert_eq!(
            wrapper_seal::bytes::Seal::try_from_bytes(bytes)
                .map(wrapper_seal::bytes::Seal::raw),
            Ok(bytes)
        );
        assert!(
            wrapper_seal::text::Seal::try_from_str(text).is_ok(),
            "{text}"
        );
        assert_eq!(
            wrapper_seal::duration::Seal::try_from_count(count)
                .map(wrapper_seal::duration::Seal::count),
            Ok(count)
        );
    }

    #[test]
    fn wrapper_named_add_rhs_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            wrapper_add_rhs::integral::AddRhs::try_make(raw)
                .map(wrapper_add_rhs::integral::AddRhs::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_add_rhs::checked::AddRhs::try_make(raw)
                .map(wrapper_add_rhs::checked::AddRhs::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_add_rhs::float::AddRhs::try_make(ratio)
                .map(wrapper_add_rhs::float::AddRhs::raw),
            Ok(ratio)
        );
        assert_eq!(
            wrapper_add_rhs::checked_float::AddRhs::try_make(ratio)
                .map(wrapper_add_rhs::checked_float::AddRhs::raw),
            Ok(ratio)
        );
        assert_eq!(wrapper_add_rhs::nominal::AddRhs::make(wide).raw(), wide);
        assert_eq!(
            wrapper_add_rhs::bitflag::AddRhs::Read.into_value().raw(),
            bits
        );
        assert_eq!(
            wrapper_add_rhs::bytes::AddRhs::try_from_bytes(bytes)
                .map(wrapper_add_rhs::bytes::AddRhs::raw),
            Ok(bytes)
        );
        assert!(
            wrapper_add_rhs::text::AddRhs::try_from_str(text).is_ok(),
            "{text}"
        );
        assert_eq!(
            wrapper_add_rhs::duration::AddRhs::try_from_count(count)
                .map(wrapper_add_rhs::duration::AddRhs::count),
            Ok(count)
        );
    }

    #[test]
    fn wrapper_named_text_make_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            wrapper_text_make::integral::TextMake::try_make(raw)
                .map(wrapper_text_make::integral::TextMake::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_text_make::checked::TextMake::try_make(raw)
                .map(wrapper_text_make::checked::TextMake::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_text_make::float::TextMake::try_make(ratio)
                .map(wrapper_text_make::float::TextMake::raw),
            Ok(ratio)
        );
        assert_eq!(
            wrapper_text_make::checked_float::TextMake::try_make(ratio)
                .map(wrapper_text_make::checked_float::TextMake::raw),
            Ok(ratio)
        );
        assert_eq!(
            wrapper_text_make::nominal::TextMake::make(wide).raw(),
            wide
        );
        assert_eq!(
            wrapper_text_make::bitflag::TextMake::Read
                .into_value()
                .raw(),
            bits
        );
        assert_eq!(
            wrapper_text_make::bytes::TextMake::try_from_bytes(bytes)
                .map(wrapper_text_make::bytes::TextMake::raw),
            Ok(bytes)
        );
        assert!(
            wrapper_text_make::text::TextMake::try_from_str(text).is_ok(),
            "{text}"
        );
        assert_eq!(
            wrapper_text_make::duration::TextMake::try_from_count(count)
                .map(wrapper_text_make::duration::TextMake::count),
            Ok(count)
        );
    }

    #[test]
    fn wrapper_named_hex_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            wrapper_hex::integral::Hex::try_make(raw)
                .map(wrapper_hex::integral::Hex::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_hex::checked::Hex::try_make(raw)
                .map(wrapper_hex::checked::Hex::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_hex::float::Hex::try_make(ratio)
                .map(wrapper_hex::float::Hex::raw),
            Ok(ratio)
        );
        assert_eq!(
            wrapper_hex::checked_float::Hex::try_make(ratio)
                .map(wrapper_hex::checked_float::Hex::raw),
            Ok(ratio)
        );
        assert_eq!(wrapper_hex::nominal::Hex::make(wide).raw(), wide);
        assert_eq!(wrapper_hex::bitflag::Hex::Read.into_value().raw(), bits);
        assert_eq!(
            wrapper_hex::bytes::Hex::try_from_bytes(bytes)
                .map(wrapper_hex::bytes::Hex::raw),
            Ok(bytes)
        );
        assert!(wrapper_hex::text::Hex::try_from_str(text).is_ok(), "{text}");
        assert_eq!(
            wrapper_hex::duration::Hex::try_from_count(count)
                .map(wrapper_hex::duration::Hex::count),
            Ok(count)
        );
    }

    #[test]
    fn wrapper_named_rejection_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            wrapper_rejection::integral::Rejection::try_make(raw)
                .map(wrapper_rejection::integral::Rejection::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_rejection::checked::Rejection::try_make(raw)
                .map(wrapper_rejection::checked::Rejection::raw),
            Ok(raw)
        );
        assert_eq!(
            wrapper_rejection::float::Rejection::try_make(ratio)
                .map(wrapper_rejection::float::Rejection::raw),
            Ok(ratio)
        );
        assert_eq!(
            wrapper_rejection::checked_float::Rejection::try_make(ratio)
                .map(wrapper_rejection::checked_float::Rejection::raw),
            Ok(ratio)
        );
        assert_eq!(
            wrapper_rejection::nominal::Rejection::make(wide).raw(),
            wide
        );
        assert_eq!(
            wrapper_rejection::bitflag::Rejection::Read
                .into_value()
                .raw(),
            bits
        );
        assert_eq!(
            wrapper_rejection::bytes::Rejection::try_from_bytes(bytes)
                .map(wrapper_rejection::bytes::Rejection::raw),
            Ok(bytes)
        );
        assert!(
            wrapper_rejection::text::Rejection::try_from_str(text).is_ok(),
            "{text}"
        );
        assert_eq!(
            wrapper_rejection::duration::Rejection::try_from_count(count)
                .map(wrapper_rejection::duration::Rejection::count),
            Ok(count)
        );
    }
}

/// Callbacks named like a generated local or a private helper function.
#[cfg(test)]
mod callback_names {
    use super::*;

    #[test]
    fn callback_named_value_rejects() {
        let raw = 7;
        let ratio = 0.5;
        let bits = 7;
        let bytes = [
            0,
            0,
            0,
            0,
        ];
        let text = "Draft";

        assert!(
            callback_value::integral::Level::try_make(raw).is_err(),
            "{raw}"
        );
        assert!(
            callback_value::checked::Level::try_make(raw).is_err(),
            "{raw}"
        );
        assert!(
            callback_value::float::Level::try_make(ratio).is_err(),
            "{ratio}"
        );
        assert!(
            callback_value::checked_float::Level::try_make(ratio).is_err(),
            "{ratio}"
        );
        assert!(
            callback_value::bitflag::LevelValue::try_make(bits).is_err(),
            "{bits}"
        );
        assert!(
            callback_value::bytes::Level::try_from_bytes(bytes).is_err(),
            "{bytes:?}"
        );
        assert!(
            callback_value::text::Level::try_from_str(text).is_err(),
            "{text}"
        );
    }

    #[test]
    fn callback_named_bits_rejects() {
        let raw = 7;
        let ratio = 0.5;
        let bits = 7;
        let bytes = [
            0,
            0,
            0,
            0,
        ];
        let text = "Draft";

        assert!(
            callback_bits::integral::Level::try_make(raw).is_err(),
            "{raw}"
        );
        assert!(
            callback_bits::checked::Level::try_make(raw).is_err(),
            "{raw}"
        );
        assert!(
            callback_bits::float::Level::try_make(ratio).is_err(),
            "{ratio}"
        );
        assert!(
            callback_bits::checked_float::Level::try_make(ratio).is_err(),
            "{ratio}"
        );
        assert!(
            callback_bits::bitflag::LevelValue::try_make(bits).is_err(),
            "{bits}"
        );
        assert!(
            callback_bits::bytes::Level::try_from_bytes(bytes).is_err(),
            "{bytes:?}"
        );
        assert!(
            callback_bits::text::Level::try_from_str(text).is_err(),
            "{text}"
        );
    }

    #[test]
    fn callback_named_encode_rejects() {
        let raw = 7;
        let ratio = 0.5;
        let bits = 7;
        let bytes = [
            0,
            0,
            0,
            0,
        ];
        let text = "Draft";

        assert!(
            callback_encode::integral::Level::try_make(raw).is_err(),
            "{raw}"
        );
        assert!(
            callback_encode::checked::Level::try_make(raw).is_err(),
            "{raw}"
        );
        assert!(
            callback_encode::float::Level::try_make(ratio).is_err(),
            "{ratio}"
        );
        assert!(
            callback_encode::checked_float::Level::try_make(ratio).is_err(),
            "{ratio}"
        );
        assert!(
            callback_encode::bitflag::LevelValue::try_make(bits).is_err(),
            "{bits}"
        );
        assert!(
            callback_encode::bytes::Level::try_from_bytes(bytes).is_err(),
            "{bytes:?}"
        );
        assert!(
            callback_encode::text::Level::try_from_str(text).is_err(),
            "{text}"
        );
    }

    #[test]
    fn callback_named_decode_rejects() {
        let raw = 7;
        let ratio = 0.5;
        let bits = 7;
        let bytes = [
            0,
            0,
            0,
            0,
        ];
        let text = "Draft";

        assert!(
            callback_decode::integral::Level::try_make(raw).is_err(),
            "{raw}"
        );
        assert!(
            callback_decode::checked::Level::try_make(raw).is_err(),
            "{raw}"
        );
        assert!(
            callback_decode::float::Level::try_make(ratio).is_err(),
            "{ratio}"
        );
        assert!(
            callback_decode::checked_float::Level::try_make(ratio).is_err(),
            "{ratio}"
        );
        assert!(
            callback_decode::bitflag::LevelValue::try_make(bits).is_err(),
            "{bits}"
        );
        assert!(
            callback_decode::bytes::Level::try_from_bytes(bytes).is_err(),
            "{bytes:?}"
        );
        assert!(
            callback_decode::text::Level::try_from_str(text).is_err(),
            "{text}"
        );
    }

    #[test]
    fn callback_named_admit_rejects() {
        let raw = 7;
        let ratio = 0.5;
        let bits = 7;
        let bytes = [
            0,
            0,
            0,
            0,
        ];
        let text = "Draft";

        assert!(
            callback_admit::integral::Level::try_make(raw).is_err(),
            "{raw}"
        );
        assert!(
            callback_admit::checked::Level::try_make(raw).is_err(),
            "{raw}"
        );
        assert!(
            callback_admit::float::Level::try_make(ratio).is_err(),
            "{ratio}"
        );
        assert!(
            callback_admit::checked_float::Level::try_make(ratio).is_err(),
            "{ratio}"
        );
        assert!(
            callback_admit::bitflag::LevelValue::try_make(bits).is_err(),
            "{bits}"
        );
        assert!(
            callback_admit::bytes::Level::try_from_bytes(bytes).is_err(),
            "{bytes:?}"
        );
        assert!(
            callback_admit::text::Level::try_from_str(text).is_err(),
            "{text}"
        );
    }
}

/// Lowercase constants, statics, unit structs, and a primitive's alias in
/// scope.
#[cfg(test)]
mod scope_items {
    use super::*;

    #[test]
    fn const_raw_in_scope_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            const_raw::integral::Level::try_make(raw)
                .map(const_raw::integral::Level::raw),
            Ok(raw)
        );
        assert_eq!(
            const_raw::checked::Level::try_make(raw)
                .map(const_raw::checked::Level::raw),
            Ok(raw)
        );
        assert_eq!(
            const_raw::float::Level::try_make(ratio)
                .map(const_raw::float::Level::raw),
            Ok(ratio)
        );
        assert_eq!(
            const_raw::checked_float::Level::try_make(ratio)
                .map(const_raw::checked_float::Level::raw),
            Ok(ratio)
        );
        assert_eq!(const_raw::nominal::Level::make(wide).raw(), wide);
        assert_eq!(const_raw::bitflag::Level::Read.into_value().raw(), bits);
        assert_eq!(
            const_raw::bytes::Level::try_from_bytes(bytes)
                .map(const_raw::bytes::Level::raw),
            Ok(bytes)
        );
        assert!(const_raw::text::Level::try_from_str(text).is_ok(), "{text}");
        assert_eq!(
            const_raw::duration::Level::try_from_count(count)
                .map(const_raw::duration::Level::count),
            Ok(count)
        );
    }

    #[test]
    fn const_it_in_scope_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            const_it::integral::Level::try_make(raw)
                .map(const_it::integral::Level::raw),
            Ok(raw)
        );
        assert_eq!(
            const_it::checked::Level::try_make(raw)
                .map(const_it::checked::Level::raw),
            Ok(raw)
        );
        assert_eq!(
            const_it::float::Level::try_make(ratio)
                .map(const_it::float::Level::raw),
            Ok(ratio)
        );
        assert_eq!(
            const_it::checked_float::Level::try_make(ratio)
                .map(const_it::checked_float::Level::raw),
            Ok(ratio)
        );
        assert_eq!(const_it::nominal::Level::make(wide).raw(), wide);
        assert_eq!(const_it::bitflag::Level::Read.into_value().raw(), bits);
        assert_eq!(
            const_it::bytes::Level::try_from_bytes(bytes)
                .map(const_it::bytes::Level::raw),
            Ok(bytes)
        );
        assert!(const_it::text::Level::try_from_str(text).is_ok(), "{text}");
        assert_eq!(
            const_it::duration::Level::try_from_count(count)
                .map(const_it::duration::Level::count),
            Ok(count)
        );
    }

    #[test]
    fn static_raw_in_scope_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            static_raw::integral::Level::try_make(raw)
                .map(static_raw::integral::Level::raw),
            Ok(raw)
        );
        assert_eq!(
            static_raw::checked::Level::try_make(raw)
                .map(static_raw::checked::Level::raw),
            Ok(raw)
        );
        assert_eq!(
            static_raw::float::Level::try_make(ratio)
                .map(static_raw::float::Level::raw),
            Ok(ratio)
        );
        assert_eq!(
            static_raw::checked_float::Level::try_make(ratio)
                .map(static_raw::checked_float::Level::raw),
            Ok(ratio)
        );
        assert_eq!(static_raw::nominal::Level::make(wide).raw(), wide);
        assert_eq!(static_raw::bitflag::Level::Read.into_value().raw(), bits);
        assert_eq!(
            static_raw::bytes::Level::try_from_bytes(bytes)
                .map(static_raw::bytes::Level::raw),
            Ok(bytes)
        );
        assert!(
            static_raw::text::Level::try_from_str(text).is_ok(),
            "{text}"
        );
        assert_eq!(
            static_raw::duration::Level::try_from_count(count)
                .map(static_raw::duration::Level::count),
            Ok(count)
        );
    }

    #[test]
    fn unit_struct_value_in_scope_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let bytes = [
            0,
            0,
            0,
            1,
        ];
        let text = "draft";
        let count = 5;

        assert_eq!(
            struct_value::integral::Level::try_make(raw)
                .map(struct_value::integral::Level::raw),
            Ok(raw)
        );
        assert_eq!(
            struct_value::checked::Level::try_make(raw)
                .map(struct_value::checked::Level::raw),
            Ok(raw)
        );
        assert_eq!(
            struct_value::float::Level::try_make(ratio)
                .map(struct_value::float::Level::raw),
            Ok(ratio)
        );
        assert_eq!(
            struct_value::checked_float::Level::try_make(ratio)
                .map(struct_value::checked_float::Level::raw),
            Ok(ratio)
        );
        assert_eq!(struct_value::nominal::Level::make(wide).raw(), wide);
        assert_eq!(struct_value::bitflag::Level::Read.into_value().raw(), bits);
        assert_eq!(
            struct_value::bytes::Level::try_from_bytes(bytes)
                .map(struct_value::bytes::Level::raw),
            Ok(bytes)
        );
        assert!(
            struct_value::text::Level::try_from_str(text).is_ok(),
            "{text}"
        );
        assert_eq!(
            struct_value::duration::Level::try_from_count(count)
                .map(struct_value::duration::Level::count),
            Ok(count)
        );
    }

    #[test]
    fn u8_alias_in_scope_compiles() {
        let raw = 5;
        let wide = 5;
        let ratio = 0.25;
        let bits = 1;
        let text = "draft";
        let count = 5;

        assert_eq!(
            type_u8::integral::Level::try_make(raw)
                .map(type_u8::integral::Level::raw),
            Ok(raw)
        );
        assert_eq!(
            type_u8::checked::Level::try_make(raw)
                .map(type_u8::checked::Level::raw),
            Ok(raw)
        );
        assert_eq!(
            type_u8::float::Level::try_make(ratio)
                .map(type_u8::float::Level::raw),
            Ok(ratio)
        );
        assert_eq!(
            type_u8::checked_float::Level::try_make(ratio)
                .map(type_u8::checked_float::Level::raw),
            Ok(ratio)
        );
        assert_eq!(type_u8::nominal::Level::make(wide).raw(), wide);
        assert_eq!(type_u8::bitflag::Level::Read.into_value().raw(), bits);
        assert!(type_u8::text::Level::try_from_str(text).is_ok(), "{text}");
        assert_eq!(
            type_u8::duration::Level::try_from_count(count)
                .map(type_u8::duration::Level::count),
            Ok(count)
        );
    }
}

/// `error = Name` named like a generic parameter or a protocol trait.
#[cfg(test)]
mod error_names {
    use super::*;

    #[test]
    fn error_named_f_rejects() {
        let raw = 0;
        let ratio = 2.0;
        let bits = 4;
        let bytes = [
            0,
            0,
            0,
            0,
        ];
        let text = "Draft";
        let count = 0;

        assert!(error_f::integral::Level::try_make(raw).is_err(), "{raw}");
        assert!(error_f::checked::Level::try_make(raw).is_err(), "{raw}");
        assert!(error_f::float::Level::try_make(ratio).is_err(), "{ratio}");
        assert!(
            error_f::checked_float::Level::try_make(ratio).is_err(),
            "{ratio}"
        );
        assert!(
            error_f::bitflag::LevelValue::try_make(bits).is_err(),
            "{bits}"
        );
        assert!(
            error_f::bytes::Level::try_from_bytes(bytes).is_err(),
            "{bytes:?}"
        );
        assert!(error_f::text::Level::try_from_str(text).is_err(), "{text}");
        assert!(
            error_f::duration::Level::try_from_count(count).is_err(),
            "{count}"
        );
    }

    #[test]
    fn error_named_t_rejects() {
        let raw = 0;
        let ratio = 2.0;
        let bits = 4;
        let bytes = [
            0,
            0,
            0,
            0,
        ];
        let text = "Draft";
        let count = 0;

        assert!(error_t::integral::Level::try_make(raw).is_err(), "{raw}");
        assert!(error_t::checked::Level::try_make(raw).is_err(), "{raw}");
        assert!(error_t::float::Level::try_make(ratio).is_err(), "{ratio}");
        assert!(
            error_t::checked_float::Level::try_make(ratio).is_err(),
            "{ratio}"
        );
        assert!(
            error_t::bitflag::LevelValue::try_make(bits).is_err(),
            "{bits}"
        );
        assert!(
            error_t::bytes::Level::try_from_bytes(bytes).is_err(),
            "{bytes:?}"
        );
        assert!(error_t::text::Level::try_from_str(text).is_err(), "{text}");
        assert!(
            error_t::duration::Level::try_from_count(count).is_err(),
            "{count}"
        );
    }

    #[test]
    fn error_named_seal_rejects() {
        let raw = 0;
        let ratio = 2.0;
        let bits = 4;
        let bytes = [
            0,
            0,
            0,
            0,
        ];
        let text = "Draft";
        let count = 0;

        assert!(error_seal::integral::Level::try_make(raw).is_err(), "{raw}");
        assert!(error_seal::checked::Level::try_make(raw).is_err(), "{raw}");
        assert!(
            error_seal::float::Level::try_make(ratio).is_err(),
            "{ratio}"
        );
        assert!(
            error_seal::checked_float::Level::try_make(ratio).is_err(),
            "{ratio}"
        );
        assert!(
            error_seal::bitflag::LevelValue::try_make(bits).is_err(),
            "{bits}"
        );
        assert!(
            error_seal::bytes::Level::try_from_bytes(bytes).is_err(),
            "{bytes:?}"
        );
        assert!(
            error_seal::text::Level::try_from_str(text).is_err(),
            "{text}"
        );
        assert!(
            error_seal::duration::Level::try_from_count(count).is_err(),
            "{count}"
        );
    }
}

/// Literal macros used where a lowercase `const value` and `type u16 = u8`
/// are in scope.
#[cfg(test)]
mod literal_macros {
    use super::*;

    #[test]
    fn literal_beside_const_value_at_the_declaration_compiles() {
        assert_eq!(literal_scope::integral::declared().raw(), 443);
        assert_eq!(literal_scope::integral::declared_inline().raw(), 443);
        assert_eq!(literal_scope::lit_path::declared().raw(), 443);
        assert_eq!(literal_scope::text::declared().raw(), "draft");
    }

    #[test]
    fn literal_beside_const_value_at_the_call_site_compiles() {
        assert_eq!(literal_scope::call_site::port().raw(), 443);
        assert_eq!(literal_scope::call_site::port_inline().raw(), 443);
        assert_eq!(literal_scope::call_site::path_port().raw(), 443);
        assert_eq!(literal_scope::call_site::stage().raw(), "final");
    }
}

/// `Within` and `Rescale` targets whose emitted proof engines meet
/// lowercase items and primitive aliases.
#[cfg(test)]
mod proof_engines {
    use super::*;

    #[test]
    fn within_target_beside_engine_names_compiles() {
        let byte = engine_scope::source::Byte::try_make(100).unwrap();

        assert_eq!(engine_scope::within::Level::of(byte).raw(), 100);
    }

    #[test]
    fn rescale_target_beside_engine_names_compiles() {
        let least = engine_scope::source::Byte::try_make(1).unwrap();
        let greatest = engine_scope::source::Byte::try_make(100).unwrap();

        assert_eq!(engine_scope::rescale::Permille::rescale(least).raw(), 0);
        assert_eq!(
            engine_scope::rescale::Permille::rescale(greatest).raw(),
            1000
        );
    }
}
