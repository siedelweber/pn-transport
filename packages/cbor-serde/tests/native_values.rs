//! Public forms, loans and constructor types for edition zero
//! (´[DESIGN-verif:cbor:native-interface-witnesses]´).
//! Function items below check signatures without reading or judging any input.

use pn_cbor_serde::{
    ArrayView, BytesView, CertifiedValue, DraftError, DraftObligation, EncodedValue, EntryView, Form, FormError, FormFailure,
    FormProfile, MapView, NativeContent, NativeDraft, NativeError, NativeFloat, NativeMap, NativeMeasures, NativeReading,
    NativeValue, NativeView, ReadError, SimpleCode, TextView,
    operation::{Natural, SizeRefusal},
};

/// Complete profile identifiers distinguish deterministic forms.
/// ´test:integration:native-profile-identity-uses-complete-identifier´
#[test]
fn native_profile_identity_uses_complete_identifier() {
    const IDENTIFIER: &str = FormProfile::BUILT_IN.identifier();
    const PROFILE: FormProfile = FormProfile::new("io.github.siedelweber.pntransport.det");
    assert_eq!(
        IDENTIFIER, "io.github.siedelweber.pntransport.det",
        "edition zero built-in identifier"
    );
    assert_eq!(
        Form::DETERMINISTIC,
        Form::Deterministic(PROFILE),
        "built-in deterministic choice"
    );
    assert_ne!(Form::Faithful, Form::DETERMINISTIC, "the alternatives differ");
    let other = FormProfile::new("io.github.siedelweber.pntransport.det.other");
    assert_eq!(
        other.identifier(),
        "io.github.siedelweber.pntransport.det.other",
        "unjudged suffix retained"
    );
    assert_ne!(Form::Deterministic(other), Form::DETERMINISTIC, "different final suffix");
}

/// The assigned undefined code is 23.
/// ´test:integration:native-undefined-keeps-its-code´
#[test]
fn native_undefined_keeps_its_code() {
    const CODE: u8 = SimpleCode::UNDEFINED.get();
    assert_eq!(CODE, 23, "simple code for undefined");
}

fn share<T: Send + Sync + core::fmt::Debug>() {}

/// The named types meet the thread and debugging bounds.
/// ´test:integration:native-holders-and-loans-can-move-and-be-shared´
#[test]
fn native_holders_and_loans_can_move_and_be_shared() {
    share::<NativeDraft<'_>>();
    share::<NativeValue>();
    share::<NativeMap>();
    share::<NativeFloat>();
    share::<SimpleCode>();
    share::<NativeMeasures>();
    share::<NativeReading<'_>>();
    share::<CertifiedValue<'_>>();
    share::<EncodedValue<'_>>();
    share::<NativeView<'_>>();
    share::<NativeContent<'_>>();
    share::<ArrayView<'_>>();
    share::<MapView<'_>>();
    share::<EntryView<'_>>();
    share::<BytesView<'_>>();
    share::<TextView<'_>>();
    share::<DraftError>();
    share::<DraftObligation>();
    share::<FormError>();
    share::<FormFailure>();
    share::<NativeError>();
    share::<ReadError>();
    share::<Form>();
    share::<FormProfile>();
}

fn refusal(held: CertifiedValue<'_>) -> Result<NativeValue, (SizeRefusal, CertifiedValue<'_>)> {
    held.into_native()
}

fn observations<'a>(array: ArrayView<'a>, map: MapView<'a>, bytes: BytesView<'a>, text: TextView<'a>) {
    fn both<T: Send + Sync>(_: T) {}
    both(array.iter());
    both(map.iter());
    both(bytes.segments());
    both(text.segments());
}

/// The refusal and four iterator return types meet the declared bounds.
/// ´test:integration:native-refusal-and-iterator-signatures-type-check´
#[test]
fn native_refusal_and_iterator_signatures_type_check() {
    fn accepts<T>(_: T) {}
    accepts(refusal);
    accepts(observations);
}
fn float_kind(item: NativeFloat) -> &'static str {
    match item {
        NativeFloat::Half(bits) => {
            let _: u16 = bits;
            "Half"
        }
        NativeFloat::Single(bits) => {
            let _: u32 = bits;
            "Single"
        }
        NativeFloat::Double(bits) => {
            let _: u64 = bits;
            "Double"
        }
    }
}

