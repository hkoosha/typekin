use crate::*;

#[typekin::friend(
    relation = DocumentParts,
    mapped = [
        document_parts(Self),
        DocumentInspector for reader_parts(Reader),
        DocumentInspector for writer_parts(Writer),
    ],
)]
pub struct Document {
    id: u32,
    access: u8,
}

impl Document {
    pub fn of_parts(parts: DocumentParts) -> Self {
        return Self {
            id: parts.id,
            access: parts.access,
        };
    }
}

pub(crate) fn make_document(
    id: u32,
    access: u8,
) -> Document {
    return Document { id, access };
}

pub(crate) fn document_id(document: &Document) -> u32 {
    return document.id;
}

pub(crate) fn document_access(document: &Document) -> u8 {
    return document.access;
}

#[typekin::friend(
    relation = DirectParts,
    scope = pub direct_friendship,
    mapped = [],
)]
pub struct Direct;

impl Direct {
    pub fn of_parts(_: DirectParts) -> Self {
        return Self;
    }
}

#[derive(Copy, Clone)]
pub struct DirectParts;

#[derive(Copy, Clone)]
pub struct DocumentParts {
    pub(crate) id: u32,
    pub(crate) access: u8,
}

pub fn document_parts(document: Document) -> DocumentParts {
    return DocumentParts {
        id: document.id,
        access: document.access,
    };
}

pub struct Reader {
    pub(crate) id: u32,
}

pub struct Writer {
    pub(crate) id: u32,
}

pub fn reader_parts(reader: Reader) -> DocumentParts {
    return DocumentParts {
        id: reader.id,
        access: 0b001,
    };
}

pub fn writer_parts(writer: Writer) -> DocumentParts {
    return DocumentParts {
        id: writer.id,
        access: 0b010,
    };
}

// ==============================================================================

pub(crate) mod qualified_sources {
    pub(crate) struct Source(pub(crate) u8);
}

pub(crate) fn qualified_raw(source: qualified_sources::Source) -> u8 {
    return source.0 + 1;
}

/// One source declared twice with one conversion: a single friend with
/// both capabilities.
#[typekin::friend(
    relation = ::core::primitive::u8,
    mapped = [
        Make for qualified_raw(qualified_sources::Source),
        Bit for qualified_raw(qualified_sources::Source),
    ],
    scope = qualified_friend_protocol,
)]
pub struct QualifiedTarget(u8);

impl QualifiedTarget {
    fn of_parts(value: u8) -> Self {
        return Self(value);
    }
}

pub(crate) fn qualified_friend_bit(source: qualified_sources::Source) -> u8 {
    return qualified_friend_protocol::Bit::to_u8(source);
}

pub(crate) fn qualified_value(target: &QualifiedTarget) -> u8 {
    return target.0;
}

// ==============================================================================

#[typekin::friend(
    relation = ScopedDocumentParts,
    scope = pub scoped_document_protocol,
    mapped = scoped_document_parts(Self),
)]
pub struct ScopedDocument;

pub struct ScopedDocumentParts;

impl ScopedDocument {
    pub fn of_parts(_: ScopedDocumentParts) -> Self {
        return Self;
    }
}

pub fn scoped_document_parts(_: ScopedDocument) -> ScopedDocumentParts {
    return ScopedDocumentParts;
}

// ==============================================================================

#[typekin::friend(relation = ConstDocumentParts)]
pub struct ConstDocument;

pub struct ConstDocumentParts;

impl ConstDocument {
    pub fn of_parts(_: ConstDocumentParts) -> Self {
        return Self;
    }
}

// ==============================================================================

pub mod inspector_conversions {
    pub fn inspector_text(source: super::InspectorSource) -> String {
        let super::InspectorSource {
            text,
            lifetime: _lifetime,
        } = source;
        text
    }
}

#[typekin::friend(
    relation = String,
    scope = pub inspector_protocol,
    mapped = Inspect for inspector_conversions::inspector_text(InspectorSource),
)]
pub struct Inspectable;

#[allow(dead_code)]
impl Inspectable {
    fn of_parts(_: String) -> Self {
        return Self;
    }
}

const _: () = {
    // Do not remove this unless you are adding a direct usage of this
    // struct somewhere, else rust will warn about unused struct.
    let _ = Inspectable;
};

