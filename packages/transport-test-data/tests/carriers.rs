//! External access and equality (´[DESIGN-dec:testing:carrier-fields-and-alternatives]´)
//! (´[DESIGN-dec:testing:carrier-traits]´). Literal data exercises representation alone.

use core::fmt::Debug;
use pn_transport_test_data::{Completeness, IncompleteReason, ReleaseStep, Snapshot, TestCase};

const fn carrier<T: Debug + Send + Sync>(_: &T) {}

const fn total<T: Eq>(_: &T) {}

/// An external holder can fill, read and change the owned records.
/// ´test:integration:owned-carriers-expose-their-fields´
#[test]
fn owned_carriers_expose_their_fields() {
    let mut case = TestCase {
        case_id: "pair",
        grounds: "Two bytes are required.",
        valid_neighbour: "pair",
        valid: vec![4, 5],
        neighbours: vec![("short", vec![4])],
        expected: [true, false],
        releases: vec![ReleaseStep {
            role_occurrence: 3,
            token: 9,
        }],
    };
    carrier(&case);
    assert_eq!(case.case_id, "pair");
    assert_eq!(case.grounds, "Two bytes are required.");
    assert_eq!(case.valid_neighbour, "pair");
    assert_eq!(case.valid, [4, 5]);
    assert_eq!(case.neighbours, [("short", vec![4])]);
    assert_eq!(case.expected, [true, false]);
    assert_eq!(case.releases.len(), 1);
    for step in &case.releases {
        carrier(step);
        assert_eq!(step.role_occurrence, 3);
        assert_eq!(step.token, 9);
    }
    case.valid = vec![6, 7];
    assert_eq!(case.valid, [6, 7]);

    let mut snapshot = Snapshot {
        case_id: "pair",
        owner: "buffer",
        selected_fault: Some("short"),
        reached_boundaries: vec!["read", "read"],
        evidence: [4],
        completeness: Completeness::Complete,
    };
    carrier(&snapshot);
    assert_eq!(snapshot.case_id, "pair");
    assert_eq!(snapshot.owner, "buffer");
    assert_eq!(snapshot.selected_fault, Some("short"));
    assert_eq!(snapshot.reached_boundaries, ["read", "read"]);
    assert_eq!(snapshot.evidence, [4]);
    assert_eq!(snapshot.completeness, Completeness::Complete);
    snapshot.selected_fault = None;
    assert_eq!(snapshot.selected_fault, None);
}

/// Every known alternative has a distinct value, including each reason.
/// ´test:integration:completeness-compares-all-known-values´
#[test]
fn completeness_compares_all_known_values() {
    use Completeness::{Complete, Incomplete};
    use IncompleteReason::{Loss, RecordingFailure, Unreached};

    let values = [
        Complete,
        Incomplete { reason: Loss },
        Incomplete { reason: Unreached },
        Incomplete {
            reason: RecordingFailure,
        },
    ];
    let answers = [
        [true, false, false, false],
        [false, true, false, false],
        [false, false, true, false],
        [false, false, false, true],
    ];
    let names = ["complete", "loss", "unreached", "failure"];
    for ((value, row), name) in values.iter().zip(answers).zip(names) {
        carrier(value);
        total(value);
        for (other, answer) in values.iter().zip(row) {
            assert_eq!(value == other, answer, "{value:?} against {other:?}");
        }
        let label = match value {
            Complete => "complete",
            Incomplete { reason } => {
                carrier(reason);
                total(reason);
                match reason {
                    Loss => "loss",
                    Unreached => "unreached",
                    RecordingFailure => "failure",
                    _ => "unknown",
                }
            }
        };
        assert_eq!(label, name);
    }
}
