//! document declarations test controls.

#![cfg(feature = "derive")]

use pn_cddl_serde::{Schema, SchemaLimits, parse_schema};
use pn_document::__private::SchemaEvidenceError;
use pn_document::internal::limits::{EvalLimits, ReadLimits, SchemaLimits as EvidenceSchemaLimits};
use pn_document::{
    ConstructError, FieldError, FieldValue, InstanceLimits, PredicateFailure, PredicateWork, ResourceFailure, ShapeKind,
    StructuralReadError, document,
};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::subscriber::Interest;
use tracing::{Event, Metadata, Subscriber};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExampleCase {
    Base,
    Other,
}

// Justified: the fixed schema fixture must resolve for this test crate.
#[expect(clippy::expect_used, reason = "fixed schema fixture")]
fn synthetic_schema() -> Result<&'static Schema, SchemaEvidenceError> {
    static SCHEMA: OnceLock<Schema> = OnceLock::new();
    let _ = SCHEMA.get_or_init(|| {
        let limits = SchemaLimits {
            source_bytes: 4096,
            output_bytes: 4096,
            allocation_bytes: 4 * 1024 * 1024,
            work: 4096,
            depth: 16,
        };
        parse_schema(
            "; @pn-instance-rule count-under-90\nexample = {2 => 0..99, 3 => tstr .size (0..40), 4 => bstr .size 32}",
            limits,
        )
        .expect("fixed schema syntax")
        .into_builder(limits)
        .expect("fixed schema builder")
        .finish()
        .expect("fixed schema resolution")
    });
    SCHEMA.get().ok_or(SchemaEvidenceError::Provider)
}
const EVIDENCE: ReadLimits = ReadLimits {
    input_bytes: 4096,
    canonical_allocation_bytes: 4096,
    evaluation: EvalLimits {
        scratch_bytes: 4096,
        work: 4096,
    },
    typed_allocation_bytes: 4096,
    output_bytes: 4096,
    schema: EvidenceSchemaLimits {
        source_bytes: 4096,
        output_bytes: 4096,
        allocation_bytes: 4 * 1024 * 1024,
        evaluation: EvalLimits {
            scratch_bytes: 4096,
            work: 4096,
        },
    },
};

fn count_under_90(values: &[FieldValue<'_>], work: &mut PredicateWork) -> Result<bool, PredicateFailure> {
    work.charge(1)?;
    let [FieldValue::Unsigned(count)] = values else {
        return Ok(false);
    };
    Ok(*count <= 90)
}

#[document(owner = "DOCMODEL", schema = synthetic_schema, case_type = ExampleCase, case = ExampleCase::Base, evidence = EVIDENCE, repr = map)]
#[body_rule(label = "count-under-90", fields(count), check = count_under_90)]
struct ExampleDoc {
    #[field(key = 2, min = 0, max = 99)]
    count: u64,
    #[field(key = 3, max_bytes = 40)]
    text: String,
    #[field(key = 4, reference)]
    child: [u8; 32],
}

// Justified: the fixed seven-field schema fixture must resolve for this test crate.
#[expect(clippy::expect_used, reason = "fixed seven-field schema fixture")]
fn wide_schema() -> Result<&'static Schema, SchemaEvidenceError> {
    static SCHEMA: OnceLock<Schema> = OnceLock::new();
    let _ = SCHEMA.get_or_init(|| {
        let limits = SchemaLimits {
            source_bytes: 4096,
            output_bytes: 4096,
            allocation_bytes: 4 * 1024 * 1024,
            work: 4096,
            depth: 16,
        };
        parse_schema(
            "wide = {2 => 0..99, 3 => 0..99, 4 => 0..99, 5 => 0..99, 6 => 0..99, 7 => 0..99, 8 => 0..99}",
            limits,
        )
        .expect("fixed wide schema syntax")
        .into_builder(limits)
        .expect("fixed wide schema builder")
        .finish()
        .expect("fixed wide schema resolution")
    });
    SCHEMA.get().ok_or(SchemaEvidenceError::Provider)
}

