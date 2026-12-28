use crate::fx_hot::*;

/// Which functions of `typekin-proof` need to be fast: those in a program that
/// uses typekin's types, not those that only rustc runs.
#[cfg(test)]
mod programs {
    use super::*;

    #[test]
    fn hold_only_hot_proof_functions() {
        let cold = EMITTED
            .iter()
            .filter(|it| !it.starts_with(HOT))
            .collect::<Vec<_>>();

        assert!(
            cold.is_empty(),
            "generated code runs these at runtime: call them in a `const`, or \
            move them to `{HOT}` and make them fast: {cold:#?}"
        );
    }

    #[test]
    fn hold_every_hot_proof_function() {
        let emitted = EMITTED
            .iter()
            .filter(|it| it.starts_with(HOT))
            .filter_map(|it| it.rsplit("::").next())
            .collect();

        assert_eq!(
            hot_functions(),
            emitted,
            "left: defined in `{HOT}`; right: reached by generated code. Move \
            a function that nothing reaches out, or extend `fx_hot`"
        );
    }
}