/// A consumer can name each float alternative without a default
/// (´[DESIGN-verif:compatibility:public-alternative-controls]´).
/// ´test:integration:native-float-match-covers-all-alternatives´
#[test]
fn native_float_match_covers_all_alternatives() {
    assert_eq!(float_kind(NativeFloat::Half(0)), "Half", "first float alternative");
}

fn content_kind(item: NativeContent<'_>) -> &'static str {
    match item {
        NativeContent::Unsigned(..) => "Unsigned",
        NativeContent::Negative(..) => "Negative",
        NativeContent::Bytes(..) => "Bytes",
        NativeContent::Text(..) => "Text",
        NativeContent::Array(..) => "Array",
        NativeContent::Map(..) => "Map",
        NativeContent::Tag(..) => "Tag",
        NativeContent::Boolean(..) => "Boolean",
        NativeContent::Null => "Null",
        NativeContent::Simple(..) => "Simple",
        NativeContent::Float(..) => "Float",
    }
}

/// A consumer can name each content alternative without a default
/// (´[DESIGN-verif:compatibility:public-alternative-controls]´).
/// ´test:integration:native-content-match-covers-all-alternatives´
#[test]
fn native_content_match_covers_all_alternatives() {
    assert_eq!(
        content_kind(NativeContent::Unsigned(0)),
        "Unsigned",
        "first content alternative"
    );
}

fn form_kind(item: Form) -> &'static str {
    match item {
        Form::Faithful => "Faithful",
        Form::Deterministic(..) => "Deterministic",
    }
}

/// A consumer can name each form alternative without a default
/// (´[DESIGN-verif:compatibility:public-alternative-controls]´).
/// ´test:integration:native-form-match-covers-all-alternatives´
#[test]
fn native_form_match_covers_all_alternatives() {
    assert_eq!(form_kind(Form::Faithful), "Faithful", "first form alternative");
}

/// An external consumer handles all current causes and leaves room for further ones
/// (´[DESIGN-verif:compatibility:public-alternative-controls]´).
/// ´test:integration:native-refusals-leave-room-for-more-causes´
#[test]
fn native_refusals_leave_room_for_more_causes() {
    fn accepts<T>(_: T) {}
    accepts(refusal_kind);
    accepts(obligation_kind);
    accepts(failure_kind);
}

fn refusal_kind(value: &NativeError) -> &'static str {
    match value {
        NativeError::Read(..) => "Read",
        NativeError::Draft(..) => "Draft",
        NativeError::Form(..) => "Form",
        NativeError::InvalidDescription(..) => "InvalidDescription",
        _ => "another cause",
    }
}

fn obligation_kind(value: &DraftObligation) -> &'static str {
    match value {
        DraftObligation::IntegerRange => "IntegerRange",
        DraftObligation::TagNumberRange => "TagNumberRange",
        DraftObligation::SimpleCode => "SimpleCode",
        DraftObligation::Utf8 => "Utf8",
        DraftObligation::FloatWidth => "FloatWidth",
        DraftObligation::FloatBits => "FloatBits",
        _ => "another cause",
    }
}

fn failure_kind(value: &FormFailure) -> &'static str {
    match value {
        FormFailure::Malformed(..) => "Malformed",
        FormFailure::UnsupportedProfile => "UnsupportedProfile",
        FormFailure::InvalidSelection => "InvalidSelection",
        FormFailure::Category => "Category",
        FormFailure::Requirement(..) => "Requirement",
        _ => "another cause",
    }
}

/// The construction and observation witnesses have consumer spellings
/// (´[DESIGN-verif:cbor:native-interface-witnesses]´).
/// This checks the function bodies by type alone, without executing the observations.
/// ´test:integration:native-witnesses-admit-the-listed-operands´
#[test]
fn native_witnesses_admit_the_listed_operands() {
    fn accepts<T>(_: T) {}
    accepts(presentations);
    accepts(declarations);
    accepts(projections);
    accepts(retained_evidence);
}

