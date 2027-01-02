/// What a `Rescale` friend scales from.
#[cfg(test)]
mod hull {
    use crate::v1::IntPiece;
    use crate::v1::internal::hot::Scale;
    use crate::v1::internal::rescale::{
        Hull,
        hull,
    };

    #[test]
    fn interval_form_has_a_hull() {
        let hull = hull(&[IntPiece::new(-5, 7)]);

        assert!(matches!(
            hull,
            Hull::Interval(Scale { least, span: 12 })
                if least == (-5i128) as u128
        ));
    }

    #[test]
    fn interleaved_residues_form_one_interval() {
        let pieces = [
            IntPiece::new(0, 10).with_step(2),
            IntPiece::new(1, 9).with_step(2),
        ];
        let hull = hull(&pieces);

        assert!(matches!(hull, Hull::Interval(Scale { least: 0, span: 10 })));
    }

    #[test]
    fn missing_residue_leaves_holes() {
        let hull = hull(&[IntPiece::new(0, 10).with_step(2)]);

        assert!(matches!(hull, Hull::Holes));
    }

    #[test]
    fn single_member_is_a_point() {
        let hull = hull(&[IntPiece::new(7, 7)]);

        assert!(matches!(hull, Hull::Point));
    }

    #[test]
    fn full_u128_is_one_interval() {
        let hull = hull(&[IntPiece::gte0(0, u128::MAX)]);

        assert!(matches!(
            hull,
            Hull::Interval(Scale {
                least: 0,
                span: u128::MAX
            })
        ));
    }
}