// The generated constructor has nine arguments: case, seven fields and limits.
#[document(owner = "DOCMODEL", schema = wide_schema, case_type = ExampleCase, case = ExampleCase::Base, evidence = EVIDENCE, repr = map)]
struct WideConstructorDoc {
    #[field(key = 2, min = 0, max = 99)]
    one: u64,
    #[field(key = 3, min = 0, max = 99)]
    two: u64,
    #[field(key = 4, min = 0, max = 99)]
    three: u64,
    #[field(key = 5, min = 0, max = 99)]
    four: u64,
    #[field(key = 6, min = 0, max = 99)]
    five: u64,
    #[field(key = 7, min = 0, max = 99)]
    six: u64,
    #[field(key = 8, min = 0, max = 99)]
    seven: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PairCase {
    Base,
}

// Justified: the fixed pair schema fixture must resolve for this test crate.
#[expect(clippy::expect_used, reason = "fixed pair schema fixture")]
fn pair_schema() -> Result<&'static Schema, SchemaEvidenceError> {
    static SCHEMA: OnceLock<Schema> = OnceLock::new();
    let _ = SCHEMA.get_or_init(|| {
        let limits = SchemaLimits {
            source_bytes: 4096,
            output_bytes: 4096,
            allocation_bytes: 4 * 1024 * 1024,
            work: 4096,
            depth: 16,
        };
        parse_schema("; @pn-instance-rule pair\npair = {2 => 0..99, 3 => 0..99}", limits)
            .expect("fixed pair syntax")
            .into_builder(limits)
            .expect("fixed pair builder")
            .finish()
            .expect("fixed pair resolution")
    });
    SCHEMA.get().ok_or(SchemaEvidenceError::Provider)
}

#[document(owner = "DOCMODEL", schema = pair_schema, case_type = PairCase, case = PairCase::Base, evidence = EVIDENCE, repr = map)]
#[body_rule(label = "pair", fields(first, second), check = pair_check)]
struct PairDoc {
    #[field(key = 2, min = 0, max = 99)]
    first: u64,
    #[field(key = 3, min = 0, max = 99)]
    second: u64,
}

#[document(owner = "DOCMODEL", schema = pair_schema, case_type = PairCase, case = PairCase::Base, evidence = EVIDENCE, repr = map)]
#[body_rule(label = "pair", fields(__borrow_a, a), check = pair_check)]
struct CollisionDoc {
    #[field(key = 2, min = 0, max = 99)]
    __borrow_a: u64,
    #[field(key = 3, min = 0, max = 99)]
    a: u64,
}

fn pair_check(values: &[FieldValue<'_>], work: &mut PredicateWork) -> Result<bool, PredicateFailure> {
    work.charge(1)?;
    Ok(matches!(values, [FieldValue::Unsigned(_), FieldValue::Unsigned(_)]))
}

const CASE_TRUE: bool = true;

// Justified: the fixed shadow schema fixture must resolve for this test crate.
#[expect(clippy::expect_used, reason = "fixed shadow schema fixture")]
fn shadow_schema() -> Result<&'static Schema, SchemaEvidenceError> {
    static SCHEMA: OnceLock<Schema> = OnceLock::new();
    let limits = SchemaLimits {
        source_bytes: 4096,
        output_bytes: 4096,
        allocation_bytes: 4 * 1024 * 1024,
        work: 4096,
        depth: 16,
    };
    let _ = SCHEMA.get_or_init(|| {
        parse_schema("shadow = {2 => bool}", limits)
            .expect("fixed shadow syntax")
            .into_builder(limits)
            .expect("fixed shadow builder")
            .finish()
            .expect("fixed shadow resolution")
    });
    SCHEMA.get().ok_or(SchemaEvidenceError::Provider)
}

mod case_shadow {
    use super::CASE_TRUE as selected;
    use super::document;

    #[document(owner = "DOCMODEL", schema = super::shadow_schema, case_type = bool, case = selected, evidence = super::EVIDENCE, repr = map)]
    pub(super) struct ShadowDoc {
        #[field(key = 2)]
        selected: bool,
    }

    pub(super) fn offered_case() -> bool {
        selected
    }
}

/// ´test:integration:case-path-cannot-be-shadowed-by-a-field´
#[test]
fn case_path_cannot_be_shadowed_by_a_field() {
    assert!(case_shadow::offered_case());
    assert!(matches!(
        case_shadow::ShadowDoc::try_new(false, false, limits()),
        Err(ConstructError::CaseMismatch { selected: 0 })
    ));
    let read = case_shadow::ShadowDoc::read(&[0xa1, 0x02, 0xf4], limits()).expect("fixed case from module binding");
    assert!(read.case());
}

mod caller_scope {
    use super::ExampleCase;
    type Result<T> = Option<T>;
    macro_rules! unreachable {
        ($value:expr) => {
            $value
        };
    }