fn presentations() -> Result<(), SizeRefusal> {
    let repeated = NativeMap::new(vec![(1_u8.into(), 2_u8.into()), (1_u8.into(), 3_u8.into())]);
    let first = NativeMap::new(vec![(1_u8.into(), 2_u8.into())]);
    let _ = repeated == first;
    let _maps = format!("{repeated:?} {first:?}");
    let array = NativeValue::array(vec![0_u8.into()]);
    let _conversion: Result<NativeMap, NativeValue> = NativeMap::try_from(array);
    let half = NativeValue::float(NativeFloat::Half(0x7e01));
    let _ = half.eq(&half);
    for value in [
        NativeValue::from(5_u8),
        NativeValue::negative(u64::MAX),
        NativeValue::from(1.0_f64),
        half,
        NativeValue::from(repeated),
        NativeValue::big_integer(5),
        NativeValue::big_integer(0),
        NativeValue::big_integer(-1),
        NativeValue::from(1_u8),
        NativeValue::float(NativeFloat::Half(0x3c00)),
        NativeValue::from(0.0_f64),
        NativeValue::from(-0.0_f64),
    ] {
        let _text = format!("{value:?}");
        let _octets = value.root().encode_faithful()?;
    }
    let mut nested = NativeValue::null();
    for _ in 0..100_000 {
        nested = NativeValue::array(vec![nested]);
    }
    let copied = nested.root().to_value()?;
    let _ = nested.root().compare(copied.root());
    let _ = nested.root() == copied.root();
    drop(nested);
    drop(copied);
    Ok(())
}

fn declarations() {
    use std::borrow::Cow;
    let bound = Natural::from(u64::MAX);
    let child = NativeDraft::unsigned(0_u64.into());
    let _negative = NativeDraft::negative(bound.clone());
    let _tagged = NativeDraft::tag(bound.clone(), child);
    let _unsigned = NativeDraft::unsigned(bound);
    for code in [19_u64, 20, 23, 24, 31, 32, 255, 256] {
        let _simple = NativeDraft::simple(code.into());
    }
    for (width, bits) in [(8_u64, 1), (16, 2), (32, 3), (32, 4)] {
        let _float = NativeDraft::float(width.into(), Cow::Owned(vec![0; bits]));
    }
    for octet in [0xff, 0x41] {
        let _text = NativeDraft::utf8(Cow::Owned(vec![octet]));
    }
    let _map = NativeDraft::map(vec![(
        NativeDraft::unsigned(0_u64.into()),
        NativeDraft::simple(24_u64.into()),
    )]);
    let _plain = NativeDraft::array(vec![NativeDraft::unsigned(0_u64.into())]);
    let _finished = NativeDraft::array(vec![NativeDraft::from(NativeValue::from(0_u8))]);
    let item = NativeValue::from(5_u8);
    let draft = NativeDraft::from(item.root());
    let _presentation = format!("{item:?} {draft:?}");
}

fn projections<'a>(
    text: TextView<'a>,
    held: NativeView<'a>,
    long: NativeView<'a>,
    certified: CertifiedValue<'a>,
) -> Result<(), SizeRefusal> {
    let _ = text.contiguous();
    let _ = text.segments().count();
    let _joined_text = text.to_contiguous()?;
    if let Some(bytes) = held.bytes() {
        let _ = bytes.extent();
        let _ = bytes.segments().count();
        let _joined_bytes = bytes.to_contiguous()?;
    }
    let _whole = EncodedValue::from(vec![0x42, 1, 2]);
    let _split = EncodedValue::from_segments(vec![&[0x42, 1], &[2]]);
    let _empty = NativeValue::bytes(Vec::new()).root().bytes().is_some();
    let _tag = NativeValue::tag(24, NativeValue::bytes(vec![1, 2])).root().bytes().is_some();
    let _text = NativeValue::from(String::from("a")).root().bytes().is_some();
    let _array = NativeValue::array(vec![1_u8.into(), 2_u8.into()]).root().bytes().is_some();
    let _chunks = EncodedValue::from(vec![0x7f, 0x61, 0x61, 0x61, 0x62, 0xff]);
    let _segments = EncodedValue::from_segments(vec![&[], &[0x82], &[], &[1, 2]]);
    let incomplete = EncodedValue::from(vec![0x82, 1]);
    let _declaration = format!("{incomplete:?}");
    let short = NativeDraft::bytes(std::borrow::Cow::Borrowed(&[1]));
    let _array = NativeDraft::array(vec![short, NativeDraft::from(long)]);
    let _owned = long.to_value();
    let _result = certified.into_native();
    Ok(())
}

fn retained_evidence(
    read: &ReadError,
    form: &FormError,
    certified: &CertifiedValue<'_>,
    octet: u8,
) -> (Natural, bool, bool, Option<Natural>, NativeMeasures) {
    (
        read.offset(),
        read.expects(octet),
        read.expects_end(),
        form.offset(),
        certified.measures(),
    )
}
