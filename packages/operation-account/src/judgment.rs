//! Independent expectations and the answers facilities share
//! (´[DESIGN-dec:operation:finding-common-part]´).

use crate::Natural;

/// A published judgment named independently of its outcome
///
/// A fixed text retains its meaning. The stage counts from zero in the
/// list of stages. The position counts from zero in the list published
/// for that facility and stage. An unfamiliar
/// alternative names a judgment that neither known form designates.
/// A host can still compare that designation for equality.
/// Writing an expectation establishes no list membership or result.
/// (´[DESIGN-dec:operation:facility-supplied-designations]´).
///
/// An external match needs a fallback
/// (´[DESIGN-verif:compatibility:public-alternative-controls]´).
///
/// ```
/// use pn_operation_account::*;
/// fn inspect(value: Judgment) {
///     use Judgment::*;
///     match value {
///         Position { .. } | Proposition(_) => (),
///         _ => (),
///     }
/// }
/// ```
///
/// ```compile_fail,E0004
/// use pn_operation_account::*;
/// fn inspect(value: Judgment) {
///     use Judgment::*;
///     match value {
///         Position { .. } | Proposition(_) => (),
///     }
/// }
/// ```
///
/// The growing vocabulary withholds Copy
/// (´[DESIGN-verif:compatibility:public-held-value-contracts]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Copy>() {}
/// require::<Disposition>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Copy>() {}
/// require::<Judgment>();
/// ```
///
/// The growing vocabulary withholds Clone
/// (´[DESIGN-verif:compatibility:public-held-value-contracts]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<Disposition>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<Judgment>();
/// ```
///
/// A consumer cannot require `PartialOrd` here
/// (´[DESIGN-dec:operation:facility-supplied-designations]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: core::cmp::Ord>() {}
/// require::<PathStep>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: core::cmp::PartialOrd>() {}
/// require::<Judgment>();
/// ```
#[derive(Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Judgment {
    /// An entry of a facility's published list.
    Position {
        /// Stable designation of the facility.
        facility: &'static str,
        /// Stage in dependency order.
        stage: Natural,
        /// Position within that facility and stage.
        position: Natural,
    },
    /// The proposition selected for examination.
    Proposition(&'static str),
}

/// The three possible answers to a selected question
/// (´[DESIGN-dec:operation:finding-common-part]´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Disposition {
    /// Everything the question asks was judged and holds.
    Positive,
    /// A requirement of the question fails and the facility’s contract lets that failure decide,
    /// even if another part cannot be judged.
    Negative,
    /// No failure decides the question, but something needed only to answer it is missing or fails.
    /// For example, under an unsupported edition a failed form cannot decide admission
    /// (´[DESIGN-dec:documents:admission-edition-selection]´).
    UnableToJudge,
}

/// The status of a judgment or obligation in coverage
/// (´[DESIGN-def:operation:coverage-statuses]´).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CoverageStatus {
    /// A judgment was made. This alone says nothing about whether it holds.
    Completed,
    /// A completed judgment has a failed or unavailable disposition visible here.
    FailedOrUnavailable,
    /// A prerequisite blocks the proof.
    DependencyBlocked,
    /// The judgment was cut short.
    Curtailed,
    /// The scope remains to be expanded.
    Unexpanded,
}