    #[pn_document::document(owner = "DOCMODEL", schema = super::synthetic_schema, case_type = ExampleCase, case = ExampleCase::Base, evidence = super::EVIDENCE, repr = map)]
    #[body_rule(label = "count-under-90", fields(count), check = super::count_under_90)]
    pub(super) struct ShadowDoc {
        #[field(key = 2, min = 0, max = 99)]
        count: u64,
        #[field(key = 3, max_bytes = 40)]
        text: String,
        #[field(key = 4, reference)]
        child: [u8; 32],
    }

    pub(super) fn marker(give: bool) -> Result<u8> {
        let _ = unreachable!(1u8);
        give.then_some(7)
    }
}

/// ´test:integration:caller-result-alias-and-super-rule´
#[test]
fn caller_result_alias_and_super_rule() {
    assert_eq!(caller_scope::marker(true), Some(7));
    let doc = caller_scope::ShadowDoc::try_new(ExampleCase::Base, 42, String::from("hi"), [7; 32], limits())
        .expect("qualified expansion in shadowed scope");
    assert_eq!(doc.count(), 42);
    assert_eq!(doc.bytes().as_ref()[..4], [0xa3, 0x02, 0x18, 42]);
}

/// ´test:integration:predicate-allowances´
#[test]
fn predicate_allowances() {
    assert!(WideConstructorDoc::try_new(ExampleCase::Base, 1, 2, 3, 4, 5, 6, 7, limits()).is_ok());
    let mut exact = limits();
    exact.validation_work = 4;
    assert!(ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), [7; 32], exact).is_ok());
    let mut short = exact;
    short.validation_work = 3;
    assert!(matches!(
        ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), [7; 32], short),
        Err(ConstructError::Fields(FieldError::Predicate {
            cause: PredicateFailure::Work,
            ..
        }))
    ));
    short.validation_work = 0;
    assert!(matches!(
        ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), [7; 32], short),
        Err(ConstructError::Resource(ResourceFailure::Limit))
    ));
}

/// ´test:integration:membership-validator-bypass´
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "inv:xchg:document-description")]
fn membership_validator_bypass() {
    let mut doc = ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), [7; 32], limits()).expect("fixed fields");
    doc.count = 100;
    drop(doc.bytes());
}

fn limits() -> InstanceLimits {
    InstanceLimits::new(
        4096,
        4096,
        4096,
        4096,
        4096,
        4096,
        8,
        pn_cbor_serde::Limits {
            bytes: 4096,
            items: 32,
            depth: 8,
            scratch: 8,
            work: 4096,
        },
    )
}

/// ´test:integration:one-case-roundtrip´
#[test]
fn one_case_roundtrip() {
    let word = [7; 32];
    assert!(matches!(
        ExampleDoc::try_new(ExampleCase::Other, 42, String::from("hi"), word, limits()),
        Err(ConstructError::CaseMismatch { selected: 0 })
    ));
    let doc = ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), word, limits()).expect("fields admitted");
    assert_eq!(doc.case(), ExampleCase::Base);
    assert_eq!(doc.count(), 42);
    assert_eq!(doc.text(), "hi");
    assert_eq!(doc.child(), &word);
    let first = doc.bytes();
    let mut expected = vec![0xa3, 0x02, 0x18, 42, 0x03, 0x62, b'h', b'i', 0x04, 0x58, 0x20];
    expected.extend_from_slice(&word);
    assert_eq!(first.as_ref(), expected);
    let second = doc.bytes();
    assert_eq!(second.as_ref(), first.as_ref());
    let read = ExampleDoc::read(first.as_ref(), limits()).expect("exact read");
    assert_eq!(read, doc);
    assert_eq!(read.bytes().as_ref(), expected);
}

/// ´test:integration:generated-profile-matches-wire´
#[test]
fn generated_profile_matches_wire() {
    use pn_cbor_serde::{CodecProfile, Key, Layout};

    let profile = <__example_doc_wire::Wire<'_> as CodecProfile>::PROFILE;
    let Layout::Struct(members) = profile.layout() else {
        panic!("generated map wire must have struct members");
    };
    assert_eq!(members.len(), 3);
    assert_eq!(members[0].serde_name(), "count");
    assert_eq!(members[0].key(), Key::Unsigned(2));
    assert_eq!(members[1].serde_name(), "text");
    assert_eq!(members[1].key(), Key::Unsigned(3));
    assert_eq!(members[2].serde_name(), "child");
    assert_eq!(members[2].key(), Key::Unsigned(4));
}

