use crate::fx_konst_read::*;

#[cfg(test)]
mod const_reads {
    use super::*;

    #[test]
    fn integral_reads_are_const() {
        const fn reads(even: Even) -> u32 {
            return even.raw() + even.count_ones() + even.leading_zeros();
        }
        let raw = 4;
        let even = Even::try_make(raw).unwrap();
        assert_eq!(reads(even), raw + 1 + 29, "{raw}");
    }

    #[test]
    fn fixed_profile_reads_are_const() {
        const fn reads(step: Step) -> u32 {
            return step.raw().unsigned_abs() + step.count_ones();
        }
        let raw = -4;
        let step = Step::try_make(raw).unwrap();
        assert_eq!(reads(step), 4 + 30, "{raw}");
    }

    #[test]
    fn float_reads_are_const() {
        const fn negative(unit: Unit) -> bool {
            return unit.raw() < 0.0 && unit.is_sign_negative();
        }
        let raw = -0.25;
        let unit = Unit::try_make(raw).unwrap();
        assert!(negative(unit), "{raw}");
    }

    #[test]
    fn text_reads_are_const() {
        const fn length(short: &Short) -> usize {
            return short.raw().len();
        }
        let raw = "tag";
        let short = Short::try_make(raw).unwrap();
        assert_eq!(length(&short), raw.len(), "{raw}");
    }

    #[test]
    fn bytes_reads_are_const() {
        const fn sum(pair: &Pair) -> u8 {
            return pair.bytes()[0] + pair.raw()[1];
        }
        let raw = [
            1,
            2,
        ];
        let pair = Pair::try_from_bytes(raw).unwrap();
        assert_eq!(sum(&pair), 3, "{raw:?}");
    }

    #[test]
    fn duration_constructs_in_a_const() {
        const COUNT: Option<u64> = match Secs::try_from_count(3) {
            Ok(it) => Some(it.count()),
            Err(_) => None,
        };
        assert_eq!(COUNT, Some(3));
    }

    #[test]
    fn bitflag_constructs_in_a_const() {
        const UNION: AccessValue = AccessValue::Read.union(AccessValue::Write);
        const RETAINED: AccessValue = Access::from_bits_retain(0b111);
        assert_eq!(UNION.raw(), 0b11);
        assert_eq!(RETAINED.raw(), 0b111);
    }
}

#[cfg(test)]
mod runtime_validation {
    use super::*;

    #[test]
    fn integral_try_make_runs_the_callback() {
        let odd = 3;
        let even = 4;
        assert!(Even::try_make(odd).is_err(), "{odd}");
        assert!(Even::try_make(even).is_ok(), "{even}");
    }

    #[test]
    fn integral_next_runs_the_callback() {
        let raw = 4;
        let even = Even::try_make(raw).unwrap();
        assert!(even.checked_next().is_none(), "{raw}");
        assert_eq!(even.saturating_next().raw(), raw, "{raw}");
    }

    #[test]
    fn fixed_profile_try_make_runs_the_callback() {
        let odd = -3;
        assert!(Step::try_make(odd).is_err(), "{odd}");
    }

    #[test]
    fn float_try_make_runs_the_callback() {
        let half = 0.5;
        assert!(Unit::try_make(half).is_err(), "{half}");
    }

    #[test]
    fn text_try_make_runs_the_callback() {
        let long = "longer than ten";
        assert!(Short::try_make(long).is_err(), "{long}");
    }

    #[test]
    fn text_try_make_runs_parsed() {
        let port = "8080";
        let word = "http";
        assert!(Port::try_make(port).is_ok(), "{port}");
        assert!(Port::try_make(word).is_err(), "{word}");
    }

    #[test]
    fn bytes_try_from_bytes_runs_the_callback() {
        let zero = [
            0,
            0,
        ];
        assert!(Pair::try_from_bytes(zero).is_err(), "{zero:?}");
    }
}
