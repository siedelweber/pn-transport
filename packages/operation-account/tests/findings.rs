//! Independent cases for the initial alternatives of findings
//! (´[DESIGN-dec:operation:facility-supplied-designations]´)
//! (´[DESIGN-dec:operation:question-order-place]´)
//! (´[DESIGN-dec:operation:finding-common-part]´)
//! (´[DESIGN-def:operation:coverage-statuses]´).
//! These cases check signatures alone for places supplied by a facility.

use core::fmt::Debug;
use pn_operation_account::{
    CoverageStatus, Disposition, EntryRole, EventPlace, InvalidDescription, ItemPlace, Judgment, Natural, Occurrence, PathStep,
    QuestionOrder, RootLevel, SettledPlace, SubjectRoot,
};

const fn common<T: Debug + Send + Sync>() {}

const fn free<T: Copy + Eq>() {}

/// All named types meet the debug and thread bounds. Event places, dispositions and statuses also meet Copy and Eq and need no drop.
/// ´test:integration:shared-coordinates-carry-thread-promises´
#[test]
fn shared_coordinates_carry_thread_promises() {
    common::<Occurrence>();
    common::<SubjectRoot>();
    common::<RootLevel>();
    common::<PathStep>();
    common::<EventPlace>();
    common::<ItemPlace>();
    common::<SettledPlace>();
    common::<QuestionOrder>();
    common::<Judgment>();
    common::<Disposition>();
    common::<CoverageStatus>();
    common::<EntryRole>();
    common::<InvalidDescription>();
    free::<EventPlace>();
    free::<Disposition>();
    free::<CoverageStatus>();
    assert!(!core::mem::needs_drop::<EventPlace>());
    assert!(!core::mem::needs_drop::<Disposition>());
    assert!(!core::mem::needs_drop::<CoverageStatus>());
}

/// Every published coordinate participates in identity.
/// ´test:integration:positions-distinguish-entries-of-different-lists´
#[test]
fn positions_distinguish_entries_of_different_lists() {
    let n = Natural::from;
    let role = EntryRole::new("syntax", "document-roles", n(0));
    assert_eq!(role, EntryRole::new("syntax", "document-roles", n(0)));
    assert_ne!(role, EntryRole::new("syntax", "selection-roles", n(0)));
    assert_ne!(role, EntryRole::new("content", "document-roles", n(0)));
    assert_ne!(role, EntryRole::new("syntax", "document-roles", n(1)));
    let position = |facility, stage, position| Judgment::Position {
        facility,
        stage: n(stage),
        position: n(position),
    };
    let first = position("syntax", 0, 0);
    assert_eq!(first, position("syntax", 0, 0));
    assert_ne!(first, position("syntax", 0, 1));
    assert_ne!(first, position("syntax", 1, 0));
    assert_ne!(first, position("other", 0, 0));
    assert_ne!(first, Judgment::Proposition("syntax"));
    assert_eq!(Judgment::Proposition("a"), Judgment::Proposition("a"));
    assert_ne!(Judgment::Proposition("a"), Judgment::Proposition("b"));
}

/// A settled root is distinct from a pending place.
/// ´test:integration:outer-match-needs-no-default´
#[test]
fn outer_match_needs_no_default() {
    for (place, expected) in [
        (QuestionOrder::Settled(SettledPlace::Root), true),
        (QuestionOrder::Unsettled, false),
    ] {
        let settled = match place {
            QuestionOrder::Settled(_) => true,
            QuestionOrder::Unsettled => false,
        };
        assert_eq!(settled, expected, "expected settlement {expected}");
    }
}

/// Each answer and each status has its own exhaustive arm.
/// ´test:integration:closed-choices-retain-their-cases´
#[test]
fn closed_choices_retain_their_cases() {
    use CoverageStatus::{Completed, Curtailed, DependencyBlocked, FailedOrUnavailable, Unexpanded};
    use Disposition::{Negative, Positive, UnableToJudge};

    for (answer, expected) in [(Positive, "yes"), (Negative, "no"), (UnableToJudge, "unknown")] {
        let observed = match answer {
            Positive => "yes",
            Negative => "no",
            UnableToJudge => "unknown",
        };
        assert_eq!(observed, expected, "{answer:?}");
        assert_eq!(answer == Positive, expected == "yes", "{answer:?}");
    }
    for (status, expected) in [
        (Completed, "made"),
        (FailedOrUnavailable, "reported"),
        (DependencyBlocked, "blocked"),
        (Curtailed, "cut"),
        (Unexpanded, "pending"),
    ] {
        let observed = match status {
            Completed => "made",
            FailedOrUnavailable => "reported",
            DependencyBlocked => "blocked",
            Curtailed => "cut",
            Unexpanded => "pending",
        };
        assert_eq!(observed, expected, "{status:?}");
        assert_eq!(status == Completed, expected == "made", "{status:?}");
    }
}