/// ´test:integration:read-owned-fields-match-input´
#[test]
fn read_owned_fields_match_input() {
    let bytes = [0xa2, 0x02, 0x07, 0x03, 0x09];
    let read = PairDoc::read(&bytes, limits()).expect("two same-kind fields admitted");
    assert_eq!(read.first(), 7);
    assert_eq!(read.second(), 9);
    assert_eq!(read.bytes().as_ref(), bytes);
    let built = PairDoc::try_new(PairCase::Base, 7, 9, limits()).expect("typed fields admitted");
    assert_eq!(built.bytes().as_ref(), bytes);
    assert_eq!(built, read);
}

/// ´test:integration:generated-locals-cannot-shadow-fields´
#[test]
fn generated_locals_cannot_shadow_fields() {
    let bytes = [0xa2, 0x02, 0x07, 0x03, 0x09];
    let read = CollisionDoc::read(&bytes, limits()).expect("same-kind fields with a generated-looking name admitted");
    assert_eq!(read.__borrow_a(), 7);
    assert_eq!(read.a(), 9);
    assert_eq!(read.bytes().as_ref(), bytes);
    let built = CollisionDoc::try_new(PairCase::Base, 7, 9, limits()).expect("same-kind fields admitted");
    assert_eq!(built.bytes().as_ref(), bytes);
}

/// ´test:integration:constructor-read-cause-parity´
#[test]
fn constructor_read_cause_parity() {
    let word = [7; 32];
    let constructed = ExampleDoc::try_new(ExampleCase::Base, 100, String::from("hi"), word, limits());
    let Err(ConstructError::Fields(FieldError::Shape(cause))) = constructed else {
        panic!("expected constructor range refusal");
    };
    assert_eq!(cause.field, Some(0));
    assert_eq!(cause.kind, ShapeKind::Range);
    assert_eq!(cause.offset, None);

    let valid = ExampleDoc::try_new(ExampleCase::Base, 90, String::from("hi"), word, limits()).expect("valid document");
    let mut bytes = valid.bytes().as_ref().to_vec();
    bytes[3] = 100;
    let read = ExampleDoc::read(&bytes, limits());
    let Err(StructuralReadError::Fields(FieldError::Shape(cause))) = read else {
        panic!("expected read range refusal");
    };
    assert_eq!(cause.field, Some(0));
    assert_eq!(cause.kind, ShapeKind::Range);
    assert_eq!(cause.offset, Some(2));
}

/// ´test:integration:predicate-cause-parity´
#[test]
fn predicate_cause_parity() {
    let word = [7; 32];
    let constructed = ExampleDoc::try_new(ExampleCase::Base, 91, String::from("hi"), word, limits());
    let Err(ConstructError::Fields(FieldError::Rule(cause))) = constructed else {
        panic!("expected constructor predicate refusal");
    };
    assert_eq!(cause.rule, 0);
    assert_eq!(cause.offset, None);

    let valid = ExampleDoc::try_new(ExampleCase::Base, 90, String::from("hi"), word, limits()).expect("valid document");
    let mut bytes = valid.bytes().as_ref().to_vec();
    bytes[3] = 91;
    let read = ExampleDoc::read(&bytes, limits());
    let Err(StructuralReadError::Fields(FieldError::Rule(cause))) = read else {
        panic!("expected read predicate refusal");
    };
    assert_eq!(cause.rule, 0);
    assert_eq!(cause.offset, None);
}

/// ´test:integration:declared-root-type-and-locations´
#[test]
fn declared_root_type_and_locations() {
    let Err(StructuralReadError::Fields(FieldError::Shape(root))) = ExampleDoc::read(&[0x80], limits()) else {
        panic!("array root must refuse the map declaration");
    };
    assert_eq!(root.field, None);
    assert_eq!(root.offset, Some(0));
    assert_eq!(root.kind, ShapeKind::Type);

    let Err(StructuralReadError::Fields(FieldError::Shape(missing))) = ExampleDoc::read(&[0xa0], limits()) else {
        panic!("empty map must name its first missing field");
    };
    assert_eq!(missing.field, Some(0));
    assert_eq!(missing.offset, None);
    assert_eq!(missing.kind, ShapeKind::MissingKey);

    let Err(StructuralReadError::Fields(FieldError::Shape(unknown))) = ExampleDoc::read(&[0xa1, 0x01, 0xf5], limits()) else {
        panic!("unknown key must keep its source offset");
    };
    assert_eq!(unknown.field, None);
    assert_eq!(unknown.offset, Some(1));
    assert_eq!(unknown.kind, ShapeKind::UnknownKey);
}

