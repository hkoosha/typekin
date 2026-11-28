/// A position: differences are plain `f32`, and positions cannot be added.
#[typekin::point(
    konst = none,
    produce = Self::into_offset(_) -> f32,
)]
pub struct Position(f32);

impl Position {
    /// The raw difference of two positions, which need not be a position.
    fn into_offset(difference: f32) -> f32 {
        return difference;
    }
}

fn main() {
    let start = Position::make(1.5);
    let end = Position::make(4.0);

    let offset: f32 = end - start;
    assert_eq!(offset, 2.5);
    assert!(start < end);

    println!("{offset}");
}
