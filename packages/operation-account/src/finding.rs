//! The common part of a finding
//! (´[DESIGN-dec:operation:finding-common-part]´).

use core::fmt;
use std::sync::Arc;

use crate::{CoverageUnit, Disposition, Judgment, Occurrence, QuestionOrder, unwritten};

/// An extract of one finding that keeps no subject alive
///
/// A clone shares the readings in constant work. The finding itself
/// stays with its holder. The common part has no public constructor here.
/// The choice of a maker remains open.
/// (´[DESIGN-dec:operation:finding-common-part]´).
///
/// ```
/// use pn_operation_account::*;
/// let _make = CommonFinding::clone;
/// ```
///
/// ```compile_fail,E0423
/// use pn_operation_account::*;
/// let _make = CommonFinding;
/// ```
///
/// A caller cannot require `Copy` of this type
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Clone>() {}
/// require::<CommonFinding>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: Copy>() {}
/// require::<CommonFinding>();
/// ```
///
/// A caller cannot require `PartialEq` of this type
/// (´[DESIGN-dec:compatibility:public-offered-traits]´).
///
/// ```
/// use pn_operation_account::*;
/// fn require<T: Eq>() {}
/// require::<Disposition>();
/// ```
///
/// ```compile_fail,E0277
/// use pn_operation_account::*;
/// fn require<T: PartialEq>() {}
/// require::<CommonFinding>();
/// ```
#[derive(Clone)]
pub struct CommonFinding(Arc<Readings>);

struct Readings {
    judgment: Judgment,
    occurrence: Occurrence,
    disposition: Disposition,
    order: QuestionOrder,
    coverage: Vec<CoverageUnit>,
}

impl fmt::Debug for CommonFinding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        unwritten((self, formatter))
    }
}

impl CommonFinding {
    /// The judgment named by the facility
    /// (´[DESIGN-dec:operation:finding-common-part]´).
    #[must_use]
    pub fn judgment(&self) -> &Judgment {
        &self.0.judgment
    }

    /// The subject occurrence without the subject's octets
    /// (´[DESIGN-dec:operation:finding-common-part]´).
    #[must_use]
    pub fn occurrence(&self) -> &Occurrence {
        &self.0.occurrence
    }

    /// The answer shared across facilities beside the facility's own outcome
    /// (´[DESIGN-dec:operation:finding-common-part]´).
    #[must_use]
    pub fn disposition(&self) -> Disposition {
        self.0.disposition
    }

    /// The settled place in the question order or the indication that it is unsettled
    /// (´[DESIGN-dec:operation:finding-common-part]´).
    #[must_use]
    pub fn order(&self) -> &QuestionOrder {
        &self.0.order
    }

    /// The coverage of this check
    ///
    /// Units ordered by a statement keep that relative order in every list
    /// that contains them. The shared type adds no further order.
    /// (´[DESIGN-dec:operation:finding-common-part]´).
    #[must_use]
    pub fn coverage(&self) -> &[CoverageUnit] {
        &self.0.coverage
    }
}

#[cfg(test)]
pub mod tests {
    //! Independent loans from the common part (´[DESIGN-dec:operation:finding-common-part]´).

    use super::*;
    use crate::{CoverageDesignation, CoverageStatus, SubjectRoot};

    pub fn stored_finding() -> CommonFinding {
        CommonFinding(Arc::new(Readings {
            judgment: Judgment::Proposition("structure"),
            occurrence: Occurrence {
                root: SubjectRoot::new(Vec::new(), None),
                path: Vec::new(),
            },
            disposition: Disposition::Positive,
            order: QuestionOrder::Unsettled,
            coverage: vec![crate::coverage::tests::completed_unit()],
        }))
    }

    /// A retained copy lends the readings after the first holder goes.
    /// ´test:unit:common-copy-retains-all-five-readings´
    #[test]
    fn common_copy_retains_all_five_readings() {
        let finding = stored_finding();
        let kept = finding.clone();
        assert!(Arc::ptr_eq(&finding.0, &kept.0));
        drop(finding);
        assert_eq!(kept.judgment(), &Judgment::Proposition("structure"));
        assert_eq!(kept.occurrence().root, SubjectRoot::new(Vec::new(), None));
        assert_eq!(kept.occurrence().path, [] as [crate::PathStep; 0]);
        assert_eq!(kept.disposition(), Disposition::Positive);
        assert!(matches!(kept.order(), QuestionOrder::Unsettled));
        assert_eq!(kept.coverage().len(), 1);
        for unit in kept.coverage() {
            assert_eq!(unit.status(), CoverageStatus::Completed);
            assert!(matches!(
                unit.designation(),
                CoverageDesignation::Judgment(Judgment::Proposition("syntax"))
            ));
        }
    }
}