/// ´test:integration:codec-budget-before-seal´
#[test]
fn codec_budget_before_seal() {
    let word = [7; 32];
    let baseline = ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), word, limits()).expect("baseline");
    let exact = baseline.bytes().as_ref().len();
    // Three fields take seven item visits; each of the two compared one-byte
    // keys costs its encoded byte plus one, for four comparison units total.
    let required_work = exact + 7 + 4;
    let cases = [
        (
            "bytes",
            pn_cbor_serde::Limits {
                bytes: exact - 1,
                ..limits().codec
            },
        ),
        (
            "items",
            pn_cbor_serde::Limits {
                items: 6,
                ..limits().codec
            },
        ),
        (
            "depth",
            pn_cbor_serde::Limits {
                depth: 1,
                ..limits().codec
            },
        ),
        (
            "scratch",
            pn_cbor_serde::Limits {
                scratch: 0,
                ..limits().codec
            },
        ),
        (
            "work",
            pn_cbor_serde::Limits {
                work: required_work - 1,
                ..limits().codec
            },
        ),
    ];
    for (name, codec) in cases {
        let mut allowance = limits();
        allowance.codec = codec;
        assert!(
            matches!(
                ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), word, allowance),
                Err(ConstructError::Resource(ResourceFailure::Limit))
            ),
            "{name}"
        );
    }
    let mut allowance = limits();
    allowance.output_bytes = exact - 1;
    assert!(matches!(
        ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), word, allowance),
        Err(ConstructError::Resource(ResourceFailure::Limit))
    ));
    let mut allowance = limits();
    allowance.scratch_bytes = 0;
    assert!(matches!(
        ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), word, allowance),
        Err(ConstructError::Resource(ResourceFailure::Limit))
    ));
    let mut allowance = limits();
    allowance.typed_bytes = 0;
    assert!(matches!(
        ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), word, allowance),
        Err(ConstructError::Resource(ResourceFailure::Limit))
    ));

    let mut exact_allowance = limits();
    exact_allowance.output_bytes = exact;
    exact_allowance.scratch_bytes = std::mem::size_of::<pn_cbor_serde::Frame>();
    exact_allowance.codec = pn_cbor_serde::Limits {
        bytes: exact,
        items: 7,
        depth: 2,
        scratch: 1,
        work: required_work,
    };
    let admitted =
        ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), word, exact_allowance).expect("exact codec allowance");
    assert_eq!(admitted.bytes().as_ref(), baseline.bytes().as_ref());
}

/// ´test:integration:typed-accounting-boundary´
#[test]
fn typed_accounting_boundary() {
    let word = [7; 32];
    let baseline = ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), word, limits()).expect("baseline");
    let bytes = baseline.bytes();
    let accepted = |bound: usize| {
        let mut allowance = limits();
        allowance.typed_bytes = bound;
        ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), word, allowance).is_ok()
    };
    let mut lower = 0;
    let mut upper = limits().typed_bytes;
    while lower < upper {
        let middle = lower + (upper - lower) / 2;
        if accepted(middle) {
            upper = middle;
        } else {
            lower = middle + 1;
        }
    }
    let derived =
        std::mem::size_of::<__example_doc_accounting_layout>() + "hi".len() + pn_document::__private::shared_owner_size();
    assert_eq!(lower, derived);
    assert!(lower > 0);
    assert!(accepted(lower));
    assert!(!accepted(lower - 1));
    let mut exact = limits();
    exact.typed_bytes = lower;
    assert!(ExampleDoc::read(bytes.as_ref(), exact).is_ok());
    exact.typed_bytes -= 1;
    assert!(matches!(
        ExampleDoc::read(bytes.as_ref(), exact),
        Err(StructuralReadError::Resource(ResourceFailure::Limit))
    ));
}

/// ´test:integration:declared-lease-survives-doc´
#[test]
fn declared_lease_survives_doc() {
    let built = ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), [7; 32], limits()).expect("fixed fields");
    let lease = built.bytes();
    let shared = built.bytes();
    assert_eq!(lease.as_ref(), shared.as_ref());
    drop(built);
    assert_eq!(lease.as_ref(), shared.as_ref());
    let read = ExampleDoc::read(lease.as_ref(), limits()).expect("retained read");
    drop(lease);
    assert_eq!(read.bytes().as_ref(), shared.as_ref());
}

