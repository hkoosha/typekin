use std::alloc::GlobalAlloc;
use std::cell::Cell;
use std::rc::Rc;

use typekin::prelude::*;

use crate::*;

//noinspection SpellCheckingInspection
pub(crate) const MY_WORD: &str = "safeé";

pub(crate) const fn valid_owned_text(value: &str) -> bool {
    if value == "panic" {
        panic!("validator panic");
    }
    return value == "safe" || value == MY_WORD;
}

#[typekin::text(domain = self::valid_owned_text(_))]
pub(crate) struct OwnedText(String);

pub(crate) fn tracked_text(value: &str) -> (OwnedText, AllocationWatch) {
    let mut backing = String::with_capacity(64);
    backing.push_str(value);
    let text = OwnedText::try_make(backing).unwrap();
    assert!(text.capacity() >= 64);
    let watch = AllocationWatch::watch(text.as_str().as_ptr());
    return (text, watch);
}

/// What happened to a buffer given to an operation that fails.
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct Release {
    pub(crate) failed: bool,
    pub(crate) deallocations: usize,
    pub(crate) reallocations: usize,
}

/// The operation fails and frees the buffer, which it never grew.
pub(crate) const RELEASED: Release = Release {
    failed: true,
    deallocations: 1,
    reallocations: 0,
};

/// Builds from an owned `value`; `construct` returns whether it failed.
pub(crate) fn release_by(
    value: &str,
    construct: impl FnOnce(String) -> bool,
) -> Release {
    let mut raw = String::with_capacity(64);
    raw.push_str(value);
    let watch = AllocationWatch::watch(raw.as_ptr());
    let failed = construct(raw);
    return Release {
        failed,
        deallocations: watch.deallocations(),
        reallocations: watch.reallocations(),
    };
}

/// Mutates the valid text `safe`, which `mutate` makes invalid.
pub(crate) fn release_by_rejection(
    mutate: impl FnOnce(OwnedText) -> Result<OwnedText, ()>
) -> Release {
    let (text, watch) = tracked_text("safe");
    let failed = mutate(text).is_err();
    return Release {
        failed,
        deallocations: watch.deallocations(),
        reallocations: watch.reallocations(),
    };
}

/// Mutates `MY_WORD` at an index where `String` panics.
pub(crate) fn release_by_panic(
    mutate: impl FnOnce(OwnedText) + std::panic::UnwindSafe
) -> Release {
    let (text, watch) = tracked_text(MY_WORD);
    let failed = std::panic::catch_unwind(move || mutate(text)).is_err();
    return Release {
        failed,
        deallocations: watch.deallocations(),
        reallocations: watch.reallocations(),
    };
}

pub(crate) struct EmptySetSource(pub(crate) String);

pub(crate) const fn empty_set_text(source: EmptySetSource) -> String {
    source.0
}

#[typekin::text(
    domain = {},
    mapped = Make for empty_set_text(EmptySetSource),
)]
pub(crate) struct EmptySetText(String);

pub(crate) struct DropProbe(pub(crate) Rc<Cell<usize>>);

impl DropProbe {
    pub(crate) fn assert_live(&self) {
        assert_eq!(self.0.get(), 0);
    }
}

impl Drop for DropProbe {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

// =============================================================================

pub(crate) const fn is_slug(value: &str) -> bool {
    return !value.is_empty()
        && crate::every_byte(value, const |byte| {
            byte.is_ascii_lowercase() || byte == b'-'
        });
}

pub(crate) const fn is_not_reserved(value: &str) -> bool {
    return value != "reserved";
}

pub(crate) struct SlugSource(pub(crate) String);

impl SlugSource {
    pub(crate) const fn into_string(self) -> String {
        return self.0;
    }
}

#[typekin::text(
    domain = {"draft", "published"},
    mapped = Make for SlugSource::into_string(SlugSource),
)]
pub(crate) struct Slug(String);

#[typekin::text]
pub(crate) struct FullyGeneratedText(String);

#[typekin::text(without = clone)]
#[derive(Clone)]
pub(crate) struct ManuallyDerivedText(String);

#[typekin::text(
    mapped = Make for SlugSource::into_string(SlugSource),
    domain = self::is_slug(_),
)]
pub(crate) struct CallbackText(String);

#[typekin::text(domain = self::is_slug(_) & self::is_not_reserved(_))]
pub(crate) struct CallbackChainText(String);

#[typekin::text(domain = {"", "é"})]
pub(crate) struct LiteralText(String);

#[typekin::text]
pub(crate) struct DisplayText(String);

/// `#[derive(Default)]` below the attribute: typekin generates it.
#[typekin::text]
#[derive(Default)]
pub(crate) struct DefaultText(String);

pub(crate) const DEFAULT_TEXT: DefaultText = DefaultText::EMPTY;

/// A domain that admits `""`.
#[typekin::text(domain = {"", "draft"})]
#[derive(Default)]
pub(crate) struct DefaultDraft(String);

/// The full path is taken too.
#[typekin::text]
#[derive(::core::default::Default)]
pub(crate) struct DefaultByPath(String);

/// The other derives stay.
#[typekin::text(without = debug)]
#[derive(Default, Debug)]
pub(crate) struct DefaultWithDebug(String);

pub(crate) const fn is_short(value: &str) -> bool {
    return value.len() < 4;
}

/// A callback admitting `""`: `Default` validates it at runtime.
#[typekin::text(domain = self::is_short(_), with = default_or_panic)]
pub(crate) struct DefaultOrPanicShort(String);

/// A callback rejecting `""`: `Default` panics.
#[typekin::text(domain = self::is_slug(_), with = default_or_panic)]
pub(crate) struct DefaultOrPanicSlug(String);

/// With the feature `nightly`, a `const impl Default`.
#[typekin::text(without = external)]
#[derive(Default)]
pub(crate) struct NightlyDefaultText(String);

#[cfg(feature = "nightly")]
pub(crate) const NIGHTLY_DEFAULT_TEXT: NightlyDefaultText =
    NightlyDefaultText::default();

/// With the feature `nightly`, the callback of `default_or_panic` runs in a
/// constant.
#[typekin::text(
    without = external,
    domain = self::is_short(_),
    with = default_or_panic,
)]
pub(crate) struct ConstDefaultOrPanicShort(String);