pub struct InspectorSource {
    pub(crate) text: String,
    pub(crate) lifetime: SourceLifetime,
}

pub struct SourceLifetime(pub(crate) std::rc::Rc<std::cell::Cell<usize>>);

impl Drop for SourceLifetime {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

#[allow(private_bounds)]
pub(crate) fn inspect<T>(source: T) -> String
where
    T: inspector_protocol::Inspect,
{
    inspector_protocol::Inspect::to_string(source)
}

// ==============================================================================

#[typekin::friend(
        relation = SelfScopedParts,
        seal = SelfScopedSeal,
        scope = self,
        mapped = [],
)]
pub struct SelfScoped;

pub struct SelfScopedParts;

impl SelfScoped {
    pub fn of_parts(_: SelfScopedParts) -> Self {
        return Self;
    }
}

#[allow(private_bounds)]
pub(crate) fn requires_self_scoped_seal<T: SelfScopedSeal>(_: T) {}

// ==============================================================================

pub mod rooted_sources {
    pub struct Source(pub u8);

    pub fn convert(source: Source) -> u8 {
        return source.0 * 3;
    }
}

#[typekin::friend(
    relation = u8,
    scope = rooted_friend_protocol,
    mapped = Inspect for crate::fx_friendship::rooted_sources::convert(
        crate::fx_friendship::rooted_sources::Source,
    ),
)]
pub struct RootedTarget(u8);

impl RootedTarget {
    fn of_parts(value: u8) -> Self {
        return Self(value);
    }
}

pub(crate) fn rooted_friend_inspect(source: rooted_sources::Source) -> u8 {
    return rooted_friend_protocol::Inspect::to_u8(source);
}

pub(crate) fn rooted_value(target: &RootedTarget) -> u8 {
    return target.0;
}

// ==============================================================================

pub type Reading = u16;

pub struct Sensor(pub(crate) u16);

pub(crate) fn sensor_reading(sensor: Sensor) -> u16 {
    return sensor.0;
}

#[typekin::friend(
    relation = Reading,
    value = u16,
    method = into_value,
    scope = sensor_protocol,
    mapped = Inspect for sensor_reading(Sensor),
)]
pub struct Gauge(u16);

impl Gauge {
    fn of_parts(reading: u16) -> Self {
        return Self(reading);
    }
}

pub(crate) fn sensor_into_value() -> fn(Sensor) -> u16 {
    return <Sensor as sensor_protocol::Inspect>::into_value;
}

pub(crate) fn gauge_value(gauge: &Gauge) -> u16 {
    return gauge.0;
}

// ==============================================================================

pub(crate) struct Outer(pub(crate) u8);

pub(crate) fn outer_value(outer: Outer) -> u8 {
    return outer.0 + 1;
}

/// `scope = name` emits the protocol one module below the item: paths
/// written in the item's module still resolve from there.
pub(crate) mod anchored {
    pub(crate) struct Inner(pub(crate) u8);

    pub(crate) fn inner_value(inner: Inner) -> u8 {
        return inner.0 + 2;
    }

    #[typekin::friend(
        relation = u8,
        mapped = [
            Make for super::outer_value(super::Outer),
            Make for self::inner_value(self::Inner),
        ],
        scope = anchored_protocol,
    )]
    pub(crate) struct Anchored(u8);

    impl Anchored {
        fn of_parts(value: u8) -> Self {
            return Self(value);
        }
    }

    pub(crate) fn anchored_value(anchored: &Anchored) -> u8 {
        return anchored.0;
    }
}

/// A private item's `of` stays callable from the item's module.
#[typekin::friend(
    relation = u8,
    mapped = Make for outer_value(Outer),
    scope = private_protocol,
)]
struct PrivateScoped(u8);

impl PrivateScoped {
    fn of_parts(value: u8) -> Self {
        return Self(value);
    }
}

pub(crate) fn private_scoped_value(outer: Outer) -> u8 {
    return PrivateScoped::of(outer).0;
}

pub(crate) struct Switch(pub(crate) bool);

pub(crate) fn switch_state(switch: Switch) -> bool {
    return switch.0;
}

/// A relation that is a primitive but no number.
#[typekin::friend(
    relation = bool,
    mapped = Make for switch_state(Switch),
    scope = light_protocol,
)]
pub(crate) struct Light(bool);