/// ´test:integration:constructor-does-not-traverse´
// Justified: the child process and capture locks are controlled test infrastructure.
#[expect(
    clippy::disallowed_methods,
    clippy::significant_drop_tightening,
    reason = "isolated observation fixture"
)]
#[test]
fn constructor_does_not_traverse() {
    if std::env::var_os("PN_DOCUMENT_CONSTRUCTOR_CHILD").is_none() {
        let output = std::process::Command::new(std::env::current_exe().expect("test executable"))
            .args(["--exact", "constructor_does_not_traverse", "--nocapture"])
            .env("PN_DOCUMENT_CONSTRUCTOR_CHILD", "1")
            .output()
            .expect("isolated observer child");
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        return;
    }
    let capture = SpanCapture::default();
    let observed = capture.clone();
    tracing::subscriber::with_default(capture, || {
        drop(
            ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), [7; 32], limits())
                .expect("construction admits typed contributions"),
        );
    });
    let records = observed.records.lock().expect("span records");
    assert!(records.iter().any(|(_, item)| item == "PublicationPlan::derive"));
    assert!(!records.iter().any(|(_, item)| item == "Publication::write_once"));
}

/// ´test:integration:fixed-candidate-no-owned-pass´
// Justified: the child process and capture locks are controlled test infrastructure.
#[expect(
    clippy::disallowed_methods,
    clippy::significant_drop_tightening,
    reason = "isolated observation fixture"
)]
#[test]
fn fixed_candidate_no_owned_pass() {
    if std::env::var_os("PN_DOCUMENT_FIXED_CANDIDATE_CHILD").is_none() {
        let output = std::process::Command::new(std::env::current_exe().expect("test executable"))
            .args(["--exact", "fixed_candidate_no_owned_pass", "--nocapture"])
            .env("PN_DOCUMENT_FIXED_CANDIDATE_CHILD", "1")
            .output()
            .expect("isolated observer child");
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        return;
    }
    let bytes = [0xa2, 0x02, 0x07, 0x03, 0x09];
    let capture = SpanCapture::default();
    let observed = capture.clone();
    tracing::subscriber::with_default(capture, || {
        drop(PairDoc::read(&bytes, limits()).expect("borrowed fixed candidate"));
    });
    let records = observed.records.lock().expect("span records");
    assert!(!records.iter().any(|(_, item)| item == "decode::Value::from_canonical_bytes"));
}

#[derive(Default)]
struct RecordedFields {
    owner: Option<String>,
    item: Option<String>,
    outcome: Option<String>,
    values: Vec<(String, String)>,
}

impl Visit for RecordedFields {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.values.push((field.name().to_owned(), value.to_owned()));
        match field.name() {
            "execution_owner" => self.owner = Some(value.to_owned()),
            "source_item" => self.item = Some(value.to_owned()),
            "outcome" => self.outcome = Some(value.to_owned()),
            _ => {}
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        let text = format!("{value:?}");
        self.record_str(field, text.trim_matches('"'));
    }
}

#[derive(Clone, Default)]
struct SpanCapture {
    next: Arc<AtomicU64>,
    records: Arc<Mutex<Vec<(String, String)>>>,
    events: Arc<Mutex<Vec<(String, String, String)>>>,
    items: Arc<Mutex<std::collections::BTreeMap<u64, String>>>,
    values: Arc<Mutex<Vec<(String, String, String)>>>,
    active: Arc<Mutex<Vec<String>>>,
}

impl Subscriber for SpanCapture {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }
    fn register_callsite(&self, _: &'static Metadata<'static>) -> Interest {
        Interest::always()
    }
    // Justified: these locks capture spans in a test-only subscriber.
    #[expect(clippy::expect_used, reason = "test subscriber lock")]
    fn new_span(&self, attrs: &Attributes<'_>) -> Id {
        let mut fields = RecordedFields::default();
        attrs.record(&mut fields);
        let id = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        if let (Some(owner), Some(item)) = (fields.owner, fields.item) {
            self.values
                .lock()
                .expect("span values")
                .extend(fields.values.into_iter().map(|(field, value)| (item.clone(), field, value)));
            self.items.lock().expect("span items").insert(id, item.clone());
            self.records.lock().expect("span capture lock").push((owner, item));
        }
        Id::from_u64(id)
    }
    // Justified: these locks capture values in a test-only subscriber.
    #[expect(clippy::expect_used, reason = "test subscriber lock")]
    fn record(&self, id: &Id, values: &Record<'_>) {
        let mut fields = RecordedFields::default();
        values.record(&mut fields);
        let item = self.items.lock().expect("span items").get(&id.into_u64()).cloned();
        if let Some(item) = item {
            self.values
                .lock()
                .expect("span values")
                .extend(fields.values.into_iter().map(|(field, value)| (item.clone(), field, value)));
        }
    }
    fn record_follows_from(&self, _: &Id, _: &Id) {}
    // Justified: these locks capture events in a test-only subscriber.
    #[expect(clippy::expect_used, reason = "test subscriber lock")]
    fn event(&self, event: &Event<'_>) {
        let mut fields = RecordedFields::default();
        event.record(&mut fields);
        let item = self.active.lock().expect("active spans").last().cloned();
        if let Some(item) = item {
            self.values.lock().expect("span values").extend(
                fields
                    .values
                    .iter()
                    .cloned()
                    .map(|(field, value)| (item.clone(), field, value)),
            );
        }
        if let (Some(owner), Some(item), Some(outcome)) = (fields.owner, fields.item, fields.outcome) {
            self.events.lock().expect("event capture lock").push((owner, item, outcome));
        }
    }
    // Justified: these locks track the active span in a test-only subscriber.
    #[expect(clippy::expect_used, reason = "test subscriber lock")]
    fn enter(&self, id: &Id) {
        let item = self.items.lock().expect("span items").get(&id.into_u64()).cloned();
        if let Some(item) = item {
            self.active.lock().expect("active spans").push(item);
        }
    }
    // Justified: this lock tracks the active span in a test-only subscriber.
    #[expect(clippy::expect_used, reason = "test subscriber lock")]
    fn exit(&self, _: &Id) {
        self.active.lock().expect("active spans").pop();
    }
}