#[cfg(feature = "nightly")]
pub(crate) const CONST_DEFAULT_SHORT: ConstDefaultOrPanicShort =
    ConstDefaultOrPanicShort::default();

#[typekin::text(without = display)]
pub(crate) struct NoDisplayText(String);

impl core::fmt::Display for NoDisplayText {
    fn fmt(
        &self,
        formatter: &mut core::fmt::Formatter<'_>,
    ) -> core::fmt::Result {
        return formatter.write_str(self.as_str());
    }
}

thread_local! {
    static MUTATION_CALLS: Cell<usize> = const { Cell::new(0) };
}

pub(crate) fn reset() {
    MUTATION_CALLS.set(0);
}
pub(crate) fn inc() {
    MUTATION_CALLS.set(MUTATION_CALLS.get() + 1);
}
pub(crate) fn require(it: usize) {
    MUTATION_CALLS.with(|v| assert_eq!(v.get(), it));
}

pub(crate) fn validate_mutation(value: &str) -> bool {
    inc();
    return !value.is_empty() && value != "b" && !value.contains('!');
}

#[typekin::text(konst = false, domain = self::validate_mutation(_))]
pub(crate) struct CheckedMutationText(String);

pub(crate) fn validate_empty_mutation(value: &str) -> bool {
    inc();
    return value.is_empty();
}

#[typekin::text(konst = false, domain = self::validate_empty_mutation(_))]
pub(crate) struct CheckedEmptyText(String);

/// What `mutate` makes of `initial`, or `None` where validation rejects it.
/// Validation runs exactly once.
pub(crate) fn validated_once(
    initial: &str,
    mutate: impl FnOnce(CheckedMutationText) -> Result<CheckedMutationText, ()>,
) -> Option<String> {
    let text = CheckedMutationText::try_from_str(initial).unwrap();
    reset();
    let result = mutate(text);
    require(1);
    return result.ok().map(CheckedMutationText::into_inner);
}

/// Whether `mutate` panics on `initial` before it validates.
pub(crate) fn panics_unvalidated(
    initial: &str,
    mutate: impl FnOnce(CheckedMutationText) + std::panic::UnwindSafe,
) -> bool {
    let text = CheckedMutationText::try_from_str(initial).unwrap();
    reset();
    let result = std::panic::catch_unwind(move || mutate(text));
    require(0);
    return result.is_err();
}

#[typekin::text(domain = {"a", "ab", "abc"})]
pub(crate) struct MemberMutationText(String);

/// A `MemberMutationText` of a valid `value`.
pub(crate) fn member(value: &str) -> MemberMutationText {
    return MemberMutationText::try_from_str(value).unwrap();
}

/// The text of an accepted mutation.
pub(crate) fn accepted(
    result: Result<MemberMutationText, ()>
) -> Option<String> {
    return result.ok().map(MemberMutationText::into_inner);
}

#[typekin::text(domain = self::is_not_reserved(_))]
pub(crate) struct MutationAllocationText(String);

pub(crate) const fn is_serde_text_valid(value: &str) -> bool {
    return value == "valid";
}

#[typekin::text(
    domain = self::is_serde_text_valid(_),
    with = serde,
)]
pub(crate) struct SerdeText(String);

#[typekin::text(domain = self::is_slug(_))]
pub(crate) struct OrderedText(String);

pub(crate) struct CheckedSource(pub(crate) String);

pub(crate) const fn checked_text(source: CheckedSource) -> String {
    source.0
}

#[typekin::text(
    domain = {},
    mapped = Make for checked_text(CheckedSource),
)]
pub(crate) struct EmptyDomain(String);

#[typekin::text(domain = {})]
pub(crate) struct CallbackEmptyDomain(String);

#[typekin::text(domain = {""})]
pub(crate) struct EmptyStringOnly(String);

#[typekin::text(konst = false, domain = self::is_slug(_))]
pub(crate) struct ValidatedSlug(String);

#[typekin::text(friend = [], domain = self::is_slug(_))]
pub(crate) struct NoFriendText(String);

pub(crate) fn self_make_text(text: SelfMakeText) -> String {
    return text.into_inner();
}

#[typekin::text(
    konst = false,
    domain = self::is_slug(_),
    mapped = Make for self_make_text(Self),
)]
pub(crate) struct SelfMakeText(String);

#[typekin::text(error = (), domain = self::is_slug(_))]
pub(crate) struct UnitErrorText(String);

#[typekin::text(without = [serde])]
pub(crate) struct NoSerdeText(String);

#[typekin::text(with = display)]
pub(crate) struct SingleDisplayFlagText(String);

#[typekin::text(with = [clone, debug, hash])]
pub(crate) struct ExplicitTraitsText(String);

#[typekin::text(without = [clone, debug, hash])]
pub(crate) struct NoTraitsText(String);

pub(crate) fn short_at_runtime(text: &str) -> bool {
    return text.len() < 10;
}