impl Light {
    fn of_parts(on: bool) -> Self {
        return Self(on);
    }
}

pub(crate) fn light_on(light: &Light) -> bool {
    return light.0;
}

pub(crate) struct Slot(pub(crate) Option<u8>);

pub(crate) fn slot_content(slot: Slot) -> Option<u8> {
    return slot.0;
}

/// A relation from the prelude, with a generic argument.
#[typekin::friend(
    relation = Option<u8>,
    mapped = Make for slot_content(Slot),
    scope = drawer_protocol,
)]
pub(crate) struct Drawer(Option<u8>);

impl Drawer {
    fn of_parts(content: Option<u8>) -> Self {
        return Self(content);
    }
}

pub(crate) fn drawer_content(drawer: &Drawer) -> Option<u8> {
    return drawer.0;
}

pub(crate) type Celsius = i16;

pub(crate) struct Thermometer(pub(crate) i16);

pub(crate) fn thermometer_reading(thermometer: Thermometer) -> i16 {
    return thermometer.0;
}

/// A `value` type declared in the item's module.
#[typekin::friend(
    relation = i16,
    value = Celsius,
    mapped = Make for thermometer_reading(Thermometer),
    scope = climate_protocol,
)]
pub(crate) struct Climate(i16);

impl Climate {
    fn of_parts(celsius: Celsius) -> Self {
        return Self(celsius);
    }
}

pub(crate) fn climate_celsius(climate: &Climate) -> Celsius {
    return climate.0;
}

/// A raw reading, converted into its byte.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Probe(pub(crate) u8);

pub(crate) const fn probe_raw(probe: Probe) -> u8 {
    return probe.0;
}

/// `of` and `try_of` side by side without `checked`.
#[typekin::integral(domain = 1..=10, mapped = Make for probe_raw(Probe))]
pub(crate) struct Level(u8);

/// `try_of` reporting `error = Name`.
#[typekin::integral(
    domain = 1..=10,
    error = GradeError,
    mapped = Make for probe_raw(Probe),
)]
pub(crate) struct Grade(u8);

/// Any byte: a source `Percent` validates.
#[typekin::integral]
pub(crate) struct SampleValue(u8);

/// A typed friend without `checked`.
#[typekin::integral(domain = 0..=100, friend = Make for SampleValue)]
pub(crate) struct Percent(u8);

/// A float whose primitive friend converts with `as`.
#[typekin::ieee_float(domain = 0.0..=1.0, friend = Make for f32)]
pub(crate) struct Ratio(f64);

pub(crate) struct Tick(pub(crate) u16);

pub(crate) fn tick_count(tick: Tick) -> u16 {
    return tick.0;
}

/// A `value` other than the relation: the relation converts with `Into`.
#[typekin::friend(
    relation = u8,
    value = u16,
    mapped = Make for tick_count(Tick),
    scope = widened_protocol,
)]
pub(crate) struct Widened(u16);

impl Widened {
    fn of_parts(count: u16) -> Self {
        return Self(count);
    }
}

pub(crate) fn widened_count(widened: &Widened) -> u16 {
    return widened.0;
}

/// Two `scope = self` protocols in one module: the default trait names
/// carry the item's name.
pub(crate) mod beside {
    pub(crate) struct Knob(pub(crate) u8);

    pub(crate) fn knob_level(knob: Knob) -> u8 {
        return knob.0;
    }

    #[typekin::friend(
        relation = u8,
        mapped = Make for knob_level(Knob),
        scope = self,
    )]
    pub(crate) struct Volume(u8);

    impl Volume {
        fn of_parts(level: u8) -> Self {
            return Self(level);
        }
    }

    #[typekin::friend(
        relation = u8,
        mapped = Make for knob_level(Knob),
        scope = self,
    )]
    pub(crate) struct Balance(u8);

    impl Balance {
        fn of_parts(level: u8) -> Self {
            return Self(level);
        }
    }

    pub(crate) fn volume_level(volume: &Volume) -> u8 {
        return volume.0;
    }

    pub(crate) fn balance_level(balance: &Balance) -> u8 {
        return balance.0;
    }

    /// Converts through `Volume`'s protocol, by its traits' names.
    #[allow(private_bounds)]
    pub(crate) fn volume_convert<T: VolumeMake + VolumeSeal>(it: T) -> u8 {
        return VolumeMake::to_u8(it);
    }

    /// Converts through `Balance`'s protocol, by its traits' names.
    #[allow(private_bounds)]
    pub(crate) fn balance_convert<T: BalanceMake + BalanceSeal>(it: T) -> u8 {
        return BalanceMake::to_u8(it);
    }
}