#[cfg(debug_assertions)]
#[derive(Clone)]
struct MembershipCapture(Arc<Mutex<Vec<std::collections::BTreeMap<String, String>>>>);

#[cfg(debug_assertions)]
#[derive(Default)]
struct MembershipFields(std::collections::BTreeMap<String, String>);

#[cfg(debug_assertions)]
impl Visit for MembershipFields {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.insert(field.name().to_owned(), value.to_owned());
    }
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        self.record_str(field, format!("{value:?}").trim_matches('"'));
    }
}

#[cfg(debug_assertions)]
impl Subscriber for MembershipCapture {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.is_event() && *metadata.level() <= tracing::Level::DEBUG
    }
    fn register_callsite(&self, metadata: &'static Metadata<'static>) -> Interest {
        if metadata.is_event() {
            Interest::always()
        } else {
            Interest::never()
        }
    }
    // Justified: this test subscriber rejects spans while verifying parent-free events.
    #[expect(clippy::panic, reason = "parent-free event fixture")]
    fn new_span(&self, _: &Attributes<'_>) -> Id {
        panic!("membership capture disables parent spans")
    }
    fn record(&self, _: &Id, _: &Record<'_>) {}
    fn record_follows_from(&self, _: &Id, _: &Id) {}
    fn enter(&self, _: &Id) {}
    fn exit(&self, _: &Id) {}
    // Justified: this lock captures membership events for the test.
    #[expect(clippy::expect_used, reason = "test subscriber lock")]
    fn event(&self, event: &Event<'_>) {
        assert!(event.parent().is_none(), "membership event has no explicit parent");
        let mut fields = MembershipFields::default();
        event.record(&mut fields);
        if fields
            .0
            .get("source_item")
            .is_some_and(|item| item == "assert_fixed_membership")
        {
            fields.0.insert("event_name".to_owned(), event.metadata().name().to_owned());
            fields
                .0
                .insert("event_level".to_owned(), event.metadata().level().to_string());
            self.0.lock().expect("membership capture").push(fields.0);
        }
    }
}

#[cfg(debug_assertions)]
// Justified: required fields in captured fixture events must be present and numeric.
#[expect(clippy::expect_used, reason = "fixed event fixture")]
fn assert_membership_attribution(fields: &std::collections::BTreeMap<String, String>, outcome: &str) {
    for (name, expected) in [
        ("event_name", "inv:xchg:document-description"),
        ("event_level", "DEBUG"),
        ("claim_owner", "PNTRANSPORT"),
        ("claim_label", "inv:xchg:document-description"),
        ("execution_owner", "DOCMODEL"),
        ("operation", "fixed_membership"),
        ("event_kind", "completion"),
        ("source_item", "assert_fixed_membership"),
        ("outcome", outcome),
    ] {
        assert_eq!(fields.get(name).map(String::as_str), Some(expected), "{name}");
    }
    for name in ["evaluation_work", "evaluation_scratch_bytes", "evaluation_allocation_calls"] {
        fields
            .get(name)
            .expect("resource field")
            .parse::<usize>()
            .expect("numeric resource field");
    }
}

