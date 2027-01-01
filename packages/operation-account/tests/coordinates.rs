//! Written expectations for comparisons within declared inputs
//! (´[DESIGN-dec:operation:subject-root-readings]´)
//! (´[DESIGN-tab:operation:occurrence-path-alternatives]´).
//! These cases judge coordinates alone.

use core::cmp::Ordering::{Equal, Greater, Less};
use pn_operation_account::{Natural, Occurrence, PathStep, RootLevel, SubjectRoot};

fn number(value: u64) -> Natural {
    Natural::from(value)
}

/// A declared zero occupies a slot even if no neighbour was supplied.
/// ´test:integration:declared-zero-distinguishes-inputs-and-roots´
#[test]
fn declared_zero_distinguishes_inputs_and_roots() {
    let level = RootLevel::new(number(2), Some(number(0)), vec![number(6), number(1)]);
    assert_eq!(level.role(), &number(2));
    assert_eq!(level.input(), Some(&number(0)));
    assert_eq!(level.members(), &[number(6), number(1)]);
    let root = SubjectRoot::new(vec![level], Some(number(0)));
    assert_eq!(root.root_role(), Some(&number(0)));
    for (role, input, members, position, equal) in [
        (2, Some(0), vec![6, 1], Some(0), true),
        (1, Some(0), vec![6, 1], Some(0), false),
        (2, None, vec![6, 1], Some(0), false),
        (2, Some(1), vec![6, 1], Some(0), false),
        (2, Some(0), vec![6, 2], Some(0), false),
        (2, Some(0), vec![6], Some(0), false),
        (2, Some(0), vec![6, 1], None, false),
        (2, Some(0), vec![6, 1], Some(1), false),
    ] {
        let other = RootLevel::new(number(role), input.map(number), members.into_iter().map(number).collect());
        let candidate = SubjectRoot::new(vec![other], position.map(number));
        assert_eq!(candidate == root, equal, "{candidate:?} against {root:?}");
    }
}

/// Member positions stay local to their levels. Equal empty paths precede an extension.
/// ´test:integration:embedding-keeps-member-positions-local´
#[test]
fn embedding_keeps_member_positions_local() {
    let original = RootLevel::new(number(0), None, vec![]);
    assert_eq!(original.members(), [], "original level before embedding");
    let inner = RootLevel::new(number(4), None, vec![number(2)]);
    let root = SubjectRoot::new(vec![original, inner], None);
    let [outer, roster] = root.levels() else {
        assert_eq!(root.levels().len(), 2);
        return;
    };
    assert_eq!(outer.members(), [], "outer level after embedding");
    assert_eq!(roster.role(), &number(4));
    assert_eq!(roster.members(), &[number(2)]);
    assert!(root.root_role().is_none());
    let whole = Occurrence { root, path: vec![] };
    let expected = Occurrence {
        root: SubjectRoot::new(
            vec![
                RootLevel::new(number(0), None, vec![]),
                RootLevel::new(number(4), None, vec![number(2)]),
            ],
            None,
        ),
        path: vec![],
    };
    assert_eq!(whole, expected);
    let child = Occurrence {
        root: expected.root,
        path: vec![PathStep::MapEntry(number(0)), PathStep::MapKey],
    };
    assert_ne!(whole, child);
    assert!(whole.path < child.path);
    assert_ne!(
        child.root,
        SubjectRoot::new(vec![RootLevel::new(number(4), None, vec![number(2)])], None)
    );
}

/// Adjacent steps follow the published sequence and then their payloads.
/// ´test:integration:step-position-precedes-payload´
#[test]
fn step_position_precedes_payload() {
    use PathStep::{
        ArrayItem, ByteRange, EmbeddedItem, MapEntry, MapKey, MapValue, ModelField, ModelItem, ModelVariant, TagContent,
    };

    let steps = [
        ArrayItem(number(0)),
        ArrayItem(number(u64::MAX)),
        MapEntry(number(0)),
        MapKey,
        MapValue,
        TagContent,
        EmbeddedItem,
        ModelField(number(2)),
        ModelItem(number(0)),
        ModelVariant(number(1)),
        ByteRange(number(0), number(0)),
        ByteRange(number(0), number(4)),
        ByteRange(number(1), number(1)),
    ];
    for pair in steps.windows(2) {
        if let [a, b] = pair {
            assert_eq!(a.cmp(b), Less, "{pair:?}");
            assert_eq!(b.partial_cmp(a), Some(Greater), "{pair:?}");
            assert_eq!(a.cmp(a), Equal, "{pair:?}");
        }
    }
    assert!(vec![MapEntry(number(0)), MapKey] < vec![MapEntry(number(0)), MapValue]);
}