#[typekin::text(konst = false, domain = self::short_at_runtime(_))]
pub(crate) struct ShortStatic(&'static str);

#[typekin::text(without = external)]
pub(crate) struct NightlyKonstText(String);

// =============================================================================

/// A literal domain of 3000 members: membership is one flat `||` chain.
#[typekin::text(
    domain = {
        "v0000", "v0001", "v0002", "v0003", "v0004", "v0005", "v0006", "v0007",
        "v0008", "v0009", "v0010", "v0011", "v0012", "v0013", "v0014", "v0015",
        "v0016", "v0017", "v0018", "v0019", "v0020", "v0021", "v0022", "v0023",
        "v0024", "v0025", "v0026", "v0027", "v0028", "v0029", "v0030", "v0031",
        "v0032", "v0033", "v0034", "v0035", "v0036", "v0037", "v0038", "v0039",
        "v0040", "v0041", "v0042", "v0043", "v0044", "v0045", "v0046", "v0047",
        "v0048", "v0049", "v0050", "v0051", "v0052", "v0053", "v0054", "v0055",
        "v0056", "v0057", "v0058", "v0059", "v0060", "v0061", "v0062", "v0063",
        "v0064", "v0065", "v0066", "v0067", "v0068", "v0069", "v0070", "v0071",
        "v0072", "v0073", "v0074", "v0075", "v0076", "v0077", "v0078", "v0079",
        "v0080", "v0081", "v0082", "v0083", "v0084", "v0085", "v0086", "v0087",
        "v0088", "v0089", "v0090", "v0091", "v0092", "v0093", "v0094", "v0095",
        "v0096", "v0097", "v0098", "v0099", "v0100", "v0101", "v0102", "v0103",
        "v0104", "v0105", "v0106", "v0107", "v0108", "v0109", "v0110", "v0111",
        "v0112", "v0113", "v0114", "v0115", "v0116", "v0117", "v0118", "v0119",
        "v0120", "v0121", "v0122", "v0123", "v0124", "v0125", "v0126", "v0127",
        "v0128", "v0129", "v0130", "v0131", "v0132", "v0133", "v0134", "v0135",
        "v0136", "v0137", "v0138", "v0139", "v0140", "v0141", "v0142", "v0143",
        "v0144", "v0145", "v0146", "v0147", "v0148", "v0149", "v0150", "v0151",
        "v0152", "v0153", "v0154", "v0155", "v0156", "v0157", "v0158", "v0159",
        "v0160", "v0161", "v0162", "v0163", "v0164", "v0165", "v0166", "v0167",
        "v0168", "v0169", "v0170", "v0171", "v0172", "v0173", "v0174", "v0175",
        "v0176", "v0177", "v0178", "v0179", "v0180", "v0181", "v0182", "v0183",
        "v0184", "v0185", "v0186", "v0187", "v0188", "v0189", "v0190", "v0191",
        "v0192", "v0193", "v0194", "v0195", "v0196", "v0197", "v0198", "v0199",
        "v0200", "v0201", "v0202", "v0203", "v0204", "v0205", "v0206", "v0207",
        "v0208", "v0209", "v0210", "v0211", "v0212", "v0213", "v0214", "v0215",
        "v0216", "v0217", "v0218", "v0219", "v0220", "v0221", "v0222", "v0223",
        "v0224", "v0225", "v0226", "v0227", "v0228", "v0229", "v0230", "v0231",
        "v0232", "v0233", "v0234", "v0235", "v0236", "v0237", "v0238", "v0239",
        "v0240", "v0241", "v0242", "v0243", "v0244", "v0245", "v0246", "v0247",
        "v0248", "v0249", "v0250", "v0251", "v0252", "v0253", "v0254", "v0255",
        "v0256", "v0257", "v0258", "v0259", "v0260", "v0261", "v0262", "v0263",
        "v0264", "v0265", "v0266", "v0267", "v0268", "v0269", "v0270", "v0271",
        "v0272", "v0273", "v0274", "v0275", "v0276", "v0277", "v0278", "v0279",
        "v0280", "v0281", "v0282", "v0283", "v0284", "v0285", "v0286", "v0287",
        "v0288", "v0289", "v0290", "v0291", "v0292", "v0293", "v0294", "v0295",
        "v0296", "v0297", "v0298", "v0299", "v0300", "v0301", "v0302", "v0303",
        "v0304", "v0305", "v0306", "v0307", "v0308", "v0309", "v0310", "v0311",
        "v0312", "v0313", "v0314", "v0315", "v0316", "v0317", "v0318", "v0319",
        "v0320", "v0321", "v0322", "v0323", "v0324", "v0325", "v0326", "v0327",
        "v0328", "v0329", "v0330", "v0331", "v0332", "v0333", "v0334", "v0335",
        "v0336", "v0337", "v0338", "v0339", "v0340", "v0341", "v0342", "v0343",
        "v0344", "v0345", "v0346", "v0347", "v0348", "v0349", "v0350", "v0351",
        "v0352", "v0353", "v0354", "v0355", "v0356", "v0357", "v0358", "v0359",
        "v0360", "v0361", "v0362", "v0363", "v0364", "v0365", "v0366", "v0367",
        "v0368", "v0369", "v0370", "v0371", "v0372", "v0373", "v0374", "v0375",
        "v0376", "v0377", "v0378", "v0379", "v0380", "v0381", "v0382", "v0383",
        "v0384", "v0385", "v0386", "v0387", "v0388", "v0389", "v0390", "v0391",
        "v0392", "v0393", "v0394", "v0395", "v0396", "v0397", "v0398", "v0399",
        "v0400", "v0401", "v0402", "v0403", "v0404", "v0405", "v0406", "v0407",
        "v0408", "v0409", "v0410", "v0411", "v0412", "v0413", "v0414", "v0415",
        "v0416", "v0417", "v0418", "v0419", "v0420", "v0421", "v0422", "v0423",
        "v0424", "v0425", "v0426", "v0427", "v0428", "v0429", "v0430", "v0431",
        "v0432", "v0433", "v0434", "v0435", "v0436", "v0437", "v0438", "v0439",
        "v0440", "v0441", "v0442", "v0443", "v0444", "v0445", "v0446", "v0447",
        "v0448", "v0449", "v0450", "v0451", "v0452", "v0453", "v0454", "v0455",
        "v0456", "v0457", "v0458", "v0459", "v0460", "v0461", "v0462", "v0463",
        "v0464", "v0465", "v0466", "v0467", "v0468", "v0469", "v0470", "v0471",
        "v0472", "v0473", "v0474", "v0475", "v0476", "v0477", "v0478", "v0479",
        "v0480", "v0481", "v0482", "v0483", "v0484", "v0485", "v0486", "v0487",
        "v0488", "v0489", "v0490", "v0491", "v0492", "v0493", "v0494", "v0495",
        "v0496", "v0497", "v0498", "v0499", "v0500", "v0501", "v0502", "v0503",
        "v0504", "v0505", "v0506", "v0507", "v0508", "v0509", "v0510", "v0511",
        "v0512", "v0513", "v0514", "v0515", "v0516", "v0517", "v0518", "v0519",
        "v0520", "v0521", "v0522", "v0523", "v0524", "v0525", "v0526", "v0527",
        "v0528", "v0529", "v0530", "v0531", "v0532", "v0533", "v0534", "v0535",
        "v0536", "v0537", "v0538", "v0539", "v0540", "v0541", "v0542", "v0543",
        "v0544", "v0545", "v0546", "v0547", "v0548", "v0549", "v0550", "v0551",
        "v0552", "v0553", "v0554", "v0555", "v0556", "v0557", "v0558", "v0559",
        "v0560", "v0561", "v0562", "v0563", "v0564", "v0565", "v0566", "v0567",
        "v0568", "v0569", "v0570", "v0571", "v0572", "v0573", "v0574", "v0575",
        "v0576", "v0577", "v0578", "v0579", "v0580", "v0581", "v0582", "v0583",
        "v0584", "v0585", "v0586", "v0587", "v0588", "v0589", "v0590", "v0591",
        "v0592", "v0593", "v0594", "v0595", "v0596", "v0597", "v0598", "v0599",
        "v0600", "v0601", "v0602", "v0603", "v0604", "v0605", "v0606", "v0607",
        "v0608", "v0609", "v0610", "v0611", "v0612", "v0613", "v0614", "v0615",
        "v0616", "v0617", "v0618", "v0619", "v0620", "v0621", "v0622", "v0623",
        "v0624", "v0625", "v0626", "v0627", "v0628", "v0629", "v0630", "v0631",
        "v0632", "v0633", "v0634", "v0635", "v0636", "v0637", "v0638", "v0639",
        "v0640", "v0641", "v0642", "v0643", "v0644", "v0645", "v0646", "v0647",
        "v0648", "v0649", "v0650", "v0651", "v0652", "v0653", "v0654", "v0655",
        "v0656", "v0657", "v0658", "v0659", "v0660", "v0661", "v0662", "v0663",
        "v0664", "v0665", "v0666", "v0667", "v0668", "v0669", "v0670", "v0671",
        "v0672", "v0673", "v0674", "v0675", "v0676", "v0677", "v0678", "v0679",
        "v0680", "v0681", "v0682", "v0683", "v0684", "v0685", "v0686", "v0687",
        "v0688", "v0689", "v0690", "v0691", "v0692", "v0693", "v0694", "v0695",
        "v0696", "v0697", "v0698", "v0699", "v0700", "v0701", "v0702", "v0703",
        "v0704", "v0705", "v0706", "v0707", "v0708", "v0709", "v0710", "v0711",
        "v0712", "v0713", "v0714", "v0715", "v0716", "v0717", "v0718", "v0719",
        "v0720", "v0721", "v0722", "v0723", "v0724", "v0725", "v0726", "v0727",
        "v0728", "v0729", "v0730", "v0731", "v0732", "v0733", "v0734", "v0735",
        "v0736", "v0737", "v0738", "v0739", "v0740", "v0741", "v0742", "v0743",
        "v0744", "v0745", "v0746", "v0747", "v0748", "v0749", "v0750", "v0751",
        "v0752", "v0753", "v0754", "v0755", "v0756", "v0757", "v0758", "v0759",
        "v0760", "v0761", "v0762", "v0763", "v0764", "v0765", "v0766", "v0767",
        "v0768", "v0769", "v0770", "v0771", "v0772", "v0773", "v0774", "v0775",
        "v0776", "v0777", "v0778", "v0779", "v0780", "v0781", "v0782", "v0783",
        "v0784", "v0785", "v0786", "v0787", "v0788", "v0789", "v0790", "v0791",
        "v0792", "v0793", "v0794", "v0795", "v0796", "v0797", "v0798", "v0799",
        "v0800", "v0801", "v0802", "v0803", "v0804", "v0805", "v0806", "v0807",
        "v0808", "v0809", "v0810", "v0811", "v0812", "v0813", "v0814", "v0815",
        "v0816", "v0817", "v0818", "v0819", "v0820", "v0821", "v0822", "v0823",
        "v0824", "v0825", "v0826", "v0827", "v0828", "v0829", "v0830", "v0831",
        "v0832", "v0833", "v0834", "v0835", "v0836", "v0837", "v0838", "v0839",
        "v0840", "v0841", "v0842", "v0843", "v0844", "v0845", "v0846", "v0847",
        "v0848", "v0849", "v0850", "v0851", "v0852", "v0853", "v0854", "v0855",
        "v0856", "v0857", "v0858", "v0859", "v0860", "v0861", "v0862", "v0863",
        "v0864", "v0865", "v0866", "v0867", "v0868", "v0869", "v0870", "v0871",
        "v0872", "v0873", "v0874", "v0875", "v0876", "v0877", "v0878", "v0879",
        "v0880", "v0881", "v0882", "v0883", "v0884", "v0885", "v0886", "v0887",
        "v0888", "v0889", "v0890", "v0891", "v0892", "v0893", "v0894", "v0895",
        "v0896", "v0897", "v0898", "v0899", "v0900", "v0901", "v0902", "v0903",
        "v0904", "v0905", "v0906", "v0907", "v0908", "v0909", "v0910", "v0911",
        "v0912", "v0913", "v0914", "v0915", "v0916", "v0917", "v0918", "v0919",
        "v0920", "v0921", "v0922", "v0923", "v0924", "v0925", "v0926", "v0927",
        "v0928", "v0929", "v0930", "v0931", "v0932", "v0933", "v0934", "v0935",
        "v0936", "v0937", "v0938", "v0939", "v0940", "v0941", "v0942", "v0943",
        "v0944", "v0945", "v0946", "v0947", "v0948", "v0949", "v0950", "v0951",
        "v0952", "v0953", "v0954", "v0955", "v0956", "v0957", "v0958", "v0959",
        "v0960", "v0961", "v0962", "v0963", "v0964", "v0965", "v0966", "v0967",
        "v0968", "v0969", "v0970", "v0971", "v0972", "v0973", "v0974", "v0975",
        "v0976", "v0977", "v0978", "v0979", "v0980", "v0981", "v0982", "v0983",
        "v0984", "v0985", "v0986", "v0987", "v0988", "v0989", "v0990", "v0991",
        "v0992", "v0993", "v0994", "v0995", "v0996", "v0997", "v0998", "v0999",
        "v1000", "v1001", "v1002", "v1003", "v1004", "v1005", "v1006", "v1007",
        "v1008", "v1009", "v1010", "v1011", "v1012", "v1013", "v1014", "v1015",
        "v1016", "v1017", "v1018", "v1019", "v1020", "v1021", "v1022", "v1023",
        "v1024", "v1025", "v1026", "v1027", "v1028", "v1029", "v1030", "v1031",
        "v1032", "v1033", "v1034", "v1035", "v1036", "v1037", "v1038", "v1039",
        "v1040", "v1041", "v1042", "v1043", "v1044", "v1045", "v1046", "v1047",
        "v1048", "v1049", "v1050", "v1051", "v1052", "v1053", "v1054", "v1055",
        "v1056", "v1057", "v1058", "v1059", "v1060", "v1061", "v1062", "v1063",
        "v1064", "v1065", "v1066", "v1067", "v1068", "v1069", "v1070", "v1071",
        "v1072", "v1073", "v1074", "v1075", "v1076", "v1077", "v1078", "v1079",
        "v1080", "v1081", "v1082", "v1083", "v1084", "v1085", "v1086", "v1087",
        "v1088", "v1089", "v1090", "v1091", "v1092", "v1093", "v1094", "v1095",
        "v1096", "v1097", "v1098", "v1099", "v1100", "v1101", "v1102", "v1103",
        "v1104", "v1105", "v1106", "v1107", "v1108", "v1109", "v1110", "v1111",
        "v1112", "v1113", "v1114", "v1115", "v1116", "v1117", "v1118", "v1119",
        "v1120", "v1121", "v1122", "v1123", "v1124", "v1125", "v1126", "v1127",
        "v1128", "v1129", "v1130", "v1131", "v1132", "v1133", "v1134", "v1135",
        "v1136", "v1137", "v1138", "v1139", "v1140", "v1141", "v1142", "v1143",
        "v1144", "v1145", "v1146", "v1147", "v1148", "v1149", "v1150", "v1151",
        "v1152", "v1153", "v1154", "v1155", "v1156", "v1157", "v1158", "v1159",
        "v1160", "v1161", "v1162", "v1163", "v1164", "v1165", "v1166", "v1167",
        "v1168", "v1169", "v1170", "v1171", "v1172", "v1173", "v1174", "v1175",
        "v1176", "v1177", "v1178", "v1179", "v1180", "v1181", "v1182", "v1183",
        "v1184", "v1185", "v1186", "v1187", "v1188", "v1189", "v1190", "v1191",
        "v1192", "v1193", "v1194", "v1195", "v1196", "v1197", "v1198", "v1199",
        "v1200", "v1201", "v1202", "v1203", "v1204", "v1205", "v1206", "v1207",
        "v1208", "v1209", "v1210", "v1211", "v1212", "v1213", "v1214", "v1215",
        "v1216", "v1217", "v1218", "v1219", "v1220", "v1221", "v1222", "v1223",
        "v1224", "v1225", "v1226", "v1227", "v1228", "v1229", "v1230", "v1231",
        "v1232", "v1233", "v1234", "v1235", "v1236", "v1237", "v1238", "v1239",
        "v1240", "v1241", "v1242", "v1243", "v1244", "v1245", "v1246", "v1247",
        "v1248", "v1249", "v1250", "v1251", "v1252", "v1253", "v1254", "v1255",
        "v1256", "v1257", "v1258", "v1259", "v1260", "v1261", "v1262", "v1263",
        "v1264", "v1265", "v1266", "v1267", "v1268", "v1269", "v1270", "v1271",
        "v1272", "v1273", "v1274", "v1275", "v1276", "v1277", "v1278", "v1279",
        "v1280", "v1281", "v1282", "v1283", "v1284", "v1285", "v1286", "v1287",
        "v1288", "v1289", "v1290", "v1291", "v1292", "v1293", "v1294", "v1295",
        "v1296", "v1297", "v1298", "v1299", "v1300", "v1301", "v1302", "v1303",
        "v1304", "v1305", "v1306", "v1307", "v1308", "v1309", "v1310", "v1311",
        "v1312", "v1313", "v1314", "v1315", "v1316", "v1317", "v1318", "v1319",
        "v1320", "v1321", "v1322", "v1323", "v1324", "v1325", "v1326", "v1327",
        "v1328", "v1329", "v1330", "v1331", "v1332", "v1333", "v1334", "v1335",
        "v1336", "v1337", "v1338", "v1339", "v1340", "v1341", "v1342", "v1343",
        "v1344", "v1345", "v1346", "v1347", "v1348", "v1349", "v1350", "v1351",
        "v1352", "v1353", "v1354", "v1355", "v1356", "v1357", "v1358", "v1359",
        "v1360", "v1361", "v1362", "v1363", "v1364", "v1365", "v1366", "v1367",
        "v1368", "v1369", "v1370", "v1371", "v1372", "v1373", "v1374", "v1375",
        "v1376", "v1377", "v1378", "v1379", "v1380", "v1381", "v1382", "v1383",
        "v1384", "v1385", "v1386", "v1387", "v1388", "v1389", "v1390", "v1391",
        "v1392", "v1393", "v1394", "v1395", "v1396", "v1397", "v1398", "v1399",
        "v1400", "v1401", "v1402", "v1403", "v1404", "v1405", "v1406", "v1407",
        "v1408", "v1409", "v1410", "v1411", "v1412", "v1413", "v1414", "v1415",
        "v1416", "v1417", "v1418", "v1419", "v1420", "v1421", "v1422", "v1423",
        "v1424", "v1425", "v1426", "v1427", "v1428", "v1429", "v1430", "v1431",
        "v1432", "v1433", "v1434", "v1435", "v1436", "v1437", "v1438", "v1439",
        "v1440", "v1441", "v1442", "v1443", "v1444", "v1445", "v1446", "v1447",
        "v1448", "v1449", "v1450", "v1451", "v1452", "v1453", "v1454", "v1455",
        "v1456", "v1457", "v1458", "v1459", "v1460", "v1461", "v1462", "v1463",
        "v1464", "v1465", "v1466", "v1467", "v1468", "v1469", "v1470", "v1471",
        "v1472", "v1473", "v1474", "v1475", "v1476", "v1477", "v1478", "v1479",
        "v1480", "v1481", "v1482", "v1483", "v1484", "v1485", "v1486", "v1487",
        "v1488", "v1489", "v1490", "v1491", "v1492", "v1493", "v1494", "v1495",
        "v1496", "v1497", "v1498", "v1499", "v1500", "v1501", "v1502", "v1503",
        "v1504", "v1505", "v1506", "v1507", "v1508", "v1509", "v1510", "v1511",
        "v1512", "v1513", "v1514", "v1515", "v1516", "v1517", "v1518", "v1519",
        "v1520", "v1521", "v1522", "v1523", "v1524", "v1525", "v1526", "v1527",
        "v1528", "v1529", "v1530", "v1531", "v1532", "v1533", "v1534", "v1535",
        "v1536", "v1537", "v1538", "v1539", "v1540", "v1541", "v1542", "v1543",
        "v1544", "v1545", "v1546", "v1547", "v1548", "v1549", "v1550", "v1551",
        "v1552", "v1553", "v1554", "v1555", "v1556", "v1557", "v1558", "v1559",
        "v1560", "v1561", "v1562", "v1563", "v1564", "v1565", "v1566", "v1567",
        "v1568", "v1569", "v1570", "v1571", "v1572", "v1573", "v1574", "v1575",
        "v1576", "v1577", "v1578", "v1579", "v1580", "v1581", "v1582", "v1583",
        "v1584", "v1585", "v1586", "v1587", "v1588", "v1589", "v1590", "v1591",
        "v1592", "v1593", "v1594", "v1595", "v1596", "v1597", "v1598", "v1599",
        "v1600", "v1601", "v1602", "v1603", "v1604", "v1605", "v1606", "v1607",
        "v1608", "v1609", "v1610", "v1611", "v1612", "v1613", "v1614", "v1615",
        "v1616", "v1617", "v1618", "v1619", "v1620", "v1621", "v1622", "v1623",
        "v1624", "v1625", "v1626", "v1627", "v1628", "v1629", "v1630", "v1631",
        "v1632", "v1633", "v1634", "v1635", "v1636", "v1637", "v1638", "v1639",
        "v1640", "v1641", "v1642", "v1643", "v1644", "v1645", "v1646", "v1647",
        "v1648", "v1649", "v1650", "v1651", "v1652", "v1653", "v1654", "v1655",
        "v1656", "v1657", "v1658", "v1659", "v1660", "v1661", "v1662", "v1663",
        "v1664", "v1665", "v1666", "v1667", "v1668", "v1669", "v1670", "v1671",
        "v1672", "v1673", "v1674", "v1675", "v1676", "v1677", "v1678", "v1679",
        "v1680", "v1681", "v1682", "v1683", "v1684", "v1685", "v1686", "v1687",
        "v1688", "v1689", "v1690", "v1691", "v1692", "v1693", "v1694", "v1695",
        "v1696", "v1697", "v1698", "v1699", "v1700", "v1701", "v1702", "v1703",
        "v1704", "v1705", "v1706", "v1707", "v1708", "v1709", "v1710", "v1711",
        "v1712", "v1713", "v1714", "v1715", "v1716", "v1717", "v1718", "v1719",
        "v1720", "v1721", "v1722", "v1723", "v1724", "v1725", "v1726", "v1727",
        "v1728", "v1729", "v1730", "v1731", "v1732", "v1733", "v1734", "v1735",
        "v1736", "v1737", "v1738", "v1739", "v1740", "v1741", "v1742", "v1743",
        "v1744", "v1745", "v1746", "v1747", "v1748", "v1749", "v1750", "v1751",
        "v1752", "v1753", "v1754", "v1755", "v1756", "v1757", "v1758", "v1759",
        "v1760", "v1761", "v1762", "v1763", "v1764", "v1765", "v1766", "v1767",
        "v1768", "v1769", "v1770", "v1771", "v1772", "v1773", "v1774", "v1775",
        "v1776", "v1777", "v1778", "v1779", "v1780", "v1781", "v1782", "v1783",
        "v1784", "v1785", "v1786", "v1787", "v1788", "v1789", "v1790", "v1791",
        "v1792", "v1793", "v1794", "v1795", "v1796", "v1797", "v1798", "v1799",
        "v1800", "v1801", "v1802", "v1803", "v1804", "v1805", "v1806", "v1807",
        "v1808", "v1809", "v1810", "v1811", "v1812", "v1813", "v1814", "v1815",
        "v1816", "v1817", "v1818", "v1819", "v1820", "v1821", "v1822", "v1823",
        "v1824", "v1825", "v1826", "v1827", "v1828", "v1829", "v1830", "v1831",
        "v1832", "v1833", "v1834", "v1835", "v1836", "v1837", "v1838", "v1839",
        "v1840", "v1841", "v1842", "v1843", "v1844", "v1845", "v1846", "v1847",
        "v1848", "v1849", "v1850", "v1851", "v1852", "v1853", "v1854", "v1855",
        "v1856", "v1857", "v1858", "v1859", "v1860", "v1861", "v1862", "v1863",
        "v1864", "v1865", "v1866", "v1867", "v1868", "v1869", "v1870", "v1871",
        "v1872", "v1873", "v1874", "v1875", "v1876", "v1877", "v1878", "v1879",
        "v1880", "v1881", "v1882", "v1883", "v1884", "v1885", "v1886", "v1887",
        "v1888", "v1889", "v1890", "v1891", "v1892", "v1893", "v1894", "v1895",
        "v1896", "v1897", "v1898", "v1899", "v1900", "v1901", "v1902", "v1903",
        "v1904", "v1905", "v1906", "v1907", "v1908", "v1909", "v1910", "v1911",
        "v1912", "v1913", "v1914", "v1915", "v1916", "v1917", "v1918", "v1919",
        "v1920", "v1921", "v1922", "v1923", "v1924", "v1925", "v1926", "v1927",
        "v1928", "v1929", "v1930", "v1931", "v1932", "v1933", "v1934", "v1935",
        "v1936", "v1937", "v1938", "v1939", "v1940", "v1941", "v1942", "v1943",
        "v1944", "v1945", "v1946", "v1947", "v1948", "v1949", "v1950", "v1951",
        "v1952", "v1953", "v1954", "v1955", "v1956", "v1957", "v1958", "v1959",
        "v1960", "v1961", "v1962", "v1963", "v1964", "v1965", "v1966", "v1967",
        "v1968", "v1969", "v1970", "v1971", "v1972", "v1973", "v1974", "v1975",
        "v1976", "v1977", "v1978", "v1979", "v1980", "v1981", "v1982", "v1983",
        "v1984", "v1985", "v1986", "v1987", "v1988", "v1989", "v1990", "v1991",
        "v1992", "v1993", "v1994", "v1995", "v1996", "v1997", "v1998", "v1999",
        "v2000", "v2001", "v2002", "v2003", "v2004", "v2005", "v2006", "v2007",
        "v2008", "v2009", "v2010", "v2011", "v2012", "v2013", "v2014", "v2015",
        "v2016", "v2017", "v2018", "v2019", "v2020", "v2021", "v2022", "v2023",
        "v2024", "v2025", "v2026", "v2027", "v2028", "v2029", "v2030", "v2031",
        "v2032", "v2033", "v2034", "v2035", "v2036", "v2037", "v2038", "v2039",
        "v2040", "v2041", "v2042", "v2043", "v2044", "v2045", "v2046", "v2047",
        "v2048", "v2049", "v2050", "v2051", "v2052", "v2053", "v2054", "v2055",
        "v2056", "v2057", "v2058", "v2059", "v2060", "v2061", "v2062", "v2063",
        "v2064", "v2065", "v2066", "v2067", "v2068", "v2069", "v2070", "v2071",
        "v2072", "v2073", "v2074", "v2075", "v2076", "v2077", "v2078", "v2079",
        "v2080", "v2081", "v2082", "v2083", "v2084", "v2085", "v2086", "v2087",
        "v2088", "v2089", "v2090", "v2091", "v2092", "v2093", "v2094", "v2095",
        "v2096", "v2097", "v2098", "v2099", "v2100", "v2101", "v2102", "v2103",
        "v2104", "v2105", "v2106", "v2107", "v2108", "v2109", "v2110", "v2111",
        "v2112", "v2113", "v2114", "v2115", "v2116", "v2117", "v2118", "v2119",
        "v2120", "v2121", "v2122", "v2123", "v2124", "v2125", "v2126", "v2127",
        "v2128", "v2129", "v2130", "v2131", "v2132", "v2133", "v2134", "v2135",
        "v2136", "v2137", "v2138", "v2139", "v2140", "v2141", "v2142", "v2143",
        "v2144", "v2145", "v2146", "v2147", "v2148", "v2149", "v2150", "v2151",
        "v2152", "v2153", "v2154", "v2155", "v2156", "v2157", "v2158", "v2159",
        "v2160", "v2161", "v2162", "v2163", "v2164", "v2165", "v2166", "v2167",
        "v2168", "v2169", "v2170", "v2171", "v2172", "v2173", "v2174", "v2175",
        "v2176", "v2177", "v2178", "v2179", "v2180", "v2181", "v2182", "v2183",
        "v2184", "v2185", "v2186", "v2187", "v2188", "v2189", "v2190", "v2191",
        "v2192", "v2193", "v2194", "v2195", "v2196", "v2197", "v2198", "v2199",
        "v2200", "v2201", "v2202", "v2203", "v2204", "v2205", "v2206", "v2207",
        "v2208", "v2209", "v2210", "v2211", "v2212", "v2213", "v2214", "v2215",
        "v2216", "v2217", "v2218", "v2219", "v2220", "v2221", "v2222", "v2223",
        "v2224", "v2225", "v2226", "v2227", "v2228", "v2229", "v2230", "v2231",
        "v2232", "v2233", "v2234", "v2235", "v2236", "v2237", "v2238", "v2239",
        "v2240", "v2241", "v2242", "v2243", "v2244", "v2245", "v2246", "v2247",
        "v2248", "v2249", "v2250", "v2251", "v2252", "v2253", "v2254", "v2255",
        "v2256", "v2257", "v2258", "v2259", "v2260", "v2261", "v2262", "v2263",
        "v2264", "v2265", "v2266", "v2267", "v2268", "v2269", "v2270", "v2271",
        "v2272", "v2273", "v2274", "v2275", "v2276", "v2277", "v2278", "v2279",
        "v2280", "v2281", "v2282", "v2283", "v2284", "v2285", "v2286", "v2287",
        "v2288", "v2289", "v2290", "v2291", "v2292", "v2293", "v2294", "v2295",
        "v2296", "v2297", "v2298", "v2299", "v2300", "v2301", "v2302", "v2303",
        "v2304", "v2305", "v2306", "v2307", "v2308", "v2309", "v2310", "v2311",
        "v2312", "v2313", "v2314", "v2315", "v2316", "v2317", "v2318", "v2319",
        "v2320", "v2321", "v2322", "v2323", "v2324", "v2325", "v2326", "v2327",
        "v2328", "v2329", "v2330", "v2331", "v2332", "v2333", "v2334", "v2335",
        "v2336", "v2337", "v2338", "v2339", "v2340", "v2341", "v2342", "v2343",
        "v2344", "v2345", "v2346", "v2347", "v2348", "v2349", "v2350", "v2351",
        "v2352", "v2353", "v2354", "v2355", "v2356", "v2357", "v2358", "v2359",
        "v2360", "v2361", "v2362", "v2363", "v2364", "v2365", "v2366", "v2367",
        "v2368", "v2369", "v2370", "v2371", "v2372", "v2373", "v2374", "v2375",
        "v2376", "v2377", "v2378", "v2379", "v2380", "v2381", "v2382", "v2383",
        "v2384", "v2385", "v2386", "v2387", "v2388", "v2389", "v2390", "v2391",
        "v2392", "v2393", "v2394", "v2395", "v2396", "v2397", "v2398", "v2399",
        "v2400", "v2401", "v2402", "v2403", "v2404", "v2405", "v2406", "v2407",
        "v2408", "v2409", "v2410", "v2411", "v2412", "v2413", "v2414", "v2415",
        "v2416", "v2417", "v2418", "v2419", "v2420", "v2421", "v2422", "v2423",
        "v2424", "v2425", "v2426", "v2427", "v2428", "v2429", "v2430", "v2431",
        "v2432", "v2433", "v2434", "v2435", "v2436", "v2437", "v2438", "v2439",
        "v2440", "v2441", "v2442", "v2443", "v2444", "v2445", "v2446", "v2447",
        "v2448", "v2449", "v2450", "v2451", "v2452", "v2453", "v2454", "v2455",
        "v2456", "v2457", "v2458", "v2459", "v2460", "v2461", "v2462", "v2463",
        "v2464", "v2465", "v2466", "v2467", "v2468", "v2469", "v2470", "v2471",
        "v2472", "v2473", "v2474", "v2475", "v2476", "v2477", "v2478", "v2479",
        "v2480", "v2481", "v2482", "v2483", "v2484", "v2485", "v2486", "v2487",
        "v2488", "v2489", "v2490", "v2491", "v2492", "v2493", "v2494", "v2495",
        "v2496", "v2497", "v2498", "v2499", "v2500", "v2501", "v2502", "v2503",
        "v2504", "v2505", "v2506", "v2507", "v2508", "v2509", "v2510", "v2511",
        "v2512", "v2513", "v2514", "v2515", "v2516", "v2517", "v2518", "v2519",
        "v2520", "v2521", "v2522", "v2523", "v2524", "v2525", "v2526", "v2527",
        "v2528", "v2529", "v2530", "v2531", "v2532", "v2533", "v2534", "v2535",
        "v2536", "v2537", "v2538", "v2539", "v2540", "v2541", "v2542", "v2543",
        "v2544", "v2545", "v2546", "v2547", "v2548", "v2549", "v2550", "v2551",
        "v2552", "v2553", "v2554", "v2555", "v2556", "v2557", "v2558", "v2559",
        "v2560", "v2561", "v2562", "v2563", "v2564", "v2565", "v2566", "v2567",
        "v2568", "v2569", "v2570", "v2571", "v2572", "v2573", "v2574", "v2575",
        "v2576", "v2577", "v2578", "v2579", "v2580", "v2581", "v2582", "v2583",
        "v2584", "v2585", "v2586", "v2587", "v2588", "v2589", "v2590", "v2591",
        "v2592", "v2593", "v2594", "v2595", "v2596", "v2597", "v2598", "v2599",
        "v2600", "v2601", "v2602", "v2603", "v2604", "v2605", "v2606", "v2607",
        "v2608", "v2609", "v2610", "v2611", "v2612", "v2613", "v2614", "v2615",
        "v2616", "v2617", "v2618", "v2619", "v2620", "v2621", "v2622", "v2623",
        "v2624", "v2625", "v2626", "v2627", "v2628", "v2629", "v2630", "v2631",
        "v2632", "v2633", "v2634", "v2635", "v2636", "v2637", "v2638", "v2639",
        "v2640", "v2641", "v2642", "v2643", "v2644", "v2645", "v2646", "v2647",
        "v2648", "v2649", "v2650", "v2651", "v2652", "v2653", "v2654", "v2655",
        "v2656", "v2657", "v2658", "v2659", "v2660", "v2661", "v2662", "v2663",
        "v2664", "v2665", "v2666", "v2667", "v2668", "v2669", "v2670", "v2671",
        "v2672", "v2673", "v2674", "v2675", "v2676", "v2677", "v2678", "v2679",
        "v2680", "v2681", "v2682", "v2683", "v2684", "v2685", "v2686", "v2687",
        "v2688", "v2689", "v2690", "v2691", "v2692", "v2693", "v2694", "v2695",
        "v2696", "v2697", "v2698", "v2699", "v2700", "v2701", "v2702", "v2703",
        "v2704", "v2705", "v2706", "v2707", "v2708", "v2709", "v2710", "v2711",
        "v2712", "v2713", "v2714", "v2715", "v2716", "v2717", "v2718", "v2719",
        "v2720", "v2721", "v2722", "v2723", "v2724", "v2725", "v2726", "v2727",
        "v2728", "v2729", "v2730", "v2731", "v2732", "v2733", "v2734", "v2735",
        "v2736", "v2737", "v2738", "v2739", "v2740", "v2741", "v2742", "v2743",
        "v2744", "v2745", "v2746", "v2747", "v2748", "v2749", "v2750", "v2751",
        "v2752", "v2753", "v2754", "v2755", "v2756", "v2757", "v2758", "v2759",
        "v2760", "v2761", "v2762", "v2763", "v2764", "v2765", "v2766", "v2767",
        "v2768", "v2769", "v2770", "v2771", "v2772", "v2773", "v2774", "v2775",
        "v2776", "v2777", "v2778", "v2779", "v2780", "v2781", "v2782", "v2783",
        "v2784", "v2785", "v2786", "v2787", "v2788", "v2789", "v2790", "v2791",
        "v2792", "v2793", "v2794", "v2795", "v2796", "v2797", "v2798", "v2799",
        "v2800", "v2801", "v2802", "v2803", "v2804", "v2805", "v2806", "v2807",
        "v2808", "v2809", "v2810", "v2811", "v2812", "v2813", "v2814", "v2815",
        "v2816", "v2817", "v2818", "v2819", "v2820", "v2821", "v2822", "v2823",
        "v2824", "v2825", "v2826", "v2827", "v2828", "v2829", "v2830", "v2831",
        "v2832", "v2833", "v2834", "v2835", "v2836", "v2837", "v2838", "v2839",
        "v2840", "v2841", "v2842", "v2843", "v2844", "v2845", "v2846", "v2847",
        "v2848", "v2849", "v2850", "v2851", "v2852", "v2853", "v2854", "v2855",
        "v2856", "v2857", "v2858", "v2859", "v2860", "v2861", "v2862", "v2863",
        "v2864", "v2865", "v2866", "v2867", "v2868", "v2869", "v2870", "v2871",
        "v2872", "v2873", "v2874", "v2875", "v2876", "v2877", "v2878", "v2879",
        "v2880", "v2881", "v2882", "v2883", "v2884", "v2885", "v2886", "v2887",
        "v2888", "v2889", "v2890", "v2891", "v2892", "v2893", "v2894", "v2895",
        "v2896", "v2897", "v2898", "v2899", "v2900", "v2901", "v2902", "v2903",
        "v2904", "v2905", "v2906", "v2907", "v2908", "v2909", "v2910", "v2911",
        "v2912", "v2913", "v2914", "v2915", "v2916", "v2917", "v2918", "v2919",
        "v2920", "v2921", "v2922", "v2923", "v2924", "v2925", "v2926", "v2927",
        "v2928", "v2929", "v2930", "v2931", "v2932", "v2933", "v2934", "v2935",
        "v2936", "v2937", "v2938", "v2939", "v2940", "v2941", "v2942", "v2943",
        "v2944", "v2945", "v2946", "v2947", "v2948", "v2949", "v2950", "v2951",
        "v2952", "v2953", "v2954", "v2955", "v2956", "v2957", "v2958", "v2959",
        "v2960", "v2961", "v2962", "v2963", "v2964", "v2965", "v2966", "v2967",
        "v2968", "v2969", "v2970", "v2971", "v2972", "v2973", "v2974", "v2975",
        "v2976", "v2977", "v2978", "v2979", "v2980", "v2981", "v2982", "v2983",
        "v2984", "v2985", "v2986", "v2987", "v2988", "v2989", "v2990", "v2991",
        "v2992", "v2993", "v2994", "v2995", "v2996", "v2997", "v2998", "v2999",
    },
)]
pub(crate) struct LargeDomainText(String);