pub(crate) const fn double(raw: u8) -> u16 {
    return raw as u16 * 2;
}

/// A primitive friend with a written conversion: `Make` and `Rel` call it
/// rather than casting.
#[typekin::integral(domain = ..=1000, mapped = Make + Rel for double(u8))]
pub(crate) struct Doubled(u16);

/// A `Make` friend wider than the raw type: its value is range-tested
/// before the cast, so `0x1_0000_0007` is never stored as 7.
#[typekin::integral(domain = ..=10, friend = Make for u64)]
pub(crate) struct Narrow(u8);

/// Unlike the automatic friendship, an explicitly declared `usize` may
/// construct this type even when it is wider than `u32`.
#[typekin::integral(friend = Make for usize)]
pub(crate) struct Word(u32);

/// A narrowing override beside a facet default under `checked`.
#[typekin::integral(
    domain = 1..=10,
    overlay = checked,
    friend = [Make for i16, Make for u8],
)]
pub(crate) struct CheckedNarrow(u8);

/// A narrowing friend beside a `mapped` one, which keeps the plain raw value as
/// its error.
#[typekin::integral(
    domain = 1..=10,
    friend = Make for i16,
    mapped = Make for probe_raw(Probe),
)]
pub(crate) struct MixedNarrow(u8);

/// A narrowing friend with `error = Name`.
#[typekin::integral(
    domain = 1..=10,
    error = NamedNarrowError,
    friend = Make for i16,
)]
pub(crate) struct NamedNarrow(u8);

/// `error = Name` without validation: only a value that does not fit is
/// rejected.
#[typekin::integral(
    overlay = checked,
    error = CheckedCountError,
    friend = Make for u64,
)]
pub(crate) struct CheckedCount(u8);

/// A source wider than the raw type of `FromWide`.
#[typekin::integral]
pub(crate) struct WideSample(u16);

/// A narrowing friend that is a typekin type.
#[typekin::integral(domain = ..=10, friend = Make for WideSample)]
pub(crate) struct FromWide(u8);

/// A narrowing friend in constants.
#[typekin::integral(
    domain = 1..=10,
    friend = Make for i16,
)]
pub(crate) struct ConstNarrow(u8);

/// A source whose conversion returns more than its targets hold.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Elapsed(pub(crate) u64);

pub(crate) const fn elapsed_minutes(elapsed: Elapsed) -> u64 {
    return elapsed.0;
}

/// A `mapped` function that declares a wider integer.
#[typekin::integral(
    domain = ..=1000,
    mapped = Make for elapsed_minutes(Elapsed) -> u64,
)]
pub(crate) struct Minutes(u16);

/// The same under `checked`, which has no `of`.
#[typekin::integral(
    domain = ..=1000,
    overlay = checked,
    mapped = Make for elapsed_minutes(Elapsed) -> u64,
)]
pub(crate) struct CheckedMinutes(u16);

/// The same without validation.
#[typekin::integral(mapped = Make for elapsed_minutes(Elapsed) -> u64)]
pub(crate) struct AnyMinutes(u16);

#[derive(Clone, Copy, Debug)]
pub(crate) struct Offset(pub(crate) i64);

pub(crate) const fn offset_value(offset: Offset) -> i64 {
    return offset.0;
}

/// A signed return for an unsigned type, with `error = Name`.
#[typekin::integral(
    domain = 1..=10,
    error = PositionError,
    mapped = Make for offset_value(Offset) -> i64,
)]
pub(crate) struct Position(u8);

#[derive(Clone, Copy, Debug)]
pub(crate) struct Step(pub(crate) u8);

pub(crate) const fn step_size(step: Step) -> u8 {
    return step.0;
}

/// A return that always fits, so that operators take it too.
#[typekin::integral(mapped = Math for step_size(Step) -> u8)]
pub(crate) struct Total(u16);
