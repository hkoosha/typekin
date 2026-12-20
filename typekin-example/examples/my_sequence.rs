#[typekin::tree(
    with = human_readable,
    Direction {
        type Rev = In <-> Out,
    },
)]
trait MakerSeal {}

/// `point - point` is generated and gives an offset; `point + offset` has
/// another output, so it is written by hand below.
#[typekin::integral(
    with = human_readable,
    konst = none,
    overlay = [circular, point],
    produce = Self::into_offset(_) -> SeqOffset<D>,
)]
struct SeqPoint<D: Direction>(u32);

#[typekin::delta(konst = none, with = human_readable)]
struct SeqOffset<D: Direction>(i32);

#[typekin::wrapping(konst = none, with = human_readable)]
struct WrappingCounter(u32);

#[typekin::wrapping(
    with = human_readable,
    konst = none,
    domain = 1..,
)]
struct NonZeroSerial(u32);

impl<D: Direction> SeqPoint<D> {
    /// The raw wrapped difference of two points, as an offset.
    fn into_offset(difference: u32) -> SeqOffset<D> {
        return SeqOffset::make(difference as i32);
    }
}

impl<D: Direction> core::ops::Add<SeqOffset<D>> for SeqPoint<D> {
    type Output = Self;

    fn add(
        self,
        offset: SeqOffset<D>,
    ) -> Self {
        return Self::make(self.raw().wrapping_add(offset.raw() as u32));
    }
}

impl<D: Direction> core::ops::AddAssign<SeqOffset<D>> for SeqPoint<D> {
    fn add_assign(
        &mut self,
        offset: SeqOffset<D>,
    ) {
        *self = *self + offset;
    }
}

/// The acknowledgment of `seq` travels the other way.
fn acknowledge<D: Direction>(seq: SeqPoint<D>) -> SeqPoint<D::Rev> {
    return SeqPoint::make(seq.raw());
}

fn directional_sequence<D: Direction>() {
    let maximum = SeqPoint::<D>::make(u32::MAX);
    let zero = SeqPoint::<D>::make(0);
    let offset = zero - maximum;

    assert_eq!(offset.raw(), 1);
    assert!(maximum.precedes(zero));
    assert!(!zero.precedes(SeqPoint::make(1 << 31)));

    let mut wrapped = maximum;
    wrapped += SeqOffset::<D>::make(1);
    assert_eq!(wrapped.raw(), 0);

    let offset = SeqOffset::<D>::make(i32::MAX) + SeqOffset::<D>::make(1);
    assert_eq!(offset.raw(), i32::MIN);

    let echoed: SeqPoint<D> = acknowledge(acknowledge(wrapped));
    assert_eq!(echoed, wrapped);
}

fn main() {
    directional_sequence::<In>();
    directional_sequence::<Out>();

    let maximum = WrappingCounter::make(u32::MAX);
    let wrapped = maximum + WrappingCounter::make(1);
    assert_eq!(wrapped.raw(), 0);
    assert!(WrappingCounter::make(1) < WrappingCounter::make(2));

    let serial = NonZeroSerial::try_make(7).unwrap();
    assert_eq!(serial.raw(), 7);
    assert_eq!(NonZeroSerial::try_make(0), Err(0));
}