/// ´test:integration:declaration-observation-placement´
// Justified: this test probes observation in a controlled child process.
#[expect(clippy::disallowed_methods, reason = "isolated observation fixture")]
// Justified: only the debug capture branch triggers the drop-lifetime lint.
#[cfg_attr(
    debug_assertions,
    expect(clippy::significant_drop_tightening, reason = "debug capture guard lifetime")
)]
#[test]
fn declaration_observation_placement() {
    if std::env::var_os("PN_DOCUMENT_OBSERVE_CHILD").is_none() {
        let output = std::process::Command::new(std::env::current_exe().expect("test executable"))
            .args(["--exact", "declaration_observation_placement", "--nocapture"])
            .env("PN_DOCUMENT_OBSERVE_CHILD", "1")
            .output()
            .expect("isolated observer child");
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed; 0 failed"));
        return;
    }
    let capture = SpanCapture::default();
    let observed = capture.clone();
    tracing::subscriber::with_default(capture, || {
        let doc =
            ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), [7; 32], limits()).expect("observed construction");
        assert!(
            !observed
                .records
                .lock()
                .expect("span records")
                .iter()
                .any(|(_, item)| item == "Publication::write_once"),
            "construction must not traverse the wire"
        );
        let first = doc.bytes();
        let public_bytes: &[u8] = first.as_ref();
        let lease_debug = format!("{first:?}");
        assert!(lease_debug.contains("is_empty: false"));
        assert!(lease_debug.contains(&format!("bytes: {public_bytes:?}")));
        let _cached = doc.bytes();
        let read = ExampleDoc::read(first.as_ref(), limits()).expect("observed read");
        let _retained = read.bytes();
    });
    let records = observed.records.lock().expect("span records");
    let count = |owner: &str, item: &str| records.iter().filter(|(o, i)| o == owner && i == item).count();
    assert_eq!(count("DOCMODEL", "ExampleDoc::try_new"), 1);
    assert_eq!(count("DOCMODEL", "ExampleDoc::read"), 1);
    assert_eq!(count("DOCMODEL", "ExampleDoc::bytes"), 3);
    assert_eq!(count("DOCMODEL", "PublicationPlan::derive"), 1);
    assert_eq!(count("DOCMODEL", "Publication::reserve"), 1);
    assert_eq!(count("DOCMODEL", "Publication::write_once"), 1);
    let values = observed.values.lock().expect("span values");
    let has = |item: &str, field: &str, fragment: &str| {
        values
            .iter()
            .any(|(i, f, value)| i == item && f == field && value.contains(fragment))
    };
    assert!(has("PublicationPlan::derive", "fields", "MapContribution"));
    assert!(has("PublicationPlan::derive", "return", "PublicationPlan {"));
    assert!(has("Publication::write_once", "limits", "Limits"));
    assert!(has("Publication::write_once", "return", "43"));
    assert!(has("ExampleDoc::bytes", "self", "ExampleDoc"));
    assert!(has("ExampleDoc::bytes", "return", "ByteLease"));
    assert_eq!(count("CBORSERDE", "decode::Value::from_canonical_bytes"), 0);
    #[cfg(debug_assertions)]
    assert_eq!(count("DOCMODEL", "inspect_fixed_binding"), 1);
    #[cfg(not(debug_assertions))]
    assert_eq!(count("DOCMODEL", "inspect_fixed_binding"), 0);
    #[cfg(debug_assertions)]
    {
        let events = observed.events.lock().expect("membership events");
        let membership = events
            .iter()
            .filter(|(owner, item, _)| owner == "DOCMODEL" && item == "assert_fixed_membership")
            .collect::<Vec<_>>();
        assert_eq!(membership.len(), 2);
        assert!(membership.iter().all(|(_, _, outcome)| outcome == "accepted"));
    }
    #[cfg(debug_assertions)]
    {
        let doc =
            ExampleDoc::try_new(ExampleCase::Base, 42, String::from("hi"), [7; 32], limits()).expect("fixed membership fixture");
        let bytes = doc.bytes();
        let capture = MembershipCapture(Arc::new(Mutex::new(Vec::new())));
        let observed = capture.0.clone();
        tracing::subscriber::with_default(capture, || {
            drop(ExampleDoc::read(bytes.as_ref(), limits()).expect("accepted membership read"));
            let mut bounded = limits();
            bounded.validation_work = 4;
            drop(ExampleDoc::read(bytes.as_ref(), bounded).expect("insufficient membership allowance still reads"));
        });
        let events = observed.lock().expect("membership events");
        assert_eq!(events.len(), 2);
        assert_membership_attribution(&events[0], "accepted");
        assert_membership_attribution(&events[1], "skipped");
    }
}