/// The designation of an input role in a published list
///
/// Equality compares the full facility name, the full list name and the position in that list
/// (´[DESIGN-dec:operation:facility-supplied-designations]´).
///
/// A consumer cannot require `PartialOrd` here
/// (´[DESIGN-dec:operation:facility-supplied-designations]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: core::cmp::Ord>() {}
/// require::<PathStep>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: core::cmp::PartialOrd>() {}
/// require::<EntryRole>();
/// ```
///
/// A host can compare roles but cannot read the `facility` field directly.
///
/// ```
/// use pn_operation_account::{EntryRole, Natural};
/// fn check(mut value: EntryRole, other: EntryRole) { let _ = value == other; }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::{EntryRole, Natural};
/// fn check(mut value: EntryRole, other: EntryRole) { let _ = &value.facility; }
/// ```
///
/// A host can replace the whole role but cannot write the `facility` field directly.
///
/// ```
/// use pn_operation_account::{EntryRole, Natural};
/// fn check(mut value: EntryRole, other: EntryRole) { value = other; }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::{EntryRole, Natural};
/// fn check(mut value: EntryRole, other: EntryRole) { value.facility = "forms"; }
/// ```
///
/// A host can compare roles but cannot read the `list` field directly.
///
/// ```
/// use pn_operation_account::{EntryRole, Natural};
/// fn check(mut value: EntryRole, other: EntryRole) { let _ = value == other; }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::{EntryRole, Natural};
/// fn check(mut value: EntryRole, other: EntryRole) { let _ = &value.list; }
/// ```
///
/// A host can replace the whole role but cannot write the `list` field directly.
///
/// ```
/// use pn_operation_account::{EntryRole, Natural};
/// fn check(mut value: EntryRole, other: EntryRole) { value = other; }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::{EntryRole, Natural};
/// fn check(mut value: EntryRole, other: EntryRole) { value.list = "roles"; }
/// ```
///
/// A host can compare roles but cannot read the `position` field directly.
///
/// ```
/// use pn_operation_account::{EntryRole, Natural};
/// fn check(mut value: EntryRole, other: EntryRole) { let _ = value == other; }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::{EntryRole, Natural};
/// fn check(mut value: EntryRole, other: EntryRole) { let _ = &value.position; }
/// ```
///
/// A host can replace the whole role but cannot write the `position` field directly.
///
/// ```
/// use pn_operation_account::{EntryRole, Natural};
/// fn check(mut value: EntryRole, other: EntryRole) { value = other; }
/// ```
///
/// ```compile_fail,E0616
/// use pn_operation_account::{EntryRole, Natural};
/// fn check(mut value: EntryRole, other: EntryRole) { value.position = Natural::from(1_u64); }
/// ```
#[derive(Debug, Eq, PartialEq)]
pub struct EntryRole {
    facility: &'static str,
    list: &'static str,
    position: Natural,
}

impl EntryRole {
    /// Names the facility that publishes the list, the list itself and a position counted from zero
    /// (´[DESIGN-dec:operation:facility-supplied-designations]´).
    /// Use the same publisher and list names wherever the list is embedded,
    /// even when another facility is called. Construction makes no claim that the role exists.
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn new(facility: &'static str, list: &'static str, position: Natural) -> Self {
        Self {
            facility,
            list,
            position,
        }
    }
}

/// A diagnosis naming the first offending input role in entry order
/// (´[DESIGN-dec:operation:description]´).
///
/// A host can read the role that the facility supplies
/// (´[DESIGN-dec:operation:refusal-errors]´).
///
/// ```
/// use pn_operation_account::*;
/// fn read(value: &InvalidDescription) -> &EntryRole { value.role() }
/// ```
///
/// This interface offers callers no way to make a diagnosis. The next
/// example checks field privacy alone. It leaves the choice of a future
/// constructor open.
///
/// ```compile_fail,E0451
/// use pn_operation_account::*;
/// fn make(role: EntryRole) -> InvalidDescription { InvalidDescription { role } }
/// ```
#[derive(Debug)]
pub struct InvalidDescription {
    role: EntryRole,
}

impl InvalidDescription {
    /// Lends the role that is missing, repeated or in conflict
    /// (´[DESIGN-dec:operation:description]´).
    #[must_use]
    // Justified: The public signature gives no promise of constant evaluation.
    #[expect(clippy::missing_const_for_fn, reason = "The public design omits const")]
    pub fn role(&self) -> &EntryRole {
        &self.role
    }
}

#[cfg(test)]
mod tests {
    //! Storage of input role designations and the loan of a role by a diagnosis
    //! (´[DESIGN-dec:operation:facility-supplied-designations]´)
    //! (´[DESIGN-dec:operation:description]´).

    use super::{EntryRole, InvalidDescription, Natural};

    /// The publisher and the list occupy distinct slots.
    /// ´test:unit:designation-retains-publisher-list-and-position´
    #[test]
    fn designation_retains_publisher_list_and_position() {
        let role = EntryRole::new("syntax", "document-roles", Natural::from(3_u64));
        assert_eq!(role.facility, "syntax");
        assert_eq!(role.list, "document-roles");
        assert_eq!(role.position.as_u64(), Some(3));
    }

    /// The reading returns the stored role on loan.
    /// ´test:unit:diagnosis-lends-its-own-role´
    #[test]
    fn diagnosis_lends_its_own_role() {
        let diagnosis = InvalidDescription {
            role: EntryRole::new("content", "selection-roles", Natural::from(1_u64)),
        };
        let observed = diagnosis.role();
        assert_eq!(observed.facility, "content");
        assert_eq!(observed.list, "selection-roles");
        assert_eq!(observed.position.as_u64(), Some(1));
        assert!(core::ptr::eq(observed, &raw const diagnosis.role));
    }
}
