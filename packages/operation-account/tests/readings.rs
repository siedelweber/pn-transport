//! Host expectations for designations, input boundaries and thread promises
//! (´[DESIGN-dec:operation:facility-supplied-designations]´)
//! (´[DESIGN-dec:operation:coverage-unit-readings]´)
//! (´[DESIGN-dec:operation:finding-common-part]´)
//! (´[DESIGN-dec:operation:export-after-refusal]´).

use pn_operation_account::{
    Blocker, CommonFinding, CoverageDesignation, CoveragePlace, CoverageRequest, CoverageUnit, Judgment, Natural, Obligation,
    Occurrence, RefusalIdentity, RequestOrigin, RequestPlace, RootLevel, SubjectRoot,
};

const fn shared<T: core::fmt::Debug + Send + Sync>() {}

/// All readings can travel and be shared. Origins and places also support equality.
/// ´test:integration:coverage-readings-cross-thread-boundaries´
#[test]
fn coverage_readings_cross_thread_boundaries() {
    fn identity<T: Eq + Clone>() {}
    fn equal<T: Eq>() {}
    shared::<Blocker>();
    shared::<CommonFinding>();
    shared::<CoverageDesignation>();
    shared::<CoveragePlace>();
    equal::<RequestOrigin>();
    equal::<CoveragePlace>();
    shared::<CoverageRequest>();
    shared::<CoverageUnit>();
    shared::<Obligation>();
    shared::<RefusalIdentity>();
    shared::<RequestOrigin>();
    shared::<RequestPlace>();
    identity::<RefusalIdentity>();
}

/// Equality distinguishes each text as well as an empty name from absence.
/// ´test:integration:obligation-equality-distinguishes-author-names´
#[test]
fn obligation_equality_distinguishes_author_names() {
    let expected = Obligation::new("names", "selections", "reading", Some("branch"));
    assert_ne!(expected, Obligation::new("names", "bindings", "reading", Some("branch")));
    assert_eq!(expected.name(), Some("branch"));
    assert_eq!(expected, Obligation::new("names", "selections", "reading", Some("branch")));
    assert_ne!(expected, Obligation::new("names", "selections", "reading", Some("leaf")));
    assert_ne!(expected, Obligation::new("names", "selections", "writing", Some("branch")));
    assert_ne!(expected, Obligation::new("records", "selections", "reading", Some("branch")));
    let unnamed = Obligation::new("names", "selections", "reading", None);
    assert_eq!(unnamed.name(), None);
    assert_ne!(unnamed, Obligation::new("names", "selections", "reading", Some("")));
}

/// Progress distinguishes inputs at the same level. Both kinds of designation match.
/// ´test:integration:input-boundary-needs-no-invented-occurrence´
#[test]
fn input_boundary_needs_no_invented_occurrence() {
    let input = CoveragePlace::Input {
        input: vec![RootLevel::new(Natural::from(2_u64), None, Vec::new())],
        reached: Some(Natural::from(7_u64)),
    };
    let earlier = CoveragePlace::Input {
        input: vec![RootLevel::new(Natural::from(2_u64), None, Vec::new())],
        reached: Some(Natural::from(6_u64)),
    };
    assert_ne!(input, earlier);
    assert_ne!(input, CoveragePlace::None);
    assert!(matches!(input, CoveragePlace::Input { input, reached: Some(n) }
        if matches!(input.as_slice(), [level] if level.role().as_u64() == Some(2)) && n.as_u64() == Some(7)));
    let occurrence = Occurrence {
        root: SubjectRoot::new(Vec::new(), None),
        path: Vec::new(),
    };
    assert!(matches!(CoveragePlace::Occurrence(occurrence), CoveragePlace::Occurrence(o) if o.path.is_empty()));
    assert_eq!(CoveragePlace::None, CoveragePlace::None);
    let choices = [
        CoverageDesignation::Judgment(Judgment::Proposition("syntax")),
        CoverageDesignation::Obligation(Obligation::new("syntax", "document", "input", None)),
    ];
    for choice in choices {
        match choice {
            CoverageDesignation::Judgment(value) => assert_eq!(value, Judgment::Proposition("syntax")),
            CoverageDesignation::Obligation(value) => assert_eq!(value, Obligation::new("syntax", "document", "input", None)),
        }
    }
}
