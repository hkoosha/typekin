//! Where a panic in generated code is reported: at the consumer's call,
//! not inside the generated function.

use typekin::prelude::*;

use crate::fx_panic_location::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_operator_result_reports_the_caller() {
        let lhs = Percent::try_make(60).unwrap();
        let rhs = Percent::try_make(50).unwrap();

        let expected = (file!().to_owned(), line!() + 1);
        let location = panic_location(|| lhs + rhs);

        assert_eq!(location, expected, "{lhs:?} + {rhs:?}");
    }

    #[test]
    fn invalid_forward_result_reports_the_caller() {
        let lhs = Percent::try_make(60).unwrap();
        let rhs = Percent::try_make(50).unwrap();

        let expected = (file!().to_owned(), line!() + 1);
        let location = panic_location(|| lhs.saturating_add(rhs));

        assert_eq!(location, expected, "{lhs:?}.saturating_add({rhs:?})");
    }

    #[test]
    fn panicking_primitive_function_reports_the_caller() {
        let zero = Count::make(0);

        let expected = (file!().to_owned(), line!() + 1);
        let location = panic_location(|| zero.ilog2());

        assert_eq!(location, expected, "{zero:?}.ilog2()");
    }

    #[test]
    fn overflow_check_in_an_operator_reports_the_caller() {
        let lhs = Count::make(250);
        let rhs = Count::make(10);

        let expected = (file!().to_owned(), line!() + 1);
        let location = panic_location(|| lhs + rhs);

        assert_eq!(location, expected, "{lhs:?} + {rhs:?}");
    }

    #[test]
    fn invalid_friend_value_reports_the_caller() {
        let invalid = 200u16;

        let expected = (file!().to_owned(), line!() + 1);
        let location = panic_location(|| Percent::of(invalid));

        assert_eq!(location, expected, "Percent::of({invalid})");
    }
}

#[cfg(test)]
mod text_mutations {
    use super::*;

    #[test]
    fn try_insert_inside_a_character_reports_the_caller() {
        let index = 1;

        let expected = (file!().to_owned(), line!() + 1);
        let insert = || accented_word().try_insert(index, 'x');
        let location = panic_location(insert);

        assert_eq!(location, expected, "try_insert({index}, 'x')");
    }

    #[test]
    fn try_insert_str_inside_a_character_reports_the_caller() {
        let index = 1;

        let expected = (file!().to_owned(), line!() + 1);
        let insert = || accented_word().try_insert_str(index, "x");
        let location = panic_location(insert);

        assert_eq!(location, expected, "try_insert_str({index}, \"x\")");
    }

    #[test]
    fn try_replace_range_inside_a_character_reports_the_caller() {
        let range = 1..2;

        let expected = (file!().to_owned(), line!() + 1);
        let replace = || accented_word().try_replace_range(range.clone(), "x");
        let location = panic_location(replace);

        assert_eq!(location, expected, "try_replace_range({range:?}, \"x\")");
    }

    #[test]
    fn try_truncate_inside_a_character_reports_the_caller() {
        let length = 1;

        let expected = (file!().to_owned(), line!() + 1);
        let truncate = || accented_word().try_truncate(length);
        let location = panic_location(truncate);

        assert_eq!(location, expected, "try_truncate({length})");
    }
}

#[cfg(test)]
mod capture {
    use std::cell::Cell;

    use super::*;

    #[test]
    fn operation_runs_exactly_once() {
        let calls = Cell::new(0);
        let lhs = Count::make(250);
        let rhs = Count::make(10);

        let _ = panic_location(|| {
            calls.set(calls.get() + 1);
            lhs + rhs
        });

        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn panic_of_another_thread_is_not_captured() {
        let lhs = Count::make(250);
        let rhs = Count::make(10);
        let before = delegated_panics();

        let expected = (file!().to_owned(), line!() + 8);
        let location = panic_location(|| {
            let other = std::thread::spawn(|| {
                std::panic::catch_unwind(|| panic!("other thread"))
            })
            .join()
            .unwrap();
            assert!(other.is_err());
            lhs + rhs
        });

        assert_eq!(location, expected);
        assert!(
            delegated_panics() > before,
            "the other panic was not delegated"
        );
    }
}
