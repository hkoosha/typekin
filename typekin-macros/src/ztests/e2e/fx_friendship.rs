use crate::*;

#[typekin::friends(
    relation = DocumentParts,
    friend = [
        document_parts(Self) -> [],
        reader_parts(Reader) -> [DocumentInspector],
        writer_parts(Writer) -> [DocumentInspector],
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

#[typekin::friends(
    relation = (u32, u8),
    scope = pub declared_document_protocol,
    extra_caps = [DocumentDeclared],
)]
pub struct DocumentProtocol;

#[allow(dead_code)]
impl DocumentProtocol {
    pub fn of_parts(_: (u32, u8)) -> Self {
        return Self;
    }
}

#[typekin::friends(
    relation = DirectParts,
    scope = pub direct_friendship,
    friend = [],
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

impl declared_document_protocol::Seal for Reader {}

impl declared_document_protocol::DocumentDeclared for Reader {
    fn convert(self) -> (u32, u8) {
        let parts = reader_parts(self);
        (parts.id, parts.access)
    }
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
#[typekin::friends(
    relation = ::core::primitive::u8,
    friend = [
        qualified_raw(qualified_sources::Source) -> Make,
        qualified_raw(qualified_sources::Source) -> Bit,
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

#[typekin::friends(
    relation = ScopedDocumentParts,
    scope = pub scoped_document_protocol,
    friend = scoped_document_parts(Self) -> [],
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

#[typekin::friends(relation = ConstDocumentParts)]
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

#[typekin::friends(
    relation = String,
    scope = pub inspector_protocol,
    extra_caps = [ReservedScalar, ReservedFirst, ReservedSecond],
    friend = [
        inspector_conversions::inspector_text(InspectorSource) -> Inspect,
    ],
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

impl inspector_protocol::ReservedScalar for InspectorSource {
    fn to_string(self) -> String {
        return inspector_conversions::inspector_text(self);
    }
}

impl inspector_protocol::ReservedFirst for InspectorSource {
    fn to_string(self) -> String {
        return inspector_conversions::inspector_text(self);
    }
}

impl inspector_protocol::ReservedSecond for InspectorSource {
    fn to_string(self) -> String {
        return inspector_conversions::inspector_text(self);
    }
}

#[allow(private_bounds)]
pub(crate) fn inspect<T>(source: T) -> String
where
    T: inspector_protocol::Inspect
        + inspector_protocol::ReservedScalar
        + inspector_protocol::ReservedFirst
        + inspector_protocol::ReservedSecond,
{
    inspector_protocol::Inspect::to_string(source)
}

#[allow(private_bounds)]
pub(crate) fn construct_declared<T>(source: T) -> Document
where
    T: declared_document_protocol::DocumentDeclared,
{
    let (id, access) =
        declared_document_protocol::DocumentDeclared::convert(source);
    Document::of(DocumentParts { id, access })
}

// ==============================================================================

#[typekin::friends(
        relation = SelfScopedParts,
        seal = SelfScopedSeal,
        scope = self,
        friend = [],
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

#[typekin::friends(
    relation = u8,
    scope = rooted_friend_protocol,
    friend = crate::fx_friendship::rooted_sources::convert(
        crate::fx_friendship::rooted_sources::Source
    ) -> Inspect,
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

#[typekin::friends(
    relation = Reading,
    value = u16,
    conversion = into_value,
    scope = sensor_protocol,
    friend = sensor_reading(Sensor) -> Inspect,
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

    #[typekin::friends(
        relation = u8,
        friend = [
            super::outer_value(super::Outer) -> Make,
            self::inner_value(self::Inner) -> Make,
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
#[typekin::friends(
    relation = u8,
    friend = outer_value(Outer) -> Make,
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
#[typekin::friends(
    relation = bool,
    friend = switch_state(Switch) -> Make,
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
#[typekin::friends(
    relation = Option<u8>,
    friend = slot_content(Slot) -> Make,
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
#[typekin::friends(
    relation = i16,
    value = Celsius,
    friend = thermometer_reading(Thermometer) -> Make,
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
#[typekin::integral(domain = 1..=10, friend = probe_raw(Probe) -> Make)]
pub(crate) struct Level(u8);

/// `try_of` reporting `error = Name`.
#[typekin::integral(
    domain = 1..=10,
    error = GradeError,
    friend = probe_raw(Probe) -> Make,
)]
pub(crate) struct Grade(u8);

/// Any byte: a `typekin` friend source whose domain implies nothing.
#[typekin::integral]
pub(crate) struct SampleValue(u8);

/// A `typekin` friend without `checked`.
#[typekin::integral(domain = 0..=100, friend = typekin _(SampleValue) -> Make)]
pub(crate) struct Percent(u8);

/// A float whose primitive friend converts with `as`.
#[typekin::float(domain = 0.0..=1.0, friend = _(f32) -> Make)]
pub(crate) struct Ratio(f64);

pub(crate) struct Tick(pub(crate) u16);

pub(crate) fn tick_count(tick: Tick) -> u16 {
    return tick.0;
}

/// A `value` other than the relation: the relation converts with `Into`.
#[typekin::friends(
    relation = u8,
    value = u16,
    friend = tick_count(Tick) -> Make,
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

    #[typekin::friends(
        relation = u8,
        friend = knob_level(Knob) -> Make,
        scope = self,
    )]
    pub(crate) struct Volume(u8);

    impl Volume {
        fn of_parts(level: u8) -> Self {
            return Self(level);
        }
    }

    #[typekin::friends(
        relation = u8,
        friend = knob_level(Knob) -> Make,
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
#[typekin::integral(domain = ..=1000, friend = double(u8) -> [Make, Rel])]
pub(crate) struct Doubled(u16);

/// A `Make` friend wider than the raw type: its value is range-tested
/// before the cast, so `0x1_0000_0007` is never stored as 7.
#[typekin::integral(domain = ..=10, friend = _(u64) -> Make)]
pub(crate) struct Narrow(u8);
